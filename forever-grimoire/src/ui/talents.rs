use crate::db::GrimoireDb;
use crate::models::{TalentNode, TalentTab};
use crate::state::UserState;
use crate::theme::{self, GOLD, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::tooltips;
use egui::{Color32, RichText, ScrollArea, Stroke, Ui};

const MAX_POINTS_LV60: i32 = 51;

#[derive(Default)]
pub struct TalentsViewState {
    cached_class_id: i32,
    tabs: Vec<TalentTab>,
    talents: Vec<TalentNode>,
    copied_msg: Option<String>,
}

impl TalentsViewState {
    pub fn show(&mut self, ui: &mut Ui, db: &GrimoireDb, user: &mut UserState) {
        let Some(combo) = db
            .combos
            .iter()
            .find(|c| c.combo_id == user.selected_combo_id)
            .or_else(|| db.combos.first())
        else {
            return;
        };
        let Some(cls) = db.classes.iter().find(|c| c.id == combo.class_id) else {
            return;
        };

        if self.cached_class_id != cls.id {
            self.tabs = db.talent_tabs_for_class(cls.id);
            self.talents = db.talents_for_class(cls.id);
            self.cached_class_id = cls.id;
        }

        let total_spent = user.total_points_in_class(&cls.slug);
        let req_level = if total_spent == 0 { 1 } else { 9 + total_spent };

        // Top control bar: Class, Dual Spec slot A/B, 51-pt budget, Copy & Reset
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("{} Talent Planner (1.60.1.71542 DB2)", cls.name))
                        .strong()
                        .size(16.0)
                        .color(theme::class_color(&cls.name)),
                );
                ui.separator();
                if ui.selectable_label(user.active_spec_slot == 0, "Primary Spec").clicked() {
                    user.active_spec_slot = 0;
                    user.save();
                }
                if ui
                    .selectable_label(user.active_spec_slot == 1, "Dual Spec (Lv 40 · 50g)")
                    .clicked()
                {
                    user.active_spec_slot = 1;
                    user.save();
                }
                ui.separator();
                let budget_col = if total_spent >= MAX_POINTS_LV60 {
                    VERIFIED_GREEN
                } else {
                    GOLD
                };
                theme::badge(
                    ui,
                    &format!("Points: {}/{} (Req Lv {})", total_spent, MAX_POINTS_LV60, req_level),
                    budget_col,
                );
                if ui.button("Copy Build").clicked() {
                    let summary = self.format_build_summary(&cls.name, &cls.slug, user);
                    ui.ctx().copy_text(summary);
                    self.copied_msg = Some("Talent build copied to clipboard!".into());
                }
                if ui.button("Reset Spec").clicked() {
                    user.reset_class_build(&cls.slug);
                    self.copied_msg = Some("Spec reset.".into());
                }
                if let Some(ref msg) = self.copied_msg {
                    ui.label(RichText::new(msg).size(11.5).color(VERIFIED_GREEN));
                }
            });
            ui.label(
                RichText::new("Left-click a talent to invest (+1) · Right-click to refund (-1) · Hover for exact live DB2 description")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
        });

        ui.add_space(6.0);

        // 3 side-by-side talent trees
        let tab_count = self.tabs.len().max(1);
        ScrollArea::vertical().id_salt("talent_trees_scroll").show(ui, |ui| {
            ui.columns(tab_count, |cols| {
                for (i, tab) in self.tabs.iter().enumerate() {
                    let tab_talents: Vec<&TalentNode> =
                        self.talents.iter().filter(|t| t.tab_id == tab.id).collect();
                    let tab_pts: i32 = tab_talents
                        .iter()
                        .map(|t| user.points_for(&cls.slug, t.id))
                        .sum();
                    let max_tier = tab_talents.iter().map(|t| t.tier_id).max().unwrap_or(6);

                    cols[i].vertical(|ui| {
                        theme::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&tab.name).strong().size(15.0).color(GOLD));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    theme::badge(ui, &format!("{tab_pts} pts"), VIOLET_ACCENT);
                                });
                            });
                            ui.separator();

                            egui::Grid::new(format!("tal_grid_{}", tab.id))
                                .spacing([6.0, 6.0])
                                .show(ui, |ui| {
                                    for tier in 0..=max_tier {
                                        for col in 0..4 {
                                            if let Some(tal) = tab_talents
                                                .iter()
                                                .find(|t| t.tier_id == tier && t.column_index == col)
                                            {
                                                let pts = user.points_for(&cls.slug, tal.id);
                                                let prereq_met = if tal.prereq_talent_id > 0 {
                                                    tab_talents
                                                        .iter()
                                                        .find(|p| p.id == tal.prereq_talent_id)
                                                        .map(|p| user.points_for(&cls.slug, p.id) >= p.max_rank)
                                                        .unwrap_or(true)
                                                } else {
                                                    true
                                                };
                                                let tier_unlocked = tab_pts >= tier * 5 && prereq_met;
                                                let can_add = tier_unlocked
                                                    && pts < tal.max_rank
                                                    && total_spent < MAX_POINTS_LV60;

                                                let border_col = if pts >= tal.max_rank {
                                                    GOLD
                                                } else if pts > 0 {
                                                    VERIFIED_GREEN
                                                } else if tier_unlocked {
                                                    Color32::from_rgb(95, 86, 120)
                                                } else {
                                                    Color32::from_rgb(46, 42, 58)
                                                };
                                                let text_col = if pts > 0 {
                                                    TEXT_MAIN
                                                } else if tier_unlocked {
                                                    Color32::from_rgb(200, 196, 210)
                                                } else {
                                                    TEXT_MUTED
                                                };

                                                let short_name = if tal.name.len() > 14 {
                                                    format!("{}…", &tal.name.chars().take(13).collect::<String>())
                                                } else {
                                                    tal.name.clone()
                                                };
                                                let btn = egui::Button::new(
                                                    RichText::new(format!("{short_name}\n{pts}/{}", tal.max_rank))
                                                        .size(10.5)
                                                        .color(text_col),
                                                )
                                                .min_size(egui::vec2(82.0, 44.0))
                                                .stroke(Stroke::new(1.2_f32, border_col));

                                                let resp = ui.add(btn);
                                                if resp.clicked() && can_add {
                                                    user.set_points(&cls.slug, tal.id, pts + 1);
                                                }
                                                if resp.secondary_clicked() && pts > 0 {
                                                    // Ensure refund doesn't strand higher tiers
                                                    let highest_used_tier = tab_talents
                                                        .iter()
                                                        .filter(|t| user.points_for(&cls.slug, t.id) > 0)
                                                        .map(|t| t.tier_id)
                                                        .max()
                                                        .unwrap_or(0);
                                                    let pts_below_highest: i32 = tab_talents
                                                        .iter()
                                                        .filter(|t| t.tier_id < highest_used_tier)
                                                        .map(|t| user.points_for(&cls.slug, t.id))
                                                        .sum();
                                                    let safe = tier >= highest_used_tier
                                                        || (pts_below_highest - 1) >= highest_used_tier * 5;
                                                    if safe {
                                                        user.set_points(&cls.slug, tal.id, pts - 1);
                                                    }
                                                }
                                                resp.on_hover_ui(|ui| {
                                                    tooltips::render_talent_tooltip(ui, tal, pts);
                                                    if !tier_unlocked && pts == 0 {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "Requires {} points in {}",
                                                                tier * 5,
                                                                tab.name
                                                            ))
                                                            .size(11.0)
                                                            .color(WARN_AMBER),
                                                        );
                                                    }
                                                });
                                            } else {
                                                ui.allocate_space(egui::vec2(82.0, 44.0));
                                            }
                                        }
                                        ui.end_row();
                                    }
                                });
                        });
                    });
                }
            });
        });
    }

    fn format_build_summary(&self, class_name: &str, class_slug: &str, user: &UserState) -> String {
        let mut counts = Vec::new();
        let mut lines = Vec::new();
        for tab in &self.tabs {
            let mut t_pts = 0;
            let mut picks = Vec::new();
            for tal in self.talents.iter().filter(|t| t.tab_id == tab.id) {
                let p = user.points_for(class_slug, tal.id);
                if p > 0 {
                    t_pts += p;
                    picks.push(format!("  - {} ({}/{})", tal.name, p, tal.max_rank));
                }
            }
            counts.push(t_pts.to_string());
            if !picks.is_empty() {
                lines.push(format!("{} ({}):\n{}", tab.name, t_pts, picks.join("\n")));
            }
        }
        format!(
            "WoW: Forever 1.60.1.71542 — {} ({}) [Slot {}]\n{}",
            class_name,
            counts.join("/"),
            if user.active_spec_slot == 0 { "Primary" } else { "Dual Spec" },
            lines.join("\n")
        )
    }
}
