#![allow(dead_code)]
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, RichText, Shadow, Stroke, Style, Visuals};
use std::sync::Arc;

// ═══════════════════════════════════════════════════════════════════════════════
//  THE FOREVER GRIMOIRE — COLLECTOR'S EDITION LUXURY PALETTE
//  Obsidian Void · Forged Antique Gold · Arcane Violet · Warm Ivory
// ═══════════════════════════════════════════════════════════════════════════════

pub const BG_VOID: Color32 = Color32::from_rgb(10, 7, 16);        // #0a0710 deepest obsidian
pub const BG_DARK: Color32 = Color32::from_rgb(16, 11, 25);       // #100b19 sidebar / topbar
pub const BG_PANEL: Color32 = Color32::from_rgb(14, 10, 22);      // #0e0a16 central canvas
pub const BG_CARD: Color32 = Color32::from_rgb(23, 17, 36);       // #171124 elevated card
pub const BG_CARD_ALT: Color32 = Color32::from_rgb(19, 14, 30);   // #130e1e recessed card
pub const BG_INPUT: Color32 = Color32::from_rgb(13, 9, 21);       // #0d0915 recessed input
pub const BG_TOOLTIP: Color32 = Color32::from_rgba_premultiplied(11, 8, 20, 248);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(55, 42, 79);
pub const BORDER_GOLD: Color32 = Color32::from_rgb(156, 122, 58);
pub const GOLD_DIM: Color32 = Color32::from_rgb(126, 97, 38);
pub const GOLD: Color32 = Color32::from_rgb(226, 190, 104);       // #e2be68 forged gold
pub const GOLD_BRIGHT: Color32 = Color32::from_rgb(248, 226, 158);// #f8e29e illuminated gold
pub const VIOLET_DEEP: Color32 = Color32::from_rgb(76, 36, 132);
pub const VIOLET_ACCENT: Color32 = Color32::from_rgb(176, 124, 252);

pub const TEXT_MAIN: Color32 = Color32::from_rgb(242, 237, 228);  // Warm parchment ivory
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(186, 176, 204);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(126, 116, 148);

pub const ALLIANCE_BLUE: Color32 = Color32::from_rgb(74, 158, 255);
pub const ALLIANCE_BG: Color32 = Color32::from_rgb(16, 33, 64);
pub const HORDE_RED: Color32 = Color32::from_rgb(236, 76, 82);
pub const HORDE_BG: Color32 = Color32::from_rgb(58, 17, 24);
pub const VERIFIED_GREEN: Color32 = Color32::from_rgb(52, 211, 134);
pub const WARN_AMBER: Color32 = Color32::from_rgb(245, 178, 56);

pub fn display_family() -> FontFamily {
    FontFamily::Name("display".into())
}

pub fn semibold_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn display_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, display_family()))
        .color(color)
}

pub fn semi_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, semibold_family()))
        .color(color)
}

pub fn body_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, FontFamily::Proportional))
        .color(color)
}

pub fn mono_text(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, FontFamily::Monospace))
        .color(color)
}

pub fn quality_color(q: i32) -> Color32 {
    match q {
        0 => Color32::from_rgb(157, 157, 157),
        1 => Color32::from_rgb(243, 241, 236),
        2 => Color32::from_rgb(38, 240, 72),
        3 => Color32::from_rgb(66, 165, 255),
        4 => Color32::from_rgb(194, 108, 255),
        5 => Color32::from_rgb(255, 154, 42),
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

pub fn faction_bg(faction: &str) -> Color32 {
    if faction.eq_ignore_ascii_case("Alliance") {
        ALLIANCE_BG
    } else if faction.eq_ignore_ascii_case("Horde") {
        HORDE_BG
    } else {
        BG_CARD
    }
}

pub fn class_color(class_name: &str) -> Color32 {
    match class_name.to_lowercase().as_str() {
        "warrior" => Color32::from_rgb(208, 166, 120),
        "paladin" => Color32::from_rgb(245, 148, 194),
        "hunter" => Color32::from_rgb(174, 218, 118),
        "rogue" => Color32::from_rgb(255, 244, 112),
        "priest" => Color32::from_rgb(242, 242, 248),
        "shaman" => Color32::from_rgb(38, 158, 255),
        "mage" => Color32::from_rgb(108, 208, 245),
        "warlock" => Color32::from_rgb(168, 144, 245),
        "druid" => Color32::from_rgb(255, 134, 24),
        _ => GOLD,
    }
}

pub fn install_fonts_and_theme(ctx: &egui::Context) {
    // Embed lightweight static OFL fonts (Cinzel Bold 45KB, Inter 317KB+318KB, JetBrainsMono 109KB)
    let mut fonts = FontDefinitions::empty();
    fonts.font_data.insert(
        "cinzel_bold".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Cinzel-Bold.ttf"))),
    );
    fonts.font_data.insert(
        "inter_regular".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf"))),
    );
    fonts.font_data.insert(
        "inter_semibold".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Inter-SemiBold.ttf"))),
    );
    fonts.font_data.insert(
        "jb_mono".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"))),
    );

    fonts
        .families
        .insert(FontFamily::Proportional, vec!["inter_regular".into(), "inter_semibold".into()]);
    fonts
        .families
        .insert(FontFamily::Monospace, vec!["jb_mono".into(), "inter_regular".into()]);
    fonts
        .families
        .insert(display_family(), vec!["cinzel_bold".into(), "inter_semibold".into()]);
    fonts
        .families
        .insert(semibold_family(), vec!["inter_semibold".into(), "inter_regular".into()]);

    ctx.set_fonts(fonts);

    let mut style = Style::default();
    let mut vis = Visuals::dark();
    vis.panel_fill = BG_PANEL;
    vis.window_fill = BG_DARK;
    vis.faint_bg_color = Color32::from_rgb(20, 15, 32);
    vis.extreme_bg_color = BG_INPUT;
    vis.code_bg_color = Color32::from_rgb(14, 10, 24);
    vis.selection.bg_fill = Color32::from_rgb(86, 48, 146);
    vis.selection.stroke = Stroke::new(1.0_f32, GOLD);

    vis.widgets.noninteractive.bg_fill = BG_CARD;
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    vis.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_MAIN);
    vis.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    vis.widgets.inactive.bg_fill = Color32::from_rgb(28, 21, 44);
    vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(26, 19, 41);
    vis.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(66, 51, 92));
    vis.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_MAIN);
    vis.widgets.inactive.corner_radius = CornerRadius::same(6);

    vis.widgets.hovered.bg_fill = Color32::from_rgb(44, 33, 68);
    vis.widgets.hovered.weak_bg_fill = Color32::from_rgb(40, 30, 62);
    vis.widgets.hovered.bg_stroke = Stroke::new(1.1_f32, GOLD);
    vis.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, GOLD_BRIGHT);
    vis.widgets.hovered.corner_radius = CornerRadius::same(6);

    vis.widgets.active.bg_fill = Color32::from_rgb(64, 44, 102);
    vis.widgets.active.weak_bg_fill = Color32::from_rgb(58, 40, 94);
    vis.widgets.active.bg_stroke = Stroke::new(1.3_f32, GOLD_BRIGHT);
    vis.widgets.active.fg_stroke = Stroke::new(1.0_f32, GOLD_BRIGHT);
    vis.widgets.active.corner_radius = CornerRadius::same(6);

    vis.window_corner_radius = CornerRadius::same(8);
    vis.window_stroke = Stroke::new(1.2_f32, BORDER_GOLD);
    vis.window_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 2,
        color: Color32::from_black_alpha(170),
    };
    vis.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 2,
        color: Color32::from_black_alpha(200),
    };

    style.visuals = vis;
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(14);
    style.spacing.scroll.bar_width = 7.0;
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(14))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: Color32::from_black_alpha(90),
        })
}

pub fn gilded_card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgb(24, 17, 38))
        .stroke(Stroke::new(1.1_f32, BORDER_GOLD))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(14))
        .shadow(Shadow {
            offset: [0, 3],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(120),
        })
}

pub fn recessed_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD_ALT)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 34, 64)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(10))
}

pub fn badge(ui: &mut egui::Ui, label: &str, color: Color32) {
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 30);
    let stroke_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 175);
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke_col))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.add(egui::Label::new(semi_text(label, 10.5, color)).extend());
        });
}

pub fn pill_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let (fill, stroke, text_col) = if active {
        (
            Color32::from_rgb(66, 40, 108),
            Stroke::new(1.2_f32, GOLD),
            GOLD_BRIGHT,
        )
    } else {
        (
            Color32::from_rgb(26, 19, 40),
            Stroke::new(1.0_f32, BORDER_SUBTLE),
            TEXT_SECONDARY,
        )
    };
    ui.add(
        egui::Button::new(semi_text(label, 12.0, text_col))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(6)),
    )
}
