use crate::db::GrimoireDb;
use crate::models::{TalentNode, TalentTab};
use crate::state::UserState;
use crate::theme::{self, BORDER_GOLD, GOLD, GOLD_BRIGHT, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::{art, tooltips};
use egui::{pos2, vec2, Color32, CornerRadius, Rect, ScrollArea, Sense, Stroke, Ui};
use std::collections::HashMap;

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
        let cls_col = theme::class_color(&cls.name);

        // Ornate Top Control Banner
        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::display_text(
                    format!("{} TALENT PLANNER", cls.name.to_uppercase()),
                    17.0,
                    cls_col,
                ));
                ui.add_space(6.0);
                if theme::pill_button(ui, "Primary Spec", user.active_spec_slot == 0).clicked() {
                    user.active_spec_slot = 0;
                    user.save();
                }
                if theme::pill_button(ui, "Dual Spec (Lv 40 · 50g)", user.active_spec_slot == 1).clicked() {
                    user.active_spec_slot = 1;
                    user.save();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::pill_button(ui, "Reset Spec", false).clicked() {
                        user.reset_class_build(&cls.slug);
                        self.copied_msg = Some("Spec points refunded.".into());
                    }
                    if theme::pill_button(ui, "Copy Build Summary", true).clicked() {
                        let summary = self.format_build_summary(&cls.name, &cls.slug, user);
                        ui.ctx().copy_text(summary);
                        self.copied_msg = Some("Build copied to clipboard!".into());
                    }
                    if let Some(ref msg) = self.copied_msg {
                        ui.label(theme::semi_text(msg, 11.5, VERIFIED_GREEN));
                    }
                });
            });
            ui.add_space(6.0);
            art::gilded_progress_bar(
                ui,
                total_spent as f32 / MAX_POINTS_LV60 as f32,
                &format!("Talent Budget: {} / {} Points Spent  (Requires Level {})", total_spent, MAX_POINTS_LV60, req_level),
                Color32::from_rgb(92, 46, 168),
                GOLD,
            );
            ui.add_space(2.0);
            ui.label(theme::body_text(
                "Left-click node to invest (+1)  ·  Right-click node to refund (-1)  ·  Hover for live 1.60.1.71542 DB2 rank description",
                11.0,
                TEXT_MUTED,
            ));
        });

        ui.add_space(8.0);

        // 3 Side-by-Side Authentic Beveled WoW Talent Trees with Prerequisite Connector Arrows!
        let tab_count = self.tabs.len().max(1);
        let tree_tints = [
            Color32::from_rgb(38, 22, 60),
            Color32::from_rgb(24, 34, 58),
            Color32::from_rgb(44, 24, 38),
        ];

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
                        let avail_w = ui.available_width();
                        let cell_gap = 8.0;
                        let pad = 12.0;
                        let node_w = ((avail_w - pad * 2.0 - cell_gap * 3.0) / 4.0).clamp(64.0, 96.0);
                        let node_h = 54.0;
                        let header_h = 44.0;
                        let total_h = header_h + pad + (max_tier + 1) as f32 * (node_h + cell_gap) + pad;

                        let (tree_rect, _) = ui.allocate_exact_size(vec2(avail_w, total_h), Sense::hover());
                        let painter = ui.painter();
                        let tint = tree_tints[i % tree_tints.len()];

                        // Rich Tree Backdrop + Ornate Gold Frame
                        art::paint_vertical_gradient(painter, tree_rect, tint, Color32::from_rgb(12, 9, 20));
                        art::paint_ornate_frame(painter, tree_rect, if tab_pts > 0 { GOLD } else { VIOLET_ACCENT });

                        // Tree Header Bar
                        let hdr_rect = Rect::from_min_max(
                            pos2(tree_rect.left() + 5.0, tree_rect.top() + 5.0),
                            pos2(tree_rect.right() - 5.0, tree_rect.top() + header_h),
                        );
                        painter.text(
                            pos2(hdr_rect.left() + 10.0, hdr_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            tab.name.to_uppercase(),
                            egui::FontId::new(13.5, theme::display_family()),
                            GOLD_BRIGHT,
                        );
                        // Point Counter Medallion on right
                        let pill_rect = Rect::from_min_max(
                            pos2(hdr_rect.right() - 62.0, hdr_rect.center().y - 11.0),
                            pos2(hdr_rect.right() - 8.0, hdr_rect.center().y + 11.0),
                        );
                        painter.rect_filled(pill_rect, CornerRadius::same(10), Color32::from_rgb(16, 11, 26));
                        painter.rect_stroke(pill_rect, CornerRadius::same(10), Stroke::new(1.0_f32, BORDER_GOLD), egui::StrokeKind::Inside);
                        painter.text(
                            pill_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{tab_pts} pts"),
                            egui::FontId::new(10.5, theme::semibold_family()),
                            if tab_pts > 0 { VERIFIED_GREEN } else { TEXT_MUTED },
                        );
                        painter.line_segment(
                            [pos2(tree_rect.left() + 10.0, tree_rect.top() + header_h), pos2(tree_rect.right() - 10.0, tree_rect.top() + header_h)],
                            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(GOLD.r(), GOLD.g(), GOLD.b(), 110)),
                        );

                        // Compute exact screen rects for all nodes in this tree
                        let grid_w = node_w * 4.0 + cell_gap * 3.0;
                        let start_x = tree_rect.center().x - grid_w * 0.5;
                        let start_y = tree_rect.top() + header_h + pad;
                        let mut node_rects: HashMap<i32, Rect> = HashMap::new();
                        for tal in &tab_talents {
                            let x = start_x + tal.column_index as f32 * (node_w + cell_gap);
                            let y = start_y + tal.tier_id as f32 * (node_h + cell_gap);
                            node_rects.insert(tal.id, Rect::from_min_size(pos2(x, y), vec2(node_w, node_h)));
                        }

                        // Pass 1: Draw Prerequisite Connector Arrows behind nodes
                        for tal in &tab_talents {
                            if tal.prereq_talent_id > 0 {
                                if let (Some(&from_r), Some(&to_r)) = (node_rects.get(&tal.prereq_talent_id), node_rects.get(&tal.id)) {
                                    let prereq_met = tab_talents
                                        .iter()
                                        .find(|p| p.id == tal.prereq_talent_id)
                                        .map(|p| user.points_for(&cls.slug, p.id) >= p.max_rank)
                                        .unwrap_or(false);
                                    let arrow_col = if prereq_met { GOLD_BRIGHT } else { Color32::from_rgb(76, 68, 92) };
                                    let p1 = pos2(from_r.center().x, from_r.bottom());
                                    let p2 = pos2(to_r.center().x, to_r.top() - 2.0);
                                    painter.line_segment([p1, p2], Stroke::new(2.2_f32, arrow_col));
                                    // Arrowhead
                                    let tip = pos2(to_r.center().x, to_r.top());
                                    painter.add(egui::Shape::convex_polygon(
                                        vec![tip, pos2(tip.x - 4.5, tip.y - 6.0), pos2(tip.x + 4.5, tip.y - 6.0)],
                                        arrow_col,
                                        Stroke::NONE,
                                    ));
                                }
                            }
                        }

                        // Pass 2: Draw Interactive Sculpted Beveled Talent Nodes
                        for tal in &tab_talents {
                            let Some(&nrect) = node_rects.get(&tal.id) else { continue };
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
                            let tier_unlocked = tab_pts >= tal.tier_id * 5 && prereq_met;
                            let can_add = tier_unlocked && pts < tal.max_rank && total_spent < MAX_POINTS_LV60;

                            let id = ui.make_persistent_id(format!("tal_node_{}_{}", user.active_spec_slot, tal.id));
                            let resp = ui.interact(nrect, id, Sense::click());

                            let (bg_top, bg_bot, border_col, title_col, rank_col) = if pts >= tal.max_rank {
                                (
                                    Color32::from_rgb(76, 56, 22),
                                    Color32::from_rgb(38, 28, 12),
                                    GOLD_BRIGHT,
                                    GOLD_BRIGHT,
                                    GOLD_BRIGHT,
                                )
                            } else if pts > 0 {
                                (
                                    Color32::from_rgb(20, 56, 40),
                                    Color32::from_rgb(12, 32, 24),
                                    VERIFIED_GREEN,
                                    TEXT_MAIN,
                                    VERIFIED_GREEN,
                                )
                            } else if tier_unlocked {
                                (
                                    Color32::from_rgb(34, 26, 54),
                                    Color32::from_rgb(20, 15, 34),
                                    if resp.hovered() { GOLD } else { Color32::from_rgb(104, 86, 138) },
                                    TEXT_MAIN,
                                    TEXT_MAIN,
                                )
                            } else {
                                (
                                    Color32::from_rgb(20, 17, 28),
                                    Color32::from_rgb(14, 12, 20),
                                    Color32::from_rgb(48, 42, 62),
                                    TEXT_MUTED,
                                    TEXT_MUTED,
                                )
                            };

                            if pts >= tal.max_rank || resp.hovered() {
                                art::paint_radial_glow(
                                    painter,
                                    nrect.center(),
                                    node_w * 0.58,
                                    Color32::from_rgba_unmultiplied(border_col.r(), border_col.g(), border_col.b(), 36),
                                );
                            }
                            art::paint_vertical_gradient(painter, nrect, bg_top, bg_bot);
                            painter.rect_stroke(nrect, CornerRadius::same(6), Stroke::new(1.4_f32, border_col), egui::StrokeKind::Inside);
                            painter.rect_stroke(
                                nrect.shrink(2.2),
                                CornerRadius::same(4),
                                Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 24)),
                                egui::StrokeKind::Inside,
                            );

                            // Wrap name cleanly to 2 lines max
                            let short = wrap_talent_label(&tal.name, 13);
                            painter.text(
                                pos2(nrect.center().x, nrect.top() + 8.0),
                                egui::Align2::CENTER_TOP,
                                short,
                                egui::FontId::new(10.0, theme::semibold_family()),
                                title_col,
                            );

                            // Corner Rank Pill (e.g. 5/5) pinned bottom-right
                            let rpill = Rect::from_min_max(
                                pos2(nrect.right() - 28.0, nrect.bottom() - 16.0),
                                pos2(nrect.right() - 3.0, nrect.bottom() - 3.0),
                            );
                            painter.rect_filled(rpill, CornerRadius::same(3), Color32::from_rgb(10, 7, 16));
                            painter.rect_stroke(rpill, CornerRadius::same(3), Stroke::new(0.8_f32, border_col), egui::StrokeKind::Inside);
                            painter.text(
                                rpill.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("{pts}/{}", tal.max_rank),
                                egui::FontId::new(9.2, theme::semibold_family()),
                                rank_col,
                            );

                            if resp.clicked() && can_add {
                                user.set_points(&cls.slug, tal.id, pts + 1);
                            }
                            if resp.secondary_clicked() && pts > 0 {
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
                                let safe = tal.tier_id >= highest_used_tier
                                    || (pts_below_highest - 1) >= highest_used_tier * 5;
                                if safe {
                                    user.set_points(&cls.slug, tal.id, pts - 1);
                                }
                            }
                            resp.on_hover_ui(|ui| {
                                tooltips::render_talent_tooltip(ui, tal, pts);
                                if !tier_unlocked && pts == 0 {
                                    ui.label(theme::semi_text(
                                        format!("Requires {} points in {}", tal.tier_id * 5, tab.name),
                                        11.0,
                                        WARN_AMBER,
                                    ));
                                }
                            });
                        }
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

fn wrap_talent_label(name: &str, max_line: usize) -> String {
    if name.len() <= max_line {
        return name.to_string();
    }
    let mut line1 = String::new();
    let mut line2 = String::new();
    for word in name.split_whitespace() {
        if line1.is_empty() {
            line1.push_str(word);
        } else if line1.len() + 1 + word.len() <= max_line && line2.is_empty() {
            line1.push(' ');
            line1.push_str(word);
        } else {
            if !line2.is_empty() {
                line2.push(' ');
            }
            line2.push_str(word);
        }
    }
    if line2.len() > max_line {
        line2 = format!("{}...", line2.chars().take(max_line.saturating_sub(2)).collect::<String>());
    }
    if line2.is_empty() {
        line1.chars().take(max_line).collect()
    } else {
        format!("{line1}\n{line2}")
    }
}
