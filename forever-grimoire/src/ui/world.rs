use crate::db::GrimoireDb;
use crate::models::{DungeonRaidSummary, RaidBossGuideSummary};
use crate::theme::{self, GOLD, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::leveling::render_readable_json;
use egui::{RichText, ScrollArea, Ui};
use serde_json::Value;

pub struct WorldViewState {
    pub category: String, // "phase1_raid", "new_forever_dungeon", "classic_dungeon", "battleground", "regions", "raid_guides"
    cached_cat: String,
    instances: Vec<DungeonRaidSummary>,
    selected_slug: String,
    selected_detail: Option<Value>,
    // Raid boss guides (ForeverChanges 26 pages)
    raid_filter: String,
    boss_guides: Vec<RaidBossGuideSummary>,
    selected_boss_slug: String,
    selected_boss_detail: Option<Value>,
}

impl Default for WorldViewState {
    fn default() -> Self {
        Self {
            category: "phase1_raid".into(),
            cached_cat: String::new(),
            instances: vec![],
            selected_slug: String::new(),
            selected_detail: None,
            raid_filter: "barrow-deeps".into(),
            boss_guides: vec![],
            selected_boss_slug: String::new(),
            selected_boss_detail: None,
        }
    }
}

impl WorldViewState {
    pub fn show(&mut self, ui: &mut Ui, db: &mut GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("WORLD, 9 NEW DUNGEONS & PHASE 1 RAIDS").strong().size(15.0).color(GOLD));
                ui.separator();
                for (cat, lbl) in [
                    ("phase1_raid", "Phase-1 Raids (3)"),
                    ("raid_guides", "Raid Boss Guides & Loot (26)"),
                    ("new_forever_dungeon", "New Forever Dungeons (9)"),
                    ("classic_dungeon", "Classic Dungeons (22)"),
                    ("battleground", "Battlegrounds (9)"),
                    ("regions", "4 New Regions"),
                ] {
                    if ui.selectable_label(self.category == cat, lbl).clicked() {
                        self.category = cat.to_string();
                    }
                }
            });
        });

        ui.add_space(6.0);
        if self.category == "regions" {
            self.show_new_regions(ui, db);
            return;
        }
        if self.category == "raid_guides" {
            self.show_raid_boss_guides(ui, db);
            return;
        }

        if self.cached_cat != self.category {
            self.instances = db.dungeons_and_raids(Some(&self.category));
            self.cached_cat = self.category.clone();
            if let Some(first) = self.instances.first() {
                self.selected_slug = first.slug.clone();
                self.selected_detail = db.dungeon_detail(&first.slug);
            } else {
                self.selected_slug.clear();
                self.selected_detail = None;
            }
        }

        ui.columns(2, |cols| {
            cols[0].vertical(|ui| {
                ScrollArea::vertical().id_salt("world_inst_list").show(ui, |ui| {
                    for inst in &self.instances {
                        let is_sel = inst.slug == self.selected_slug;
                        let lv_str = match (inst.min_level, inst.max_level) {
                            (Some(a), Some(b)) if a > 0 => format!("Lv {a}–{b}"),
                            _ => "Lv 60".into(),
                        };
                        let resp = ui.selectable_label(
                            is_sel,
                            RichText::new(format!(
                                "{}  [{} · {} bosses]",
                                inst.name, lv_str, inst.boss_count
                            ))
                            .strong()
                            .color(if is_sel { GOLD } else { TEXT_MAIN }),
                        );
                        if resp.clicked() {
                            self.selected_slug = inst.slug.clone();
                            self.selected_detail = db.dungeon_detail(&inst.slug);
                        }
                    }
                });
            });

            cols[1].vertical(|ui| {
                ScrollArea::vertical().id_salt("world_inst_detail").show(ui, |ui| {
                    let Some(inst) = self.instances.iter().find(|x| x.slug == self.selected_slug) else {
                        ui.label("Select an instance to inspect.");
                        return;
                    };
                    theme::card_frame().show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&inst.name).strong().size(17.0).color(GOLD));
                            if let Some(mid) = inst.map_id {
                                theme::badge(ui, &format!("Map #{mid}"), VIOLET_ACCENT);
                            }
                            if let Some(lid) = inst.lfg_id {
                                theme::badge(ui, &format!("LFG #{lid}"), VERIFIED_GREEN);
                            }
                        });
                        if !inst.entrance_zone.is_empty() {
                            ui.label(RichText::new(format!("Entrance: {}", inst.entrance_zone)).color(TEXT_MAIN));
                        }
                        if !inst.bosses_csv.is_empty() {
                            ui.add_space(4.0);
                            ui.label(RichText::new(format!("Encounters ({}):", inst.boss_count)).strong().color(WARN_AMBER));
                            ui.label(RichText::new(&inst.bosses_csv).size(12.0).color(TEXT_MAIN));
                        }
                        if let Some(ref det) = self.selected_detail {
                            ui.separator();
                            render_readable_json(ui, det, 0);
                        }
                    });
                });
            });
        });
    }

    fn show_new_regions(&self, ui: &mut Ui, db: &mut GrimoireDb) {
        let Some(doc) = db.kv_doc("new_regions").cloned() else {
            ui.label("New regions document not found.");
            return;
        };
        ScrollArea::vertical().id_salt("regions_scroll").show(ui, |ui| {
            theme::card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new("4 New WoW: Forever Regions (Zephras Isle, Riverglades, Shen'dralas, Mount Hyjal) & Updated Zones")
                        .strong()
                        .size(15.0)
                        .color(GOLD),
                );
                ui.separator();
                render_readable_json(ui, &doc, 0);
            });
        });
    }

    fn show_raid_boss_guides(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        ui.horizontal_wrapped(|ui| {
            for (rslug, lbl) in [
                ("barrow-deeps", "The Barrow Deeps (10m)"),
                ("hyjal-summit", "Hyjal Summit (20m)"),
                ("onyxias-lair", "Onyxia's Lair (40m)"),
            ] {
                if ui.selectable_label(self.raid_filter == rslug, lbl).clicked() {
                    self.raid_filter = rslug.to_string();
                    self.boss_guides = db.raid_boss_guides(Some(rslug));
                    self.selected_boss_slug = self.boss_guides.first().map(|b| b.slug.clone()).unwrap_or_default();
                    self.selected_boss_detail = if !self.selected_boss_slug.is_empty() {
                        db.raid_boss_guide_detail(&self.selected_boss_slug)
                    } else {
                        None
                    };
                }
            }
        });
        if self.boss_guides.is_empty() {
            self.boss_guides = db.raid_boss_guides(Some(&self.raid_filter));
            if let Some(first) = self.boss_guides.first() {
                self.selected_boss_slug = first.slug.clone();
                self.selected_boss_detail = db.raid_boss_guide_detail(&first.slug);
            }
        }
        ui.add_space(6.0);
        ui.columns(2, |cols| {
            cols[0].vertical(|ui| {
                ScrollArea::vertical().id_salt("raid_boss_list").show(ui, |ui| {
                    for bg in &self.boss_guides {
                        let is_sel = bg.slug == self.selected_boss_slug;
                        if ui
                            .selectable_label(is_sel, RichText::new(&bg.title).color(if is_sel { GOLD } else { TEXT_MAIN }))
                            .clicked()
                        {
                            self.selected_boss_slug = bg.slug.clone();
                            self.selected_boss_detail = db.raid_boss_guide_detail(&bg.slug);
                        }
                    }
                });
            });
            cols[1].vertical(|ui| {
                ScrollArea::vertical().id_salt("raid_boss_detail").show(ui, |ui| {
                    let Some(ref det) = self.selected_boss_detail else {
                        ui.label("Select a raid or boss guide.");
                        return;
                    };
                    theme::card_frame().show(ui, |ui| {
                        let title = det.get("title").and_then(|x| x.as_str()).unwrap_or("Raid Boss");
                        ui.label(RichText::new(title).strong().size(15.5).color(GOLD));
                        if let Some(u) = det.get("url").or_else(|| det.get("source_url")).and_then(|x| x.as_str()) {
                            ui.label(RichText::new(format!("Source: {u}")).size(10.5).color(TEXT_MUTED));
                        }
                        ui.separator();
                        render_readable_json(ui, det, 0);
                    });
                });
            });
        });
    }
}
