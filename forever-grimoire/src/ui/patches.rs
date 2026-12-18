use crate::db::GrimoireDb;
use crate::models::HotfixEntry;
use crate::theme::{
    self, ALLIANCE_BLUE, BORDER_GOLD, BORDER_SUBTLE, GOLD, GOLD_BRIGHT, TEXT_MAIN, TEXT_MUTED,
    TEXT_SECONDARY, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER,
};
use crate::ui::art;
use crate::ui::leveling::render_readable_json;
use egui::{pos2, vec2, Color32, CornerRadius, ScrollArea, Sense, Stroke, Ui};

pub struct PatchesViewState {
    pub sub_tab: usize, // 0=Hotfixes & Blue Posts (68), 1=PTR 1.60.2 Diff, 2=2026-2027 Roadmap
    pub source_filter: String,
    pub query: String,
    cache_key: (String, String),
    results: Vec<HotfixEntry>,
    pub selected_id: String,
}

impl Default for PatchesViewState {
    fn default() -> Self {
        Self {
            sub_tab: 0,
            source_filter: "All".into(),
            query: String::new(),
            cache_key: ("__init__".into(), String::new()),
            results: vec![],
            selected_id: String::new(),
        }
    }
}

impl PatchesViewState {
    pub fn show(&mut self, ui: &mut Ui, db: &mut GrimoireDb) {
        // ═══ ORNATE COLLECTOR'S PROVENANCE BANNER (VERIFIED strictly ABOVE COLLECTED) ═══
        let (banner_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 144.0), Sense::hover());
        {
            let p = ui.painter();
            art::paint_vertical_gradient(
                p,
                banner_rect,
                Color32::from_rgb(30, 18, 52),
                Color32::from_rgb(14, 10, 24),
            );
            art::paint_radial_glow(
                p,
                pos2(banner_rect.left() + 140.0, banner_rect.center().y),
                130.0,
                Color32::from_rgba_unmultiplied(52, 211, 134, 42),
            );
            art::paint_ornate_frame(p, banner_rect, GOLD);
        }

        let inner = banner_rect.shrink2(vec2(18.0, 14.0));
        let seal_w = 276.0_f32.min(inner.width() * 0.34);
        let left_r = egui::Rect::from_min_max(
            inner.left_top(),
            pos2((inner.right() - seal_w - 14.0).max(inner.left() + 260.0), inner.bottom()),
        );
        let right_r = egui::Rect::from_min_max(
            pos2(inner.right() - seal_w, inner.top()),
            inner.right_bottom(),
        );

        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left_r), |ui| {
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(theme::display_text(
                        "PATCHES, HOTFIXES & DATA PROVENANCE",
                        16.5,
                        GOLD_BRIGHT,
                    ));
                    ui.add_space(6.0);
                    theme::badge(ui, &format!("LIVE {}", db.meta.live_build), VERIFIED_GREEN);
                    theme::badge(ui, &format!("PTR {}", db.meta.ptr_build), VIOLET_ACCENT);
                });
                ui.add_space(5.0);
                ui.label(theme::body_text(
                    format!("Latest Official Blizzard Hotfix: {}", db.meta.latest_hotfix_label),
                    12.0,
                    WARN_AMBER,
                ));
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::pill_button(
                        ui,
                        "Official Hotfixes (28) & Blue Posts (40)",
                        self.sub_tab == 0,
                    )
                    .clicked()
                    {
                        self.sub_tab = 0;
                    }
                    if theme::pill_button(
                        ui,
                        "PTR 1.60.2 vs Live 1.60.1 Diff",
                        self.sub_tab == 1,
                    )
                    .clicked()
                    {
                        self.sub_tab = 1;
                    }
                    if theme::pill_button(
                        ui,
                        "2026–2027 Content Roadmap",
                        self.sub_tab == 2,
                    )
                    .clicked()
                    {
                        self.sub_tab = 2;
                    }
                });
            });
        });

        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right_r), |ui| {
            // Recessed Provenance Seal — VERIFIED strictly ABOVE COLLECTED
            egui::Frame::new()
                .fill(Color32::from_rgb(13, 9, 22))
                .stroke(Stroke::new(1.0_f32, BORDER_GOLD))
                .corner_radius(CornerRadius::same(7))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical(|ui| {
                        ui.label(theme::display_text("AUDIT SEAL", 10.5, GOLD));
                        ui.add_space(2.0);
                        ui.label(theme::semi_text(
                            format!("Verified:  {}", db.meta.verified_at),
                            11.0,
                            VERIFIED_GREEN,
                        ));
                        ui.label(theme::mono_text(
                            format!("UTC:       {}", db.meta.verified_at_utc),
                            9.8,
                            TEXT_SECONDARY,
                        ));
                        ui.add_space(3.0);
                        ui.label(theme::body_text(
                            format!("Collected: {}", db.meta.collected_at),
                            10.5,
                            TEXT_MUTED,
                        ));
                        ui.label(theme::mono_text(
                            format!("UTC:       {}", db.meta.collected_at_utc),
                            9.8,
                            TEXT_MUTED,
                        ));
                    });
                });
        });

        ui.add_space(8.0);
        match self.sub_tab {
            0 => self.show_hotfix_browser(ui, db),
            1 => {
                if let Some(diff) = db.kv_doc("ptr_1602_diff").cloned() {
                    ScrollArea::vertical().id_salt("ptr_diff_scroll").show(ui, |ui| {
                        theme::gilded_card_frame().show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(theme::display_text(
                                    "PTR 1.60.2.71347 VS LIVE 1.60.1.71542 DB2 DIFF",
                                    15.5,
                                    VIOLET_ACCENT,
                                ));
                                theme::badge(ui, "+1 Table · 620 Total", GOLD);
                                theme::badge(ui, "SkillLine 3032 Freelance Crafting", VERIFIED_GREEN);
                            });
                            art::gold_divider(ui);
                            render_readable_json(ui, &diff, 0);
                        });
                    });
                }
            }
            2 => {
                if let Some(rm) = db.kv_doc("roadmap_2026_2027").cloned() {
                    ScrollArea::vertical().id_salt("roadmap_2627_scroll").show(ui, |ui| {
                        // Highlighted 3-Phase Horizon Strip
                        ui.columns(3, |cols| {
                            roadmap_card(
                                &mut cols[0],
                                "HARDCORE REALMS",
                                "Feb 4, 2027 · 15:00 PST / 23:00 GMT",
                                "Official Hardcore launch for World of Warcraft: Forever",
                                WARN_AMBER,
                            );
                            roadmap_card(
                                &mut cols[1],
                                "SPRING 2027",
                                "Phase 2 Content Wave",
                                "Next raid tier, expanded zones, class & profession updates",
                                VIOLET_ACCENT,
                            );
                            roadmap_card(
                                &mut cols[2],
                                "SUMMER 2027",
                                "Major Expansion Milestone",
                                "Endgame progression & long-horizon Forever content",
                                VERIFIED_GREEN,
                            );
                        });
                        ui.add_space(8.0);
                        theme::gilded_card_frame().show(ui, |ui| {
                            ui.label(theme::display_text(
                                "OFFICIAL WORLD OF WARCRAFT: FOREVER 2026–2027 ROADMAP",
                                15.0,
                                GOLD_BRIGHT,
                            ));
                            art::gold_divider(ui);
                            render_readable_json(ui, &rm, 0);
                        });
                    });
                }
            }
            _ => {}
        }
    }

    fn show_hotfix_browser(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (sf, lbl) in [
                    ("All", "All Official Posts (68)"),
                    ("hotfix_thread_2403040", "Master Hotfix Thread 2403040 (28)"),
                    ("blizzard_blue_post", "Blizzard Blue Posts (40)"),
                ] {
                    if theme::pill_button(ui, lbl, self.source_filter == sf).clicked() {
                        self.source_filter = sf.to_string();
                    }
                }
                ui.add_space(10.0);
                ui.label(theme::semi_text("FTS5 Search:", 12.0, GOLD));
                ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .desired_width(270.0)
                        .hint_text("e.g. Black Lotus, Penance, Skyborne, Umbrinoth..."),
                );
            });
        });

        let key = (self.source_filter.clone(), self.query.clone());
        if self.cache_key != key {
            self.results = db.search_hotfixes(&self.source_filter, &self.query);
            self.cache_key = key;
            if self.selected_id.is_empty() || !self.results.iter().any(|r| r.id == self.selected_id) {
                self.selected_id = self.results.first().map(|r| r.id.clone()).unwrap_or_default();
            }
        }

        ui.add_space(8.0);
        let total_w = ui.available_width();
        let left_w = 370.0_f32.min(total_w * 0.38);
        let right_w = (total_w - left_w - 12.0).max(320.0);
        let avail_h = ui.available_height();

        ui.horizontal_top(|ui| {
            // LEFT: Sculpted Post List
            ui.allocate_ui_with_layout(
                vec2(left_w, avail_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    theme::card_frame().show(ui, |ui| {
                        ui.label(theme::display_text(
                            format!("DISPATCHES ({})", self.results.len()),
                            12.0,
                            GOLD,
                        ));
                        art::gold_divider(ui);
                        ScrollArea::vertical()
                            .id_salt("hf_list_scroll")
                            .max_height((ui.available_height() - 6.0).max(200.0))
                            .show(ui, |ui| {
                                for hf in &self.results {
                                    let is_sel = hf.id == self.selected_id;
                                    let is_hf = hf.source_type == "hotfix_thread_2403040";
                                    let date_short: String = hf.created_at.chars().take(10).collect();
                                    let accent = if is_hf { WARN_AMBER } else { ALLIANCE_BLUE };
                                    let tag = if is_hf { "HOTFIX" } else { "BLUE POST" };

                                    let desired = vec2(ui.available_width(), 50.0);
                                    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
                                    let p = ui.painter();

                                    if is_sel {
                                        art::paint_horizontal_gradient(
                                            p,
                                            rect,
                                            Color32::from_rgb(54, 34, 92),
                                            Color32::from_rgb(24, 17, 38),
                                        );
                                        p.rect_stroke(
                                            rect,
                                            CornerRadius::same(6),
                                            Stroke::new(1.1_f32, BORDER_GOLD),
                                            egui::StrokeKind::Inside,
                                        );
                                        let bar = egui::Rect::from_min_max(
                                            pos2(rect.left(), rect.top() + 5.0),
                                            pos2(rect.left() + 3.5, rect.bottom() - 5.0),
                                        );
                                        p.rect_filled(bar, CornerRadius::same(2), accent);
                                    } else if resp.hovered() {
                                        p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(33, 24, 52));
                                        p.rect_stroke(
                                            rect,
                                            CornerRadius::same(6),
                                            Stroke::new(1.0_f32, BORDER_SUBTLE),
                                            egui::StrokeKind::Inside,
                                        );
                                    } else {
                                        p.rect_filled(rect, CornerRadius::same(6), theme::BG_CARD_ALT);
                                    }

                                    let short_title = if hf.title.chars().count() > 42 {
                                        format!("{}...", hf.title.chars().take(41).collect::<String>())
                                    } else {
                                        hf.title.clone()
                                    };
                                    p.text(
                                        pos2(rect.left() + 12.0, rect.top() + 8.0),
                                        egui::Align2::LEFT_TOP,
                                        short_title,
                                        egui::FontId::new(12.0, theme::semibold_family()),
                                        if is_sel { GOLD_BRIGHT } else { TEXT_MAIN },
                                    );
                                    p.text(
                                        pos2(rect.left() + 12.0, rect.top() + 28.0),
                                        egui::Align2::LEFT_TOP,
                                        format!("{tag}  ·  {date_short}  ·  {}", hf.username),
                                        egui::FontId::new(10.0, egui::FontFamily::Proportional),
                                        accent,
                                    );
                                    if resp.clicked() {
                                        self.selected_id = hf.id.clone();
                                    }
                                    ui.add_space(4.0);
                                }
                            });
                    });
                },
            );

            ui.add_space(10.0);

            // RIGHT: Verbatim Official Blizzard Reader
            ui.allocate_ui_with_layout(
                vec2(right_w, avail_h),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ScrollArea::vertical().id_salt("hf_detail_scroll").show(ui, |ui| {
                        let Some(hf) = self.results.iter().find(|r| r.id == self.selected_id) else {
                            theme::card_frame().show(ui, |ui| {
                                ui.label(theme::body_text(
                                    "Select a hotfix or official blue post to read verbatim.",
                                    12.5,
                                    TEXT_MUTED,
                                ));
                            });
                            return;
                        };
                        let is_hf = hf.source_type == "hotfix_thread_2403040";
                        theme::gilded_card_frame().show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                theme::badge(
                                    ui,
                                    if is_hf { "OFFICIAL HOTFIX" } else { "BLIZZARD BLUE POST" },
                                    if is_hf { WARN_AMBER } else { ALLIANCE_BLUE },
                                );
                                theme::badge(ui, &format!("Topic #{}", hf.topic_id), VIOLET_ACCENT);
                                theme::badge(ui, &format!("Post #{}", hf.post_number), GOLD);
                            });
                            ui.add_space(6.0);
                            ui.label(theme::display_text(&hf.title, 16.5, GOLD_BRIGHT));
                            ui.label(theme::mono_text(
                                format!("Posted by {}  ·  {}", hf.username, hf.created_at),
                                11.0,
                                TEXT_MUTED,
                            ));
                            art::gold_divider(ui);
                            ui.label(theme::body_text(&hf.text, 12.5, TEXT_MAIN));
                        });
                    });
                },
            );
        });
    }
}

fn roadmap_card(ui: &mut Ui, title: &str, date: &str, desc: &str, accent: Color32) {
    egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(Stroke::new(1.1_f32, accent))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::badge(ui, title, accent);
            ui.add_space(4.0);
            ui.label(theme::semi_text(date, 12.5, GOLD_BRIGHT));
            ui.add_space(2.0);
            ui.label(theme::body_text(desc, 11.5, TEXT_SECONDARY));
        });
}
