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
use crate::theme::{self, GOLD, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT};
use egui::{Key, Modifiers, RichText, ScrollArea};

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
        theme::apply_grimoire_theme(&cc.egui_ctx);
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

    fn show_omni_search(&mut self, ctx: &egui::Context) {
        if !self.omni_open {
            return;
        }
        let mut open = self.omni_open;
        let mut jump_action: Option<(String, String)> = None;

        egui::Window::new("Global Omni-Search (Ctrl+K) — <1ms FTS5")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(640.0)
            .default_height(460.0)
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
                ui.label(
                    RichText::new(format!("{} matches across live 1.60.1.71542 database", self.omni_hits.len()))
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.separator();
                ScrollArea::vertical().show(ui, |ui| {
                    for hit in &self.omni_hits {
                        ui.horizontal_wrapped(|ui| {
                            theme::badge(ui, hit.kind, theme::quality_color(hit.quality));
                            if ui
                                .selectable_label(false, RichText::new(&hit.title).strong().color(theme::quality_color(hit.quality)))
                                .clicked()
                            {
                                jump_action = Some((hit.kind.to_string(), hit.key.clone()));
                            }
                        });
                        if !hit.subtitle.is_empty() {
                            let sub = if hit.subtitle.len() > 140 {
                                format!("{}…", hit.subtitle.chars().take(139).collect::<String>())
                            } else {
                                hit.subtitle.clone()
                            };
                            ui.label(RichText::new(sub).size(11.0).color(TEXT_MUTED));
                        }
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
        // Ctrl+K shortcut for instant Global Omni-Search
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
            self.omni_open = !self.omni_open;
        }

        // Top provenance & character bar (Verified strictly ABOVE Collected!)
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_DARK)
                    .stroke(egui::Stroke::new(1.0_f32, theme::BORDER_GOLD))
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("THE FOREVER GRIMOIRE").strong().size(17.0).color(GOLD));
                            theme::badge(ui, &format!("LIVE {}", self.db.meta.live_build), VERIFIED_GREEN);
                            theme::badge(ui, &format!("PTR {}", self.db.meta.ptr_build), VIOLET_ACCENT);
                        });
                        if let Some(c) = self.db.combos.iter().find(|x| x.combo_id == self.user.selected_combo_id) {
                            ui.label(
                                RichText::new(format!(
                                    "Active Character: {} {} ({})  ·  Lv {}  ·  {:.0}g",
                                    c.race_name, c.class_name, c.faction, self.user.current_level, self.user.current_gold
                                ))
                                .size(11.5)
                                .color(theme::class_color(&c.class_name)),
                            );
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Provenance timestamps: VERIFIED strictly ABOVE COLLECTED
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(format!("Verified:  {}", self.db.meta.verified_at))
                                    .size(10.5)
                                    .strong()
                                    .color(VERIFIED_GREEN),
                            );
                            ui.label(
                                RichText::new(format!("Collected: {}", self.db.meta.collected_at))
                                    .size(10.5)
                                    .color(TEXT_MUTED),
                            );
                        });
                        ui.separator();
                        if ui.button(RichText::new("🔍 Omni-Search (Ctrl+K)").strong().color(GOLD)).clicked() {
                            self.omni_open = true;
                        }
                    });
                });
            });

        // Left navigation sidebar
        egui::SidePanel::left("nav_sidebar")
            .resizable(false)
            .exact_width(196.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_DARK)
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(54, 46, 72)))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new("GRIMOIRE CHAPTERS").size(11.0).strong().color(TEXT_MUTED));
                ui.add_space(6.0);
                let nav_items = [
                    (MainTab::Character, "1. Character & 56 Combos"),
                    (MainTab::Talents, "2. Talent Planner (432)"),
                    (MainTab::Gear, "3. Gear, BiS & 19k Items"),
                    (MainTab::Leveling, "4. Leveling 1–60 & Travel"),
                    (MainTab::World, "5. Dungeons, Raids & World"),
                    (MainTab::Systems, "6. Systems, Legacy & Pets"),
                    (MainTab::Patches, "7. Patches & Dec 18 Notes"),
                ];
                for (tab, label) in nav_items {
                    let active = self.active_tab == tab;
                    let btn = egui::Button::new(
                        RichText::new(label)
                            .size(12.5)
                            .strong()
                            .color(if active { GOLD } else { TEXT_MAIN }),
                    )
                    .min_size(egui::vec2(174.0, 32.0))
                    .fill(if active {
                        egui::Color32::from_rgb(58, 40, 92)
                    } else {
                        theme::BG_CARD
                    });
                    if ui.add(btn).clicked() {
                        self.active_tab = tab;
                    }
                    ui.add_space(3.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(
                        RichText::new("Offline-First · Pure Rust\nZero WebView · <1ms FTS5")
                            .size(10.0)
                            .color(TEXT_MUTED),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new("Alliance (28) + Horde (28)\nAll 9 Classes · 10 Races")
                            .size(10.5)
                            .color(GOLD),
                    );
                });
            });

        // Main central canvas
        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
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
