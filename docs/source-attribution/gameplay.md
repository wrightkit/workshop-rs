# Hero gameplay source attribution

[← Source attribution index](README.md)

## Hero gameplay data (`crates/workshop-rs/src/data/gameplay.json`)

The gameplay dataset is a workshop-rs-owned, MIT-compatible projection of the
user-provided `workshop-data/workshop-data.json` export. Its source is pinned
to commit `5a7d0e294b8cad73b9701987bb584d0551d7fa4d` (commit date
2026-10-06). The export is used only for hero identity, localized naming, and
declared named ability-slot topology; no OverPy or OSTW data is copied.

The committed projection contains hero identities, role facts, and
export-declared named ability slots, plus official-detail variant records for
Bastion, D.Va, and Ramattra. Each hero/ability name fact and export record
carries the export path as a `SourceReference`. Each role fact carries its
official Blizzard hero-detail URL and access date 2026-08-18 as a separate
source reference. D.Mon's localized ability names were verified against the
official localized hero-detail pages (`overwatch.blizzard.com/<locale>/heroes/dmon/`,
accessed 2026-10-08), and its `zh-CN` names come from the official Overwatch
China patch notes (`ow.blizzard.cn`, accessed 2026-10-08) because the export
carries no `zh-CN` spellings for them yet.

One hero, Doctrine, is not present in the pinned export at all: its entire
record is sourced from the official localized hero detail pages and the
official Overwatch China hero detail, accessed 2026-10-08. Hudson is recorded
the same way, accessed 2026-12-09, because the export predates his Season 6
release. zh-CN names absent
from the export (D.Mon's kit and hero name, the Bastion/D.Va/Ramattra variant
primaries, and Sojourn's Charged Shot) are filled from the official Overwatch
China hero detail pages (`ow.blizzard.cn/heroes/<id>/`) and patch notes,
accessed 2026-10-08.

The current identity digest is
`sha256:1196eea36e70c766da01d678ed6d8cf9d25f399ba4c988833286672db68ccb5f`.

Representative ability keywords are semantic labels, not Blizzard or Workshop
enum values. Their labels and the six variant names/shapes are source-linked to
the official Blizzard hero-detail URLs for Ana, Brigitte, Ramattra, D.Va,
Bastion, and Venture, accessed 2026-08-18;
the variants intentionally carry no fabricated Workshop-export source
attribution.
Venture base health and Drill Dash cooldown/damage are intentionally absent
because the cited June 30, 2026 Community Crafted patch source is scoped to a
limited mode and that scope is not modeled. Other base stats, armor/shields, cooldowns, damage,
healing, ammo, durations, ranges, projectile speeds, resources, and balance
values remain absent unless supported by a current explicit source. The
loader verifies the separate gameplay dataset identity and deterministic
SHA-256 digest; it does not alter the Workshop catalog identity.

## Hero values (`crates/workshop-rs/src/gameplay/values/`)

Hero base values (health pools, ability cooldowns, ultimate cost) are
workshop-rs-owned data pinned to a game client version, one file per version
(`docs/hero-values.md`). A file name and its `balanceVersion` are the client
version string recorded by the `wrightkit/athena` probe captures
(`client.version`, for example `2.25.0.0 - 154461.1`); the pin carries no hero
values by itself. The pinned `workshop-data` export records only
percentage-based custom-game modifiers, not absolute values, and the official
hero-detail pages name abilities without listing their numbers, so neither is a
source for this data. A value lands only when a reviewed source records the
number for the pinned version.
