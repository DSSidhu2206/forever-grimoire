use crate::db::GrimoireDb;
use crate::models::{DungeonRaidSummary, RaidBossGuideSummary};
use crate::theme::{
    self, BORDER_GOLD, BORDER_SUBTLE, GOLD, GOLD_BRIGHT, TEXT_MAIN, TEXT_MUTED, TEXT_SECONDARY,
    VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER,
};
use crate::ui::art;
use crate::ui::leveling::render_readable_json;
use egui::{pos2, vec2, Color32, CornerRadius, ScrollArea, Sense, Stroke, Ui};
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
        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::display_text(
                    "WORLD, DUNGEONS & PHASE 1 RAIDS",
                    16.0,
                    GOLD_BRIGHT,
                ));
                ui.add_space(10.0);
                for (cat, lbl) in [
                    ("phase1_raid", "Phase-1 Raids (3)"),
                    ("raid_guides", "Raid Boss Guides (26)"),
                    ("new_forever_dungeon", "New Forever Dungeons (9)"),
                    ("classic_dungeon", "Classic Dungeons (22)"),
                    ("battleground", "Battlegrounds (9)"),
                    ("regions", "4 New Regions"),
                ] {
                    if theme::pill_button(ui, lbl, self.category == cat).clicked() {
                        self.category = cat.to_string();
                    }
                }
            });
        });

        ui.add_space(8.0);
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

        let total_w = ui.available_width();
        let left_w = 330.0_f32.min(total_w * 0.36);
        let right_w = (total_w - left_w - 12.0).max(320.0);
        let avail_h = ui.available_height();

        ui.horizontal_top(|ui| {
            // LEFT: Sculpted Instance Master List
            ui.allocate_ui_with_layout(
                vec2(left_w, avail_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    theme::card_frame().show(ui, |ui| {
                        ui.label(theme::display_text(
                            format!("INSTANCES ({})", self.instances.len()),
                            12.0,
                            GOLD,
                        ));
                        art::gold_divider(ui);
                        ScrollArea::vertical()
                            .id_salt("world_inst_list")
                            .max_height((ui.available_height() - 6.0).max(200.0))
                            .show(ui, |ui| {
                                for inst in &self.instances {
                                    let is_sel = inst.slug == self.selected_slug;
                                    let lv_str = match (inst.min_level, inst.max_level) {
                                        (Some(a), Some(b)) if a > 0 => format!("Lv {a}–{b}"),
                                        _ => "Lv 60".into(),
                                    };
                                    let sub = format!("{}  ·  {} encounters", lv_str, inst.boss_count);
                                    if master_list_card(ui, &inst.name, &sub, is_sel, GOLD_BRIGHT).clicked() {
                                        self.selected_slug = inst.slug.clone();
                                        self.selected_detail = db.dungeon_detail(&inst.slug);
                                    }
                                    ui.add_space(4.0);
                                }
                            });
                    });
                },
            );

            ui.add_space(10.0);

            // RIGHT: Ornate Instance Detail View
            ui.allocate_ui_with_layout(
                vec2(right_w, avail_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ScrollArea::vertical().id_salt("world_inst_detail").show(ui, |ui| {
                        let Some(inst) = self.instances.iter().find(|x| x.slug == self.selected_slug) else {
                            theme::card_frame().show(ui, |ui| {
                                ui.label(theme::body_text("Select an instance to inspect.", 12.5, TEXT_MUTED));
                            });
                            return;
                        };

                        // Ornate Hero Header Banner
                        let (banner_rect, _) = ui.allocate_exact_size(
                            vec2((right_w - 14.0).max(280.0), 106.0),
                            Sense::hover(),
                        );
                        {
                            let p = ui.painter();
                            art::paint_vertical_gradient(
                                p,
                                banner_rect,
                                Color32::from_rgb(34, 21, 58),
                                Color32::from_rgb(16, 11, 28),
                            );
                            art::paint_radial_glow(
                                p,
                                pos2(banner_rect.left() + 120.0, banner_rect.center().y),
                                120.0,
                                Color32::from_rgba_unmultiplied(176, 124, 252, 48),
                            );
                            art::paint_ornate_frame(p, banner_rect, VIOLET_ACCENT);
                        }
                        ui.allocate_new_ui(
                            egui::UiBuilder::new().max_rect(banner_rect.shrink2(vec2(18.0, 12.0))),
                            |ui| {
                                ui.set_clip_rect(banner_rect.shrink(4.0));
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(theme::display_text(&inst.name, 19.0, GOLD_BRIGHT));
                                    if let Some(mid) = inst.map_id {
                                        theme::badge(ui, &format!("Map #{mid}"), VIOLET_ACCENT);
                                    }
                                    if let Some(lid) = inst.lfg_id {
                                        theme::badge(ui, &format!("LFG #{lid}"), VERIFIED_GREEN);
                                    }
                                    theme::badge(ui, &format!("{} Bosses", inst.boss_count), WARN_AMBER);
                                });
                                ui.add_space(4.0);
                                let ent = if inst.entrance_zone.is_empty() {
                                    "Verified Build 1.60.1.71542 Instance Record".to_string()
                                } else {
                                    format!("Entrance: {}", inst.entrance_zone)
                                };
                                ui.label(theme::body_text(ent, 11.5, TEXT_SECONDARY));
                            },
                        );

                        ui.add_space(8.0);

                        theme::gilded_card_frame().show(ui, |ui| {
                            ui.set_width((right_w - 42.0).max(260.0));
                            if !inst.bosses_csv.is_empty() {
                                ui.label(theme::display_text(
                                    format!("ENCOUNTER ROSTER ({})", inst.boss_count),
                                    13.0,
                                    WARN_AMBER,
                                ));
                                ui.add_space(6.0);
                                let sep = if inst.bosses_csv.contains('|') { '|' } else { ',' };
                                let boss_list: Vec<&str> = inst
                                    .bosses_csv
                                    .split(sep)
                                    .map(|s| s.trim())
                                    .filter(|s| !s.is_empty())
                                    .collect();
                                for row in boss_list.chunks(3) {
                                    ui.horizontal(|ui| {
                                        for b in row {
                                            theme::badge(ui, b, GOLD);
                                        }
                                    });
                                    ui.add_space(4.0);
                                }
                                art::gold_divider(ui);
                            }
                            if let Some(ref det) = self.selected_detail {
                                // Filter out redundant raw DB2 arrays already showcased cleanly above
                                if let Some(obj) = det.as_object() {
                                    let filtered: serde_json::Map<String, Value> = obj
                                        .iter()
                                        .filter(|(k, _)| {
                                            !matches!(
                                                k.as_str(),
                                                "bosses_db2"
                                                    | "lfg_dungeon_db2"
                                                    | "map_db2"
                                                    | "entrances"
                                                    | "group_finder_activity"
                                                    | "slug"
                                                    | "map_id"
                                                    | "lfg_id"
                                            )
                                        })
                                        .map(|(k, v)| (k.clone(), v.clone()))
                                        .collect();
                                    render_readable_json(ui, &Value::Object(filtered), 0);
                                } else {
                                    render_readable_json(ui, det, 0);
                                }
                            }
                        });
                    });
                },
            );
        });
    }

    fn show_new_regions(&self, ui: &mut Ui, db: &mut GrimoireDb) {
        let Some(doc) = db.kv_doc("new_regions").cloned() else {
            ui.label(theme::body_text("New regions document not found.", 12.0, TEXT_MUTED));
            return;
        };
        ScrollArea::vertical().id_salt("regions_scroll").show(ui, |ui| {
            theme::gilded_card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(theme::display_text(
                        "4 NEW WORLD OF WARCRAFT: FOREVER REGIONS",
                        16.0,
                        GOLD_BRIGHT,
                    ));
                    theme::badge(ui, "Zephras Isle", VIOLET_ACCENT);
                    theme::badge(ui, "Riverglades", VERIFIED_GREEN);
                    theme::badge(ui, "Shen'dralas", GOLD);
                    theme::badge(ui, "Mount Hyjal", WARN_AMBER);
                });
                art::gold_divider(ui);
                render_readable_json(ui, &doc, 0);
            });
        });
    }

    fn show_raid_boss_guides(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text("Phase-1 Raid:", 12.0, GOLD));
                for (rslug, lbl) in [
                    ("barrow-deeps", "The Barrow Deeps (10m)"),
                    ("hyjal-summit", "Hyjal Summit (20m)"),
                    ("onyxias-lair", "Onyxia's Lair (40m)"),
                ] {
                    if theme::pill_button(ui, lbl, self.raid_filter == rslug).clicked() {
                        self.raid_filter = rslug.to_string();
                        self.boss_guides = db.raid_boss_guides(Some(rslug));
                        self.selected_boss_slug = self
                            .boss_guides
                            .first()
                            .map(|b| b.slug.clone())
                            .unwrap_or_default();
                        self.selected_boss_detail = if !self.selected_boss_slug.is_empty() {
                            db.raid_boss_guide_detail(&self.selected_boss_slug)
                        } else {
                            None
                        };
                    }
                }
            });
        });

        if self.boss_guides.is_empty() {
            self.boss_guides = db.raid_boss_guides(Some(&self.raid_filter));
            if let Some(first) = self.boss_guides.first() {
                self.selected_boss_slug = first.slug.clone();
                self.selected_boss_detail = db.raid_boss_guide_detail(&first.slug);
            }
        }

        ui.add_space(8.0);
        let total_w = ui.available_width();
        let left_w = 330.0_f32.min(total_w * 0.36);
        let right_w = (total_w - left_w - 12.0).max(320.0);
        let avail_h = ui.available_height();

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                vec2(left_w, avail_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    theme::card_frame().show(ui, |ui| {
                        ui.label(theme::display_text(
                            format!("BOSS GUIDES ({})", self.boss_guides.len()),
                            12.0,
                            GOLD,
                        ));
                        art::gold_divider(ui);
                        ScrollArea::vertical()
                            .id_salt("raid_boss_list")
                            .max_height((ui.available_height() - 6.0).max(200.0))
                            .show(ui, |ui| {
                                for bg in &self.boss_guides {
                                    let is_sel = bg.slug == self.selected_boss_slug;
                                    if master_list_card(ui, &bg.title, &bg.raid_slug, is_sel, WARN_AMBER).clicked() {
                                        self.selected_boss_slug = bg.slug.clone();
                                        self.selected_boss_detail = db.raid_boss_guide_detail(&bg.slug);
                                    }
                                    ui.add_space(4.0);
                                }
                            });
                    });
                },
            );

            ui.add_space(10.0);

            ui.allocate_ui_with_layout(
                vec2(right_w, avail_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ScrollArea::vertical().id_salt("raid_boss_detail").show(ui, |ui| {
                        let Some(ref det) = self.selected_boss_detail else {
                            theme::card_frame().show(ui, |ui| {
                                ui.label(theme::body_text("Select a raid or boss guide.", 12.5, TEXT_MUTED));
                            });
                            return;
                        };
                        theme::gilded_card_frame().show(ui, |ui| {
                            let title = det.get("title").and_then(|x| x.as_str()).unwrap_or("Raid Boss");
                            ui.label(theme::display_text(title, 17.0, GOLD_BRIGHT));
                            if let Some(u) = det
                                .get("url")
                                .or_else(|| det.get("source_url"))
                                .and_then(|x| x.as_str())
                            {
                                ui.label(theme::mono_text(format!("Source: {u}"), 10.5, TEXT_MUTED));
                            }
                            art::gold_divider(ui);
                            render_readable_json(ui, det, 0);
                        });
                    });
                },
            );
        });
    }
}

fn master_list_card(
    ui: &mut Ui,
    title: &str,
    subtitle: &str,
    selected: bool,
    accent: Color32,
) -> egui::Response {
    let desired = vec2(ui.available_width(), 46.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let p = ui.painter();

    if selected {
        art::paint_horizontal_gradient(
            p,
            rect,
            Color32::from_rgb(54, 34, 92),
            Color32::from_rgb(24, 17, 38),
        );
        p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.1_f32, BORDER_GOLD), egui::StrokeKind::Inside);
        let bar = egui::Rect::from_min_max(
            pos2(rect.left(), rect.top() + 5.0),
            pos2(rect.left() + 3.5, rect.bottom() - 5.0),
        );
        p.rect_filled(bar, CornerRadius::same(2), accent);
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(33, 24, 52));
        p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);
    } else {
        p.rect_filled(rect, CornerRadius::same(6), theme::BG_CARD_ALT);
    }

    p.text(
        pos2(rect.left() + 12.0, rect.top() + 8.0),
        egui::Align2::LEFT_TOP,
        title,
        egui::FontId::new(12.5, theme::semibold_family()),
        if selected { GOLD_BRIGHT } else { TEXT_MAIN },
    );
    p.text(
        pos2(rect.left() + 12.0, rect.top() + 26.0),
        egui::Align2::LEFT_TOP,
        subtitle,
        egui::FontId::new(10.5, egui::FontFamily::Proportional),
        if selected { GOLD } else { TEXT_MUTED },
    );
    resp
}
