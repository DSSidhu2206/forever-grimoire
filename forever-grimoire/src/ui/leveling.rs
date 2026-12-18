use crate::db::GrimoireDb;
use crate::models::FlightPathNode;
use crate::state::UserState;
use crate::theme::{self, ALLIANCE_BLUE, GOLD, HORDE_RED, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT};
use egui::{RichText, ScrollArea, Ui};
use serde_json::Value;

pub struct LevelingViewState {
    pub sub_tab: usize, // 0=1-60 Roadmap & Checklist, 1=XP & Gold Planner, 2=Flight Paths (101), 3=Cozy Bag & DMF
    pub faction_view: String,
    pub fp_filter: String,
    pub fp_search: String,
    fp_cache_key: (String, String),
    fp_results: Vec<FlightPathNode>,
}

impl Default for LevelingViewState {
    fn default() -> Self {
        Self {
            sub_tab: 0,
            faction_view: "Auto".into(),
            fp_filter: "All".into(),
            fp_search: String::new(),
            fp_cache_key: ("__init__".into(), String::new()),
            fp_results: vec![],
        }
    }
}

impl LevelingViewState {
    pub fn show(&mut self, ui: &mut Ui, db: &mut GrimoireDb, user: &mut UserState) {
        let active_faction = db
            .combos
            .iter()
            .find(|c| c.combo_id == user.selected_combo_id)
            .map(|c| c.faction.clone())
            .unwrap_or_else(|| "Horde".into());
        let display_faction = if self.faction_view == "Auto" {
            active_faction
        } else {
            self.faction_view.clone()
        };

        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("1–60 LEVELING, CHECKLISTS & TRAVEL").strong().size(15.0).color(GOLD));
                ui.separator();
                for (idx, lbl) in [
                    (0, "1–60 Roadmap & Checklist"),
                    (1, "XP Curve & Lv 40 Gold Plan"),
                    (2, "101 Flight Paths"),
                    (3, "Cozy Sleeping Bag & Darkmoon Faire"),
                ] {
                    if ui.selectable_label(self.sub_tab == idx, lbl).clicked() {
                        self.sub_tab = idx;
                    }
                }
                ui.separator();
                for f in ["Auto", "Alliance", "Horde"] {
                    if ui.selectable_label(self.faction_view == f, f).clicked() {
                        self.faction_view = f.to_string();
                    }
                }
            });
        });

        ui.add_space(6.0);
        match self.sub_tab {
            0 => self.show_roadmap_and_checklist(ui, db, user, &display_faction),
            1 => self.show_xp_and_gold(ui, db, user),
            2 => self.show_flight_paths(ui, db),
            3 => self.show_bonus_guides(ui, db),
            _ => {}
        }
    }

    fn show_roadmap_and_checklist(
        &self,
        ui: &mut Ui,
        db: &mut GrimoireDb,
        user: &mut UserState,
        faction: &str,
    ) {
        let routes_doc = db.kv_doc("leveling_routes").cloned();
        let wowgg_key = if faction == "Alliance" {
            "wowgg_leveling_alliance"
        } else {
            "wowgg_leveling_horde"
        };
        let wowgg_doc = db.kv_doc(wowgg_key).cloned();

        ui.columns(2, |cols| {
            // LEFT: Persistent Interactive 1-60 Milestone Checklist
            cols[0].vertical(|ui| {
                theme::card_frame().show(ui, |ui| {
                    let milestones = default_milestones(faction);
                    let done_cnt = milestones
                        .iter()
                        .filter(|(id, _, _)| user.completed_milestones.contains(*id))
                        .count();
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} 1–60 Checklist", faction))
                                .strong()
                                .color(theme::faction_color(faction)),
                        );
                        theme::badge(
                            ui,
                            &format!("{}/{} Done", done_cnt, milestones.len()),
                            VERIFIED_GREEN,
                        );
                    });
                    ui.separator();
                    ScrollArea::vertical()
                        .id_salt("checklist_scroll")
                        .max_height(ui.available_height() - 12.0)
                        .show(ui, |ui| {
                            for (id, bracket, desc) in milestones {
                                let mut checked = user.completed_milestones.contains(id);
                                let was_checked = checked;
                                if ui
                                    .checkbox(
                                        &mut checked,
                                        RichText::new(format!("[{bracket}] {desc}")).color(if was_checked {
                                            TEXT_MUTED
                                        } else {
                                            TEXT_MAIN
                                        }),
                                    )
                                    .changed()
                                {
                                    if checked {
                                        user.completed_milestones.insert(id.to_string());
                                    } else {
                                        user.completed_milestones.remove(id);
                                    }
                                    user.save();
                                }
                            }
                        });
                });
            });

            // RIGHT: Full Verified Roadmap Data (DB2 + Forever New Dungeons + New Regions)
            cols[1].vertical(|ui| {
                ScrollArea::vertical().id_salt("roadmap_text_scroll").show(ui, |ui| {
                    if let Some(ref rd) = routes_doc {
                        theme::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                theme::badge(ui, faction, if faction == "Alliance" { ALLIANCE_BLUE } else { HORDE_RED });
                                ui.label(
                                    RichText::new(format!(
                                        "{} 1–60 Verified WoW: Forever Roadmap (Dec 18, 2026)",
                                        faction
                                    ))
                                    .strong()
                                    .color(GOLD),
                                );
                            });
                            ui.separator();
                            render_faction_roadmap_json(ui, rd, faction);
                        });
                    }
                    if let Some(ref wg) = wowgg_doc {
                        ui.add_space(6.0);
                        theme::card_frame().show(ui, |ui| {
                            let url = wg.get("canonical_url").and_then(|x| x.as_str()).unwrap_or("https://wow.gg");
                            let upd = wg.get("updated_at").and_then(|x| x.as_str()).unwrap_or("");
                            ui.label(
                                RichText::new(format!("Post-Launch Reference Guide (Data: wow.gg · updated {upd})"))
                                    .strong()
                                    .color(VIOLET_ACCENT),
                            );
                            ui.hyperlink_to(url, url);
                            if let Some(secs) = wg.get("sections").and_then(|x| x.as_array()) {
                                for s in secs.iter().take(12) {
                                    let h = s.get("heading").or_else(|| s.get("title")).and_then(|x| x.as_str()).unwrap_or("Section");
                                    let body = s.get("content").or_else(|| s.get("markdown")).or_else(|| s.get("text")).and_then(|x| x.as_str()).unwrap_or("");
                                    egui::CollapsingHeader::new(RichText::new(h).strong().color(GOLD))
                                        .default_open(false)
                                        .show(ui, |ui| {
                                            ui.label(RichText::new(body).size(11.5).color(TEXT_MAIN));
                                        });
                                }
                            } else if let Some(md) = wg.get("content").or_else(|| wg.get("markdown")).and_then(|x| x.as_str()) {
                                egui::CollapsingHeader::new("Read Full Post-Launch wow.gg Leveling Guide")
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(md).size(11.5).color(TEXT_MAIN));
                                    });
                            }
                        });
                    }
                });
            });
        });
    }

    fn show_xp_and_gold(&self, ui: &mut Ui, db: &GrimoireDb, user: &mut UserState) {
        let total_1_to_60: i64 = db
            .xp_table
            .iter()
            .filter(|(lv, _)| *lv < 60)
            .map(|(_, xp)| *xp)
            .sum();
        let earned_so_far: i64 = db
            .xp_table
            .iter()
            .filter(|(lv, _)| *lv < user.current_level)
            .map(|(_, xp)| *xp)
            .sum();
        let cur_lvl_xp: i64 = db
            .xp_table
            .iter()
            .find(|(lv, _)| *lv == user.current_level)
            .map(|(_, xp)| *xp)
            .unwrap_or(0);
        let pct = if total_1_to_60 > 0 {
            (earned_so_far as f32 / total_1_to_60 as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };

        ScrollArea::vertical().id_salt("xp_gold_scroll").show(ui, |ui| {
            theme::card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new("Exact 1–60 XP Curve Calculator (LevelExperience.db2 — 1.60.1.71542)")
                        .strong()
                        .size(14.5)
                        .color(GOLD),
                );
                ui.horizontal(|ui| {
                    ui.label("Your Current Level:");
                    if ui.add(egui::Slider::new(&mut user.current_level, 1..=60)).changed() {
                        user.save();
                    }
                });
                ui.add(egui::ProgressBar::new(pct).text(format!(
                    "{:.1}% of total 1→60 XP ({} / {} XP)",
                    pct * 100.0,
                    earned_so_far,
                    total_1_to_60
                )));
                ui.label(
                    RichText::new(format!(
                        "Level {} → {} requires {} XP   |   Remaining to 60: {} XP",
                        user.current_level,
                        (user.current_level + 1).min(60),
                        cur_lvl_xp,
                        (total_1_to_60 - earned_so_far).max(0)
                    ))
                    .size(12.0)
                    .color(TEXT_MAIN),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Forever XP Rules: Nov 8 & Nov 14 hotfixes boosted dungeon enemy & player-level dungeon XP; Cozy Sleeping Bag grants +3% rested/XP bonus; Camping grants rested XP in the open world.")
                        .size(11.5)
                        .color(VERIFIED_GREEN),
                );
            });

            ui.add_space(8.0);
            theme::card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new("Level 40 Budget Tracker — Mount (90–100g) + Dual Spec (50g)")
                        .strong()
                        .size(14.5)
                        .color(GOLD),
                );
                ui.horizontal(|ui| {
                    ui.label("Current Gold:");
                    if ui
                        .add(egui::DragValue::new(&mut user.current_gold).speed(1.0).range(0.0..=10000.0).suffix("g"))
                        .changed()
                    {
                        user.save();
                    }
                });
                let target_honored = 140.0_f32; // 90g mount + 50g Dual Spec
                let target_base = 150.0_f32;
                let g_pct = (user.current_gold / target_honored).clamp(0.0, 1.0);
                ui.add(egui::ProgressBar::new(g_pct).text(format!(
                    "{:.1}g / 140g (Honored) or 150g (Base) — Mount + Dual Spec",
                    user.current_gold
                )));
                ui.label(
                    RichText::new(format!(
                        "Remaining for Lv 40 Mount + Dual Spec: {:.1}g (Honored) / {:.1}g (Base)",
                        (target_honored - user.current_gold).max(0.0),
                        (target_base - user.current_gold).max(0.0)
                    ))
                    .size(12.0)
                    .color(TEXT_MAIN),
                );
                ui.label(
                    RichText::new("Tip: Paladin & Warlock get class mounts at Lv 40 (Dec 8 hotfix auto-grants Apprentice Riding on mount use if missing), saving ~90g toward Dual Spec! Level 48+ quests also grant increased gold.")
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
            });

            ui.add_space(8.0);
            theme::card_frame().show(ui, |ui| {
                ui.label(RichText::new("Personal Character Notes (Auto-Saved)").strong().color(GOLD));
                if ui
                    .add(egui::TextEdit::multiline(&mut user.notes).desired_rows(4).desired_width(f32::INFINITY))
                    .changed()
                {
                    user.save();
                }
            });
        });
    }

    fn show_flight_paths(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Faction:");
                for f in ["All", "Alliance", "Horde", "Neutral"] {
                    if ui.selectable_label(self.fp_filter == f, f).clicked() {
                        self.fp_filter = f.to_string();
                    }
                }
                ui.separator();
                ui.label("Search:");
                ui.text_edit_singleline(&mut self.fp_search);
            });
            ui.label(
                RichText::new("Verified 1.60.1.71542 Note: Shen'dralas has NO internal flight master (enter on foot via Desolace's Valley of Bones). Powderfuse Port connects via neutral goblin boat to Steamwheedle Port (Tanaris).")
                    .size(11.0)
                    .color(theme::WARN_AMBER),
            );
        });

        let key = (self.fp_filter.clone(), self.fp_search.clone());
        if self.fp_cache_key != key {
            self.fp_results = db.flight_paths(&self.fp_filter, &self.fp_search);
            self.fp_cache_key = key;
        }

        ui.add_space(4.0);
        ScrollArea::vertical().id_salt("fp_scroll").show(ui, |ui| {
            egui::Grid::new("fp_grid").striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                ui.label(RichText::new("ID").strong().color(GOLD));
                ui.label(RichText::new("Flight Master / Node").strong().color(GOLD));
                ui.label(RichText::new("Faction").strong().color(GOLD));
                ui.label(RichText::new("Status").strong().color(GOLD));
                ui.end_row();
                for fp in &self.fp_results {
                    ui.label(RichText::new(fp.id.to_string()).size(11.0).color(TEXT_MUTED));
                    ui.label(RichText::new(&fp.name).strong().color(TEXT_MAIN));
                    ui.label(RichText::new(&fp.faction).color(theme::faction_color(&fp.faction)));
                    if fp.is_new_forever {
                        theme::badge(ui, "NEW FOREVER", VIOLET_ACCENT);
                    } else {
                        ui.label(RichText::new("Classic").size(11.0).color(TEXT_MUTED));
                    }
                    ui.end_row();
                }
            });
        });
    }

    fn show_bonus_guides(&self, ui: &mut Ui, db: &mut GrimoireDb) {
        let bag = db.kv_doc("cozy_sleeping_bag").cloned();
        let dmf = db.kv_doc("darkmoon_faire").cloned();
        ScrollArea::vertical().id_salt("bonus_guides_scroll").show(ui, |ui| {
            for (title, doc) in [
                ("Cozy Sleeping Bag (+3% XP — Dec 11 Hotfix: Dismount Required + Resting Aura)", bag),
                ("Darkmoon Faire in World of Warcraft: Forever", dmf),
            ] {
                if let Some(ref d) = doc {
                    theme::card_frame().show(ui, |ui| {
                        let url = d.get("canonical_url").and_then(|x| x.as_str()).unwrap_or("https://wow.gg");
                        ui.label(RichText::new(title).strong().size(14.5).color(GOLD));
                        ui.hyperlink_to(format!("Data: wow.gg ({url})"), url);
                        ui.separator();
                        if let Some(body) = d.get("content").or_else(|| d.get("markdown")).and_then(|x| x.as_str()) {
                            ui.label(RichText::new(body).size(12.0).color(TEXT_MAIN));
                        } else {
                            ui.label(RichText::new(serde_json::to_string_pretty(d).unwrap_or_default()).size(11.0).color(TEXT_MAIN));
                        }
                    });
                    ui.add_space(6.0);
                }
            }
        });
    }
}

fn render_faction_roadmap_json(ui: &mut Ui, rd: &Value, faction: &str) {
    let target_key = if faction == "Alliance" {
        "alliance"
    } else {
        "horde"
    };
    if let Some(obj) = rd.as_object() {
        for (k, v) in obj {
            let kl = k.to_lowercase();
            if kl.contains("experience") || kl.contains("quest_xp") || kl.contains("quest_money") {
                continue;
            }
            if (target_key == "alliance" && kl.contains("horde"))
                || (target_key == "horde" && kl.contains("alliance"))
            {
                continue;
            }
            egui::CollapsingHeader::new(RichText::new(k.replace('_', " ").to_uppercase()).strong().color(GOLD))
                .default_open(kl.contains(target_key))
                .show(ui, |ui| {
                    render_readable_json(ui, v, 0);
                });
        }
    }
}

pub fn render_readable_json(ui: &mut Ui, v: &Value, depth: usize) {
    match v {
        Value::String(s) => {
            ui.label(RichText::new(s).size(12.0).color(TEXT_MAIN));
        }
        Value::Number(n) => {
            ui.label(RichText::new(n.to_string()).size(12.0).color(GOLD));
        }
        Value::Bool(b) => {
            ui.label(RichText::new(b.to_string()).size(12.0).color(VERIFIED_GREEN));
        }
        Value::Array(arr) => {
            for item in arr.iter().take(60) {
                match item {
                    Value::String(s) => {
                        ui.label(RichText::new(format!("• {s}")).size(11.5).color(TEXT_MAIN));
                    }
                    Value::Object(map) => {
                        let header = map
                            .get("bracket")
                            .or_else(|| map.get("title"))
                            .or_else(|| map.get("name"))
                            .or_else(|| map.get("race"))
                            .or_else(|| map.get("level_range"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("Entry");
                        ui.label(RichText::new(format!("▸ {header}")).strong().color(VIOLET_ACCENT));
                        ui.indent(format!("ind_{depth}_{header}"), |ui| {
                            for (mk, mv) in map {
                                if matches!(mk.as_str(), "bracket" | "title" | "name" | "race" | "level_range") {
                                    continue;
                                }
                                if let Some(ms) = mv.as_str() {
                                    ui.label(RichText::new(format!("{}: {}", mk.replace('_', " "), ms)).size(11.5).color(TEXT_MAIN));
                                } else if let Some(ma) = mv.as_array() {
                                    let joined: Vec<String> = ma.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect();
                                    if !joined.is_empty() {
                                        ui.label(RichText::new(format!("{}: {}", mk.replace('_', " "), joined.join(", "))).size(11.5).color(TEXT_MAIN));
                                    }
                                }
                            }
                        });
                    }
                    _ => {
                        ui.label(RichText::new(format!("• {item}")).size(11.5).color(TEXT_MAIN));
                    }
                }
            }
        }
        Value::Object(map) => {
            for (k, val) in map {
                if let Some(s) = val.as_str() {
                    ui.label(RichText::new(format!("{}: {}", k.replace('_', " "), s)).size(11.5).color(TEXT_MAIN));
                } else if depth < 2 {
                    ui.label(RichText::new(k.replace('_', " ")).strong().color(GOLD));
                    ui.indent(format!("obj_{depth}_{k}"), |ui| render_readable_json(ui, val, depth + 1));
                }
            }
        }
        Value::Null => {}
    }
}

fn default_milestones(faction: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut m = vec![
        ("lv10_talents", "Lv 10", "Unlock Talents & Class Quest (train core spells, skip filler ranks)"),
        ("cozy_bag", "Lv 15–20", "Complete Cozy Sleeping Bag chain (+3% XP bonus & portable rested camp)"),
        ("hall_thanes", "Lv 13–18", "Clear Hall of Thanes (New Forever Dungeon — grab all dungeon quests)"),
        ("ruins_lordaeron", "Lv 15–20", "Clear Ruins of Lordaeron (New Forever Dungeon)"),
        ("excavation_site", "Lv 24–29", "Clear Excavation Site: Wetlands (New Forever Dungeon)"),
        ("city_dalaran", "Lv 28–33", "Unlock Dalaran Sewer Key & clear City of Dalaran (New Forever Dungeon)"),
        ("drowned_city", "Lv 35–40", "Clear The Drowned City (New Forever Dungeon)"),
        ("lv40_mount_dual", "Lv 40", "Buy Apprentice Riding + Mount (90–100g) AND Dual Spec (50g)"),
        ("kroldok", "Lv 40–45", "Clear Krol'dok Stronghold (New Forever Dungeon)"),
        ("alcaz_prison", "Lv 48–53", "Clear Alcaz Prison in Dustwallow Marsh (New Forever Dungeon)"),
        ("lv50_class_quest", "Lv 50", "Complete Level 50 Class Quest & Sunken Temple trinket/weapon"),
        ("blackmaw_hold", "Lv 55–60", "Complete Blackmaw Hold & Ursolan quest chain (New Forever Dungeon)"),
        ("shapers_terrace", "Lv 58–60", "Clear The Shaper's Terrace (New Forever Lv 60 pre-raid BiS dungeon)"),
        ("watchers_honored", "Lv 60", "Reach Honored with The Watchers (unlocks deeper Barrow Deeps bosses)"),
        ("phase1_raids", "Lv 60", "Enter Phase 1 Raids: The Barrow Deeps (10m), Hyjal Summit (20m), Onyxia's Lair (40m)"),
    ];
    if faction == "Alliance" {
        m.insert(1, ("ally_deadmines", "Lv 17–22", "Clear Deadmines + Stockade quest chains (Westfall / Stormwind)"));
        m.insert(4, ("ally_riverglades", "Lv 20–30", "Quest through Riverglades & Shen'dralas (New Forever Regions)"));
    } else {
        m.insert(1, ("horde_rfc_wc", "Lv 13–22", "Clear Ragefire Chasm + Wailing Caverns (Leaders of the Fang / Crescent Staff)"));
        m.insert(4, ("horde_sfk_bfd", "Lv 22–28", "Clear Shadowfang Keep + Blackfathom Deeps (Gravestone Scepter / Deep Fathom)"));
    }
    m
}
