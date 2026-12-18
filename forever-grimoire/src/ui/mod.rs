pub mod art;
pub mod character;
pub mod gear;
pub mod leveling;
pub mod patches;
pub mod systems;
pub mod talents;
pub mod tooltips;
pub mod world;

use crate::db::GrimoireDb;
use crate::models::GlobalSearchHit;
use crate::state::UserState;
use crate::theme::{self, BORDER_GOLD, GOLD, GOLD_BRIGHT, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT};
use egui::{pos2, vec2, Color32, CornerRadius, Key, Modifiers, ScrollArea, Sense, Stroke};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainTab {
    Character,
    Talents,
    Gear,
    Leveling,
    World,
    Systems,
    Patches,
}

pub struct ForeverGrimoireApp {
    pub db: GrimoireDb,
    pub user: UserState,
    pub active_tab: MainTab,
    pub omni_open: bool,
    pub omni_query: String,
    omni_last_query: String,
    omni_hits: Vec<GlobalSearchHit>,
    character_ui: character::CharacterViewState,
    talents_ui: talents::TalentsViewState,
    gear_ui: gear::GearViewState,
    leveling_ui: leveling::LevelingViewState,
    world_ui: world::WorldViewState,
    systems_ui: systems::SystemsViewState,
    patches_ui: patches::PatchesViewState,
}

impl ForeverGrimoireApp {
    pub fn new(cc: &eframe::CreationContext<'_>, db: GrimoireDb) -> Self {
        theme::install_fonts_and_theme(&cc.egui_ctx);
        let user = UserState::load();
        Self {
            db,
            user,
            active_tab: MainTab::Character,
            omni_open: false,
            omni_query: String::new(),
            omni_last_query: String::new(),
            omni_hits: vec![],
            character_ui: Default::default(),
            talents_ui: Default::default(),
            gear_ui: Default::default(),
            leveling_ui: Default::default(),
            world_ui: Default::default(),
            systems_ui: Default::default(),
            patches_ui: Default::default(),
        }
    }

    pub fn set_initial_tab(&mut self, tab: MainTab) {
        self.active_tab = tab;
    }

    fn show_omni_search(&mut self, ctx: &egui::Context) {
        if !self.omni_open {
            return;
        }
        let mut open = self.omni_open;
        let mut jump_action: Option<(String, String)> = None;

        egui::Window::new(theme::display_text("GLOBAL OMNI-SEARCH  (CTRL+K)", 14.0, GOLD_BRIGHT))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(680.0)
            .default_height(480.0)
            .show(ctx, |ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.omni_query)
                        .desired_width(f32::INFINITY)
                        .hint_text("Search 19,470 items, 33,189 spells, 432 talents, 56 combos, 68 hotfixes, 2,701 recipes, 537 pets..."),
                );
                if self.omni_query.is_empty() {
                    resp.request_focus();
                }
                if self.omni_last_query != self.omni_query {
                    self.omni_hits = self.db.omni_search(&self.omni_query, 8);
                    self.omni_last_query = self.omni_query.clone();
                }
                ui.add_space(4.0);
                ui.label(theme::body_text(
                    format!("{} instant FTS5 matches in live Build {}", self.omni_hits.len(), self.db.meta.live_build),
                    11.0,
                    TEXT_MUTED,
                ));
                art::gold_divider(ui);
                ScrollArea::vertical().show(ui, |ui| {
                    for hit in &self.omni_hits {
                        theme::recessed_frame().show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                theme::badge(ui, hit.kind, theme::quality_color(hit.quality));
                                if ui
                                    .selectable_label(false, theme::semi_text(&hit.title, 13.0, theme::quality_color(hit.quality)))
                                    .clicked()
                                {
                                    jump_action = Some((hit.kind.to_string(), hit.key.clone()));
                                }
                            });
                            if !hit.subtitle.is_empty() {
                                let sub = if hit.subtitle.len() > 145 {
                                    format!("{}...", hit.subtitle.chars().take(144).collect::<String>())
                                } else {
                                    hit.subtitle.clone()
                                };
                                ui.label(theme::body_text(sub, 11.0, TEXT_MUTED));
                            }
                        });
                        ui.add_space(3.0);
                    }
                });
            });

        self.omni_open = open;
        if let Some((kind, key)) = jump_action {
            self.omni_open = false;
            match kind.as_str() {
                "Combo" => {
                    self.user.selected_combo_id = key;
                    self.user.save();
                    self.active_tab = MainTab::Character;
                }
                "Item" => {
                    self.gear_ui.sub_tab = 1;
                    self.gear_ui.min_quality = 0;
                    self.gear_ui.slot_filter = None;
                    self.gear_ui.item_query = self.omni_query.clone();
                    self.active_tab = MainTab::Gear;
                }
                "Talent" => {
                    self.active_tab = MainTab::Talents;
                }
                "Hotfix" => {
                    self.patches_ui.sub_tab = 0;
                    self.patches_ui.source_filter = "All".into();
                    self.patches_ui.query = self.omni_query.clone();
                    self.patches_ui.selected_id = key;
                    self.active_tab = MainTab::Patches;
                }
                "Pet" => {
                    self.systems_ui.sub_tab = 3;
                    self.systems_ui.pet_query = self.omni_query.clone();
                    self.active_tab = MainTab::Systems;
                }
                _ => {
                    self.active_tab = MainTab::Gear;
                }
            }
        }
    }
}

impl eframe::App for ForeverGrimoireApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
            self.omni_open = !self.omni_open;
        }

        let active_combo = self
            .db
            .combos
            .iter()
            .find(|x| x.combo_id == self.user.selected_combo_id)
            .or_else(|| self.db.combos.first())
            .cloned();

        // ═══════════════ ILLUMINATED COLLECTOR'S EDITION TOP MASTHEAD ═══════════════
        egui::TopBottomPanel::top("top_masthead")
            .exact_height(72.0)
            .frame(egui::Frame::new().fill(theme::BG_VOID).inner_margin(egui::Margin::ZERO))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter();
                art::paint_vertical_gradient(
                    painter,
                    rect,
                    Color32::from_rgb(26, 16, 44),
                    Color32::from_rgb(12, 8, 20),
                );
                // Ambient arcane/gold glow on left masthead
                art::paint_radial_glow(
                    painter,
                    pos2(rect.left() + 140.0, rect.center().y),
                    135.0,
                    Color32::from_rgba_unmultiplied(128, 72, 224, 52),
                );
                // Bottom gilded hairline rule
                painter.line_segment(
                    [pos2(rect.left(), rect.bottom() - 1.0), pos2(rect.right(), rect.bottom() - 1.0)],
                    Stroke::new(1.2_f32, BORDER_GOLD),
                );

                let inner = rect.shrink2(vec2(16.0, 8.0));
                let right_w = 472.0_f32.min(inner.width() * 0.46);
                let left_rect = egui::Rect::from_min_max(
                    inner.left_top(),
                    pos2((inner.right() - right_w - 14.0).max(inner.left() + 260.0), inner.bottom()),
                );
                let right_rect = egui::Rect::from_min_max(
                    pos2(inner.right() - right_w, inner.top()),
                    inner.right_bottom(),
                );

                // LEFT BLOCK: Faction Crest + Title + Badges + Active Character Subtitle (clipped cleanly)
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left_rect), |ui| {
                    ui.set_clip_rect(left_rect);
                    ui.horizontal_centered(|ui| {
                        let (crest_rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                        let fac = active_combo.as_ref().map(|c| c.faction.as_str()).unwrap_or("Horde");
                        art::paint_faction_crest(ui.painter(), crest_rect.center(), 20.0, fac);

                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(theme::display_text("THE FOREVER GRIMOIRE", 18.5, GOLD_BRIGHT));
                                ui.add_space(6.0);
                                theme::badge(ui, &format!("LIVE {}", self.db.meta.live_build), VERIFIED_GREEN);
                                theme::badge(ui, &format!("PTR {}", self.db.meta.ptr_build), VIOLET_ACCENT);
                            });
                            if let Some(ref c) = active_combo {
                                ui.horizontal(|ui| {
                                    ui.label(theme::semi_text(
                                        format!("{} {}", c.race_name, c.class_name),
                                        12.0,
                                        theme::class_color(&c.class_name),
                                    ));
                                    let zone_short = c.starting_zone.split(" · ").next().unwrap_or("");
                                    ui.label(theme::body_text(
                                        format!(
                                            "  ·  {}  ·  Lv {}  ·  {:.0}g  ·  {}",
                                            c.faction, self.user.current_level, self.user.current_gold, zone_short
                                        ),
                                        11.5,
                                        theme::TEXT_SECONDARY,
                                    ));
                                });
                            }
                        });
                    });
                });

                // RIGHT BLOCK: Sculpted Omni-Search Button + Compact Provenance Seal (Verified strictly ABOVE Collected)
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right_rect), |ui| {
                    ui.horizontal_centered(|ui| {
                        let (srect, sresp) = ui.allocate_exact_size(vec2(204.0, 36.0), Sense::click());
                        let sp = ui.painter();
                        let sfill = if sresp.hovered() {
                            Color32::from_rgb(38, 28, 60)
                        } else {
                            Color32::from_rgb(20, 14, 34)
                        };
                        sp.rect_filled(srect, CornerRadius::same(7), sfill);
                        sp.rect_stroke(
                            srect,
                            CornerRadius::same(7),
                            Stroke::new(1.1_f32, if sresp.hovered() { GOLD_BRIGHT } else { BORDER_GOLD }),
                            egui::StrokeKind::Inside,
                        );
                        art::paint_chapter_icon(sp, pos2(srect.left() + 18.0, srect.center().y), 6.5, 99, GOLD);
                        sp.text(
                            pos2(srect.left() + 34.0, srect.center().y),
                            egui::Align2::LEFT_CENTER,
                            "Omni-Search...",
                            egui::FontId::new(12.0, egui::FontFamily::Proportional),
                            theme::TEXT_SECONDARY,
                        );
                        sp.text(
                            pos2(srect.right() - 10.0, srect.center().y),
                            egui::Align2::RIGHT_CENTER,
                            "Ctrl+K",
                            egui::FontId::new(10.5, egui::FontFamily::Monospace),
                            GOLD,
                        );
                        if sresp.clicked() {
                            self.omni_open = true;
                        }

                        ui.add_space(10.0);

                        egui::Frame::new()
                            .fill(Color32::from_rgb(14, 10, 24))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(76, 62, 102)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.set_width(232.0);
                                ui.vertical(|ui| {
                                    ui.label(theme::semi_text(
                                        format!("Verified:  {}", self.db.meta.verified_at),
                                        10.5,
                                        VERIFIED_GREEN,
                                    ));
                                    ui.label(theme::body_text(
                                        format!("Collected: {}", self.db.meta.collected_at),
                                        10.0,
                                        TEXT_MUTED,
                                    ));
                                });
                            });
                    });
                });
            });

        // ═══════════════ ILLUMINATED GRIMOIRE SIDEBAR ═══════════════
        egui::SidePanel::left("nav_sidebar")
            .resizable(false)
            .exact_width(228.0)
            .frame(egui::Frame::new().fill(theme::BG_VOID).inner_margin(egui::Margin::ZERO))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter();
                art::paint_vertical_gradient(
                    painter,
                    rect,
                    Color32::from_rgb(18, 12, 30),
                    Color32::from_rgb(9, 6, 15),
                );
                painter.line_segment(
                    [pos2(rect.right() - 1.0, rect.top()), pos2(rect.right() - 1.0, rect.bottom())],
                    Stroke::new(1.0_f32, Color32::from_rgb(62, 48, 86)),
                );

                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(12.0, 12.0))), |ui| {
                    ui.label(theme::display_text("CHAPTERS", 11.5, GOLD));
                    art::gold_divider(ui);
                    ui.add_space(2.0);

                    let nav_items = [
                        (0, MainTab::Character, "Character & Combos", "56 Alliance & Horde"),
                        (1, MainTab::Talents, "Talent Planner", "27 Trees · 432 Talents"),
                        (2, MainTab::Gear, "Gear, BiS & Items", "19,470 Items · 545 Sets"),
                        (3, MainTab::Leveling, "Leveling & Travel", "1–60 · 101 Flight Paths"),
                        (4, MainTab::World, "Dungeons & Raids", "9 New · 3 Phase-1 Raids"),
                        (5, MainTab::Systems, "Systems & Pets", "Legacy · Recipes · 537 Pets"),
                        (6, MainTab::Patches, "Patches & Notes", "Dec 18 · 68 Official Posts"),
                    ];
                    for (idx, tab, title, sub) in nav_items {
                        if art::sidebar_nav_item(ui, idx, title, sub, self.active_tab == tab).clicked() {
                            self.active_tab = tab;
                        }
                        ui.add_space(4.0);
                    }

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        theme::recessed_frame().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                                ui.label(theme::display_text("WOW: FOREVER", 10.5, GOLD));
                                ui.label(theme::body_text("28 Alliance · 28 Horde Combos", 10.5, TEXT_MAIN));
                                ui.label(theme::body_text("Pure Rust · Offline SQLite FTS5", 10.0, TEXT_MUTED));
                            });
                        });
                    });
                });
            });

        // ═══════════════ CENTRAL VELVET-OBSIDIAN CANVAS ═══════════════
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_PANEL)
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| match self.active_tab {
                MainTab::Character => self.character_ui.show(ui, &mut self.db, &mut self.user),
                MainTab::Talents => self.talents_ui.show(ui, &self.db, &mut self.user),
                MainTab::Gear => self.gear_ui.show(ui, &self.db, &self.user),
                MainTab::Leveling => self.leveling_ui.show(ui, &mut self.db, &mut self.user),
                MainTab::World => self.world_ui.show(ui, &mut self.db),
                MainTab::Systems => self.systems_ui.show(ui, &mut self.db),
                MainTab::Patches => self.patches_ui.show(ui, &mut self.db),
            });

        self.show_omni_search(ctx);
    }
}
