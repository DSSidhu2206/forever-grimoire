# World of Warcraft: Forever — Master Verified Data Manifest

- **Verified:** `2026-12-18T15:55:23+05:30` (`2026-12-18T10:25:23Z`)
- **Collected:** `2026-12-18T15:23:13+05:30` (`2026-12-18T09:53:13Z`)
- **Verification Status:** `VERIFIED (0 errors, 0 warnings across all 3 stages)`
- **Live Game Version:** `World of Warcraft: Forever` Patch `1.60.1` — Build **`1.60.1.71542`** (published `2026-12-18T00:58:07Z`)
- **Latest Official Hotfix:** December 17, 2026 (posted `2026-12-18T01:04:17.609Z` by Kaivax, Topic `2403040` Post #28/28)
- **Active PTR Version:** Patch `1.60.2` — Build **`1.60.2.71347`** (published `2026-12-15T23:41:05Z`, Hardcore playtesting & Skyborne SD models)

---

## Stage Summary

| Stage | Directory | Data Files | `.meta.json` Sidecars | SHA-256 Verified | Size (MB) |
| :--- | :--- | ---: | ---: | ---: | ---: |
| **Stage 1 — Essentials** | `stage1_essentials/` | 7 | 7 | 7 | 0.67 MB |
| **Stage 2 — Raw Untrimmed** | `stage2_raw/` | 335 | 330 | 330 | 190.53 MB |
| **Stage 3 — Lossless Organized** | `stage3_organized/` | 85 | 85 | 85 | 292.04 MB |
| **Total** | — | **427** | **422** | **422** | **483.23 MB** |

---

## Fast-Read & Rust App Entry Points (`stage3_organized/`)

- **Primary Query Engine (`<1ms` FTS5 + Relational):** `stage3_organized/wow_forever.sqlite`
  - Tables: `items` (`19,470`), `spells` (`33,189`), `quests` (`6,715`), `professions_recipes` (`2,701`), `zones` (`1,421`), `item_sets` (`545`), `hunter_pets` (`537`), `talents` (`432`), `factions` (`253`), `level_experience` (`123`), `flight_paths` (`101`), `racials` (`90`), `hotfixes` (`68` = 28 hotfix posts + 40 blue posts), `dungeons_raids` (`57`), `legacy_perks` (`57`), `race_class_combos` (`56` = 28 Alliance + 28 Horde), `bis_entries` (`53`), `talent_tabs` (`27`), `races` (`10`), `classes` (`9`), `systems_forever` (`8`).
  - FTS5 Full-Text Indexes: `items_fts`, `spells_fts`, `talents_fts`, `hotfixes_fts` (measured `0.08ms` – `0.79ms` per query).
- **Master Navigation Index:** `stage3_organized/INDEX.json`
- **Core Canonical Shards:** `stage3_organized/core/` (`version_patches_roadmap.json`, `factions_races_classes.json`, `systems_forever.json`, `world_dungeons_raids.json`, `professions_and_economy.json`, `legacy_and_ptr1602.json`)
- **All 9 Class Shards:** `stage3_organized/classes/{warrior,paladin,hunter,rogue,priest,shaman,mage,warlock,druid}.json`
- **All 56 Race × Class Combination Shards:** `stage3_organized/combinations/index.json`, `alliance/` (28 shards), `horde/` (28 shards)
- **Faction 1–60 Leveling Shards:** `stage3_organized/leveling/{alliance_1_to_60,horde_1_to_60,xp_curve_and_milestones}.json`
- **Lossless Streamable Catalogs:** `stage3_organized/catalogs/{items.jsonl,items_compact_index.json,item_sets.json,spells.jsonl,spells_compact_index.json,quests.jsonl,hunter_pets.json,raid_loot_and_bosses.json}`
