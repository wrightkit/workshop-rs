# Catalog and locale source attribution

[← Source attribution index](README.md)

## Catalog data (`crates/workshop-rs/src/catalog/data/catalog.json`)

The catalog dataset is WrightKit-authored and is the canonical Workshop
catalog maintained by `workshop-rs`. Its machine-readable `provenance` field
records the generator, generator version, source, license, and review status; it
is embedded in the dataset and surfaced by `workshop-rs-cli version --json`.

### Sources by entry group

| Entry group | Source or review basis |
| --- | --- |
| en-US spellings of the supported Workshop surface | Transcribed from the Wright compatibility corpus Workshop snapshots (pinned OverPy 9.7.10 en-US reference emissions) and the Wright support matrix. |
| `squareRoot`, receiver-call action/value spellings (`setMoveSpeed`, `isAlive`, …) | Pinned OverPy 9.7.10 en-US emission surface for the `.opy` forms. |
| Chase family spellings (`Chase Global Variable Over Time`, `Chase Player Variable At Rate`, …) and their expected enum domains (`ChaseTimeReeval`, `ChaseRateReeval`) | Wright-authored OPY semantic manifest probe data, migrated into the canonical catalog so the standalone core resolves ambiguous bare members without any Wright tooling dependency. |
| Rule event identities and filters (`global`, `eachPlayer`, player events, `subroutine`, `EventTeam`, and `EventPlayer`) | User-provided Workshop export at commit `5a7d0e294b8cad73b9701987bb584d0551d7fa4d` (`other.events`, `other.eventTeams`, `other.eventPlayers`, and computed `other.eventSlots`), cross-checked against documented raw Workshop event blocks. |
| OSTW-exercised params/spellings and enum domains (CreateEffect, Workshop Setting, Hero/Map/Button/Icon/Rounding/InworldTextRev, …) | Pinned OSTW v3.4.0 reference probe emissions (P4/P5/P6/P6b) and the protect-ban entry-point reachable closure. |
| Element evaluation facts (`nondeterministic`, `perElementParams`, `actionReevaluatedParams`) | workshop-rs#580 reviewed per-entry data. `nondeterministic` marks the nine values whose result is not a function of their arguments alone — `randomInteger`, `randomReal`, `randomValueInArray`, `randomizedArray`, `getTotalTimeElapsed`, `getMatchTime`, `getServerLoad`, `getAverageServerLoad`, `getPeakServerLoad` — keeping random and time/server-state sources under one property per the owner decision. `perElementParams` records the positions a value evaluates once per array element with `Current Array Element`/`Current Array Index` rebound (`filteredArray`, `isTrueForAll`, `isTrueForAny`, `mappedArray`, `sortedArray`: every argument after the array source at index 0), and `actionReevaluatedParams` records the positions an action itself re-evaluates while it runs (`waitUntil` and `loopIf` argument 0; `loopIfConditionIsTrue` and `__loopIfConditionIsFalse__` declare no parameters, so their reviewed coverage is the empty list). Evidence is the pinned `workshop-data` export at commit `5a7d0e294b8cad73b9701987bb584d0551d7fa4d` argument descriptions ("evaluated for each element", "if this value becomes true") and the client semantics these entries share; entries not yet reviewed report `None` rather than `false`, matching the `reevaluationCoverage` unknown convention. |
| Per-parameter reevaluation coverage (`reevaluationCoverage`) | The member-to-parameter map records which inputs each `*Reeval` enum member keeps re-evaluating, pinned to the OverPy 9.7.10 client-side reevaluation table (`reevaluationToArgNames` in [`setClientSideReevaluatedArgIndexes`](https://github.com/Zezombye/overpy/blob/2002431649cbdd7ddc3aa70bd184b598ec2820e5/src/compiler/astToWorkshop.ts)) — the compiler's own model of which action inputs stay live under each mode — and cross-checked against the `workshop-data` action argument descriptions. Beam `POSITION*` members cover both `startPosition` and `endPosition`; members naming fields an action does not declare cover no parameter of that action, which is a reviewed empty coverage rather than an unknown one. |
| Parameter metadata (`paramDomains`, `paramDefaults`, `paramCoercions`) | Pinned-reference probe data, never copied from upstream game data. Contextual literal substitutions are recorded per parameter position and cross-checked against [OverPy's replacement metadata](https://github.com/Zezombye/overpy/blob/2002431649cbdd7ddc3aa70bd184b598ec2820e5/src/types.d.ts), [Workshop emission path](https://github.com/Zezombye/overpy/blob/2002431649cbdd7ddc3aa70bd184b598ec2820e5/src/compiler/astToWorkshop.ts), and [Wait Until handling](https://github.com/Zezombye/overpy/blob/2002431649cbdd7ddc3aa70bd184b598ec2820e5/src/compiler/functions/waitUntil.ts); they do not establish global type coercions. |
| Boolean parameter acceptance (typed rule in `values/validate.rs`, not catalog data) | [ADR-0014](../adr/0014-validation-evidence-for-slot-acceptance.md): OverPy wraps values in `First Of` keyed on the `Boolean` parameter type ([`astToWorkshop.ts`](https://github.com/Zezombye/overpy/blob/1e2688954302a402d076944b46db07efb14d7b61/src/compiler/astToWorkshop.ts)), and the fix for Zezombye/overpy#182 states every value can be put in a Boolean field. The values the client rejects there are not modelled. |
| `First Of` argument (`paramTypes[0]`: `Any`) | [ADR-0014](../adr/0014-validation-evidence-for-slot-acceptance.md): pinned OverPy 9.7.10 wraps a value the client rejects in a Boolean parameter as `First Of(<value>)` ([`astToWorkshop.ts`](https://github.com/Zezombye/overpy/blob/1e2688954302a402d076944b46db07efb14d7b61/src/compiler/astToWorkshop.ts)), so the wrapper's argument is any value (Vector, Hero, Team, Map, Color, Button, Game Mode, …). The rule is keyed on the wrapped form, not on an array; the `Array|EntityId` declaration was a presumption only. |
| Localized parameter labels (`paramAliases`) | Separately reviewed owner mappings, stored per declared parameter position and resolved only through the catalog API. The initial `Wait` `zh-CN` labels are `时间` and `等待行为`, taken from a reviewed Chinese Workshop action reference; the canonical parameter order and descriptions are cross-checked against the pinned `workshop-data` action definition. They are not generated by the general zh-CN corpus pipeline. |
| Action/Value parameter and return signatures | Workshop.codes structured article properties (Returns, Parameters, Type, and Default), cross-checked against the pinned OverPy metadata and static OSTW data; entries without convergent sources remain explicitly unresolved. Representative article links are recorded with the catalog entries. |
| Localized parameter display names (`paramDisplayNames`, `paramDisplayNameGaps`) | workshop-rs#498. en-US labels are transcribed verbatim (including client quirks such as `Number OF Actions`, `SORT ORDER`, `LOS CHECK`, `PlayerS`, `Vectical Angle`) from the Workshop.codes wiki articles' parameter lists. zh-CN labels are reconciled from two independent reviewed community sources — the client's zh-CN string table and a Chinese manual. The planned third check was unreachable at adoption time and is not claimed as a source. Parameter order is the catalog's declared `params` order. Where sources disagree, the string-table record arbitrates over the manual record's glosses (`startAcceleration[2]` 速率 not 频率, `startForcingOutlineFor[4]` 类型 not 可见类型, `mappedArray[1]` 映射表达式 not 条件, `string[0]` 字符串 not 字符, `setScore[1]` 得分 not 分数, `setInvisibility[1]` 不可见 not 不可见对象). First stage covers en-US and zh-CN; `de-DE`, `es-ES`, `es-MX`, `fr-FR`, `it-IT`, `ja-JP`, `ko-KR`, `pl-PL`, `pt-BR`, `ru-RU`, `th-TH`, `tr-TR`, and `zh-TW` are the explicit locale gap list. Two positions stay on the position gap list: `compare[1]` (the zh-CN label of the comparison-operator dropdown is not documented by any reviewed source) and `magnitude[0]` (sources conflict on both labels — `Value`/`矢量` vs `Magnitude Of`/`幅值`). No label is guessed. |
| Structural call signatures (`params`/`paramNames`/`paramTypes`/`paramDomains` on `setGlobalVariable`, `modifyGlobalVariable`, `setPlayerVariable`, `modifyPlayerVariable`, `forGlobalVariable`, `forPlayerVariable`, `if`, `elseIf`, `while`, `callSubroutine`, and the zero-argument `else`/`end`) | The pinned `workshop-data` export at commit `5a7d0e294b8cad73b9701987bb584d0551d7fa4d` (`actions.__setGlobalVariable__`, `__modifyGlobalVariable__`, `__setPlayerVariable__`, `__modifyPlayerVariable__`, `__forGlobalVariable__`, `__forPlayerVariable__`, `__if__`, `__elif__`, `__while__`, `__callSubroutine__`, `__else__`, `__end__`); parameter order follows each entry's `rule-content-v1` call shape, and `Variable`/`Subroutine` parameter types name the format's tagged `{"variable"}`/`{"subroutine"}` nodes. |
| `rule-content-v1` parameter content facts (`paramContent`: folded `globalVariable`/`playerVariable` target membership; `operations` modify-operator call ids) | The `rule-content-v1` schema's reserved variable-target calls and zero-argument operator call nodes ([`rule-content-v1.schema.json`](../../crates/workshop-rs/schemas/rule-content-v1.schema.json)) and the emitter contract in `crates/workshop-rs/src/rules/content.rs`; the folded surface parameter order is each entry's declared signature (workshop-rs#503), and the eleven `operations` ids are the `ModifyOp` catalog ids — the operand is an operator call, so the positions declare no enum domain and the former three-member `Operation` enum is removed (workshop-rs#504). |
| `Create Dummy Bot` hero parameter union (`Hero|Array`) | Workshop behavior accepts a single Hero or Hero array and selects randomly when multiple heroes are provided; pinned OverPy 9.7.10 texture-tag setup emits `getAllHeroes()` into `Create Dummy Bot`. |
| `Player` positional unions (`add`/`multiply` parameter 0, `horizontalAngleTowards` position, `getPlayersInRadius` center, `getClosestPlayer` center, `filteredArray` array, `raycastHit{Position,Player}` players-to-exclude, `playEffect` position) | [ADR-0014](../adr/0014-validation-evidence-for-slot-acceptance.md): bare Player expressions (`Event Player`, `Victim`) occupy these positions in the client-accepted real-project corpus — `bastion.ow` (`Add`, `Multiply`), `defend.ow` (`Horizontal Angle Towards`, `Closest Player To`, `Filtered Array`), `ai-pve.ow` (`Players Within Radius`, `Ray Cast Hit Position`, `Ray Cast Hit Player`, `Play Effect`). Provenance is recorded in `crates/workshop-rs/tests/fixtures/real-projects/provenance.json`; `bastion.ow` is the client-accepted import-limit anchor (`docs/import-limits.md`). Positions without such evidence stay unchanged (workshop-rs#336). |
| `stringSlice` and `squareRoot` argument 1 (`String\|Player`, `Number\|Player`; `stringSlice` `paramAcceptedValues`: `add`) | [ADR-0014](../adr/0014-validation-evidence-for-slot-acceptance.md): zh-CN client captures (client 2.25.1.0-155284.1, 2026-11-16). `String Slice` argument 1 accepted `Custom String`, `Add` results, `Host Player`, and a global variable, and rejected a Number literal, `Absolute Value`, and `Vector`. `Square Root` argument 1 accepted `Host Player` and rejected `Vector` and `Custom String`. Probes, client exports, Inspector logs, and the per-form verdicts are in `crates/workshop-rs/tests/fixtures/slot-acceptance/` (wrightkit/opy-rs#731). |
| `Create Dummy Bot` slot coercion (`paramCoercions[2]`: `falseAsNumber`, `trueAsNumber`) | Pinned OverPy 9.7.10 `optimizeForSize` emission writes `False`/`True` for the `Create Dummy Bot` slot; observed by the opy-rs builtin probe (`catalog-missing-coercion`, wrightkit/opy-rs#370) and accepted for that parameter only under ADR-0014. |
| Boolean-literal `Number` coercions (`paramCoercions`: `falseAsNumber`, `trueAsNumber`) on `customColor` (1-4), `directionFromAngles` (1-2), `setDamageDealt` (2), `setDamageReceived` (2), `setKnockbackReceived` (2), `startDamageModification` (3), `startThrottleInDirection` (3), `playEffect` (5) and `isInViewAngle` (3) | Pinned OverPy 9.7.17 writes `False`/`True` verbatim into each listed parameter; the oracle output is the fixture `slot-acceptance/number-booleans.en-US.ws`. No live-client evidence exists. Accepted per parameter under ADR-0014 (#644, #649). |
| Boolean-literal `Vector\|Player` coercions (`paramCoercions`: `falseAsPosition`, `trueAsPosition`) on the position parameter of `createEffect`, `playEffect`, `createIcon`, `createInWorldText`, `createProgressBarInWorldText`, `createProjectileEffect`, `getPlayersInRadius`, `getClosestPlayer`, the `isInLoS`, `distance` and `directionTowards` pair, and `horizontalAngleTowards` (2) | Pinned OverPy 9.7.17 writes `False`/`True` verbatim into each listed parameter; the oracle output is the fixture `slot-acceptance/position-booleans.en-US.ws`. No live-client evidence exists. Accepted per parameter under ADR-0014 (#644, #650). |
| Player-as-position coercion (`paramCoercions`: `playerAsVector`) on `add` (2), `subtract` (1-2), `multiply` (2), `divide` (1-2), `raycastHitPosition` (1), `nearestWalkablePosition` (1) and `isInViewAngle` (2) | Pinned OverPy 9.7.17 writes a Player verbatim into each listed parameter; the oracle output is the fixture `slot-acceptance/player-positions.en-US.ws`. No live-client evidence exists. Accepted per parameter under ADR-0014 (#644, #651). |
| `zh-CN` spellings of `break` (`中断`) and `isFiringSecondary` (`正在使用辅助武器`) | Pinned OverPy 9.7.10 zh-CN emission for Bastion, matching the locale corpus export (`actions.break`, `values..isFiringSecondaryFire`). `中断` is Break, not an Abort alias; the earlier `跳出循环` and `正在发射辅助攻击` spellings stay as parse aliases. |
| `zh-CN` modify-operation spellings of `min`/`max` (`最小`/`最大`; wrightkit/opy-rs#814) | Pinned OverPy 9.7.17 zh-CN emission writes `最大`/`最小` in the Modify Variable operation slot (`src/data/constants.ts` `__max__`/`__min__`), while the `Max(...)`/`Min(...)` value functions emit `较大`/`较小` (`src/data/values.ts`). The client rejects `较大`/`较小` in the operation slot, so `最小`/`最大` is the first-listed `zh-CN` operator spelling; the previous operator spellings stay parse aliases, and the `values` entries keep `较大`/`较小`. |
| First-listed `zh-CN` spelling of ten actions (`destroyAllIcons`, `destroyAllInWorldText`, `destroyAllEffects`, `destroyAllHudText`, `disableBuiltinGameMode{Announcer,Completion,Music,Scoring}`, `enableBuiltinGameModeMusic`, `unpauseMatchTime`) | Pinned OverPy 9.7.10 zh-CN emission of the corresponding functions, per [ADR-0014](../adr/0014-validation-evidence-for-slot-acceptance.md); the previously emitted spelling stays a parse alias. See [wrapper forms](../wrapper-forms.md). |
| Action/Value signature cross-check | Representative Workshop.codes article links remain recorded with the catalog entries; fetched snapshots and CI results are not generator or runtime inputs. |
| Settings emission table (`src/settings/table.rs` and generated data files) | Hand-written fixture surface plus the reviewed `workshop-data` export at commit `5a7d0e294b8cad73b9701987bb584d0551d7fa4d`; generated entries, names, locale mappings, and source paths are committed together in the declared multi-locale projection, while pinned OverPy 9.7.10 output remains the behavioral check. The export declares the tiebreaker and reveal-heroes keys (`drawTime`, `enableWallhack`, `wallhackEnabledTime`, `enableTiebreaker`, `tiebreakerTime`) under `elimination` only; the pinned OverPy 9.7.17 table also accepts them under `general` and no other mode (workshop-rs#618), so the fixture table declares them for `general` and `GENERAL_ONLY_KEYS` keeps other modes from inheriting them. The generated hero settings projection no longer carries a `brigitte` `ability3Cooldown%` entry: neither the export nor the pinned OverPy 9.7.17 schema declares that key for Brigitte, whose Shield Bash cooldown is `shieldBashCooldown%`, and the duplicate label made the parser resolve the real export's `Shield Bash Cooldown Time` to the wrong key (workshop-rs#636). The parser also tries a hero's own spellings before the generic ability-slot template. |
| Sombra Hack zh-CN setting labels (`secondaryFireCooldown%`, `enableSecondaryFire`) | The mode author confirmed the ability name `在线修复` in [workshop-rs#617](https://github.com/wrightkit/workshop-rs/issues/617), and a current client export of the Sombra toggles names the `enableSecondaryFire` toggle `在线修复`. The cooldown label follows the other ability names (`在线修复冷却时间`); no client export confirms it. The mode author reports that `secondaryFireEnergyChargeRate%`, `secondaryFireMaximumTime%` and `secondaryFireRechargeRate%` are pre-rework settings. Their Sombra labels keep the export spelling: the schema models no per-hero absence, and removing the labels makes the zh-CN emitter write mixed-language names such as `黑客入侵 Energy Charge Rate`. The old `黑客入侵` spellings still parse. The pinned gameplay ability data remains a snapshot of its recorded export. The en-US names, the ability 1 toggle `赛博空间` and the `enableUlt` name are not yet sourced. |
| Hero settings producer aliases (`src/settings/data/hero_setting_aliases.json`) | Spellings the pinned OverPy producer writes for hero settings where they differ from the export labels, plus the raw-key passthrough spellings it writes for unmapped keys. Entries were rechecked against the pinned OverPy 9.7.17 hero settings table under workshop-rs#540 (`customGameSettingsSchema` resolved by `computeCustomGameSettingsSchema`, oracle pin `overpy@9.7.17` recorded in `wrightkit/opy-rs` `tools/overpy/oracle/oracle-metadata.json`): upstream moved Take a Breather to `ability2` and removed Pig Pen, so the 9.7.10-era Roadhog ability aliases were dropped and the Sojourn zh-CN name re-pinned to `充能速度 Charged Shot`. Earlier spellings came from the reacquired AI-PVE and Bastion artifacts described by `crates/workshop-rs/tests/fixtures/real-projects/provenance.json`. |
| `Hero.DOCTRINE` member and aliases (`Doctrine`) | Official Blizzard hero-detail pages (`overwatch.blizzard.com/<locale>/heroes/doctrine/`) and the official Overwatch China hero detail (`ow.blizzard.cn/heroes/doctrine/`, zh-CN `血律`), accessed 2026-10-08. The hero is absent from the pinned `workshop-data` export, so the corpus manifest records it as an unmatched exclusion rather than an export-sourced fact; th-TH and tr-TR fall back to English on the official pages and are intentionally absent. |
| `Hero.HUDSON` member and aliases (`Hudson`) | Official Blizzard hero-detail pages (`overwatch.blizzard.com/<locale>/heroes/hudson/`) and the official Overwatch China hero detail (`ow.blizzard.cn/heroes/hudson/`, zh-CN `哈德逊`), accessed 2026-12-09. The hero is absent from the pinned `workshop-data` export, so the corpus manifest records it as an unmatched exclusion rather than an export-sourced fact. Only the locales whose official pages were transcribed (`en-US`, `zh-CN`, `zh-TW`) are recorded; the remaining locales stay absent until verified. |
| `Map.GRIMSVOTN` localized aliases (`Grímsvötn`) | Official localized Blizzard Season 5 announcement pages (`overwatch.blizzard.com/<locale>/news/24303008/`) and the official Overwatch China announcement (`ow.blizzard.cn/news/24303008/`, zh-CN `格里姆火山`), accessed 2026-10-10. The export carries only its en-US spelling, so the non-en-US locales have no export match in the corpus manifest; the ja-JP page names the map 「WATCHPOINT: GRÍMSVÖTN」, matching the ja-JP all-caps map convention, and the ru-RU, th-TH, and tr-TR pages fall back to English and are intentionally absent. |
| `Map` member `variants` (variant name → variant id, 82 maps, 109 pairs) and `Catalog::map_variant_id` | workshop-rs#629. Extracted from `mapKw` (`overpy.js:2148`) of pinned OverPy 9.7.17 (`gitHead` `ec763c1d245aa5485ef61af5b2bda4975bce4877`, `overpy@9.7.17` on npm, GPL-3.0-only). The variant ids are game-assigned facts recorded as data. No OverPy code is copied, and the table is neither generated at runtime nor read from OverPy at build time. Maps match by en-US spelling, and each map is stored under its canonical `Map` member id, not the OverPy key. The reproducible extraction is `tools/map-variants/extract.mjs`; its output is the test fixture `crates/workshop-rs/tests/fixtures/map-variants/overpy-9.7.17.json`, which `tests/map_variants.rs` compares with every `(map, variant)` pair. |
| Direction value return types (`up`, `down`, `left`, `right`, `forward`, `backward` → `Vector`) | Pinned `workshop-data` export at commit `5a7d0e294b8cad73b9701987bb584d0551d7fa4d`, which gives `Vector.UP` and the other direction constants a `Direction` (vector) return; the direction parameters they fill (for example `startThrottleInDirection.direction`) are typed `Vector`. |
| Enum parameter domains (`paramDomains`) for the 23 enum-typed positions of workshop-rs#505 | The pinned `workshop-data` export at commit `5a7d0e294b8cad73b9701987bb584d0551d7fa4d` argument types: `Team` on `createDummyBot`, `allPlayers`, `getPlayersInRadius`, `oppositeTeamOf`, `numberOfPlayers`, `getPlayersOnHero`, `getSpawnPoints`, `isTeamOnOffense`, `getPlayersInViewAngle`; `Hero` on `preloadHero`, `createDummyBot`, `setAllowedHeroes`, `hero`, `getPlayersOnHero`, `createWorkshopSettingHero`; `Button` on `getAbilityCooldown`, `getAbilityResource`, `getAbilityCharge`; plus `hasStatus.status` (`Status`), `getPlayersInRadius.losCheck` (`LosCheck`), `worldVector.transformation` (`Transform`), `getHealthOfType.health` (`Health`), `isCommunicating.type` (`Comms`). `Vector` positions accept any vector value and stay undeclared. |

### Native identity boundary

Every action and value has one identity under its native Workshop name. The
committed inventory `crates/workshop-rs/src/catalog/data/wiki-inventory.json`
records the article titles of the independent
[Workshop.codes actions](https://workshop.codes/wiki/categories/actions) and
[values](https://workshop.codes/wiki/categories/values) categories, and
`workshop-catalog-gen check` fails when an action or value carries an en-US
spelling outside it (compared case-insensitively). OverPy and OSTW names do not
enter the catalog: source-language names are mapped by `opy-rs` and `del-rs`.
The retired non-native identities `forcePlayerHero`, `stopForcingHero`,
`forceThrottle`, `stopChasingVariable`, and `isFiringSecondaryFire` duplicated
`startForcingHero`, `stopForcingCurrentHero`, `startForcingThrottle`,
`stopChasingGlobalVariable`/`stopChasingPlayerVariable`, and `isFiringSecondary`;
their zh-CN spellings were already carried by the native entries, so none moved.
The wiki covers en-US only; no independent source for other locales is named,
so no locale spelling was kept from the retired entries.

### Native display action boundary

The independent [Workshop.codes action inventory](https://workshop.codes/wiki/categories/actions)
contains no native `Debug` or `Print` action, while its [`Create HUD Text`]
article documents the native display action, its eleven parameters, and its
persistent HUD behavior. The catalog therefore represents HUD output through
the canonical `createHudText` action call. OverPy `debug(...)` and `print(...)`
remain source-language helpers whose lowering belongs to their provider, not to
canonical WIR.

[`Create HUD Text`]: https://workshop.codes/wiki/articles/create-hud-text

### Locale coverage

* `en-US` is the primary locale and is complete. The committed catalog
  validates that the primary locale is complete.
* The catalog declares the 15-locale Workshop language set exposed by pinned
  OverPy 9.7.10: `en-US`, `de-DE`, `es-ES`, `es-MX`, `fr-FR`, `it-IT`,
  `ja-JP`, `ko-KR`, `pl-PL`, `pt-BR`, `ru-RU`, `th-TH`, `tr-TR`, `zh-CN`,
  and `zh-TW`.
* Locale aliases and settings labels are merged only when the pinned export
  provides an unambiguous identity match. Unmapped or colliding spellings
  remain explicit and fail closed; `workshop-catalog-gen check` is the
  authoritative coverage report. The source for the reviewed additions is the
  user-provided `workshop-data/workshop-data.json` export at commit
  `5a7d0e294b8cad73b9701987bb584d0551d7fa4d`; the export is not committed.
* The settings locale corpus
  `crates/workshop-rs/src/settings/data/locales.json` has machine-written
  coverage and per-entry source paths from the same pinned export. It must be
  regenerated by `workshop-catalog-gen corpus`, not hand-refreshed (repository
  `AGENTS.md`).
  Each mapping records its export source paths; settings without a mapping
  continue to fail explicitly.
* Two `heroes` rows in that corpus are not export-derived: `Doctrine` (`血律`
  zh-CN/zh-TW) and `Hudson` (`哈德逊` zh-CN, `哈德遜` zh-TW) come from the same
  official hero-detail pages recorded above, because the pinned export predates
  both heroes and the settings block header otherwise fails closed in every
  non-en-US locale. These rows are a hotfix, not a generator output: refreshing
  the export or regenerating the corpus must either reproduce them from a
  reviewed source or the generator must gain an explicit catalog-hero fallback
  before the rows are dropped.

All committed locale action, value, event, enum, and member spellings come from
the JSON source data through the locale corpus pipeline. Parameter labels are a separate
owner mapping: the initial `Wait` labels are `时间` and `等待行为`, as identified
by the documented Chinese Workshop action reference cited in the table above;
their parameter order and descriptions are cross-checked against the pinned
`workshop-data` export. The
confirmed legacy mappings use the export identities/GUIDs for
`Set Player Allowed Heroes` and the four bare comparison symbols. The three enum aliases use exact export
identity/GUID matches: Lijiang Tower Lunar New Year, Visible To and Values,
and To Nearest. The two hero settings labels are composed only after exact
template and Blizzard hero identity/GUID checks. Following the explicit
product decision, `Delete All Classes`, `Chase Variable At Rate`, and `Array
Element` are not declared Workshop identities: they are legacy/provider syntax
sugar represented by the corresponding canonical Workshop identities. The
declared corpus is therefore complete and contains no silent exclusions.

The `settings.workshop` namespace aliases (`workshop` / `地图工坊`) and the
Wrecking Ball cooldown labels are pinned from the reacquired AI-PVE and Bastion
artifacts described by `crates/workshop-rs/tests/fixtures/real-projects/provenance.json`; they are source-preserving
custom data or producer aliases, not new builtin gameplay identities.

## Settings input bounds

The hand-maintained `crates/workshop-rs/src/settings/data/input_bounds.json`
records reviewed, inclusive import bounds by canonical settings path. Its
Movement Speed minimum of 50% comes from the user-reported client import in
[wright#1128](https://github.com/wrightkit/wright/issues/1128): 45% was
rejected and 50% imported. The pinned `workshop-data` export supplies the
setting identity and percent type, but no numeric bounds. Input bounds are
separate from effective-value clamping; the report establishes rejection, not
clamping. An absent bound is not enforced and does not establish client
acceptance of arbitrary values. The bounds file is an independent source, so
regenerating the export-derived settings inventory does not overwrite it.

## Description data (`crates/workshop-rs/src/catalog/data/descriptions.json`)

The descriptions dataset is WrightKit-reviewed and holds the localized
in-game-documentation texts the Workshop editor shows for actions, values,
and their parameter positions — the content the editor's element inspector
displays. Its machine-readable `provenance` field records the generator,
generator version, source, license, and review status like the catalog's.

* `en-US` ships complete-or-gapped coverage: 473 of 474 entries and 770 of
  774 parameter positions carry text; the remaining five positions are the
  dataset's explicit `gaps.en-US` list. Texts are imported verbatim from the
  pinned `workshop-data` export at commit
  `5a7d0e294b8cad73b9701987bb584d0551d7fa4d` (`data.actions`/`data.values`
  `description.en-US` fields, matched to catalog ids by exact en-US
  spelling). Those fields carry the client-rendered Workshop documentation
  strings — the same class of game-authored text as the en-US spellings the
  corpus pipeline already imports — not upstream compiler-authored content;
  the texts still on the 2019 `owws-documentation` in-game dump match
  verbatim (266 of 474 entries), and post-dump additions arrive through the
  same export. The license-incompatible upstream compiler is never a data
  source: upstream annotations that are not the client's documentation text
  are removed, reduced through the importer's reviewed-text table
  (`workshop-catalog-gen descriptions`' `REVIEWED_TEXT`, which names
  canonical Workshop surface forms instead of source-language spellings and
  drops gameplay advice and markup), or gapped. `customString`'s source
  field is a contributor credit, not a description, and is gapped
  (`GAPPED_SOURCE`); `customString.params[0]`, `compare.params[1]`,
  `string.params[0]`, and `setHealingDealt.params[1]` have empty source
  text and are gapped rather than invented.
* `zh-CN` is shipped from `tools/descriptions/zh-source.json`, a
  normalized artifact that cross-checks two reviewed zh-CN community
  source records — `byZhName` matched by the entry's zh-CN spelling,
  `byEnName` matched by its en-US name — consumed by
  `workshop-catalog-gen descriptions --zh-source`. Where the two records
  agree the text ships verbatim; where they disagree `byZhName`
  arbitrates by default — it is the client-side zh-CN string table —
  except for the positions the importer's `ZH_USE_SECONDARY` table
  names, and a `ZH_REVIEWED_TEXT` table records reviewed reductions (for
  example the primary record's `数列` where every other zh-CN text and
  the catalog's zh-CN names use `数组`). The importer's `ZH_CLIENT_GAP_FILL`
  table supplies the 20 positions that have neither a `primary` nor a
  `secondary` text, using verbatim client `zh-CN` documentation strings
  exported from game build `2.26.0.1.156318N` via OWLib DataTool
  (`--language zhCN --rcn`) and checked against the en-US descriptions; it
  never overrides a resolved source text, and the generator fails if an
  entry stops filling an uncovered position. Coverage is 474 of 474 entry
  descriptions and 774 of 774 parameter descriptions, with an empty
  `gaps."zh-CN"` list (fallback to en-US marked by `Description.fallback`
  remains the resolution behavior for any gapped locale).
* Other declared catalog locales fall back to `en-US` at resolution time
  with the fallback marked (`Description.fallback`), so partial future
  locales never need fabricated text.

The import is regenerated, not hand-edited: `workshop-catalog-gen
descriptions --export <workshop-data.json>` re-derives the dataset,
`workshop-catalog-gen build` records the digest, and `workshop-catalog-gen
check` verifies it — source data, provenance, and the generated digest are
committed together.

## Catalog identity and pipeline

* `implementation-version`: `workshop-rs` package version (`Cargo.toml`).
* `catalog-version`: the dataset `version` field; bumped by any dataset
  change.
* `catalog-digest`: sha256 of the canonical (sorted-key) serialization of the
  dataset content excluding the self-referential `digest` field; recomputed
  by `workshop-catalog-gen build` and verified by `workshop-catalog-gen check`
  and the pinned digest test (`tests/identity.rs`). `Catalog::load` verifies
  the digest of a supplied dataset; the embedded dataset is fixed at compile
  time, so `Catalog::builtin_ref` does not recompute it on each process start.
* `locale-coverage`: declared locales with per-locale mapped/total counts.
* `target-source`: recorded in the dataset `target` record.

The source-bound settings inventory is regenerated with
`tools/settings/generate_inventory.py`; its committed output is
`crates/workshop-rs/src/settings/data/inventory.json` and records the input
SHA-256 plus per-entry source paths. The generated Rust settings projection
and catalog surface are then checked with `workshop-catalog-gen check`.

Dataset changes are deliberate: edit the data, update this document and the
dataset's `provenance` field, run `workshop-catalog-gen check` then `build`,
and commit data and regenerated file together (repo `AGENTS.md`).

The catalog's `localized_enum_spelling` boundary may expose reviewed partial
locale spellings needed by a consumer while the broader locale remains outside
the complete catalog locale set. Consumer-specific source-language mappings
remain outside `workshop-rs`.
