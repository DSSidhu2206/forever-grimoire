use crate::db::GrimoireDb;
use crate::models::{HunterPet, LegacyPerk, ProfessionSummary, RecipeSummary};
use crate::theme::{
    self, BORDER_GOLD, GOLD, GOLD_BRIGHT, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT,
};
use crate::ui::art;
use crate::ui::leveling::render_readable_json;
use egui::{Color32, CornerRadius, ScrollArea, Stroke, Ui};

pub struct SystemsViewState {
    pub sub_tab: usize, // 0=Forever Core Systems, 1=Legacy Perks & PTR Rewards, 2=Professions & 2,701 Recipes, 3=537 Hunter Pets
    // Legacy state
    legacy_filter: String,
    legacy_cache_key: String,
    legacy_rows: Vec<LegacyPerk>,
    // Professions & Recipes state
    profs: Vec<ProfessionSummary>,
    selected_prof_id: Option<i32>,
    recipe_query: String,
    recipe_cache_key: (Option<i32>, String),
    recipe_rows: Vec<RecipeSummary>,
    // Hunter Pets state
    pub pet_query: String,
    pet_cache_key: String,
    pet_rows: Vec<HunterPet>,
}

impl Default for SystemsViewState {
    fn default() -> Self {
        Self {
            sub_tab: 0,
            legacy_filter: "All".into(),
            legacy_cache_key: "__init__".into(),
            legacy_rows: vec![],
            profs: vec![],
            selected_prof_id: None,
            recipe_query: String::new(),
            recipe_cache_key: (None, "__init__".into()),
            recipe_rows: vec![],
            pet_query: String::new(),
            pet_cache_key: "__init__".into(),
            pet_rows: vec![],
        }
    }
}

impl SystemsViewState {
    pub fn show(&mut self, ui: &mut Ui, db: &mut GrimoireDb) {
        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::display_text(
                    "FOREVER SYSTEMS, LEGACY, PROFESSIONS & PETS",
                    16.0,
                    GOLD_BRIGHT,
                ));
                ui.add_space(10.0);
                for (idx, lbl) in [
                    (0, "Forever Systems & Economy"),
                    (1, "Legacy Perks & PTR Rewards (57)"),
                    (2, "27 Professions & 2,701 Recipes"),
                    (3, "537 Hunter Pets (FTS5)"),
                ] {
                    if theme::pill_button(ui, lbl, self.sub_tab == idx).clicked() {
                        self.sub_tab = idx;
                    }
                }
            });
        });

        ui.add_space(8.0);
        match self.sub_tab {
            0 => self.show_core_systems(ui, db),
            1 => self.show_legacy(ui, db),
            2 => self.show_professions(ui, db),
            3 => self.show_hunter_pets(ui, db),
            _ => {}
        }
    }

    fn show_core_systems(&self, ui: &mut Ui, db: &mut GrimoireDb) {
        let sys_doc = db.kv_doc("systems_forever").cloned();
        let ah_doc = db.kv_doc("wowgg_ah_overview").cloned();
        ScrollArea::vertical().id_salt("systems_core_scroll").show(ui, |ui| {
            if let Some(ref doc) = sys_doc {
                if let Some(map) = doc.as_object() {
                    for (k, v) in map {
                        theme::gilded_card_frame().show(ui, |ui| {
                            egui::CollapsingHeader::new(theme::display_text(
                                k.replace('_', " ").to_uppercase(),
                                13.5,
                                GOLD_BRIGHT,
                            ))
                            .default_open(
                                k.contains("scaling")
                                    || k.contains("camping")
                                    || k.contains("dual"),
                            )
                            .show(ui, |ui| {
                                ui.add_space(4.0);
                                render_readable_json(ui, v, 0);
                            });
                        });
                        ui.add_space(6.0);
                    }
                }
            }
            if let Some(ref ah) = ah_doc {
                theme::gilded_card_frame().show(ui, |ui| {
                    let url = ah
                        .get("canonical_url")
                        .and_then(|x| x.as_str())
                        .unwrap_or("https://wow.gg/auction-house/forever");
                    let upd = ah.get("updated_at").and_then(|x| x.as_str()).unwrap_or("");
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, "WOW.GG LIVE AH", VIOLET_ACCENT);
                        ui.label(theme::display_text(
                            format!("AUCTION HOUSE SNAPSHOT (UPDATED {upd})"),
                            13.5,
                            GOLD_BRIGHT,
                        ));
                    });
                    ui.hyperlink_to(url, url);
                    art::gold_divider(ui);
                    render_readable_json(ui, ah, 0);
                });
            }
        });
    }

    fn show_legacy(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text("Source:", 12.0, GOLD));
                for (src, lbl) in [
                    ("All", "All (57)"),
                    ("metaforge", "MetaForge Perks (26)"),
                    ("db2_1.60.1.71542", "Live DB2 TraitNodes (27)"),
                    ("ptr_1.60.2.71347", "PTR 1.60.2 LegacyReward (4)"),
                ] {
                    if theme::pill_button(ui, lbl, self.legacy_filter == src).clicked() {
                        self.legacy_filter = src.to_string();
                    }
                }
            });
        });

        if self.legacy_cache_key != self.legacy_filter {
            self.legacy_rows = db.legacy_perks(&self.legacy_filter);
            self.legacy_cache_key = self.legacy_filter.clone();
        }

        ui.add_space(8.0);
        ScrollArea::vertical().id_salt("legacy_scroll").show(ui, |ui| {
            for pair in self.legacy_rows.chunks(2) {
                ui.columns(2, |cols| {
                    for (ci, lp) in pair.iter().enumerate() {
                        let is_ptr = lp.source.contains("ptr");
                        let border = if is_ptr { VIOLET_ACCENT } else { BORDER_GOLD };
                        let fill = if is_ptr {
                            Color32::from_rgb(30, 18, 52)
                        } else {
                            theme::BG_CARD
                        };
                        egui::Frame::new()
                            .fill(fill)
                            .stroke(Stroke::new(1.0_f32, border))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::same(12))
                            .show(&mut cols[ci], |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    theme::badge(
                                        ui,
                                        &lp.tree_name,
                                        if is_ptr { VIOLET_ACCENT } else { VERIFIED_GREEN },
                                    );
                                    ui.label(theme::semi_text(&lp.name, 13.0, GOLD_BRIGHT));
                                });
                                ui.label(theme::mono_text(&lp.source, 10.0, TEXT_MUTED));
                                if !lp.description.is_empty() {
                                    ui.add_space(3.0);
                                    ui.label(theme::body_text(&lp.description, 11.5, TEXT_MAIN));
                                }
                            });
                    }
                });
                ui.add_space(6.0);
            }
        });
    }

    fn show_professions(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        if self.profs.is_empty() {
            self.profs = db.professions();
        }
        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text("FTS5 Recipe Search:", 12.0, GOLD));
                ui.add(
                    egui::TextEdit::singleline(&mut self.recipe_query)
                        .desired_width(280.0)
                        .hint_text("e.g. Flask, Pamplona, Shadoweave, Lotus..."),
                );
                if theme::pill_button(ui, "All Professions", self.selected_prof_id.is_none()).clicked() {
                    self.selected_prof_id = None;
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for p in &self.profs {
                    if p.ability_count == 0 {
                        continue;
                    }
                    let lbl = format!("{} ({})", p.name, p.ability_count);
                    if theme::pill_button(ui, &lbl, self.selected_prof_id == Some(p.skill_line_id)).clicked() {
                        self.selected_prof_id = Some(p.skill_line_id);
                    }
                }
            });
            ui.add_space(6.0);
            theme::recessed_frame().show(ui, |ui| {
                ui.label(theme::body_text(
                    "Dec 17 Hotfix Live: Herbalism yield +100%, 1–3% bonus Black Lotus on high-level herbs (incl. Demonsage & Marefoil), 8 Forever Cooking recipes no longer BoP. PTR 1.60.2 adds SkillLine 3032 Freelance Crafting.",
                    11.5,
                    VERIFIED_GREEN,
                ));
            });
        });

        let key = (self.selected_prof_id, self.recipe_query.clone());
        if self.recipe_cache_key != key {
            self.recipe_rows = db.search_recipes(self.selected_prof_id, &self.recipe_query, 300);
            self.recipe_cache_key = key;
        }
        ui.add_space(8.0);
        theme::card_frame().show(ui, |ui| {
            ui.label(theme::body_text(
                format!("Showing {} matching recipes (instant FTS5)", self.recipe_rows.len()),
                11.0,
                TEXT_MUTED,
            ));
            ui.add_space(4.0);
            ScrollArea::vertical().id_salt("recipes_scroll").show(ui, |ui| {
                egui::Grid::new("recipes_grid")
                    .striped(true)
                    .spacing([18.0, 6.0])
                    .min_col_width(80.0)
                    .show(ui, |ui| {
                        ui.label(theme::semi_text("RECIPE / SPELL", 11.0, GOLD));
                        ui.label(theme::semi_text("PROFESSION", 11.0, GOLD));
                        ui.label(theme::semi_text("MIN SKILL", 11.0, GOLD));
                        ui.label(theme::semi_text("SPELL ID", 11.0, GOLD));
                        ui.end_row();
                        for r in &self.recipe_rows {
                            ui.label(theme::semi_text(&r.spell_name, 12.0, TEXT_MAIN));
                            theme::badge(ui, &r.skill_name, VIOLET_ACCENT);
                            ui.label(theme::mono_text(r.min_skill.to_string(), 11.5, VERIFIED_GREEN));
                            ui.label(theme::mono_text(format!("#{}", r.spell_id), 11.0, TEXT_MUTED));
                            ui.end_row();
                        }
                    });
            });
        });
    }

    fn show_hunter_pets(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text(
                    "Search 537 Tameable Hunter Pets (Name or Zone):",
                    12.5,
                    GOLD,
                ));
                ui.add(
                    egui::TextEdit::singleline(&mut self.pet_query)
                        .desired_width(340.0)
                        .hint_text("e.g. Broken Tooth, Lupos, Wind Serpent, Mulgore, Hyjal..."),
                );
            });
        });
        if self.pet_cache_key != self.pet_query {
            self.pet_rows = db.search_hunter_pets(&self.pet_query, 300);
            self.pet_cache_key = self.pet_query.clone();
        }
        ui.add_space(8.0);
        theme::card_frame().show(ui, |ui| {
            ui.label(theme::body_text(
                format!("Showing {} tameable beasts", self.pet_rows.len()),
                11.0,
                TEXT_MUTED,
            ));
            ui.add_space(4.0);
            ScrollArea::vertical().id_salt("pets_scroll").show(ui, |ui| {
                egui::Grid::new("pets_grid")
                    .striped(true)
                    .spacing([18.0, 6.0])
                    .min_col_width(80.0)
                    .show(ui, |ui| {
                        ui.label(theme::semi_text("PET NAME", 11.0, GOLD));
                        ui.label(theme::semi_text("LEVEL", 11.0, GOLD));
                        ui.label(theme::semi_text("ZONES", 11.0, GOLD));
                        ui.end_row();
                        for p in &self.pet_rows {
                            ui.label(theme::semi_text(&p.name, 12.0, VERIFIED_GREEN));
                            ui.label(theme::mono_text(
                                p.level.map(|l| l.to_string()).unwrap_or_else(|| "—".into()),
                                11.5,
                                GOLD,
                            ));
                            ui.label(theme::body_text(&p.zones, 11.5, TEXT_MAIN));
                            ui.end_row();
                        }
                    });
            });
        });
    }
}
