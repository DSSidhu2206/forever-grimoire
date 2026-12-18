use crate::models::{ClassSpell, ItemSummary, RacialAbility, SpellSummary, TalentNode};
use crate::theme::{self, GOLD, TEXT_MAIN, TEXT_MUTED, VIOLET_ACCENT};
use egui::{RichText, Ui};

pub fn render_item_tooltip(ui: &mut Ui, item: &ItemSummary) {
    ui.set_max_width(340.0);
    ui.label(
        RichText::new(&item.name)
            .strong()
            .size(14.0)
            .color(theme::quality_color(item.quality)),
    );
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!(
                "{} · {} ({})",
                theme::quality_label(item.quality),
                item.slot_name,
                if item.subclass_name.is_empty() {
                    &item.class_name
                } else {
                    &item.subclass_name
                }
            ))
            .size(11.5)
            .color(GOLD),
        );
    });
    ui.label(
        RichText::new(format!(
            "Item Level {}   |   Requires Level {}   |   DB2 ID #{}",
            item.item_level, item.required_level, item.id
        ))
        .size(11.0)
        .color(TEXT_MUTED),
    );
    if !item.stats_summary.is_empty() {
        ui.separator();
        for part in item.stats_summary.split(" · ") {
            let color = if part.starts_with('+') {
                egui::Color32::from_rgb(76, 224, 118)
            } else {
                TEXT_MAIN
            };
            ui.label(RichText::new(part).size(12.0).color(color));
        }
    }
    if item.item_set_id > 0 {
        ui.separator();
        ui.label(
            RichText::new(format!("Part of Item Set #{}", item.item_set_id))
                .size(11.0)
                .color(GOLD),
        );
    }
}

pub fn render_class_spell_tooltip(ui: &mut Ui, sp: &ClassSpell) {
    ui.set_max_width(340.0);
    let title = if sp.subtext.is_empty() {
        sp.name.clone()
    } else {
        format!("{} ({})", sp.name, sp.subtext)
    };
    ui.label(RichText::new(title).strong().size(14.0).color(VIOLET_ACCENT));
    let cd = if sp.cooldown_ms > 0 {
        format!("{:.1}s CD", sp.cooldown_ms as f64 / 1000.0)
    } else {
        "No CD".to_string()
    };
    ui.label(
        RichText::new(format!(
            "Learn Lv {}   |   {}   |   Spell #{}",
            sp.learn_level, cd, sp.spell_id
        ))
        .size(11.0)
        .color(GOLD),
    );
    if !sp.description.is_empty() {
        ui.separator();
        ui.label(RichText::new(&sp.description).size(12.0).color(TEXT_MAIN));
    }
}

#[allow(dead_code)]
pub fn render_spell_tooltip(ui: &mut Ui, sp: &SpellSummary) {
    ui.set_max_width(340.0);
    let title = if sp.subtext.is_empty() {
        sp.name.clone()
    } else {
        format!("{} ({})", sp.name, sp.subtext)
    };
    ui.label(RichText::new(title).strong().size(14.0).color(VIOLET_ACCENT));
    ui.label(
        RichText::new(format!("Spell #{} · Lv {}", sp.id, sp.spell_level))
            .size(11.0)
            .color(GOLD),
    );
    if !sp.description.is_empty() {
        ui.separator();
        ui.label(RichText::new(&sp.description).size(12.0).color(TEXT_MAIN));
    }
    if !sp.aura_desc.is_empty() && sp.aura_desc != sp.description {
        ui.label(RichText::new(format!("Aura: {}", sp.aura_desc)).size(11.0).color(TEXT_MUTED));
    }
}

pub fn render_talent_tooltip(ui: &mut Ui, tal: &TalentNode, current_pts: i32) {
    ui.set_max_width(360.0);
    ui.label(RichText::new(&tal.name).strong().size(14.0).color(GOLD));
    ui.label(
        RichText::new(format!(
            "{} · {} | Rank {}/{} | Tier {} Col {} | ID #{}",
            tal.class_name,
            tal.tab_name,
            current_pts,
            tal.max_rank,
            tal.tier_id + 1,
            tal.column_index + 1,
            tal.id
        ))
        .size(11.0)
        .color(TEXT_MUTED),
    );
    if tal.prereq_talent_id > 0 {
        ui.label(
            RichText::new(format!("Requires Talent #{}", tal.prereq_talent_id))
                .size(11.0)
                .color(theme::WARN_AMBER),
        );
    }
    if !tal.summary_desc.is_empty() {
        ui.separator();
        ui.label(RichText::new(&tal.summary_desc).size(12.0).color(TEXT_MAIN));
    }
    ui.add_space(4.0);
    ui.label(
        RichText::new("Left-click: +1 point  |  Right-click: -1 point")
            .size(10.5)
            .italics()
            .color(TEXT_MUTED),
    );
}

pub fn render_racial_tooltip(ui: &mut Ui, r: &RacialAbility) {
    ui.set_max_width(340.0);
    ui.label(RichText::new(&r.name).strong().size(13.5).color(GOLD));
    ui.label(
        RichText::new(format!(
            "{} ({}) · {}{}",
            r.race_name,
            r.faction,
            r.kind,
            r.spell_id
                .map(|id| format!(" · Spell #{id}"))
                .unwrap_or_default()
        ))
        .size(11.0)
        .color(TEXT_MUTED),
    );
    if r.cooldown_sec.is_some() || r.duration_sec.is_some() {
        ui.label(
            RichText::new(format!(
                "CD: {}   |   Duration: {}",
                r.cooldown_sec
                    .map(|c| format!("{c:.0}s"))
                    .unwrap_or_else(|| "Passive/None".into()),
                r.duration_sec
                    .map(|d| format!("{d:.0}s"))
                    .unwrap_or_else(|| "—".into())
            ))
            .size(11.0)
            .color(theme::VERIFIED_GREEN),
        );
    }
    if !r.description.is_empty() {
        ui.separator();
        ui.label(RichText::new(&r.description).size(12.0).color(TEXT_MAIN));
    }
}
