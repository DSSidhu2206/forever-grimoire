use crate::db::GrimoireDb;
use crate::models::{ClassHotfixItem, ClassSpell, RacialAbility};
use crate::state::UserState;
use crate::theme::{self, GOLD, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::tooltips;
use egui::{RichText, ScrollArea, Ui};

pub struct CharacterViewState {
    pub faction_filter: String,
    pub only_new_forever: bool,
    pub combo_search: String,
    pub sub_tab: usize, // 0=Overview/Racials, 1=Deep Dive & Hotfixes, 2=Class Spells, 3=Macros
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
            ui.label("No race-class combinations found in database.");
            return;
        };

        let active_class = db
            .classes
            .iter()
            .find(|c| c.id == active_combo.class_id)
            .cloned();
        let active_race = db
            .races
            .iter()
            .find(|r| r.id == active_combo.race_id)
            .cloned();

        // Lazy-refresh caches only when race/class/filter changes
        if self.cached_race_id != active_combo.race_id {
            self.cached_racials = db.racials_for_race(active_combo.race_id);
            self.cached_race_id = active_combo.race_id;
        }
        if self.cached_class_id != active_combo.class_id {
            self.cached_deep_dive = db.class_deep_dive_text(active_combo.class_id);
            self.cached_hotfixes = db.class_hotfixes(active_combo.class_id);
            self.cached_class_id = active_combo.class_id;
        }

        ui.columns(2, |cols| {
            // LEFT COLUMN: All 56 Race x Class Combination Selector (28 Alliance + 28 Horde)
            cols[0].vertical(|ui| {
                theme::card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("ALL 56 RACE × CLASS COMBINATIONS")
                                .strong()
                                .size(13.0)
                                .color(GOLD),
                        );
                        theme::badge(ui, "28 Alliance · 28 Horde", VERIFIED_GREEN);
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for fac in ["All", "Alliance", "Horde"] {
                            let selected = self.faction_filter == fac;
                            if ui.selectable_label(selected, fac).clicked() {
                                self.faction_filter = fac.to_string();
                            }
                        }
                        ui.checkbox(&mut self.only_new_forever, "New in Forever (16)");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Filter:");
                        ui.text_edit_singleline(&mut self.combo_search);
                    });
                    ui.separator();

                    let q = self.combo_search.trim().to_lowercase();
                    ScrollArea::vertical()
                        .id_salt("combo_list_scroll")
                        .max_height(ui.available_height() - 8.0)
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
                                let label_txt = format!(
                                    "[{}] {} {}{}",
                                    if combo.faction == "Alliance" { "A" } else { "H" },
                                    combo.race_name,
                                    combo.class_name,
                                    if combo.is_new_in_forever { " ★" } else { "" }
                                );
                                let resp = ui.selectable_label(
                                    is_sel,
                                    RichText::new(label_txt)
                                        .color(if is_sel {
                                            GOLD
                                        } else {
                                            theme::class_color(&combo.class_name)
                                        })
                                        .strong(),
                                );
                                if resp.clicked() {
                                    user.selected_combo_id = combo.combo_id.clone();
                                    user.save();
                                }
                            }
                        });
                });
            });

            // RIGHT COLUMN: Active Combination Dossier
            cols[1].vertical(|ui| {
                theme::card_frame().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, &active_combo.faction, theme::faction_color(&active_combo.faction));
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                active_combo.race_name, active_combo.class_name
                            ))
                            .strong()
                            .size(18.0)
                            .color(theme::class_color(&active_combo.class_name)),
                        );
                        if active_combo.is_new_in_forever {
                            theme::badge(ui, "NEW IN FOREVER", VIOLET_ACCENT);
                        }
                    });
                    ui.label(
                        RichText::new(format!(
                            "Starting Zone: {}   |   DB2 Race #{} · Class #{}",
                            active_combo.starting_zone, active_combo.race_id, active_combo.class_id
                        ))
                        .size(12.0)
                        .color(TEXT_MUTED),
                    );
                    if let Some(ref ci) = active_class {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "Power: {}  |  Armor: {}  |  Talents: {}  |  DB2 Spells: {}",
                                ci.power_types, ci.armor_profs, ci.talent_count, ci.spell_count
                            ))
                            .size(11.5)
                            .color(TEXT_MAIN),
                        );
                        ui.label(
                            RichText::new(format!("Weapons: {}", ci.weapon_profs))
                                .size(11.5)
                                .color(GOLD),
                        );
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for (idx, lbl) in [
                            (0, "Racials & Synergy"),
                            (1, "Deep Dive & Dec 18 Hotfixes"),
                            (2, "Class Spells (DB2)"),
                            (3, "Macros (1-Click Copy)"),
                        ] {
                            if ui.selectable_label(self.sub_tab == idx, lbl).clicked() {
                                self.sub_tab = idx;
                            }
                        }
                    });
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
            });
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
            theme::card_frame().show(ui, |ui| {
                ui.label(RichText::new("Verified Synergy Notes (1.60.1.71542)").strong().color(GOLD));
                ui.label(RichText::new(&combo.synergy_summary).color(TEXT_MAIN));
            });
            ui.add_space(6.0);
        }

        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} Racials — Live 1.60.1.71542 DB2",
                        combo.race_name
                    ))
                    .strong()
                    .color(GOLD),
                );
                theme::badge(ui, "Hover for Spell Details", VIOLET_ACCENT);
            });
            ui.add_space(4.0);
            for r in &self.cached_racials {
                ui.horizontal_wrapped(|ui| {
                    let tag = if r.kind == "live_db2_spell" {
                        "LIVE SPELL"
                    } else {
                        "UI CARD"
                    };
                    let col = if r.kind == "live_db2_spell" {
                        VERIFIED_GREEN
                    } else {
                        TEXT_MUTED
                    };
                    theme::badge(ui, tag, col);
                    let resp = ui.label(RichText::new(&r.name).strong().color(GOLD));
                    resp.on_hover_ui(|ui| tooltips::render_racial_tooltip(ui, r));
                    if let Some(sid) = r.spell_id {
                        ui.label(RichText::new(format!("#{sid}")).size(10.5).color(TEXT_MUTED));
                    }
                });
                if !r.description.is_empty() {
                    ui.label(RichText::new(&r.description).size(12.0).color(TEXT_MAIN));
                }
                ui.add_space(4.0);
            }
        });

        if combo.race_id == 95 || combo.race_id == 96 || combo.race_id == 7 || combo.race_id == 8 {
            ui.add_space(6.0);
            if let Some(disc) = db.kv_doc("racial_discrepancies").cloned() {
                theme::card_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new("Stale Blog vs Live 1.60.1.71542 DB2 Audit Warnings")
                            .strong()
                            .color(WARN_AMBER),
                    );
                    if let Some(arr) = disc.get("discrepancies").and_then(|x| x.as_array()) {
                        for item in arr {
                            let subj = item.get("subject").and_then(|x| x.as_str()).unwrap_or("");
                            let det = item.get("detail").and_then(|x| x.as_str()).unwrap_or("");
                            ui.label(RichText::new(format!("• {}: {}", subj, det)).size(11.5).color(TEXT_MAIN));
                        }
                    }
                });
            }
        }

        if let Some(r) = race {
            if !r.lore_desc.is_empty() {
                ui.add_space(6.0);
                theme::card_frame().show(ui, |ui| {
                    ui.label(RichText::new(format!("Lore — {}", r.lore_name)).strong().color(GOLD));
                    ui.label(RichText::new(&r.lore_desc).size(11.5).color(TEXT_MUTED));
                });
            }
        }
    }

    fn show_deep_dive_and_hotfixes(&self, ui: &mut Ui) {
        theme::card_frame().show(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "Post-Launch Hotfixes & Class Tuning Through Dec 18, 2026 ({} entries)",
                    self.cached_hotfixes.len()
                ))
                .strong()
                .color(WARN_AMBER),
            );
            ui.add_space(4.0);
            for hf in &self.cached_hotfixes {
                egui::CollapsingHeader::new(
                    RichText::new(format!("{} — {}", hf.date_label, hf.topic_title))
                        .strong()
                        .color(GOLD),
                )
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(RichText::new(&hf.verbatim_text).size(12.0).color(TEXT_MAIN));
                });
            }
        });

        ui.add_space(8.0);
        theme::card_frame().show(ui, |ui| {
            let (title, url, body) = &self.cached_deep_dive;
            ui.label(RichText::new(title).strong().size(14.0).color(VIOLET_ACCENT));
            if !url.is_empty() {
                ui.label(RichText::new(format!("Source: {url}")).size(10.5).color(TEXT_MUTED));
            }
            ui.separator();
            ui.label(RichText::new(body).size(12.0).color(TEXT_MAIN));
        });
    }

    fn show_class_spells(&mut self, ui: &mut Ui, db: &GrimoireDb, class_id: i32) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Search spell:");
                ui.text_edit_singleline(&mut self.spell_filter);
                ui.label("Max Lv:");
                ui.add(egui::Slider::new(&mut self.spell_max_level, 1..=60));
            });
            let key = (class_id, self.spell_filter.clone(), self.spell_max_level);
            if self.cached_spells_key != key {
                self.cached_spells = db.class_spells(class_id, &self.spell_filter, self.spell_max_level);
                self.cached_spells_key = key;
            }
            ui.label(
                RichText::new(format!(
                    "Showing {} live 1.60.1.71542 DB2 class spells (hover any row for full tooltip)",
                    self.cached_spells.len()
                ))
                .size(11.0)
                .color(TEXT_MUTED),
            );
            ui.separator();
            for sp in &self.cached_spells {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("Lv {:2}", sp.learn_level)).size(11.0).color(GOLD));
                    let title = if sp.subtext.is_empty() {
                        sp.name.clone()
                    } else {
                        format!("{} ({})", sp.name, sp.subtext)
                    };
                    let resp = ui.label(RichText::new(title).strong().color(VIOLET_ACCENT));
                    resp.on_hover_ui(|ui| tooltips::render_class_spell_tooltip(ui, sp));
                    if sp.cooldown_ms > 0 {
                        ui.label(
                            RichText::new(format!("[{:.0}s CD]", sp.cooldown_ms as f64 / 1000.0))
                                .size(10.5)
                                .color(WARN_AMBER),
                        );
                    }
                });
                if !sp.description.is_empty() {
                    ui.label(RichText::new(&sp.description).size(11.5).color(TEXT_MAIN));
                }
                ui.add_space(3.0);
            }
        });
    }

    fn show_macros(&mut self, ui: &mut Ui, class_name: &str, race_name: &str) {
        if let Some(ref toast) = self.copied_toast {
            ui.label(RichText::new(format!("Copied: {toast}")).strong().color(VERIFIED_GREEN));
        }
        let macros = curated_macros(class_name, race_name);
        for (title, body) in macros {
            theme::card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&title).strong().color(GOLD));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Copy Macro").clicked() {
                            ui.ctx().copy_text(body.clone());
                            self.copied_toast = Some(title.clone());
                        }
                    });
                });
                ui.monospace(&body);
            });
            ui.add_space(4.0);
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
            out.push(("Dual Spec Mouseover Penance (Buffed 1.60.1)".into(), "#showtooltip Penance\n/cast [@mouseover,help,nodead][@mouseover,harm,nodead][] Penance".into()));
            out.push(("Smart Mouseover Dispel Magic (Ally or Enemy)".into(), "#showtooltip Dispel Magic\n/cast [@mouseover,exists,nodead][] Dispel Magic".into()));
            out.push(("Shadow Word: Death Execute (Stopcasting)".into(), "#showtooltip Shadow Word: Death\n/stopcasting\n/cast Shadow Word: Death".into()));
        }
        "Hunter" => {
            out.push(("Smart Pet Attack + Hunter's Mark".into(), "#showtooltip Hunter's Mark\n/cast Hunter's Mark\n/petattack".into()));
            out.push(("Instant Feign Death + Freezing Trap".into(), "#showtooltip Freezing Trap\n/stopcasting\n/petpassive\n/cast [combat] Feign Death\n/cast Freezing Trap".into()));
            out.push(("Start Auto Shot + Raptor Strike Hybrid".into(), "#showtooltip Auto Shot\n/cast !Auto Shot".into()));
            out.push(("Mend Pet / Revive Pet Combo".into(), "#showtooltip Mend Pet\n/cast [@pet,dead] Revive Pet; Mend Pet".into()));
        }
        "Warrior" => {
            out.push(("Charge + Start Attack".into(), "#showtooltip Charge\n/dismount\n/cast Battle Stance\n/cast Charge\n/startattack".into()));
            out.push(("Mortal Strike (150% Wpn Dmg Dec 15) + Start Attack".into(), "#showtooltip Mortal Strike\n/startattack\n/cast Mortal Strike".into()));
            out.push(("Spearing Strike (+15 Rage Gen Dec 15)".into(), "#showtooltip Spearing Strike\n/startattack\n/cast Spearing Strike".into()));
            out.push(("Emergency Shield Wall Swap".into(), "#showtooltip Shield Wall\n/cast Defensive Stance\n/cast Shield Wall".into()));
        }
        "Paladin" => {
            out.push(("Mouseover Holy Shock (Buffed +100% Dec 15)".into(), "#showtooltip Holy Shock\n/cast [@mouseover,help,nodead][@mouseover,harm,nodead][@player] Holy Shock".into()));
            out.push(("Mouseover Cleanse (Self Fallback)".into(), "#showtooltip Cleanse\n/cast [@mouseover,help,nodead][help,nodead][@player] Cleanse".into()));
            out.push(("Divine Shield CancelAura Toggle".into(), "#showtooltip Divine Shield\n/stopcasting\n/cancelaura Divine Shield\n/cast Divine Shield".into()));
        }
        "Shaman" => {
            out.push(("Mouseover Riptide (8s CD / +50% Chain Heal Dec 15)".into(), "#showtooltip Riptide\n/cast [@mouseover,help,nodead][help,nodead][@player] Riptide".into()));
            out.push(("Stopcasting Earth Shock Interrupt".into(), "#showtooltip Earth Shock\n/stopcasting\n/cast Earth Shock(Rank 1)".into()));
            out.push(("Mouseover Chain Heal".into(), "#showtooltip Chain Heal\n/cast [@mouseover,help,nodead][help,nodead][@player] Chain Heal".into()));
        }
        "Mage" => {
            out.push(("Stopcasting Counterspell (Arcane Subtlety Fixed Dec 17)".into(), "#showtooltip Counterspell\n/stopcasting\n/cast Counterspell".into()));
            out.push(("Stopcasting Ice Block / CancelAura".into(), "#showtooltip Ice Block\n/stopcasting\n/cancelaura Ice Block\n/cast Ice Block".into()));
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

    // Add racial-specific macro when applicable
    if race_name.contains("Skyborne") {
        out.push(("Skyborne Glide — Walk on Air (90s CD)".into(), "#showtooltip Walk on Air\n/cast Walk on Air".into()));
        if race_name.contains("High Order") {
            out.push(("High Order Skyborne — Read Leyline (+50%/+100% Regen)".into(), "#showtooltip Read Leyline\n/cast Read Leyline".into()));
        } else {
            out.push(("Windshaper Skyborne — Skysight (+15%/+30% Speed)".into(), "#showtooltip Skysight\n/cast Skysight".into()));
        }
    } else if race_name == "Undead" {
        out.push(("Will of the Forsaken (PvP Fear/Charm Break)".into(), "#showtooltip Will of the Forsaken\n/stopcasting\n/cast Will of the Forsaken".into()));
    } else if race_name == "Dwarf" {
        out.push(("Stoneform (Bleed/Poison/Disease Cleanse)".into(), "#showtooltip Stoneform\n/cast Stoneform".into()));
    }
    out
}
