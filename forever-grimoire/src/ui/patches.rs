use crate::db::GrimoireDb;
use crate::models::HotfixEntry;
use crate::theme::{self, GOLD, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::leveling::render_readable_json;
use egui::{RichText, ScrollArea, Ui};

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
        // Provenance card: VERIFIED strictly ABOVE COLLECTED!
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("PATCHES, HOTFIXES & DATA PROVENANCE").strong().size(15.0).color(GOLD));
                theme::badge(ui, &format!("LIVE {}", db.meta.live_build), VERIFIED_GREEN);
                theme::badge(ui, &format!("PTR {}", db.meta.ptr_build), VIOLET_ACCENT);
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Verified:  {}  ({})",
                    db.meta.verified_at, db.meta.verified_at_utc
                ))
                .strong()
                .size(12.0)
                .color(VERIFIED_GREEN),
            );
            ui.label(
                RichText::new(format!(
                    "Collected: {}  ({})",
                    db.meta.collected_at, db.meta.collected_at_utc
                ))
                .size(11.5)
                .color(TEXT_MUTED),
            );
            ui.label(
                RichText::new(format!(
                    "Latest Official Blizzard Hotfix: {}",
                    db.meta.latest_hotfix_label
                ))
                .size(11.5)
                .color(WARN_AMBER),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.selectable_label(self.sub_tab == 0, "Official Hotfixes (28) & Blue Posts (40)").clicked() {
                    self.sub_tab = 0;
                }
                if ui.selectable_label(self.sub_tab == 1, "PTR 1.60.2 vs Live 1.60.1 Diff").clicked() {
                    self.sub_tab = 1;
                }
                if ui.selectable_label(self.sub_tab == 2, "2026–2027 Content Roadmap").clicked() {
                    self.sub_tab = 2;
                }
            });
        });

        ui.add_space(6.0);
        match self.sub_tab {
            0 => self.show_hotfix_browser(ui, db),
            1 => {
                if let Some(diff) = db.kv_doc("ptr_1602_diff").cloned() {
                    ScrollArea::vertical().id_salt("ptr_diff_scroll").show(ui, |ui| {
                        theme::card_frame().show(ui, |ui| {
                            ui.label(
                                RichText::new("PTR 1.60.2.71347 vs Live 1.60.1.71542 DB2 Diff")
                                    .strong()
                                    .size(15.0)
                                    .color(VIOLET_ACCENT),
                            );
                            ui.separator();
                            render_readable_json(ui, &diff, 0);
                        });
                    });
                }
            }
            2 => {
                if let Some(rm) = db.kv_doc("roadmap_2026_2027").cloned() {
                    ScrollArea::vertical().id_salt("roadmap_2627_scroll").show(ui, |ui| {
                        theme::card_frame().show(ui, |ui| {
                            ui.label(
                                RichText::new("Official World of Warcraft: Forever 2026–2027 Roadmap")
                                    .strong()
                                    .size(15.0)
                                    .color(GOLD),
                            );
                            ui.separator();
                            render_readable_json(ui, &rm, 0);
                        });
                    });
                }
            }
            _ => {}
        }
    }

    fn show_hotfix_browser(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        ui.horizontal_wrapped(|ui| {
            for (sf, lbl) in [
                ("All", "All (68)"),
                ("hotfix_thread_2403040", "Master Hotfix Thread 2403040 (28)"),
                ("blizzard_blue_post", "Official Blue Posts (40)"),
            ] {
                if ui.selectable_label(self.source_filter == sf, lbl).clicked() {
                    self.source_filter = sf.to_string();
                }
            }
            ui.separator();
            ui.label("FTS5 Search:");
            ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("e.g. Black Lotus, Penance, Skyborne, Umbrinoth..."));
        });

        let key = (self.source_filter.clone(), self.query.clone());
        if self.cache_key != key {
            self.results = db.search_hotfixes(&self.source_filter, &self.query);
            self.cache_key = key;
            if self.selected_id.is_empty() || !self.results.iter().any(|r| r.id == self.selected_id) {
                self.selected_id = self.results.first().map(|r| r.id.clone()).unwrap_or_default();
            }
        }

        ui.add_space(6.0);
        ui.columns(2, |cols| {
            cols[0].vertical(|ui| {
                ScrollArea::vertical().id_salt("hf_list_scroll").show(ui, |ui| {
                    for hf in &self.results {
                        let is_sel = hf.id == self.selected_id;
                        let date_short = hf.created_at.chars().take(10).collect::<String>();
                        let tag = if hf.source_type == "hotfix_thread_2403040" { "HF" } else { "BLUE" };
                        let resp = ui.selectable_label(
                            is_sel,
                            RichText::new(format!("[{tag} · {date_short}] {}", hf.title))
                                .color(if is_sel { GOLD } else { TEXT_MAIN }),
                        );
                        if resp.clicked() {
                            self.selected_id = hf.id.clone();
                        }
                    }
                });
            });
            cols[1].vertical(|ui| {
                ScrollArea::vertical().id_salt("hf_detail_scroll").show(ui, |ui| {
                    let Some(hf) = self.results.iter().find(|r| r.id == self.selected_id) else {
                        ui.label("Select a hotfix or official blue post to read verbatim.");
                        return;
                    };
                    theme::card_frame().show(ui, |ui| {
                        ui.label(RichText::new(&hf.title).strong().size(15.0).color(GOLD));
                        ui.label(
                            RichText::new(format!(
                                "By {}  |  {}  |  Topic #{} Post #{}",
                                hf.username, hf.created_at, hf.topic_id, hf.post_number
                            ))
                            .size(11.0)
                            .color(TEXT_MUTED),
                        );
                        ui.separator();
                        ui.label(RichText::new(&hf.text).size(12.0).color(TEXT_MAIN));
                    });
                });
            });
        });
    }
}
