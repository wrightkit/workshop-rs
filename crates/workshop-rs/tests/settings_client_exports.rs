use sha2::{Digest, Sha256};
use workshop_rs::rules::IncompletenessKind;
use workshop_rs::{emitter, parser, roundtrip};

use super::common::{catalog, en, fixture, zh};

const FILES: [&str; 8] = [
    "bounty_hunter.ow",
    "control_occupation.ow",
    "deathmatch.ow",
    "escort.ow",
    "hall.ow",
    "hero_level.ow",
    "push.ow",
    "team.ow",
];

fn fixture_source(name: &str) -> String {
    std::fs::read_to_string(fixture("settings/client-zh-CN", name))
        .unwrap_or_else(|error| panic!("cannot read {name}: {error}"))
}

#[test]
fn client_zh_cn_fixtures_match_pinned_sha256() {
    let manifest: serde_json::Value =
        serde_json::from_str(&fixture_text_manifest()).expect("provenance manifest is valid JSON");
    let artifacts = manifest["artifacts"]
        .as_array()
        .expect("artifacts is an array");
    assert_eq!(artifacts.len(), FILES.len());

    for entry in artifacts {
        let source_fixture = entry["source_fixture"]
            .as_str()
            .expect("source_fixture is a string");
        let name = source_fixture
            .rsplit('/')
            .next()
            .expect("source_fixture has a file name");
        assert!(FILES.contains(&name), "unexpected fixture {name}");
        let bytes =
            std::fs::read(fixture("settings/client-zh-CN", name)).expect("fixture bytes readable");
        let digest = format!("{:x}", Sha256::digest(&bytes));
        assert_eq!(
            digest,
            entry["artifact_sha256"].as_str().unwrap_or_default(),
            "sha256 mismatch for {name}"
        );
    }
}

fn fixture_text_manifest() -> String {
    std::fs::read_to_string(fixture("settings/client-zh-CN", "provenance.json"))
        .expect("provenance.json readable")
}

#[test]
fn client_zh_cn_exports_parse_without_raw_settings_and_round_trip() {
    let catalog = catalog();
    for name in FILES {
        let source = fixture_source(name);
        let program = parser::parse(&source, &catalog, &zh())
            .unwrap_or_else(|error| panic!("{name} must parse as zh-CN: {error}"));
        program
            .validate()
            .unwrap_or_else(|error| panic!("{name} must validate: {error}"));
        let raw_issues: Vec<_> = program
            .semantic_issues(&catalog)
            .into_iter()
            .filter(|issue| issue.kind == IncompletenessKind::RawSetting)
            .collect();
        assert!(
            raw_issues.is_empty(),
            "{name} produced RawSetting issues: {raw_issues:?}"
        );

        for locale in [zh(), en()] {
            let emitted = emitter::emit(&program, &catalog, &locale)
                .unwrap_or_else(|error| panic!("{name} must emit for {locale:?}: {error}"));
            let reparsed = parser::parse(&emitted, &catalog, &locale).unwrap_or_else(|error| {
                panic!("{name} emitted text must reparse for {locale:?}: {error}")
            });
            assert!(
                roundtrip::equivalent(&program, &reparsed),
                "{name} round-trip changed WIR semantics for {locale:?}:\n{emitted}"
            );
        }
    }
}

#[test]
fn bare_modes_parse_and_emit_canonical_braced_blocks() {
    let catalog = catalog();
    for (name, header, en_header) in [
        ("bounty_hunter.ow", "赏金猎手 {", "Bounty Hunter {"),
        ("hall.ow", "死斗 {", "Deathmatch {"),
    ] {
        let program = parser::parse(&fixture_source(name), &catalog, &zh()).unwrap();
        let emitted = emitter::emit(&program, &catalog, &zh()).unwrap();
        assert!(
            emitted.lines().any(|line| line.trim() == header),
            "{name} should emit braced `{header}` line:\n{emitted}"
        );
        let en_emitted = emitter::emit(&program, &catalog, &en()).unwrap();
        assert!(
            en_emitted.lines().any(|line| line.trim() == en_header),
            "{name} should emit braced `{en_header}` line:\n{en_emitted}"
        );
    }
}

#[test]
fn declared_modes_localize_to_en_us_without_residual_chinese_keys() {
    let catalog = catalog();
    for (name, mode_header) in [
        ("control_occupation.ow", "Control"),
        ("escort.ow", "Escort"),
        ("push.ow", "Push"),
    ] {
        let program = parser::parse(&fixture_source(name), &catalog, &zh()).unwrap();
        let emitted = emitter::emit(&program, &catalog, &en()).unwrap();
        assert!(
            emitted.contains(mode_header),
            "{name} en-US output missing `{mode_header}`:\n{emitted}"
        );
        for chinese in [
            "职责限制",
            "机动推进",
            "攻防阵线",
            "闪点作战",
            "攻击护送",
            "运载目标",
            "占领要点",
        ] {
            assert!(
                !emitted.contains(chinese),
                "{name} en-US output still contains `{chinese}`:\n{emitted}"
            );
        }
    }
}

#[test]
fn inline_setting_after_mode_name_is_still_rejected() {
    let catalog = catalog();
    assert!(parser::parse("设置 { 模式 { 死斗: 开启 } }", &catalog, &zh()).is_err());
    assert!(parser::parse("settings { modes { Deathmatch: On } }", &catalog, &en()).is_err());
}
