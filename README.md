# The Forever Grimoire — World of Warcraft: Forever Complete Guide & Rust App

> **Verified:** `2026-12-18T16:34:44+05:30` (`2026-12-18T11:04:44Z`)  
> **Collected:** `2026-12-18T15:23:13+05:30` (`2026-12-18T09:53:13Z`)  
> **Live Build:** `1.60.1.71542` (`2026-12-18 00:58:07 UTC`) · **PTR Build:** `1.60.2.71347`

An ultra-fast, offline-first **pure Rust native desktop app & CLI** expanding [*The Forsaken Grimoire*](https://github.com/DSSidhu2206/undead-shadow-priest-forever-guide) into a complete **World of Warcraft: Forever** encyclopedia covering **both Alliance & Horde**, all **10 races**, **9 classes**, and **56 race × class combinations** (`28 Alliance + 28 Horde`), paired with the complete verified Stage 1 essentials and lossless Stage 3 organized dataset.

## Repository Layout

| Directory / File | Contents | Footprint |
| --- | --- | --- |
| [`forever-grimoire/`](forever-grimoire/) | Pure Rust `eframe`/`egui` native desktop app + CLI (`3.85 MB` release `.exe`), embedded static OFL fonts (`Cinzel`, `Inter`, `JetBrainsMono`), custom GPU vector artwork, and compact `zlib`+FTS5 runtime DB (`20.41 MB` `data/grimoire.db`). | `~24.3 MB` runtime |
| [`stage1_essentials/`](stage1_essentials/) | Live `1.60.1.71542` & PTR `1.60.2.71347` version snapshots, all 28 verbatim Blizzard hotfix posts (Topic `2403040` through Dec 17/18), all 40 official blue posts, DB2 table catalog, and 2026–2027 roadmap. | `0.67 MB` |
| [`stage3_organized/`](stage3_organized/) | Complete lossless organized dataset: `wow_forever.sqlite` (FTS5, tracked via Git LFS), `core/`, `classes/` (9 classes), `combinations/` (56 Alliance & Horde combos), `leveling/`, `catalogs/` (19,470 items, 33,189 spells, 6,715 quests, 545 sets, 537 pets, raid loot/bosses), and SHA-256 `.meta.json` sidecars for every file. | `292.10 MB` (170 files) |
| [`DATA_MANIFEST.md`](DATA_MANIFEST.md) & [`DATA_MANIFEST.json`](DATA_MANIFEST.json) | End-to-end provenance & SHA-256 integrity manifest (`0` errors, `0` warnings). | `7 KB` |

## Quick Start

```powershell
# Clone (with Git LFS for stage3_organized/wow_forever.sqlite)
git lfs install
git clone https://github.com/DSSidhu2206/forever-grimoire.git
cd forever-grimoire\forever-grimoire

# Build & run native Rust desktop app
cargo run --release

# Or jump directly to a chapter / run <1 ms CLI FTS5 queries
cargo run --release -- --tab talents
cargo run --release -- --verify
cargo run --release -- --search "High Warlord's"
cargo run --release -- --combo alliance_high_order_skyborne_mage
```

See [`forever-grimoire/README.md`](forever-grimoire/README.md) for full app architecture, features, and database rebuild instructions.

## Attribution
- **Blizzard Entertainment:** *World of Warcraft: Forever* live client DB2 (`1.60.1.71542`), PTR DB2 (`1.60.2.71347`), and Official Blizzard Forums hotfixes & blue posts.
- **Community Datasets:** ForeverChanges (`foreverchanges.pro`), MetaForge (`metaforge.app/wow-forever`), and [wow.gg](https://wow.gg) (live AH overview & post-launch guides with `canonical_url` attribution).
