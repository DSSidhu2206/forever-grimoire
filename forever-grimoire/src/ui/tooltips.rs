use crate::models::{ClassSpell, ItemSummary, RacialAbility, SpellSummary, TalentNode};
use crate::theme::{self, GOLD, GOLD_BRIGHT, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::art;
use egui::{Color32, CornerRadius, Stroke, Ui};

fn wow_tooltip_frame(ui: &mut Ui, border_color: Color32, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme::BG_TOOLTIP)
        .stroke(Stroke::new(1.3_f32, border_color))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(11))
        .show(ui, |ui| {
            ui.set_max_width(350.0);
            add_contents(ui);
        });
}

pub fn render_item_tooltip(ui: &mut Ui, item: &ItemSummary) {
    let qcol = theme::quality_color(item.quality);
    wow_tooltip_frame(ui, qcol, |ui| {
        ui.horizontal(|ui| {
            ui.label(theme::semi_text(&item.name, 14.5, qcol));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(theme::semi_text(format!("iLvl {}", item.item_level), 11.5, GOLD));
            });
        });
        ui.label(theme::body_text(
            format!(
                "{} · {} ({})",
                theme::quality_label(item.quality),
                item.slot_name,
                if item.subclass_name.is_empty() {
                    &item.class_name
                } else {
                    &item.subclass_name
                }
            ),
            11.5,
            GOLD_BRIGHT,
        ));
        if item.required_level > 0 {
            ui.label(theme::body_text(format!("Requires Level {}", item.required_level), 11.5, TEXT_MAIN));
        }
        if !item.stats_summary.is_empty() {
            art::gold_divider(ui);
            for part in item.stats_summary.split(" · ") {
                let col = if part.starts_with('+') {
                    VERIFIED_GREEN
                } else if part.starts_with('"') || part.len() > 60 {
                    GOLD
                } else {
                    TEXT_MAIN
                };
                ui.label(theme::body_text(part, 12.0, col));
            }
        }
        if item.item_set_id > 0 {
            ui.add_space(4.0);
            ui.label(theme::semi_text(format!("Item Set #{}", item.item_set_id), 11.5, GOLD));
        }
        ui.add_space(4.0);
        ui.label(theme::mono_text(format!("DB2 Item #{} · Build 1.60.1.71542", item.id), 10.0, TEXT_MUTED));
    });
}

pub fn render_class_spell_tooltip(ui: &mut Ui, sp: &ClassSpell) {
    wow_tooltip_frame(ui, VIOLET_ACCENT, |ui| {
        let title = if sp.subtext.is_empty() {
            sp.name.clone()
        } else {
            format!("{} ({})", sp.name, sp.subtext)
        };
        ui.label(theme::semi_text(title, 14.0, GOLD_BRIGHT));
        let cd = if sp.cooldown_ms > 0 {
            format!("{:.1}s cooldown", sp.cooldown_ms as f64 / 1000.0)
        } else {
            "No cooldown".to_string()
        };
        ui.label(theme::body_text(
            format!("Learn Lv {}  ·  {}  ·  Spell #{}", sp.learn_level, cd, sp.spell_id),
            11.0,
            VIOLET_ACCENT,
        ));
        if !sp.description.is_empty() {
            art::gold_divider(ui);
            ui.label(theme::body_text(&sp.description, 12.0, GOLD));
        }
    });
}

#[allow(dead_code)]
pub fn render_spell_tooltip(ui: &mut Ui, sp: &SpellSummary) {
    wow_tooltip_frame(ui, VIOLET_ACCENT, |ui| {
        let title = if sp.subtext.is_empty() {
            sp.name.clone()
        } else {
            format!("{} ({})", sp.name, sp.subtext)
        };
        ui.label(theme::semi_text(title, 14.0, GOLD_BRIGHT));
        ui.label(theme::mono_text(format!("Spell #{} · Lv {}", sp.id, sp.spell_level), 10.5, TEXT_MUTED));
        if !sp.description.is_empty() {
            art::gold_divider(ui);
            ui.label(theme::body_text(&sp.description, 12.0, GOLD));
        }
    });
}

pub fn render_talent_tooltip(ui: &mut Ui, tal: &TalentNode, current_pts: i32) {
    let border = if current_pts >= tal.max_rank {
        GOLD_BRIGHT
    } else if current_pts > 0 {
        VERIFIED_GREEN
    } else {
        theme::BORDER_GOLD
    };
    wow_tooltip_frame(ui, border, |ui| {
        ui.horizontal(|ui| {
            ui.label(theme::semi_text(&tal.name, 14.5, GOLD_BRIGHT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(theme::semi_text(format!("Rank {}/{}", current_pts, tal.max_rank), 11.5, VERIFIED_GREEN));
            });
        });
        ui.label(theme::body_text(
            format!("{} · {}  |  Tier {} Col {}", tal.class_name, tal.tab_name, tal.tier_id + 1, tal.column_index + 1),
            11.0,
            TEXT_MUTED,
        ));
        if tal.prereq_talent_id > 0 {
            ui.label(theme::semi_text(format!("Requires prerequisite talent #{}", tal.prereq_talent_id), 11.0, WARN_AMBER));
        }
        if !tal.summary_desc.is_empty() {
            art::gold_divider(ui);
            ui.label(theme::body_text(&tal.summary_desc, 12.0, GOLD));
        }
        ui.add_space(6.0);
        ui.label(theme::body_text("Left-click: Invest (+1)   ·   Right-click: Refund (-1)", 10.5, Color32::from_rgb(138, 224, 168)));
    });
}

pub fn render_racial_tooltip(ui: &mut Ui, r: &RacialAbility) {
    wow_tooltip_frame(ui, GOLD, |ui| {
        ui.label(theme::semi_text(&r.name, 14.0, GOLD_BRIGHT));
        ui.label(theme::body_text(
            format!(
                "{} ({}) · {}{}",
                r.race_name,
                r.faction,
                if r.kind == "live_db2_spell" { "Live 1.60.1.71542 Spell" } else { "UI Card" },
                r.spell_id.map(|id| format!(" · #{id}")).unwrap_or_default()
            ),
            11.0,
            VIOLET_ACCENT,
        ));
        if r.cooldown_sec.is_some() || r.duration_sec.is_some() {
            ui.label(theme::semi_text(
                format!(
                    "Cooldown: {}   |   Duration: {}",
                    r.cooldown_sec.map(|c| format!("{c:.0}s")).unwrap_or_else(|| "Passive".into()),
                    r.duration_sec.map(|d| format!("{d:.0}s")).unwrap_or_else(|| "—".into())
                ),
                11.0,
                VERIFIED_GREEN,
            ));
        }
        if !r.description.is_empty() {
            art::gold_divider(ui);
            ui.label(theme::body_text(&r.description, 12.0, TEXT_MAIN));
        }
    });
}
