use crate::db::GrimoireDb;
use crate::models::FlightPathNode;
use crate::state::UserState;
use crate::theme::{
    self, ALLIANCE_BLUE, BORDER_GOLD, BORDER_SUBTLE, GOLD, GOLD_BRIGHT, HORDE_RED, TEXT_MAIN,
    TEXT_MUTED, TEXT_SECONDARY, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER,
};
use crate::ui::art;
use egui::{vec2, Color32, CornerRadius, ScrollArea, Stroke, Ui};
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

        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(theme::display_text("LEVELING, CHECKLISTS & TRAVEL", 16.0, GOLD_BRIGHT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for f in ["Horde", "Alliance", "Auto"] {
                        if theme::pill_button(ui, f, self.faction_view == f).clicked() {
                            self.faction_view = f.to_string();
                        }
                    }
                    ui.label(theme::semi_text("Faction Route:", 11.5, TEXT_MUTED));
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (idx, lbl) in [
                    (0, "1–60 Roadmap & Checklist"),
                    (1, "XP Curve & Lv 40 Gold"),
                    (2, "101 Flight Paths"),
                    (3, "Cozy Bag & Darkmoon Faire"),
                ] {
                    if theme::pill_button(ui, lbl, self.sub_tab == idx).clicked() {
                        self.sub_tab = idx;
                    }
                }
            });
        });

        ui.add_space(8.0);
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

        let total_w = ui.available_width();
        let left_w = (total_w * 0.43).clamp(340.0, 470.0);
        let right_w = (total_w - left_w - 12.0).max(320.0);
        let avail_h = ui.available_height();

        ui.horizontal_top(|ui| {
            // LEFT: Persistent Interactive 1-60 Milestone Checklist
            ui.allocate_ui_with_layout(
                vec2(left_w, avail_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    theme::gilded_card_frame().show(ui, |ui| {
                        let milestones = default_milestones(faction);
                        let done_cnt = milestones
                            .iter()
                            .filter(|(id, _, _)| user.completed_milestones.contains(*id))
                            .count();
                        let frac = if milestones.is_empty() {
                            0.0
                        } else {
                            done_cnt as f32 / milestones.len() as f32
                        };

                        ui.horizontal(|ui| {
                            theme::badge(ui, faction, theme::faction_color(faction));
                            ui.label(theme::display_text(
                                format!("{} 1–60 CHECKLIST", faction.to_uppercase()),
                                13.5,
                                GOLD_BRIGHT,
                            ));
                        });
                        ui.add_space(6.0);
                        art::gilded_progress_bar(
                            ui,
                            frac,
                            &format!(
                                "{} / {} Milestones Complete ({:.0}%)",
                                done_cnt,
                                milestones.len(),
                                frac * 100.0
                            ),
                            Color32::from_rgb(28, 128, 86),
                            VERIFIED_GREEN,
                        );
                        art::gold_divider(ui);

                        ScrollArea::vertical()
                            .id_salt("checklist_scroll")
                            .max_height((ui.available_height() - 8.0).max(200.0))
                            .show(ui, |ui| {
                                for (id, bracket, desc) in milestones {
                                    let mut checked = user.completed_milestones.contains(id);
                                    let was_checked = checked;
                                    let fill = if was_checked {
                                        Color32::from_rgb(16, 22, 26)
                                    } else {
                                        theme::BG_CARD_ALT
                                    };
                                    let stroke = if was_checked {
                                        Stroke::new(1.0_f32, Color32::from_rgb(38, 102, 74))
                                    } else {
                                        Stroke::new(1.0_f32, Color32::from_rgb(48, 38, 70))
                                    };
                                    egui::Frame::new()
                                        .fill(fill)
                                        .stroke(stroke)
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(egui::Margin::symmetric(10, 7))
                                        .show(ui, |ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                if ui.checkbox(&mut checked, "").changed() {
                                                    if checked {
                                                        user.completed_milestones.insert(id.to_string());
                                                    } else {
                                                        user.completed_milestones.remove(id);
                                                    }
                                                    user.save();
                                                }
                                                theme::badge(
                                                    ui,
                                                    bracket,
                                                    if was_checked { VERIFIED_GREEN } else { GOLD },
                                                );
                                                ui.label(theme::body_text(
                                                    desc,
                                                    11.5,
                                                    if was_checked { TEXT_MUTED } else { TEXT_MAIN },
                                                ));
                                            });
                                        });
                                    ui.add_space(4.0);
                                }
                            });
                    });
                },
            );

            ui.add_space(10.0);

            // RIGHT: Full Verified Roadmap Data (DB2 + Forever New Dungeons + New Regions)
            ui.allocate_ui_with_layout(
                vec2(right_w, avail_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ScrollArea::vertical().id_salt("roadmap_text_scroll").show(ui, |ui| {
                        if let Some(ref rd) = routes_doc {
                            theme::gilded_card_frame().show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    theme::badge(
                                        ui,
                                        faction,
                                        if faction == "Alliance" { ALLIANCE_BLUE } else { HORDE_RED },
                                    );
                                    ui.label(theme::display_text(
                                        format!("{} VERIFIED 1–60 FOREVER ROADMAP", faction.to_uppercase()),
                                        14.0,
                                        GOLD_BRIGHT,
                                    ));
                                    theme::badge(ui, "DEC 18, 2026", VERIFIED_GREEN);
                                });
                                art::gold_divider(ui);
                                render_faction_roadmap_json(ui, rd, faction);
                            });
                        }
                        if let Some(ref wg) = wowgg_doc {
                            ui.add_space(8.0);
                            theme::card_frame().show(ui, |ui| {
                                let url = wg
                                    .get("canonical_url")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("https://wow.gg");
                                let upd = wg.get("updated_at").and_then(|x| x.as_str()).unwrap_or("");
                                ui.horizontal_wrapped(|ui| {
                                    theme::badge(ui, "WOW.GG", VIOLET_ACCENT);
                                    ui.label(theme::semi_text(
                                        format!("Post-Launch Community Guide (updated {upd})"),
                                        13.0,
                                        GOLD,
                                    ));
                                });
                                ui.hyperlink_to(url, url);
                                ui.add_space(4.0);
                                if let Some(secs) = wg.get("sections").and_then(|x| x.as_array()) {
                                    for s in secs.iter().take(12) {
                                        let h = s
                                            .get("heading")
                                            .or_else(|| s.get("title"))
                                            .and_then(|x| x.as_str())
                                            .unwrap_or("Section");
                                        let body = s
                                            .get("content")
                                            .or_else(|| s.get("markdown"))
                                            .or_else(|| s.get("text"))
                                            .and_then(|x| x.as_str())
                                            .unwrap_or("");
                                        egui::CollapsingHeader::new(theme::semi_text(h, 12.5, GOLD))
                                            .default_open(false)
                                            .show(ui, |ui| {
                                                ui.label(theme::body_text(body, 11.5, TEXT_MAIN));
                                            });
                                    }
                                } else if let Some(md) = wg
                                    .get("content")
                                    .or_else(|| wg.get("markdown"))
                                    .and_then(|x| x.as_str())
                                {
                                    egui::CollapsingHeader::new(theme::semi_text(
                                        "Read Full Post-Launch wow.gg Leveling Guide",
                                        12.5,
                                        GOLD,
                                    ))
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        ui.label(theme::body_text(md, 11.5, TEXT_MAIN));
                                    });
                                }
                            });
                        }
                    });
                },
            );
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
            theme::gilded_card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(theme::display_text("1–60 EXPERIENCE CURVE CALCULATOR", 15.0, GOLD_BRIGHT));
                    theme::badge(ui, "LevelExperience.db2 · 1.60.1.71542", VIOLET_ACCENT);
                });
                art::gold_divider(ui);

                ui.horizontal(|ui| {
                    ui.label(theme::semi_text("Your Current Level:", 12.5, TEXT_MAIN));
                    if ui.add(egui::Slider::new(&mut user.current_level, 1..=60)).changed() {
                        user.save();
                    }
                    theme::badge(ui, &format!("Lv {}", user.current_level), GOLD);
                });
                ui.add_space(6.0);
                art::gilded_progress_bar(
                    ui,
                    pct,
                    &format!(
                        "{:.1}% of Total 1→60 XP  ({} / {} XP)",
                        pct * 100.0,
                        earned_so_far,
                        total_1_to_60
                    ),
                    Color32::from_rgb(92, 46, 168),
                    VIOLET_ACCENT,
                );
                ui.add_space(8.0);

                ui.columns(3, |cols| {
                    stat_tile(
                        &mut cols[0],
                        &format!("LEVEL {} → {}", user.current_level, (user.current_level + 1).min(60)),
                        &format!("{} XP", cur_lvl_xp),
                        GOLD_BRIGHT,
                    );
                    stat_tile(
                        &mut cols[1],
                        "CUMULATIVE EARNED",
                        &format!("{} XP", earned_so_far),
                        VERIFIED_GREEN,
                    );
                    stat_tile(
                        &mut cols[2],
                        "REMAINING TO 60",
                        &format!("{} XP", (total_1_to_60 - earned_so_far).max(0)),
                        VIOLET_ACCENT,
                    );
                });

                ui.add_space(8.0);
                theme::recessed_frame().show(ui, |ui| {
                    ui.label(theme::body_text(
                        "Forever XP Rules: Nov 8 & Nov 14 hotfixes boosted dungeon enemy & player-level dungeon XP. Cozy Sleeping Bag grants +3% rested/XP bonus; Camping grants rested XP anywhere in the open world.",
                        11.5,
                        VERIFIED_GREEN,
                    ));
                });
            });

            ui.add_space(10.0);

            theme::gilded_card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(theme::display_text(
                        "LEVEL 40 MOUNT + DUAL SPEC GOLD BUDGET",
                        15.0,
                        GOLD_BRIGHT,
                    ));
                    theme::badge(ui, "90–100g Mount + 50g Dual Spec", GOLD);
                });
                art::gold_divider(ui);

                ui.horizontal(|ui| {
                    ui.label(theme::semi_text("Current Gold:", 12.5, TEXT_MAIN));
                    if ui
                        .add(
                            egui::DragValue::new(&mut user.current_gold)
                                .speed(1.0)
                                .range(0.0..=10000.0)
                                .suffix("g"),
                        )
                        .changed()
                    {
                        user.save();
                    }
                });
                ui.add_space(6.0);
                let target_honored = 140.0_f32;
                let target_base = 150.0_f32;
                let g_pct = (user.current_gold / target_honored).clamp(0.0, 1.0);
                art::gilded_progress_bar(
                    ui,
                    g_pct,
                    &format!(
                        "{:.1}g / 140g (Honored) or 150g (Base) — Mount + Dual Spec",
                        user.current_gold
                    ),
                    Color32::from_rgb(154, 114, 34),
                    GOLD_BRIGHT,
                );
                ui.add_space(8.0);

                ui.columns(2, |cols| {
                    stat_tile(
                        &mut cols[0],
                        "REMAINING (HONORED 10% OFF)",
                        &format!("{:.1}g", (target_honored - user.current_gold).max(0.0)),
                        GOLD_BRIGHT,
                    );
                    stat_tile(
                        &mut cols[1],
                        "REMAINING (BASE PRICE)",
                        &format!("{:.1}g", (target_base - user.current_gold).max(0.0)),
                        WARN_AMBER,
                    );
                });

                ui.add_space(6.0);
                ui.label(theme::body_text(
                    "Tip: Paladin & Warlock receive class mounts at Lv 40 (Dec 8 hotfix auto-grants Apprentice Riding on mount use if missing), saving ~90g toward Dual Spec! Level 48+ quests also award boosted gold.",
                    11.5,
                    TEXT_SECONDARY,
                ));
            });

            ui.add_space(10.0);

            theme::card_frame().show(ui, |ui| {
                ui.label(theme::display_text("PERSONAL CHARACTER NOTES (AUTO-SAVED)", 13.5, GOLD));
                ui.add_space(4.0);
                if ui
                    .add(
                        egui::TextEdit::multiline(&mut user.notes)
                            .desired_rows(4)
                            .desired_width(f32::INFINITY)
                            .hint_text("Track active quests, weapon upgrades, professions, or guild notes..."),
                    )
                    .changed()
                {
                    user.save();
                }
            });
        });
    }

    fn show_flight_paths(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text("Faction:", 12.0, GOLD));
                for f in ["All", "Alliance", "Horde", "Neutral"] {
                    if theme::pill_button(ui, f, self.fp_filter == f).clicked() {
                        self.fp_filter = f.to_string();
                    }
                }
                ui.add_space(8.0);
                ui.label(theme::semi_text("Filter:", 12.0, GOLD));
                ui.add(
                    egui::TextEdit::singleline(&mut self.fp_search)
                        .desired_width(240.0)
                        .hint_text("Zone or Flight Master name..."),
                );
            });
            ui.add_space(6.0);
            theme::recessed_frame().show(ui, |ui| {
                ui.label(theme::body_text(
                    "Verified 1.60.1.71542 Note: Shen'dralas has NO internal flight master (enter on foot via Desolace's Valley of Bones). Powderfuse Port connects via neutral goblin boat to Steamwheedle Port (Tanaris).",
                    11.5,
                    WARN_AMBER,
                ));
            });
        });

        let key = (self.fp_filter.clone(), self.fp_search.clone());
        if self.fp_cache_key != key {
            self.fp_results = db.flight_paths(&self.fp_filter, &self.fp_search);
            self.fp_cache_key = key;
        }

        ui.add_space(8.0);
        theme::card_frame().show(ui, |ui| {
            ui.label(theme::body_text(
                format!("Showing {} of 101 TaxiNodes.db2 flight points", self.fp_results.len()),
                11.0,
                TEXT_MUTED,
            ));
            ui.add_space(4.0);
            ScrollArea::vertical().id_salt("fp_scroll").show(ui, |ui| {
                egui::Grid::new("fp_grid")
                    .striped(true)
                    .spacing([18.0, 6.0])
                    .min_col_width(70.0)
                    .show(ui, |ui| {
                        ui.label(theme::semi_text("NODE ID", 11.0, GOLD));
                        ui.label(theme::semi_text("FLIGHT MASTER / DESTINATION", 11.0, GOLD));
                        ui.label(theme::semi_text("FACTION", 11.0, GOLD));
                        ui.label(theme::semi_text("ERA", 11.0, GOLD));
                        ui.end_row();
                        for fp in &self.fp_results {
                            ui.label(theme::mono_text(format!("#{}", fp.id), 11.0, TEXT_MUTED));
                            ui.label(theme::semi_text(&fp.name, 12.0, TEXT_MAIN));
                            theme::badge(ui, &fp.faction, theme::faction_color(&fp.faction));
                            if fp.is_new_forever {
                                theme::badge(ui, "NEW FOREVER", VIOLET_ACCENT);
                            } else {
                                ui.label(theme::body_text("Classic", 11.0, TEXT_MUTED));
                            }
                            ui.end_row();
                        }
                    });
            });
        });
    }

    fn show_bonus_guides(&self, ui: &mut Ui, db: &mut GrimoireDb) {
        let bag = db.kv_doc("cozy_sleeping_bag").cloned();
        let dmf = db.kv_doc("darkmoon_faire").cloned();
        ScrollArea::vertical().id_salt("bonus_guides_scroll").show(ui, |ui| {
            for (title, tag, doc) in [
                (
                    "COZY SLEEPING BAG (+3% XP BONUS)",
                    "DEC 11 HOTFIX: DISMOUNT REQUIRED + RESTING AURA",
                    bag,
                ),
                (
                    "DARKMOON FAIRE IN WOW: FOREVER",
                    "WORLD EVENT & BUFFS",
                    dmf,
                ),
            ] {
                if let Some(ref d) = doc {
                    theme::gilded_card_frame().show(ui, |ui| {
                        let url = d
                            .get("canonical_url")
                            .and_then(|x| x.as_str())
                            .unwrap_or("https://wow.gg");
                        ui.horizontal_wrapped(|ui| {
                            ui.label(theme::display_text(title, 15.0, GOLD_BRIGHT));
                            theme::badge(ui, tag, VERIFIED_GREEN);
                        });
                        ui.hyperlink_to(format!("Attribution: wow.gg ({url})"), url);
                        art::gold_divider(ui);
                        if let Some(body) = d
                            .get("content")
                            .or_else(|| d.get("markdown"))
                            .and_then(|x| x.as_str())
                        {
                            ui.label(theme::body_text(body, 12.0, TEXT_MAIN));
                        } else {
                            render_readable_json(ui, d, 0);
                        }
                    });
                    ui.add_space(10.0);
                }
            }
        });
    }
}

fn stat_tile(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    theme::recessed_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(theme::semi_text(label, 10.0, TEXT_MUTED));
        ui.add_space(2.0);
        ui.label(theme::display_text(value, 15.5, color));
    });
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
            egui::CollapsingHeader::new(theme::display_text(
                k.replace('_', " ").to_uppercase(),
                12.5,
                GOLD,
            ))
            .default_open(kl.contains(target_key))
            .show(ui, |ui| {
                render_readable_json(ui, v, 0);
            });
            ui.add_space(4.0);
        }
    }
}

/// Renders structured JSON records cleanly with collector's typography & zero raw emoji/tofu glyphs.
pub fn render_readable_json(ui: &mut Ui, v: &Value, depth: usize) {
    match v {
        Value::String(s) => {
            ui.label(theme::body_text(s, 12.0, TEXT_MAIN));
        }
        Value::Number(n) => {
            ui.label(theme::mono_text(n.to_string(), 12.0, GOLD));
        }
        Value::Bool(b) => {
            ui.label(theme::semi_text(
                if *b { "Yes" } else { "No" },
                11.5,
                if *b { VERIFIED_GREEN } else { TEXT_MUTED },
            ));
        }
        Value::Array(arr) => {
            for (idx, item) in arr.iter().take(60).enumerate() {
                match item {
                    Value::String(s) => {
                        ui.label(theme::body_text(format!("•  {s}"), 11.5, TEXT_MAIN));
                    }
                    Value::Object(map) => {
                        let header = map
                            .get("bracket")
                            .or_else(|| map.get("title"))
                            .or_else(|| map.get("name"))
                            .or_else(|| map.get("race"))
                            .or_else(|| map.get("level_range"))
                            .or_else(|| map.get("phase"))
                            .or_else(|| map.get("date"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("Entry");

                        egui::Frame::new()
                            .fill(theme::BG_CARD_ALT)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(theme::semi_text(header, 12.5, GOLD_BRIGHT));
                                    if let Some(sub) = map
                                        .get("level_range")
                                        .or_else(|| map.get("window"))
                                        .or_else(|| map.get("faction"))
                                        .and_then(|x| x.as_str())
                                    {
                                        if sub != header {
                                            theme::badge(ui, sub, VIOLET_ACCENT);
                                        }
                                    }
                                });
                                for (mk, mv) in map {
                                    if matches!(
                                        mk.as_str(),
                                        "bracket"
                                            | "title"
                                            | "name"
                                            | "race"
                                            | "level_range"
                                            | "phase"
                                            | "date"
                                    ) {
                                        continue;
                                    }
                                    let pretty_k = mk.replace('_', " ");
                                    if let Some(ms) = mv.as_str() {
                                        if !ms.is_empty() {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(theme::semi_text(
                                                    format!("{pretty_k}:"),
                                                    11.5,
                                                    VIOLET_ACCENT,
                                                ));
                                                ui.label(theme::body_text(ms, 11.5, TEXT_MAIN));
                                            });
                                        }
                                    } else if let Some(mn) = mv.as_i64() {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(theme::semi_text(
                                                format!("{pretty_k}:"),
                                                11.5,
                                                VIOLET_ACCENT,
                                            ));
                                            ui.label(theme::mono_text(mn.to_string(), 11.5, GOLD));
                                        });
                                    } else if let Some(mb) = mv.as_bool() {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(theme::semi_text(
                                                format!("{pretty_k}:"),
                                                11.5,
                                                VIOLET_ACCENT,
                                            ));
                                            ui.label(theme::semi_text(
                                                if mb { "Yes" } else { "No" },
                                                11.5,
                                                if mb { VERIFIED_GREEN } else { TEXT_MUTED },
                                            ));
                                        });
                                    } else if let Some(ma) = mv.as_array() {
                                        let joined: Vec<String> = ma
                                            .iter()
                                            .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                            .collect();
                                        if !joined.is_empty() {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(theme::semi_text(
                                                    format!("{pretty_k}:"),
                                                    11.5,
                                                    VIOLET_ACCENT,
                                                ));
                                                ui.label(theme::body_text(
                                                    joined.join("  ·  "),
                                                    11.5,
                                                    TEXT_MAIN,
                                                ));
                                            });
                                        } else if depth < 1 && !ma.is_empty() {
                                            ui.label(theme::semi_text(
                                                format!("{pretty_k}:"),
                                                11.5,
                                                BORDER_GOLD,
                                            ));
                                            ui.indent(format!("arr_{depth}_{idx}_{mk}"), |ui| {
                                                render_readable_json(ui, mv, depth + 1);
                                            });
                                        }
                                    }
                                }
                            });
                        ui.add_space(4.0);
                    }
                    _ => {
                        ui.label(theme::body_text(format!("•  {item}"), 11.5, TEXT_MAIN));
                    }
                }
            }
        }
        Value::Object(map) => {
            for (k, val) in map {
                let pretty_k = k.replace('_', " ");
                if let Some(s) = val.as_str() {
                    if !s.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(theme::semi_text(format!("{pretty_k}:"), 11.5, GOLD));
                            ui.label(theme::body_text(s, 11.5, TEXT_MAIN));
                        });
                    }
                } else if let Some(n) = val.as_i64() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(theme::semi_text(format!("{pretty_k}:"), 11.5, GOLD));
                        ui.label(theme::mono_text(n.to_string(), 11.5, TEXT_MAIN));
                    });
                } else if let Some(b) = val.as_bool() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(theme::semi_text(format!("{pretty_k}:"), 11.5, GOLD));
                        ui.label(theme::semi_text(
                            if b { "Yes" } else { "No" },
                            11.5,
                            if b { VERIFIED_GREEN } else { TEXT_MUTED },
                        ));
                    });
                } else if depth < 2 {
                    ui.add_space(4.0);
                    ui.label(theme::semi_text(pretty_k.to_uppercase(), 11.5, GOLD));
                    ui.indent(format!("obj_{depth}_{k}"), |ui| {
                        render_readable_json(ui, val, depth + 1);
                    });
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
