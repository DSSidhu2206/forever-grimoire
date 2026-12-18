# The Forever Grimoire — Native Rust WoW: Forever Guide (`1.60.1.71542`)

A fast, offline-first, low-storage-footprint **pure Rust native desktop app & CLI** expanding *The Forsaken Grimoire* into a complete encyclopedia and interactive guide for **World of Warcraft: Forever** — covering **both Alliance and Horde**, all **10 playable races**, all **9 classes**, and all **56 race × class combinations**, verified against live client build **`1.60.1.71542`** (`2026-12-18 00:58:07 UTC`) and all official Blizzard hotfixes through **December 18, 2026**.

## Features
- **Collector's-Edition Visuals, Zero WebView/Electron Bloat:** Pure Rust `eframe` + `egui` desktop app (`3.85 MB` release `.exe`) with embedded static OFL typography (`Cinzel-Bold`, `Inter-Regular`, `Inter-SemiBold`, `JetBrainsMono`), custom GPU-drawn obsidian/gold gradients, ornate corner-diamond frames, custom vector Alliance/Horde crests & chapter icons (zero emoji tofu), authentic WoW glass tooltips, and interactive 3-tree talent canvases with prerequisite connector arrows.
- **Ultra-Compact Lossless Runtime Database (`20.41 MB`):** Bundled SQLite 3 + FTS5 + `zlib` (`data/grimoire.db`) with full DB2 spell-token & arithmetic interpolation (`$s1`, `$d`, `$t1`, `$o1`, `${expr}`) across 33,189 spells and 90 racials.
- **Provenance Timestamps Always Visible:** Displays **Verified** timestamp strictly **above** **Collected** timestamp in the top masthead seal, Patches & Provenance audit banner, CLI `--verify` / `--stats`, and `.meta.json` sidecar.
- **Instant `<1 ms` Global Omni-Search (`Ctrl+K`):** FTS5 search across **19,470 items**, **33,189 spells**, **432 talents**, **56 race × class combos**, **68 verbatim Blizzard hotfix/blue posts**, **2,701 profession recipes**, and **537 tameable Hunter pets**.
- **7 Interactive Grimoire Chapters:**
  1. **Character & 56 Combos:** All 28 Alliance + 28 Horde combinations, live `1.60.1.71542` DB2 racials (with stale-blog audit alerts such as Skyborne *Wind Blessed* +2% haste), proficiencies (*Rogue Axes*, *Druid Polearms*), official Blizzard Class Deep Dives, Dec 18 class hotfix overlays, filterable class spells, and 1-click copy macros.
  2. **Interactive 3-Tree Talent Planner:** All 9 classes / 27 trees / 432 talents with Dual Spec (Lv 40 · 50g) Slot A/B persistence, 51-pt Lv 60 cap, tier & prerequisite checks, hover tooltips, and 1-click build export.
  3. **Gear, BiS & 19k Items:** Spec BiS lists (Lv 30/40/60) with live DB2 hover tooltips, full 19,470-item FTS5 browser (slot/quality/iLvl/req-level filters), and 545 Item Sets.
  4. **Leveling 1–60 & Travel:** Alliance & Horde 1–60 roadmaps (all 10 racial starts incl. Skyborne Zephras Isle), persistent milestone checklists, exact DB2 XP curve calculator, Lv 40 Mount + Dual Spec budget tracker, Cozy Sleeping Bag & Darkmoon Faire guides, and 101 Flight Paths.
  5. **Dungeons, Raids & World:** All 3 Phase-1 raids (*The Barrow Deeps*, *Hyjal Summit*, *Onyxia's Lair*) + 26 boss guides & loot tables, all 9 new Forever dungeons, 22 Classic dungeons, 9 Battlegrounds, and 4 new regions (*Zephras Isle*, *Riverglades*, *Shen'dralas*, *Mount Hyjal*).
  6. **Systems, Legacy & Pets:** Forever core systems (Stamina 15 HP/pt, Dual Spec, Camping, Realmless/PvP Lock, Economy/Writs/Dec 17 Herbalism & Black Lotus), Legacy perks + PTR `1.60.2` rewards, 27 professions + 2,701 FTS5 recipes, and 537 tameable Hunter pets.
  7. **Patches & Dec 18 Notes:** Full searchable archive of all 28 verbatim Blizzard hotfix posts + 40 official blue posts, PTR `1.60.2.71347` DB2 diff, and official 2026–2027 roadmap.

## Usage

```powershell
# Launch native desktop GUI (optionally jumping directly to any chapter)
.\target\release\forever-grimoire.exe
.\target\release\forever-grimoire.exe --tab talents

# Terminal / CLI commands (sub-millisecond queries)
.\target\release\forever-grimoire.exe --verify
.\target\release\forever-grimoire.exe --stats
.\target\release\forever-grimoire.exe --list-combos
.\target\release\forever-grimoire.exe --combo horde_undead_paladin
.\target\release\forever-grimoire.exe --search "High Warlord"
```

## Rebuilding the Compact Runtime Database
Whenever Blizzard ships a new patch or hotfix wave and Stage 1–3 raw data is refreshed:

```powershell
python .\scripts\build_db.py
```

## Attribution
- Game client data: Blizzard Entertainment *World of Warcraft: Forever* live build `1.60.1.71542` & PTR `1.60.2.71347` via Wago.tools DB2 archives and Official Blizzard Forums.
- Community raid/BiS/pet/AH datasets: ForeverChanges (`foreverchanges.pro`), MetaForge (`metaforge.app/wow-forever`), and [wow.gg](https://wow.gg) (live AH & post-launch guides with `canonical_url` attribution).
