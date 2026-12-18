use crate::db::GrimoireDb;
use crate::models::{HunterPet, LegacyPerk, ProfessionSummary, RecipeSummary};
use crate::theme::{self, GOLD, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT};
use crate::ui::leveling::render_readable_json;
use egui::{RichText, ScrollArea, Ui};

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
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("FOREVER SYSTEMS, LEGACY, PROFESSIONS & PETS").strong().size(15.0).color(GOLD));
                ui.separator();
                for (idx, lbl) in [
                    (0, "Forever Systems & Economy"),
                    (1, "Legacy Perks & PTR Rewards (57)"),
                    (2, "27 Professions & 2,701 Recipes"),
                    (3, "537 Hunter Pets (FTS5)"),
                ] {
                    if ui.selectable_label(self.sub_tab == idx, lbl).clicked() {
                        self.sub_tab = idx;
                    }
                }
            });
        });

        ui.add_space(6.0);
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
                        theme::card_frame().show(ui, |ui| {
                            egui::CollapsingHeader::new(
                                RichText::new(k.replace('_', " ").to_uppercase())
                                    .strong()
                                    .size(13.5)
                                    .color(GOLD),
                            )
                            .default_open(k.contains("scaling") || k.contains("camping") || k.contains("dual"))
                            .show(ui, |ui| {
                                render_readable_json(ui, v, 0);
                            });
                        });
                        ui.add_space(4.0);
                    }
                }
            }
            if let Some(ref ah) = ah_doc {
                theme::card_frame().show(ui, |ui| {
                    let url = ah.get("canonical_url").and_then(|x| x.as_str()).unwrap_or("https://wow.gg/auction-house/forever");
                    let upd = ah.get("updated_at").and_then(|x| x.as_str()).unwrap_or("");
                    ui.label(RichText::new(format!("Live WoW: Forever Auction House Snapshot (Data: wow.gg · updated {upd})")).strong().color(VIOLET_ACCENT));
                    ui.hyperlink_to(url, url);
                    render_readable_json(ui, ah, 0);
                });
            }
        });
    }

    fn show_legacy(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Source:");
                for (src, lbl) in [
                    ("All", "All (57)"),
                    ("metaforge", "MetaForge Perks (26)"),
                    ("db2_1.60.1.71542", "Live DB2 TraitNodes (27)"),
                    ("ptr_1.60.2.71347", "PTR 1.60.2 LegacyReward (4)"),
                ] {
                    if ui.selectable_label(self.legacy_filter == src, lbl).clicked() {
                        self.legacy_filter = src.to_string();
                    }
                }
            });
        });
        if self.legacy_cache_key != self.legacy_filter {
            self.legacy_rows = db.legacy_perks(&self.legacy_filter);
            self.legacy_cache_key = self.legacy_filter.clone();
        }
        ui.add_space(6.0);
        ScrollArea::vertical().id_salt("legacy_scroll").show(ui, |ui| {
            for lp in &self.legacy_rows {
                theme::card_frame().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(
                            ui,
                            &lp.tree_name,
                            if lp.source.contains("ptr") { VIOLET_ACCENT } else { VERIFIED_GREEN },
                        );
                        ui.label(RichText::new(&lp.name).strong().color(GOLD));
                        ui.label(RichText::new(format!("[{}]", lp.source)).size(10.5).color(TEXT_MUTED));
                    });
                    if !lp.description.is_empty() {
                        ui.label(RichText::new(&lp.description).size(12.0).color(TEXT_MAIN));
                    }
                });
                ui.add_space(3.0);
            }
        });
    }

    fn show_professions(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        if self.profs.is_empty() {
            self.profs = db.professions();
        }
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("FTS5 Recipe Search:");
                ui.add(egui::TextEdit::singleline(&mut self.recipe_query).hint_text("e.g. Flask, Pamplona, Shadoweave, Lotus..."));
                if ui.selectable_label(self.selected_prof_id.is_none(), "All Professions").clicked() {
                    self.selected_prof_id = None;
                }
            });
            ui.horizontal_wrapped(|ui| {
                for p in &self.profs {
                    if p.ability_count == 0 {
                        continue;
                    }
                    let lbl = format!("{} ({})", p.name, p.ability_count);
                    if ui.selectable_label(self.selected_prof_id == Some(p.skill_line_id), lbl).clicked() {
                        self.selected_prof_id = Some(p.skill_line_id);
                    }
                }
            });
            ui.label(
                RichText::new("Dec 17 Hotfix Live: Herbalism yield +100%, 1–3% bonus Black Lotus on high-level herbs (incl. Demonsage & Marefoil), 8 Forever Cooking recipes no longer BoP, PTR 1.60.2 adds SkillLine 3032 Freelance Crafting.")
                    .size(11.0)
                    .color(VERIFIED_GREEN),
            );
        });

        let key = (self.selected_prof_id, self.recipe_query.clone());
        if self.recipe_cache_key != key {
            self.recipe_rows = db.search_recipes(self.selected_prof_id, &self.recipe_query, 300);
            self.recipe_cache_key = key;
        }
        ui.add_space(4.0);
        ScrollArea::vertical().id_salt("recipes_scroll").show(ui, |ui| {
            egui::Grid::new("recipes_grid").striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                ui.label(RichText::new("Recipe / Spell").strong().color(GOLD));
                ui.label(RichText::new("Profession").strong().color(GOLD));
                ui.label(RichText::new("Min Skill").strong().color(GOLD));
                ui.label(RichText::new("Spell ID").strong().color(GOLD));
                ui.end_row();
                for r in &self.recipe_rows {
                    ui.label(RichText::new(&r.spell_name).strong().color(TEXT_MAIN));
                    ui.label(RichText::new(&r.skill_name).size(11.5).color(VIOLET_ACCENT));
                    ui.label(RichText::new(r.min_skill.to_string()).size(11.5).color(VERIFIED_GREEN));
                    ui.label(RichText::new(format!("#{}", r.spell_id)).size(11.0).color(TEXT_MUTED));
                    ui.end_row();
                }
            });
        });
    }

    fn show_hunter_pets(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Search 537 Tameable Hunter Pets (Name or Zone):");
                ui.add(egui::TextEdit::singleline(&mut self.pet_query).hint_text("e.g. Broken Tooth, Lupos, Wind Serpent, Mulgore, Hyjal..."));
            });
        });
        if self.pet_cache_key != self.pet_query {
            self.pet_rows = db.search_hunter_pets(&self.pet_query, 300);
            self.pet_cache_key = self.pet_query.clone();
        }
        ui.add_space(4.0);
        ScrollArea::vertical().id_salt("pets_scroll").show(ui, |ui| {
            egui::Grid::new("pets_grid").striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                ui.label(RichText::new("Pet Name").strong().color(GOLD));
                ui.label(RichText::new("Level").strong().color(GOLD));
                ui.label(RichText::new("Zones").strong().color(GOLD));
                ui.end_row();
                for p in &self.pet_rows {
                    ui.label(RichText::new(&p.name).strong().color(VERIFIED_GREEN));
                    ui.label(
                        RichText::new(p.level.map(|l| l.to_string()).unwrap_or_else(|| "—".into()))
                            .color(GOLD),
                    );
                    ui.label(RichText::new(&p.zones).size(11.5).color(TEXT_MAIN));
                    ui.end_row();
                }
            });
        });
    }
}
