use crate::theme::{self, ALLIANCE_BLUE, BORDER_GOLD, GOLD, GOLD_BRIGHT, HORDE_RED, TEXT_MUTED, VIOLET_ACCENT};
use egui::epaint::{Mesh, Vertex};
use egui::{pos2, vec2, Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui};

/// Smooth GPU-interpolated vertical gradient fill
pub fn paint_vertical_gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    let uv = egui::epaint::WHITE_UV;
    mesh.vertices.push(Vertex { pos: rect.left_top(), uv, color: top });
    mesh.vertices.push(Vertex { pos: rect.right_top(), uv, color: top });
    mesh.vertices.push(Vertex { pos: rect.right_bottom(), uv, color: bottom });
    mesh.vertices.push(Vertex { pos: rect.left_bottom(), uv, color: bottom });
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));
}

/// Smooth GPU-interpolated horizontal gradient fill
pub fn paint_horizontal_gradient(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = Mesh::default();
    let uv = egui::epaint::WHITE_UV;
    mesh.vertices.push(Vertex { pos: rect.left_top(), uv, color: left });
    mesh.vertices.push(Vertex { pos: rect.right_top(), uv, color: right });
    mesh.vertices.push(Vertex { pos: rect.right_bottom(), uv, color: right });
    mesh.vertices.push(Vertex { pos: rect.left_bottom(), uv, color: left });
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));
}

/// Layered soft ambient radial glow (zero texture bytes, pure vector)
pub fn paint_radial_glow(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let steps = 5;
    for i in (1..=steps).rev() {
        let t = i as f32 / steps as f32;
        let alpha = ((1.0 - t * 0.72) * color.a() as f32 / steps as f32).clamp(1.0, 255.0) as u8;
        let c = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
        painter.circle_filled(center, radius * t, c);
    }
}

/// Collector's-edition double-bordered ornate frame with corner diamond filigree & top gold sheen
pub fn paint_ornate_frame(painter: &Painter, rect: Rect, accent: Color32) {
    let outer_gold = Color32::from_rgba_unmultiplied(GOLD.r(), GOLD.g(), GOLD.b(), 155);
    let inner_line = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 85);
    let sheen = Color32::from_rgba_unmultiplied(GOLD_BRIGHT.r(), GOLD_BRIGHT.g(), GOLD_BRIGHT.b(), 95);

    painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.2_f32, outer_gold), egui::StrokeKind::Inside);
    painter.rect_stroke(
        rect.shrink(3.5),
        CornerRadius::same(5),
        Stroke::new(0.7_f32, inner_line),
        egui::StrokeKind::Inside,
    );
    // Top specular highlight line
    painter.line_segment(
        [pos2(rect.left() + 14.0, rect.top() + 1.0), pos2(rect.right() - 14.0, rect.top() + 1.0)],
        Stroke::new(1.0_f32, sheen),
    );
    // 4 engraved corner diamonds
    for pt in [
        pos2(rect.left() + 7.0, rect.top() + 7.0),
        pos2(rect.right() - 7.0, rect.top() + 7.0),
        pos2(rect.left() + 7.0, rect.bottom() - 7.0),
        pos2(rect.right() - 7.0, rect.bottom() - 7.0),
    ] {
        paint_diamond(painter, pt, 3.0, GOLD);
    }
}

pub fn paint_diamond(painter: &Painter, c: Pos2, r: f32, color: Color32) {
    let pts = vec![
        pos2(c.x, c.y - r),
        pos2(c.x + r, c.y),
        pos2(c.x, c.y + r),
        pos2(c.x - r, c.y),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Illuminated antique-gold filigree divider with center jewel
pub fn gold_divider(ui: &mut Ui) {
    let width = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 10.0), Sense::hover());
    let painter = ui.painter();
    let cy = rect.center().y;
    let cx = rect.center().x;
    let half = (width * 0.5 - 8.0).max(10.0);
    let line_left = Rect::from_min_max(pos2(rect.left(), cy - 0.5), pos2(cx - 7.0, cy + 0.5));
    let line_right = Rect::from_min_max(pos2(cx + 7.0, cy - 0.5), pos2(rect.right(), cy + 0.5));
    let transparent_gold = Color32::from_rgba_unmultiplied(GOLD.r(), GOLD.g(), GOLD.b(), 0);
    let bright_gold = Color32::from_rgba_unmultiplied(GOLD.r(), GOLD.g(), GOLD.b(), 180);
    if half > 12.0 {
        paint_horizontal_gradient(painter, line_left, transparent_gold, bright_gold);
        paint_horizontal_gradient(painter, line_right, bright_gold, transparent_gold);
    }
    paint_diamond(painter, pos2(cx, cy), 3.6, GOLD_BRIGHT);
    paint_diamond(painter, pos2(cx, cy), 1.6, theme::VIOLET_DEEP);
}

/// Custom vector Alliance / Horde crest medallion (zero emoji tofu!)
pub fn paint_faction_crest(painter: &Painter, center: Pos2, radius: f32, faction: &str) {
    let is_alliance = faction.eq_ignore_ascii_case("Alliance");
    let (bg, rim, emblem) = if is_alliance {
        (Color32::from_rgb(16, 40, 86), GOLD, ALLIANCE_BLUE)
    } else if faction.eq_ignore_ascii_case("Horde") {
        (Color32::from_rgb(72, 16, 22), GOLD, HORDE_RED)
    } else {
        (Color32::from_rgb(38, 28, 60), GOLD, VIOLET_ACCENT)
    };
    paint_radial_glow(painter, center, radius * 1.45, Color32::from_rgba_unmultiplied(emblem.r(), emblem.g(), emblem.b(), 65));
    painter.circle_filled(center, radius, bg);
    painter.circle_stroke(center, radius, Stroke::new(1.5_f32, rim));
    painter.circle_stroke(center, radius - 2.5, Stroke::new(0.8_f32, emblem));

    if is_alliance {
        // Stylized shield + gold crown diamond
        let r = radius * 0.52;
        let shield = vec![
            pos2(center.x - r * 0.85, center.y - r * 0.7),
            pos2(center.x + r * 0.85, center.y - r * 0.7),
            pos2(center.x + r * 0.75, center.y + r * 0.2),
            pos2(center.x, center.y + r * 0.95),
            pos2(center.x - r * 0.75, center.y + r * 0.2),
        ];
        painter.add(Shape::convex_polygon(shield, emblem, Stroke::new(1.0_f32, GOLD_BRIGHT)));
        paint_diamond(painter, pos2(center.x, center.y - r * 0.1), r * 0.34, GOLD_BRIGHT);
    } else {
        // Stylized Horde angular crimson crest + inner gold fang
        let r = radius * 0.56;
        let crest = vec![
            pos2(center.x, center.y - r),
            pos2(center.x + r * 0.88, center.y - r * 0.2),
            pos2(center.x + r * 0.55, center.y + r * 0.9),
            pos2(center.x - r * 0.55, center.y + r * 0.9),
            pos2(center.x - r * 0.88, center.y - r * 0.2),
        ];
        painter.add(Shape::convex_polygon(crest, emblem, Stroke::new(1.0_f32, GOLD_BRIGHT)));
        paint_diamond(painter, pos2(center.x, center.y + r * 0.05), r * 0.35, Color32::from_rgb(38, 8, 12));
        paint_diamond(painter, pos2(center.x, center.y + r * 0.05), r * 0.18, GOLD_BRIGHT);
    }
}

/// Crisp custom vector icons for sidebar chapters & top search (100% crisp at any DPI, zero tofu boxes)
pub fn paint_chapter_icon(painter: &Painter, c: Pos2, r: f32, idx: usize, color: Color32) {
    let st = Stroke::new(1.4_f32, color);
    match idx {
        0 => {
            // Character Shield
            let pts = vec![
                pos2(c.x - r * 0.75, c.y - r * 0.75),
                pos2(c.x + r * 0.75, c.y - r * 0.75),
                pos2(c.x + r * 0.65, c.y + r * 0.15),
                pos2(c.x, c.y + r * 0.9),
                pos2(c.x - r * 0.65, c.y + r * 0.15),
            ];
            painter.add(Shape::convex_polygon(pts, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 35), st));
            paint_diamond(painter, c, r * 0.25, color);
        }
        1 => {
            // Talents 4-point Arcane Star
            let pts = vec![
                pos2(c.x, c.y - r * 0.95),
                pos2(c.x + r * 0.28, c.y - r * 0.28),
                pos2(c.x + r * 0.95, c.y),
                pos2(c.x + r * 0.28, c.y + r * 0.28),
                pos2(c.x, c.y + r * 0.95),
                pos2(c.x - r * 0.28, c.y + r * 0.28),
                pos2(c.x - r * 0.95, c.y),
                pos2(c.x - r * 0.28, c.y - r * 0.28),
            ];
            painter.add(Shape::closed_line(pts, st));
            painter.circle_filled(c, r * 0.18, color);
        }
        2 => {
            // Gear / Crown
            let pts = vec![
                pos2(c.x - r * 0.85, c.y + r * 0.55),
                pos2(c.x - r * 0.85, c.y - r * 0.35),
                pos2(c.x - r * 0.3, c.y + r * 0.05),
                pos2(c.x, c.y - r * 0.7),
                pos2(c.x + r * 0.3, c.y + r * 0.05),
                pos2(c.x + r * 0.85, c.y - r * 0.35),
                pos2(c.x + r * 0.85, c.y + r * 0.55),
            ];
            painter.add(Shape::closed_line(pts, st));
        }
        3 => {
            // Leveling Compass
            painter.circle_stroke(c, r * 0.85, st);
            paint_diamond(painter, c, r * 0.42, color);
        }
        4 => {
            // World / Dungeon Portal
            painter.circle_stroke(c, r * 0.85, st);
            painter.circle_stroke(c, r * 0.48, Stroke::new(1.1_f32, color));
            painter.circle_filled(c, r * 0.18, color);
        }
        5 => {
            // Systems / Legacy Gem
            paint_diamond(painter, c, r * 0.85, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 38));
            let pts = vec![
                pos2(c.x, c.y - r * 0.85),
                pos2(c.x + r * 0.85, c.y),
                pos2(c.x, c.y + r * 0.85),
                pos2(c.x - r * 0.85, c.y),
            ];
            painter.add(Shape::closed_line(pts, st));
            paint_diamond(painter, c, r * 0.3, color);
        }
        6 => {
            // Patches / Sealed Scroll
            let rect = Rect::from_center_size(c, vec2(r * 1.4, r * 1.6));
            painter.rect_stroke(rect, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment([pos2(rect.left() + 3.0, c.y - r * 0.3), pos2(rect.right() - 3.0, c.y - r * 0.3)], st);
            painter.line_segment([pos2(rect.left() + 3.0, c.y + r * 0.1), pos2(rect.right() - 3.0, c.y + r * 0.1)], st);
            painter.circle_filled(pos2(rect.right() - 3.5, rect.bottom() - 3.5), 2.2, GOLD_BRIGHT);
        }
        _ => {
            // Search Magnifying Glass
            let glass = pos2(c.x - r * 0.15, c.y - r * 0.15);
            painter.circle_stroke(glass, r * 0.55, st);
            painter.line_segment([pos2(glass.x + r * 0.38, glass.y + r * 0.38), pos2(c.x + r * 0.85, c.y + r * 0.85)], Stroke::new(1.8_f32, color));
        }
    }
}

/// Custom sculpted sidebar chapter button with active gold bar, hover glow & vector icon
pub fn sidebar_nav_item(ui: &mut Ui, idx: usize, title: &str, subtitle: &str, active: bool) -> Response {
    let desired = vec2(ui.available_width(), 46.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let painter = ui.painter();

    if active {
        paint_horizontal_gradient(
            painter,
            rect,
            Color32::from_rgb(56, 34, 96),
            Color32::from_rgb(26, 17, 42),
        );
        painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, BORDER_GOLD), egui::StrokeKind::Inside);
        // Left illuminated gold accent bar
        let bar = Rect::from_min_max(pos2(rect.left(), rect.top() + 5.0), pos2(rect.left() + 3.5, rect.bottom() - 5.0));
        painter.rect_filled(bar, CornerRadius::same(2), GOLD_BRIGHT);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(31, 22, 49));
        painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, Color32::from_rgb(84, 66, 112)), egui::StrokeKind::Inside);
    } else {
        painter.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(19, 13, 30));
    }

    let icon_col = if active { GOLD_BRIGHT } else if resp.hovered() { GOLD } else { VIOLET_ACCENT };
    paint_chapter_icon(painter, pos2(rect.left() + 20.0, rect.center().y), 7.5, idx, icon_col);

    let title_col = if active { GOLD_BRIGHT } else if resp.hovered() { theme::TEXT_MAIN } else { theme::TEXT_SECONDARY };
    painter.text(
        pos2(rect.left() + 36.0, rect.top() + 9.0),
        egui::Align2::LEFT_TOP,
        title,
        egui::FontId::new(12.5, theme::semibold_family()),
        title_col,
    );
    painter.text(
        pos2(rect.left() + 36.0, rect.top() + 26.0),
        egui::Align2::LEFT_TOP,
        subtitle,
        egui::FontId::new(10.0, egui::FontFamily::Proportional),
        if active { GOLD } else { TEXT_MUTED },
    );

    resp
}

/// Sculpted gilded gradient progress bar (XP bar / Gold budget bar)
pub fn gilded_progress_bar(ui: &mut Ui, frac: f32, label: &str, left_col: Color32, right_col: Color32) {
    let f = frac.clamp(0.0, 1.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(5), theme::BG_INPUT);
    if f > 0.005 {
        let fill_rect = Rect::from_min_max(
            pos2(rect.left() + 1.5, rect.top() + 1.5),
            pos2(rect.left() + 1.5 + (rect.width() - 3.0) * f, rect.bottom() - 1.5),
        );
        paint_horizontal_gradient(painter, fill_rect, left_col, right_col);
        // Specular gloss strip on top half
        let gloss = Rect::from_min_max(fill_rect.left_top(), pos2(fill_rect.right(), fill_rect.center().y));
        painter.rect_filled(gloss, CornerRadius::same(2), Color32::from_rgba_unmultiplied(255, 255, 255, 26));
    }
    painter.rect_stroke(rect, CornerRadius::same(5), Stroke::new(1.0_f32, BORDER_GOLD), egui::StrokeKind::Inside);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::new(11.5, theme::semibold_family()),
        theme::TEXT_MAIN,
    );
}
