use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

// Authentic Forsaken Grimoire obsidian + antique gold + shadow violet palette
pub const BG_DARK: Color32 = Color32::from_rgb(13, 12, 18);
pub const BG_PANEL: Color32 = Color32::from_rgb(20, 18, 28);
pub const BG_CARD: Color32 = Color32::from_rgb(28, 25, 39);
pub const BORDER_GOLD: Color32 = Color32::from_rgb(148, 118, 62);
pub const GOLD: Color32 = Color32::from_rgb(232, 197, 108);
pub const VIOLET_ACCENT: Color32 = Color32::from_rgb(168, 108, 245);
pub const TEXT_MAIN: Color32 = Color32::from_rgb(236, 232, 224);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(156, 150, 168);

pub const ALLIANCE_BLUE: Color32 = Color32::from_rgb(64, 152, 255);
pub const HORDE_RED: Color32 = Color32::from_rgb(228, 72, 72);
pub const VERIFIED_GREEN: Color32 = Color32::from_rgb(76, 214, 122);
pub const WARN_AMBER: Color32 = Color32::from_rgb(245, 178, 56);

pub fn quality_color(q: i32) -> Color32 {
    match q {
        0 => Color32::from_rgb(157, 157, 157), // Poor
        1 => Color32::from_rgb(245, 245, 245), // Common
        2 => Color32::from_rgb(30, 255, 0),    // Uncommon
        3 => Color32::from_rgb(56, 156, 255),  // Rare (brightened slightly for dark bg contrast)
        4 => Color32::from_rgb(184, 88, 255),  // Epic
        5 => Color32::from_rgb(255, 148, 32),  // Legendary
        _ => TEXT_MAIN,
    }
}

pub fn quality_label(q: i32) -> &'static str {
    match q {
        0 => "Poor",
        1 => "Common",
        2 => "Uncommon",
        3 => "Rare",
        4 => "Epic",
        5 => "Legendary",
        _ => "Item",
    }
}

pub fn faction_color(faction: &str) -> Color32 {
    if faction.eq_ignore_ascii_case("Alliance") {
        ALLIANCE_BLUE
    } else if faction.eq_ignore_ascii_case("Horde") {
        HORDE_RED
    } else {
        GOLD
    }
}

pub fn class_color(class_name: &str) -> Color32 {
    match class_name.to_lowercase().as_str() {
        "warrior" => Color32::from_rgb(199, 156, 110),
        "paladin" => Color32::from_rgb(245, 140, 186),
        "hunter" => Color32::from_rgb(171, 212, 115),
        "rogue" => Color32::from_rgb(255, 245, 105),
        "priest" => Color32::from_rgb(240, 240, 245),
        "shaman" => Color32::from_rgb(0, 144, 255),
        "mage" => Color32::from_rgb(105, 204, 240),
        "warlock" => Color32::from_rgb(158, 138, 232),
        "druid" => Color32::from_rgb(255, 125, 10),
        _ => GOLD,
    }
}

pub fn apply_grimoire_theme(ctx: &egui::Context) {
    let mut style = Style::default();
    let mut vis = Visuals::dark();
    vis.panel_fill = BG_PANEL;
    vis.window_fill = BG_DARK;
    vis.faint_bg_color = BG_CARD;
    vis.extreme_bg_color = Color32::from_rgb(9, 8, 14);
    vis.selection.bg_fill = Color32::from_rgb(92, 54, 148);
    vis.selection.stroke = Stroke::new(1.0_f32, GOLD);
    vis.widgets.noninteractive.bg_fill = BG_CARD;
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(56, 48, 72));
    vis.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_MAIN);
    vis.widgets.inactive.bg_fill = Color32::from_rgb(33, 29, 46);
    vis.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(76, 62, 92));
    vis.widgets.hovered.bg_fill = Color32::from_rgb(52, 42, 74);
    vis.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, GOLD);
    vis.widgets.active.bg_fill = Color32::from_rgb(74, 52, 112);
    vis.widgets.active.bg_stroke = Stroke::new(1.2_f32, GOLD);
    vis.window_corner_radius = CornerRadius::same(6);
    vis.window_stroke = Stroke::new(1.0_f32, BORDER_GOLD);
    style.visuals = vis;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(66, 56, 86)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(10))
}

pub fn badge(ui: &mut egui::Ui, label: &str, color: Color32) {
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36);
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, color))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).size(11.0).strong().color(color));
        });
}
