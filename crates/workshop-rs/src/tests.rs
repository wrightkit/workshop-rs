#[path = "../tests/audit_regressions.rs"]
mod audit_regressions;
#[path = "../tests/closure.rs"]
mod closure;
#[path = "../tests/common/mod.rs"]
mod common;
#[path = "../tests/contextual_semantics.rs"]
mod contextual_semantics;
#[path = "../tests/detect.rs"]
mod detect;
#[path = "../tests/emitter.rs"]
mod emitter;
#[path = "../tests/internal.rs"]
pub(crate) mod internal;
#[path = "../tests/language_conformance.rs"]
mod language_conformance;
#[path = "../tests/locale.rs"]
mod locale;
#[path = "../tests/parser.rs"]
mod parser;
#[path = "../tests/roundtrip.rs"]
mod roundtrip;
#[path = "../tests/rule_events.rs"]
mod rule_events;
#[path = "../tests/settings_aliases.rs"]
mod settings_aliases;
#[path = "../tests/settings_client_exports.rs"]
mod settings_client_exports;
#[path = "../tests/settings_pipeline.rs"]
mod settings_pipeline;
#[path = "../tests/source_map.rs"]
mod source_map;
#[path = "../tests/source_map_materialization.rs"]
mod source_map_materialization;
#[path = "../tests/source_preservation.rs"]
mod source_preservation;
#[path = "../tests/wir_expansion.rs"]
mod wir_expansion;
#[path = "../tests/wrapper_forms.rs"]
mod wrapper_forms;
