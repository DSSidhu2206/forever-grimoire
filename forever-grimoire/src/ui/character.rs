use crate::db::GrimoireDb;
use crate::models::{ClassHotfixItem, ClassSpell, RacialAbility};
use crate::state::UserState;
use crate::theme::{self, BORDER_GOLD, GOLD, GOLD_BRIGHT, TEXT_MAIN, TEXT_MUTED, TEXT_SECONDARY, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::{art, tooltips};
use egui::{pos2, vec2, Color32, CornerRadius, ScrollArea, Sense, Stroke, Ui};

pub struct CharacterViewState {
    pub faction_filter: String,
    pub only_new_forever: bool,
    pub combo_search: String,
    pub sub_tab: usize,
    pub spell_filter: String,
    pub spell_max_level: i32,
    cached_race_id: i32,
    cached_racials: Vec<RacialAbility>,
    cached_class_id: i32,
    cached_deep_dive: (String, String, String),
    cached_hotfixes: Vec<ClassHotfixItem>,
    cached_spells_key: (i32, String, i32),
    cached_spells: Vec<ClassSpell>,
    pub copied_toast: Option<String>,
}

impl Default for CharacterViewState {
    fn default() -> Self {
        Self {
            faction_filter: "All".into(),
            only_new_forever: false,
            combo_search: String::new(),
            sub_tab: 0,
            spell_filter: String::new(),
            spell_max_level: 60,
            cached_race_id: -1,
            cached_racials: vec![],
            cached_class_id: -1,
            cached_deep_dive: (String::new(), String::new(), String::new()),
            cached_hotfixes: vec![],
            cached_spells_key: (-1, String::new(), -1),
            cached_spells: vec![],
            copied_toast: None,
        }
    }
}

impl CharacterViewState {
    pub fn show(&mut self, ui: &mut Ui, db: &mut GrimoireDb, user: &mut UserState) {
        let Some(active_combo) = db
            .combos
            .iter()
            .find(|c| c.combo_id == user.selected_combo_id)
            .or_else(|| db.combos.first())
            .cloned()
        else {
            ui.label("No race-class combinations found.");
            return;
        };

        let active_class = db.classes.iter().find(|c| c.id == active_combo.class_id).cloned();
        let active_race = db.races.iter().find(|r| r.id == active_combo.race_id).cloned();

        if self.cached_race_id != active_combo.race_id {
            self.cached_racials = db.racials_for_race(active_combo.race_id);
            self.cached_race_id = active_combo.race_id;
        }
        if self.cached_class_id != active_combo.class_id {
            self.cached_deep_dive = db.class_deep_dive_text(active_combo.class_id);
            self.cached_hotfixes = db.class_hotfixes(active_combo.class_id);
            self.cached_class_id = active_combo.class_id;
        }

        // Clean asymmetric split: 320px left selector + expansive right dossier
        let total_w = ui.available_width();
        let left_w = 320.0_f32.min(total_w * 0.34);
        let right_w = (total_w - left_w - 14.0).max(400.0);

        ui.horizontal_top(|ui| {
            // ═══════════ LEFT COLUMN: ALL 56 COMBINATIONS SELECTOR ═══════════
            ui.allocate_ui_with_layout(
                vec2(left_w, ui.available_height()),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    theme::card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(theme::display_text("56 COMBINATIONS", 13.0, GOLD_BRIGHT));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                theme::badge(ui, "28A · 28H", VERIFIED_GREEN);
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for (fac, lbl) in [("All", "All"), ("Alliance", "Alliance"), ("Horde", "Horde")] {
                                if theme::pill_button(ui, lbl, self.faction_filter == fac).clicked() {
                                    self.faction_filter = fac.to_string();
                                }
                            }
                        });
                        ui.checkbox(&mut self.only_new_forever, theme::body_text("Only New in Forever (16)", 11.5, VIOLET_ACCENT));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.combo_search)
                                .desired_width(f32::INFINITY)
                                .hint_text("Filter race, class, zone..."),
                        );
                        art::gold_divider(ui);

                        let q = self.combo_search.trim().to_lowercase();
                        ScrollArea::vertical()
                            .id_salt("combo_list_scroll")
                            .max_height((ui.available_height() - 6.0).max(200.0))
                            .show(ui, |ui| {
                                for combo in &db.combos {
                                    if self.faction_filter != "All" && combo.faction != self.faction_filter {
                                        continue;
                                    }
                                    if self.only_new_forever && !combo.is_new_in_forever {
                                        continue;
                                    }
                                    if !q.is_empty()
                                        && !combo.race_name.to_lowercase().contains(&q)
                                        && !combo.class_name.to_lowercase().contains(&q)
                                        && !combo.starting_zone.to_lowercase().contains(&q)
                                    {
                                        continue;
                                    }
                                    let is_sel = combo.combo_id == active_combo.combo_id;
                                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
                                    let p = ui.painter();
                                    let fac_col = theme::faction_color(&combo.faction);
                                    let cls_col = theme::class_color(&combo.class_name);

                                    if is_sel {
                                        art::paint_horizontal_gradient(
                                            p,
                                            rect,
                                            Color32::from_rgb(54, 34, 92),
                                            Color32::from_rgb(24, 17, 38),
                                        );
                                        p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.1_f32, BORDER_GOLD), egui::StrokeKind::Inside);
                                    } else if resp.hovered() {
                                        p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(33, 24, 52));
                                    } else {
                                        p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(18, 13, 28));
                                    }

                                    // Faction indicator bar on left edge
                                    let strip = egui::Rect::from_min_max(
                                        pos2(rect.left() + 2.0, rect.top() + 5.0),
                                        pos2(rect.left() + 5.0, rect.bottom() - 5.0),
                                    );
                                    p.rect_filled(strip, CornerRadius::same(2), fac_col);

                                    p.text(
                                        pos2(rect.left() + 13.0, rect.top() + 6.0),
                                        egui::Align2::LEFT_TOP,
                                        format!("{} {}", combo.race_name, combo.class_name),
                                        egui::FontId::new(12.2, theme::semibold_family()),
                                        if is_sel { GOLD_BRIGHT } else { cls_col },
                                    );
                                    let zone_short: String = combo.starting_zone.split(" · ").next().unwrap_or("").chars().take(28).collect();
                                    p.text(
                                        pos2(rect.left() + 13.0, rect.top() + 22.0),
                                        egui::Align2::LEFT_TOP,
                                        format!("{} · {}", combo.faction, zone_short),
                                        egui::FontId::new(10.0, egui::FontFamily::Proportional),
                                        TEXT_MUTED,
                                    );
                                    if combo.is_new_in_forever {
                                        let badge_rect = egui::Rect::from_min_max(
                                            pos2(rect.right() - 40.0, rect.top() + 10.0),
                                            pos2(rect.right() - 6.0, rect.top() + 26.0),
                                        );
                                        p.rect_filled(badge_rect, CornerRadius::same(3), Color32::from_rgba_unmultiplied(176, 124, 252, 42));
                                        p.rect_stroke(badge_rect, CornerRadius::same(3), Stroke::new(0.8_f32, VIOLET_ACCENT), egui::StrokeKind::Inside);
                                        p.text(
                                            badge_rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "NEW",
                                            egui::FontId::new(9.0, theme::semibold_family()),
                                            VIOLET_ACCENT,
                                        );
                                    }

                                    if resp.clicked() {
                                        user.selected_combo_id = combo.combo_id.clone();
                                        user.save();
                                    }
                                    ui.add_space(3.0);
                                }
                            });
                    });
                },
            );

            ui.add_space(6.0);

            // ═══════════ RIGHT COLUMN: COLLECTOR'S EDITION HERO DOSSIER ═══════════
            ui.allocate_ui_with_layout(
                vec2(right_w, ui.available_height()),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    // Ornate Illuminated Hero Banner Card
                    let banner_h = 148.0;
                    let (brect, _) = ui.allocate_exact_size(vec2(ui.available_width(), banner_h), Sense::hover());
                    let bp = ui.painter();
                    let cls_col = theme::class_color(&active_combo.class_name);
                    let fac_bg = theme::faction_bg(&active_combo.faction);
                    art::paint_vertical_gradient(bp, brect, fac_bg, Color32::from_rgb(18, 12, 30));
                    art::paint_radial_glow(
                        bp,
                        pos2(brect.left() + 65.0, brect.center().y),
                        110.0,
                        Color32::from_rgba_unmultiplied(cls_col.r(), cls_col.g(), cls_col.b(), 44),
                    );
                    art::paint_ornate_frame(bp, brect, cls_col);

                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(brect.shrink2(vec2(18.0, 14.0))), |ui| {
                        ui.set_clip_rect(brect.shrink(4.0));
                        ui.horizontal(|ui| {
                            let (cr, _) = ui.allocate_exact_size(vec2(58.0, 58.0), Sense::hover());
                            art::paint_faction_crest(ui.painter(), cr.center(), 26.0, &active_combo.faction);
                            ui.add_space(10.0);
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(theme::display_text(
                                        format!("{} {}", active_combo.race_name.to_uppercase(), active_combo.class_name.to_uppercase()),
                                        21.0,
                                        cls_col,
                                    ));
                                    theme::badge(ui, &active_combo.faction, theme::faction_color(&active_combo.faction));
                                    if active_combo.is_new_in_forever {
                                        theme::badge(ui, "NEW IN FOREVER", VIOLET_ACCENT);
                                    }
                                });
                                ui.label(theme::body_text(
                                    format!("Starting Journey: {}", active_combo.starting_zone),
                                    12.0,
                                    GOLD,
                                ));
                                if let Some(ref ci) = active_class {
                                    ui.add_space(5.0);
                                    ui.horizontal_wrapped(|ui| {
                                        if !ci.power_types.is_empty() {
                                            theme::badge(ui, &format!("Power: {}", ci.power_types), GOLD);
                                        }
                                        if !ci.armor_profs.is_empty() {
                                            theme::badge(ui, &format!("Armor: {}", ci.armor_profs), TEXT_SECONDARY);
                                        }
                                        theme::badge(ui, &format!("{} Talents · {} Spells", ci.talent_count, ci.spell_count), VIOLET_ACCENT);
                                    });
                                    if !ci.weapon_profs.is_empty() {
                                        ui.add_space(4.0);
                                        ui.label(theme::body_text(
                                            format!("Weapons: {}", ci.weapon_profs),
                                            11.5,
                                            TEXT_MAIN,
                                        ));
                                    }
                                }
                            });
                        });
                    });

                    ui.add_space(8.0);
                    // Sub-chapter sculpted pill bar
                    ui.horizontal_wrapped(|ui| {
                        for (idx, lbl) in [
                            (0, "Racials & Synergy"),
                            (1, "Class Deep Dive & Dec 18 Hotfixes"),
                            (2, "Live DB2 Class Spells"),
                            (3, "Macros (1-Click Copy)"),
                        ] {
                            if theme::pill_button(ui, lbl, self.sub_tab == idx).clicked() {
                                self.sub_tab = idx;
                            }
                        }
                    });
                    ui.add_space(6.0);

                    ScrollArea::vertical()
                        .id_salt("combo_detail_scroll")
                        .show(ui, |ui| match self.sub_tab {
                            0 => self.show_racials_and_synergy(ui, db, &active_combo, active_race.as_ref()),
                            1 => self.show_deep_dive_and_hotfixes(ui),
                            2 => self.show_class_spells(ui, db, active_combo.class_id),
                            3 => self.show_macros(ui, &active_combo.class_name, &active_combo.race_name),
                            _ => {}
                        });
                },
            );
        });
    }

    fn show_racials_and_synergy(
        &self,
        ui: &mut Ui,
        db: &mut GrimoireDb,
        combo: &crate::models::RaceClassCombo,
        race: Option<&crate::models::RaceInfo>,
    ) {
        if !combo.synergy_summary.is_empty() {
            theme::gilded_card_frame().show(ui, |ui| {
                ui.label(theme::display_text("VERIFIED SYNERGY BRIEF  (BUILD 1.60.1.71542)", 12.5, GOLD_BRIGHT));
                ui.add_space(4.0);
                ui.label(theme::body_text(&combo.synergy_summary, 12.5, TEXT_MAIN));
            });
            ui.add_space(8.0);
        }

        // Prioritize live DB2 spells cleanly in a 2-column card grid
        let live_racials: Vec<&RacialAbility> = self
            .cached_racials
            .iter()
            .filter(|r| r.kind == "live_db2_spell" && !r.name.is_empty())
            .collect();
        let display_list: Vec<&RacialAbility> = if !live_racials.is_empty() {
            live_racials
        } else {
            self.cached_racials.iter().collect()
        };

        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(theme::display_text(
                    format!("{} RACIAL TRAITS", combo.race_name.to_uppercase()),
                    13.5,
                    GOLD_BRIGHT,
                ));
                theme::badge(ui, "Resolved 1.60.1.71542 Numbers", VERIFIED_GREEN);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::body_text("Hover any trait for full DB2 spell card", 10.5, TEXT_MUTED));
                });
            });
            art::gold_divider(ui);

            ui.columns(2, |cols| {
                for (i, r) in display_list.iter().enumerate() {
                    cols[i % 2].vertical(|ui| {
                        theme::recessed_frame().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                let resp = ui.label(theme::semi_text(&r.name, 13.5, GOLD_BRIGHT));
                                resp.on_hover_ui(|ui| tooltips::render_racial_tooltip(ui, r));
                                if let Some(cd) = r.cooldown_sec {
                                    theme::badge(ui, &format!("{cd:.0}s CD"), WARN_AMBER);
                                } else {
                                    theme::badge(ui, "Passive", VIOLET_ACCENT);
                                }
                                if let Some(sid) = r.spell_id {
                                    ui.label(theme::mono_text(format!("#{sid}"), 10.0, TEXT_MUTED));
                                }
                            });
                            ui.add_space(3.0);
                            if !r.description.is_empty() {
                                ui.label(theme::body_text(&r.description, 12.0, TEXT_MAIN));
                            }
                        });
                        ui.add_space(6.0);
                    });
                }
            });
        });

        if combo.race_id == 95 || combo.race_id == 96 || combo.race_id == 7 || combo.race_id == 8 {
            ui.add_space(8.0);
            if let Some(disc) = db.kv_doc("racial_discrepancies").cloned() {
                theme::card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        theme::badge(ui, "LIVE AUDIT", WARN_AMBER);
                        ui.label(theme::display_text("STALE BLOG VS LIVE 1.60.1.71542 DB2 NOTES", 12.0, WARN_AMBER));
                    });
                    ui.add_space(4.0);
                    if let Some(arr) = disc.get("discrepancies").and_then(|x| x.as_array()) {
                        for item in arr {
                            let subj = item.get("subject").and_then(|x| x.as_str()).unwrap_or("");
                            let det = item.get("detail").and_then(|x| x.as_str()).unwrap_or("");
                            ui.label(theme::semi_text(subj, 12.0, GOLD));
                            ui.label(theme::body_text(det, 11.5, TEXT_SECONDARY));
                            ui.add_space(4.0);
                        }
                    }
                });
            }
        }

        if let Some(r) = race {
            if !r.lore_desc.is_empty() {
                ui.add_space(8.0);
                theme::recessed_frame().show(ui, |ui| {
                    ui.label(theme::display_text(format!("LORE — {}", r.lore_name.to_uppercase()), 12.0, GOLD));
                    ui.add_space(3.0);
                    ui.label(theme::body_text(&r.lore_desc, 11.5, TEXT_SECONDARY));
                });
            }
        }
    }

    fn show_deep_dive_and_hotfixes(&self, ui: &mut Ui) {
        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(theme::display_text("POST-LAUNCH CLASS TUNING & HOTFIXES", 13.5, GOLD_BRIGHT));
                theme::badge(ui, &format!("{} Verified Entries through Dec 18", self.cached_hotfixes.len()), WARN_AMBER);
            });
            art::gold_divider(ui);
            for (idx, hf) in self.cached_hotfixes.iter().enumerate() {
                egui::CollapsingHeader::new(theme::semi_text(
                    format!("{}   —   {}", hf.date_label, hf.topic_title),
                    12.5,
                    GOLD,
                ))
                .id_salt(format!("chf_{idx}"))
                .default_open(idx == 0)
                .show(ui, |ui| {
                    theme::recessed_frame().show(ui, |ui| {
                        ui.label(theme::body_text(&hf.verbatim_text, 12.0, TEXT_MAIN));
                    });
                });
            }
        });

        ui.add_space(10.0);
        theme::card_frame().show(ui, |ui| {
            let (title, url, body) = &self.cached_deep_dive;
            ui.label(theme::display_text(title.to_uppercase(), 14.0, VIOLET_ACCENT));
            if !url.is_empty() {
                ui.label(theme::mono_text(format!("Official Blizzard Source: {url}"), 10.0, TEXT_MUTED));
            }
            art::gold_divider(ui);
            ui.label(theme::body_text(body, 12.2, TEXT_MAIN));
        });
    }

    fn show_class_spells(&mut self, ui: &mut Ui, db: &GrimoireDb, class_id: i32) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text("Filter Spells:", 12.0, GOLD));
                ui.add(egui::TextEdit::singleline(&mut self.spell_filter).hint_text("Spell name or effect..."));
                ui.label(theme::semi_text("Max Level:", 12.0, GOLD));
                ui.add(egui::Slider::new(&mut self.spell_max_level, 1..=60));
            });
            let key = (class_id, self.spell_filter.clone(), self.spell_max_level);
            if self.cached_spells_key != key {
                self.cached_spells = db.class_spells(class_id, &self.spell_filter, self.spell_max_level);
                self.cached_spells_key = key;
            }
            ui.label(theme::body_text(
                format!("Showing {} resolved 1.60.1.71542 DB2 class spells (hover any spell for WoW tooltip)", self.cached_spells.len()),
                11.0,
                TEXT_MUTED,
            ));
            art::gold_divider(ui);

            for sp in &self.cached_spells {
                theme::recessed_frame().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, &format!("Lv {:2}", sp.learn_level), GOLD);
                        let title = if sp.subtext.is_empty() {
                            sp.name.clone()
                        } else {
                            format!("{} ({})", sp.name, sp.subtext)
                        };
                        let resp = ui.label(theme::semi_text(title, 13.0, GOLD_BRIGHT));
                        resp.on_hover_ui(|ui| tooltips::render_class_spell_tooltip(ui, sp));
                        if sp.cooldown_ms > 0 {
                            theme::badge(ui, &format!("{:.0}s CD", sp.cooldown_ms as f64 / 1000.0), WARN_AMBER);
                        }
                        ui.label(theme::mono_text(format!("#{}", sp.spell_id), 10.0, TEXT_MUTED));
                    });
                    if !sp.description.is_empty() {
                        ui.label(theme::body_text(&sp.description, 11.8, TEXT_MAIN));
                    }
                });
                ui.add_space(4.0);
            }
        });
    }

    fn show_macros(&mut self, ui: &mut Ui, class_name: &str, race_name: &str) {
        if let Some(ref toast) = self.copied_toast {
            theme::gilded_card_frame().show(ui, |ui| {
                ui.label(theme::semi_text(format!("Copied to clipboard: {toast}"), 12.5, VERIFIED_GREEN));
            });
            ui.add_space(6.0);
        }
        for (title, body) in curated_macros(class_name, race_name) {
            theme::card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(theme::semi_text(&title, 13.5, GOLD_BRIGHT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::pill_button(ui, "Copy Macro", false).clicked() {
                            ui.ctx().copy_text(body.clone());
                            self.copied_toast = Some(title.clone());
                        }
                    });
                });
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(theme::BG_INPUT)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 42, 82)))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        for line in body.lines() {
                            let col = if line.starts_with("#showtooltip") {
                                VIOLET_ACCENT
                            } else if line.starts_with("/stopcasting") || line.starts_with("/cancelaura") {
                                WARN_AMBER
                            } else {
                                VERIFIED_GREEN
                            };
                            ui.label(theme::mono_text(line, 11.8, col));
                        }
                    });
            });
            ui.add_space(6.0);
        }
    }
}

fn curated_macros(class_name: &str, race_name: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    match class_name {
        "Priest" => {
            out.push(("Stopcasting Silence (Instant Interrupt)".into(), "#showtooltip Silence\n/stopcasting\n/cast Silence".into()));
            out.push(("Stopcasting Psychic Scream".into(), "#showtooltip Psychic Scream\n/stopcasting\n/cast Psychic Scream".into()));
            out.push(("Mouseover Power Word: Shield (Self Fallback)".into(), "#showtooltip Power Word: Shield\n/cast [@mouseover,help,nodead][help,nodead][@player] Power Word: Shield".into()));
            out.push(("Dual Spec Mouseover Penance (+100% Buffed Dec 15)".into(), "#showtooltip Penance\n/cast [@mouseover,help,nodead][@mouseover,harm,nodead][] Penance".into()));
            out.push(("Smart Mouseover Dispel Magic (Ally or Enemy)".into(), "#showtooltip Dispel Magic\n/cast [@mouseover,exists,nodead][] Dispel Magic".into()));
            out.push(("Shadow Word: Death Execute (Stopcasting)".into(), "#showtooltip Shadow Word: Death\n/stopcasting\n/cast Shadow Word: Death".into()));
        }
        "Hunter" => {
            out.push(("Smart Pet Attack + Hunter's Mark".into(), "#showtooltip Hunter's Mark\n/cast Hunter's Mark\n/petattack".into()));
            out.push(("Instant Feign Death + Freezing Trap".into(), "#showtooltip Freezing Trap\n/stopcasting\n/petpassive\n/cast [combat] Feign Death\n/cast Freezing Trap".into()));
            out.push(("Start Auto Shot Lock".into(), "#showtooltip Auto Shot\n/cast !Auto Shot".into()));
            out.push(("Mend Pet / Revive Pet Combo".into(), "#showtooltip Mend Pet\n/cast [@pet,dead] Revive Pet; Mend Pet".into()));
        }
        "Warrior" => {
            out.push(("Charge + Start Attack".into(), "#showtooltip Charge\n/dismount\n/cast Battle Stance\n/cast Charge\n/startattack".into()));
            out.push(("Mortal Strike (150% Wpn Dmg Dec 15) + Start Attack".into(), "#showtooltip Mortal Strike\n/startattack\n/cast Mortal Strike".into()));
            out.push(("Spearing Strike (+15 Rage Gen Dec 15)".into(), "#showtooltip Spearing Strike\n/startattack\n/cast Spearing Strike".into()));
            out.push(("Emergency Shield Wall".into(), "#showtooltip Shield Wall\n/cast Defensive Stance\n/cast Shield Wall".into()));
        }
        "Paladin" => {
            out.push(("Mouseover Holy Shock (+100% Buffed Dec 15)".into(), "#showtooltip Holy Shock\n/cast [@mouseover,help,nodead][@mouseover,harm,nodead][@player] Holy Shock".into()));
            out.push(("Mouseover Cleanse (Self Fallback)".into(), "#showtooltip Cleanse\n/cast [@mouseover,help,nodead][help,nodead][@player] Cleanse".into()));
            out.push(("Divine Shield Toggle".into(), "#showtooltip Divine Shield\n/stopcasting\n/cancelaura Divine Shield\n/cast Divine Shield".into()));
        }
        "Shaman" => {
            out.push(("Mouseover Riptide (8s CD / +50% Chain Heal Dec 15)".into(), "#showtooltip Riptide\n/cast [@mouseover,help,nodead][help,nodead][@player] Riptide".into()));
            out.push(("Stopcasting Earth Shock Interrupt".into(), "#showtooltip Earth Shock\n/stopcasting\n/cast Earth Shock(Rank 1)".into()));
            out.push(("Mouseover Chain Heal".into(), "#showtooltip Chain Heal\n/cast [@mouseover,help,nodead][help,nodead][@player] Chain Heal".into()));
        }
        "Mage" => {
            out.push(("Stopcasting Counterspell (Arcane Subtlety Fixed Dec 17)".into(), "#showtooltip Counterspell\n/stopcasting\n/cast Counterspell".into()));
            out.push(("Stopcasting Ice Block Toggle".into(), "#showtooltip Ice Block\n/stopcasting\n/cancelaura Ice Block\n/cast Ice Block".into()));
            out.push(("Mouseover Remove Lesser Curse".into(), "#showtooltip Remove Lesser Curse\n/cast [@mouseover,help,nodead][@player] Remove Lesser Curse".into()));
        }
        "Warlock" => {
            out.push(("Pet Attack + Corruption Opener".into(), "#showtooltip Corruption\n/petattack\n/cast Corruption".into()));
            out.push(("Mouseover Fear".into(), "#showtooltip Fear\n/cast [@mouseover,harm,nodead][] Fear".into()));
            out.push(("Health Funnel / Drain Life Sustain".into(), "#showtooltip Health Funnel\n/cast [mod:shift] Health Funnel; Drain Life".into()));
        }
        "Rogue" => {
            out.push(("Sap Nearest Stealth Target".into(), "#showtooltip Sap\n/cleartarget\n/targetenemyplayer\n/cast Sap".into()));
            out.push(("Stopcasting Kick Interrupt".into(), "#showtooltip Kick\n/stopcasting\n/cast Kick".into()));
            out.push(("Sinister Strike + Start Attack".into(), "#showtooltip Sinister Strike\n/startattack\n/cast Sinister Strike".into()));
        }
        "Druid" => {
            out.push(("Powershift Cat Form (Break Roots)".into(), "#showtooltip Cat Form\n/cancelform\n/cast Cat Form".into()));
            out.push(("Bear Form + Feral Charge".into(), "#showtooltip Feral Charge\n/cast [noform:1] Dire Bear Form\n/cast Feral Charge".into()));
            out.push(("Mouseover Rejuvenation".into(), "#showtooltip Rejuvenation\n/cast [@mouseover,help,nodead][help,nodead][@player] Rejuvenation".into()));
        }
        _ => {}
    }
    if race_name.contains("Skyborne") {
        out.push(("Skyborne Glide — Walk on Air (10s Glide · 90s CD)".into(), "#showtooltip Walk on Air\n/cast Walk on Air".into()));
        if race_name.contains("High Order") {
            out.push(("High Order Skyborne — Read Leyline (+50% / +100% Regen)".into(), "#showtooltip Read Leyline\n/cast Read Leyline".into()));
        } else {
            out.push(("Windshaper Skyborne — Skysight (+15% / +30% Speed)".into(), "#showtooltip Skysight\n/cast Skysight".into()));
        }
    } else if race_name == "Undead" {
        out.push(("Will of the Forsaken (PvP Fear/Charm Break)".into(), "#showtooltip Will of the Forsaken\n/stopcasting\n/cast Will of the Forsaken".into()));
    } else if race_name == "Dwarf" {
        out.push(("Stoneform (Bleed/Poison/Disease Cleanse)".into(), "#showtooltip Stoneform\n/cast Stoneform".into()));
    }
    out
}
