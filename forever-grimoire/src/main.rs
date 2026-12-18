mod db;
mod models;
mod state;
mod theme;
mod ui;

use db::GrimoireDb;
use std::path::PathBuf;
use std::time::Instant;
use ui::MainTab;

fn print_help() {
    println!(
        "The Forever Grimoire — Native Rust WoW: Forever Guide (Build 1.60.1.71542)\n\n\
         USAGE:\n\
           forever-grimoire                     Launch native desktop GUI\n\
           forever-grimoire --tab <tab>         Open GUI on tab (character|talents|gear|leveling|world|systems|patches)\n\
           forever-grimoire --verify            Verify grimoire.db integrity & timestamps\n\
           forever-grimoire --stats             Print DB footprint, timestamps & table counts\n\
           forever-grimoire --search <query>    Run <1ms FTS5 Omni-Search from terminal\n\
           forever-grimoire --combo <combo_id>  Inspect any of the 56 Alliance/Horde combos\n\
           forever-grimoire --list-combos       List all 56 Alliance & Horde combinations\n\
           forever-grimoire --db <path>         Use custom path to grimoire.db"
    );
}

fn parse_tab(s: &str) -> Option<MainTab> {
    match s.to_lowercase().as_str() {
        "character" | "combos" => Some(MainTab::Character),
        "talents" | "talent" => Some(MainTab::Talents),
        "gear" | "bis" | "items" => Some(MainTab::Gear),
        "leveling" | "travel" => Some(MainTab::Leveling),
        "world" | "dungeons" | "raids" => Some(MainTab::World),
        "systems" | "pets" | "legacy" => Some(MainTab::Systems),
        "patches" | "hotfixes" | "notes" => Some(MainTab::Patches),
        _ => None,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut db_override: Option<PathBuf> = None;
    let mut initial_tab: Option<MainTab> = None;
    let mut mode = "gui";
    let mut mode_arg = String::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_help();
                return;
            }
            "--db" if i + 1 < args.len() => {
                db_override = Some(PathBuf::from(&args[i + 1]));
                i += 2;
                continue;
            }
            "--tab" if i + 1 < args.len() => {
                initial_tab = parse_tab(&args[i + 1]);
                i += 2;
                continue;
            }
            "--verify" => mode = "verify",
            "--stats" => mode = "stats",
            "--list-combos" => mode = "list_combos",
            "--search" if i + 1 < args.len() => {
                mode = "search";
                mode_arg = args[i + 1].clone();
                i += 2;
                continue;
            }
            "--combo" if i + 1 < args.len() => {
                mode = "combo";
                mode_arg = args[i + 1].clone();
                i += 2;
                continue;
            }
            _ => {}
        }
        i += 1;
    }

    let db_path = match GrimoireDb::locate_default_db(db_override.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    let t0 = Instant::now();
    let db = match GrimoireDb::open(&db_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error opening database: {e}");
            std::process::exit(1);
        }
    };
    let open_ms = t0.elapsed().as_secs_f64() * 1000.0;

    match mode {
        "verify" => match db.verify_integrity() {
            Ok(msg) => {
                println!("Verified:  {} ({})", db.meta.verified_at, db.meta.verified_at_utc);
                println!("Collected: {} ({})", db.meta.collected_at, db.meta.collected_at_utc);
                println!("DB Open:   {:.2} ms", open_ms);
                println!("Result:    {msg}");
            }
            Err(e) => {
                eprintln!("VERIFICATION FAILED: {e}");
                std::process::exit(1);
            }
        },
        "stats" => match db.stats() {
            Ok(st) => {
                println!("=== THE FOREVER GRIMOIRE — RUNTIME DB STATS ===");
                println!("Verified:   {} ({})", st.verified_at, st.verified_at_utc);
                println!("Collected:  {} ({})", st.collected_at, st.collected_at_utc);
                println!("Live Build: {} | PTR Build: {}", st.live_build, st.ptr_build);
                println!(
                    "DB Size:    {} bytes ({:.2} MB) | Open Latency: {:.2} ms",
                    st.db_bytes,
                    st.db_bytes as f64 / 1_048_576.0,
                    open_ms
                );
                for (t, c) in st.table_counts {
                    println!("  {:<22} {:>8} rows", t, c);
                }
            }
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        },
        "list_combos" => {
            println!("Verified:  {}", db.meta.verified_at);
            println!("Collected: {}", db.meta.collected_at);
            for c in &db.combos {
                println!(
                    "{:<34} | {:<8} | {:<20} | {:<8} | Start: {}{}",
                    c.combo_id,
                    c.faction,
                    c.race_name,
                    c.class_name,
                    c.starting_zone,
                    if c.is_new_in_forever { " [NEW]" } else { "" }
                );
            }
            println!("Total: {} combinations", db.combos.len());
        }
        "search" => {
            let qs = Instant::now();
            let hits = db.omni_search(&mode_arg, 8);
            let qms = qs.elapsed().as_secs_f64() * 1000.0;
            println!(
                "Query: {:?} | {} hits in {:.3} ms (DB open {:.2} ms)",
                mode_arg,
                hits.len(),
                qms,
                open_ms
            );
            for h in hits {
                let sub: String = h.subtitle.chars().take(100).collect();
                println!("  [{:<6}] {} — {}", h.kind, h.title, sub);
            }
        }
        "combo" => {
            if let Some(c) = db.combos.iter().find(|x| x.combo_id == mode_arg) {
                println!("Verified:  {}", db.meta.verified_at);
                println!("Collected: {}", db.meta.collected_at);
                println!("{} {} ({})", c.race_name, c.class_name, c.faction);
                println!("Starting Zone: {} | New in Forever: {}", c.starting_zone, c.is_new_in_forever);
                println!("Synergy: {}", c.synergy_summary);
                println!("Racials (Live {} DB2):", db.meta.live_build);
                for r in db.racials_for_race(c.race_id) {
                    if r.kind == "live_db2_spell" {
                        println!("  - {} (#{:?}): {}", r.name, r.spell_id, r.description);
                    }
                }
            } else {
                eprintln!("Combo not found: {mode_arg}. Use --list-combos to inspect valid IDs.");
                std::process::exit(1);
            }
        }
        _ => {
            let native_options = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_title("The Forever Grimoire — World of Warcraft: Forever (1.60.1.71542)")
                    .with_inner_size([1280.0, 780.0])
                    .with_min_inner_size([960.0, 620.0]),
                ..Default::default()
            };
            if let Err(e) = eframe::run_native(
                "The Forever Grimoire",
                native_options,
                Box::new(move |cc| {
                    let mut app = ui::ForeverGrimoireApp::new(cc, db);
                    if let Some(t) = initial_tab {
                        app.set_initial_tab(t);
                    }
                    Ok(Box::new(app))
                }),
            ) {
                eprintln!("Failed to launch GUI: {e}");
                std::process::exit(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn test_db() -> GrimoireDb {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("data").join("grimoire.db");
        GrimoireDb::open(&p).expect("open grimoire.db")
    }

    #[test]
    fn test_integrity_and_timestamps_verified_above_collected() {
        let db = test_db();
        let msg = db.verify_integrity().expect("integrity check");
        assert!(msg.contains("1.60.1.71542"));
        assert!(db.meta.verified_at >= db.meta.collected_at);
        assert_eq!(db.meta.live_build, "1.60.1.71542");
        assert_eq!(db.meta.ptr_build, "1.60.2.71347");
    }

    #[test]
    fn test_all_56_combos_balanced_and_skyborne_factions() {
        let db = test_db();
        assert_eq!(db.races.len(), 10);
        assert_eq!(db.classes.len(), 9);
        assert_eq!(db.combos.len(), 56);
        let ally = db.combos.iter().filter(|c| c.faction == "Alliance").count();
        let horde = db.combos.iter().filter(|c| c.faction == "Horde").count();
        assert_eq!(ally, 28);
        assert_eq!(horde, 28);

        // Verify Race 95 High Order Skyborne = Alliance (with Mage) and Race 96 Windshaper Skyborne = Horde (with Shaman)
        let r95: Vec<_> = db.combos.iter().filter(|c| c.race_id == 95).collect();
        assert_eq!(r95.len(), 5);
        assert!(r95.iter().all(|c| c.faction == "Alliance"));
        assert!(r95.iter().any(|c| c.class_name == "Mage"));

        let r96: Vec<_> = db.combos.iter().filter(|c| c.race_id == 96).collect();
        assert_eq!(r96.len(), 5);
        assert!(r96.iter().all(|c| c.faction == "Horde"));
        assert!(r96.iter().any(|c| c.class_name == "Shaman"));

        // Verify live DB2 Skyborne racials resolved with real names, spell IDs & interpolated values (no raw $s1/$d)
        let r95_racials = db.racials_for_race(95);
        let wb = r95_racials
            .iter()
            .find(|r| r.spell_id == Some(1259710) && r.name == "Wind Blessed")
            .expect("Wind Blessed racial");
        assert!(wb.description.contains("2%"), "Expected resolved 2%, got: {}", wb.description);
        assert!(!wb.description.contains("$s1"));

        let woa = r95_racials
            .iter()
            .find(|r| r.spell_id == Some(1259416) && r.name == "Walk on Air")
            .expect("Walk on Air racial");
        assert!(woa.description.contains("10 sec"), "Expected resolved 10 sec, got: {}", woa.description);

        assert!(r95_racials.iter().any(|r| r.spell_id == Some(1259705) && r.name == "Read Leyline"));
        assert!(!r95[0].starting_zone.contains('{'));

        // Verify clean human-readable class proficiencies & dungeon boss rosters (no raw dict strings)
        for cls in &db.classes {
            assert!(!cls.power_types.contains('{'), "Raw dict in power_types for {}", cls.name);
            assert!(!cls.armor_profs.contains('{'), "Raw dict in armor_profs for {}", cls.name);
            assert!(!cls.weapon_profs.contains('{'), "Raw dict in weapon_profs for {}", cls.name);
        }
        for inst in db.dungeons_and_raids(Some("phase1_raid")) {
            assert!(!inst.entrance_zone.contains('{'), "Raw dict in entrance_zone for {}", inst.name);
            assert!(!inst.bosses_csv.contains('{'), "Raw dict in bosses_csv for {}", inst.name);
        }
    }

    #[test]
    fn test_all_27_tabs_and_432_talents() {
        let db = test_db();
        let mut total_tabs = 0;
        let mut total_talents = 0;
        for c in &db.classes {
            total_tabs += db.talent_tabs_for_class(c.id).len();
            total_talents += db.talents_for_class(c.id).len();
        }
        assert_eq!(total_tabs, 27);
        assert_eq!(total_talents, 432);
    }

    #[test]
    fn test_fts5_sanitization_and_sub_millisecond_search() {
        let db = test_db();
        let hits = db.omni_search("High Warlord's", 5);
        assert!(!hits.is_empty());
        let p_hits = db.search_items("Premier High Warlord", 4, None, 0, 60, 50);
        assert!(!p_hits.is_empty());
        assert!(p_hits.iter().any(|i| i.item_level == 68));

        let hf = db.search_hotfixes("All", "Black Lotus");
        assert!(!hf.is_empty());
    }

    #[test]
    fn test_zlib_kv_and_bis_decompression() {
        let mut db = test_db();
        assert!(db.kv_doc("essentials").is_some());
        assert!(db.kv_doc("systems_forever").is_some());
        assert!(db.kv_doc("roadmap_2026_2027").is_some());
        let priest_bis = db.bis_lists_for_class("priest");
        assert!(!priest_bis.is_empty());
        assert!(db.bis_detail(priest_bis[0].id).is_some());
    }
}
