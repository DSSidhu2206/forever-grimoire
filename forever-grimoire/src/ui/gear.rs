use crate::db::GrimoireDb;
use crate::models::{BisListSummary, ItemSetSummary, ItemSummary};
use crate::state::UserState;
use crate::theme::{self, GOLD, TEXT_MAIN, TEXT_MUTED, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::tooltips;
use egui::{RichText, ScrollArea, Ui};
use serde_json::Value;

pub struct GearViewState {
    pub sub_tab: usize, // 0=Spec BiS (Lv40/60), 1=19,470 Item Browser, 2=545 Item Sets
    // BiS state
    cached_bis_class: String,
    bis_lists: Vec<BisListSummary>,
    selected_bis_id: i64,
    cached_bis_detail: Option<Value>,
    // Item browser state
    pub item_query: String,
    pub min_quality: i32,
    pub slot_filter: Option<i32>,
    pub min_req: i32,
    pub max_req: i32,
    items_cache_key: (String, i32, Option<i32>, i32, i32),
    items_results: Vec<ItemSummary>,
    // Item sets state
    pub set_query: String,
    sets_cache_key: String,
    sets_results: Vec<ItemSetSummary>,
    selected_set_id: Option<i32>,
    selected_set_detail: Option<Value>,
}

impl Default for GearViewState {
    fn default() -> Self {
        Self {
            sub_tab: 0,
            cached_bis_class: String::new(),
            bis_lists: vec![],
            selected_bis_id: -1,
            cached_bis_detail: None,
            item_query: String::new(),
            min_quality: 3, // Default Rare+ for fast high-signal browsing
            slot_filter: None,
            min_req: 0,
            max_req: 60,
            items_cache_key: ("__init__".into(), -1, None, -1, -1),
            items_results: vec![],
            set_query: String::new(),
            sets_cache_key: "__init__".into(),
            sets_results: vec![],
            selected_set_id: None,
            selected_set_detail: None,
        }
    }
}

impl GearViewState {
    pub fn show(&mut self, ui: &mut Ui, db: &GrimoireDb, user: &UserState) {
        let class_slug = db
            .combos
            .iter()
            .find(|c| c.combo_id == user.selected_combo_id)
            .and_then(|c| db.classes.iter().find(|cl| cl.id == c.class_id))
            .map(|cl| cl.slug.clone())
            .unwrap_or_else(|| "priest".into());

        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("GEAR, BiS & ITEM ENCYCLOPEDIA").strong().size(15.0).color(GOLD));
                ui.separator();
                if ui.selectable_label(self.sub_tab == 0, "Spec BiS Lists (Lv 30/40/60)").clicked() {
                    self.sub_tab = 0;
                }
                if ui.selectable_label(self.sub_tab == 1, "All 19,470 Items (FTS5)").clicked() {
                    self.sub_tab = 1;
                }
                if ui.selectable_label(self.sub_tab == 2, "545 Item Sets").clicked() {
                    self.sub_tab = 2;
                }
            });
        });

        ui.add_space(6.0);
        match self.sub_tab {
            0 => self.show_bis(ui, db, &class_slug),
            1 => self.show_item_browser(ui, db),
            2 => self.show_item_sets(ui, db),
            _ => {}
        }
    }

    fn show_bis(&mut self, ui: &mut Ui, db: &GrimoireDb, class_slug: &str) {
        if self.cached_bis_class != class_slug {
            self.bis_lists = db.bis_lists_for_class(class_slug);
            self.cached_bis_class = class_slug.to_string();
            self.selected_bis_id = self.bis_lists.first().map(|b| b.id).unwrap_or(-1);
            self.cached_bis_detail = if self.selected_bis_id > 0 {
                db.bis_detail(self.selected_bis_id)
            } else {
                None
            };
        }

        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{} BiS Specs:", class_slug.to_uppercase())).strong().color(GOLD));
                for b in &self.bis_lists {
                    let lbl = format!("[{}] {}", b.bracket.replace("level_", "Lv"), b.spec_slug);
                    if ui.selectable_label(self.selected_bis_id == b.id, lbl).clicked() {
                        self.selected_bis_id = b.id;
                        self.cached_bis_detail = db.bis_detail(b.id);
                    }
                }
            });
        });

        ui.add_space(6.0);
        ScrollArea::vertical().id_salt("bis_detail_scroll").show(ui, |ui| {
            let Some(ref v) = self.cached_bis_detail else {
                ui.label("Select a spec BiS list above.");
                return;
            };
            theme::card_frame().show(ui, |ui| {
                let title = v.get("title").and_then(|x| x.as_str()).unwrap_or("Spec BiS");
                let src = v.get("source_url").and_then(|x| x.as_str()).unwrap_or("");
                ui.label(RichText::new(title).strong().size(15.0).color(GOLD));
                if !src.is_empty() {
                    ui.label(RichText::new(format!("Verified Source: {src}")).size(10.5).color(TEXT_MUTED));
                }
                ui.separator();

                // Render slots_detailed or bis_slots_rankings cleanly with live DB2 hover tooltips!
                if let Some(slots) = v.get("slots_detailed").and_then(|x| x.as_array()) {
                    for s in slots {
                        let slot_name = s
                            .get("slot")
                            .or_else(|| s.get("slot_name"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("Slot");
                        ui.label(RichText::new(slot_name.to_uppercase()).strong().color(VIOLET_ACCENT));
                        if let Some(items) = s.get("items").and_then(|x| x.as_array()) {
                            for (idx, it) in items.iter().enumerate() {
                                let name = it
                                    .get("name")
                                    .or_else(|| it.get("item_name"))
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("Item");
                                let item_id = it.get("id").or_else(|| it.get("item_id")).and_then(|x| x.as_i64());
                                let source = it.get("source").and_then(|x| x.as_str()).unwrap_or("");
                                let db_item = item_id.and_then(|id| db.item_by_id(id));
                                let q = db_item.as_ref().map(|d| d.quality).unwrap_or(3);
                                ui.horizontal_wrapped(|ui| {
                                    let rank_lbl = if idx == 0 { "BiS" } else { "Alt" };
                                    theme::badge(
                                        ui,
                                        rank_lbl,
                                        if idx == 0 { VERIFIED_GREEN } else { TEXT_MUTED },
                                    );
                                    let resp = ui.label(
                                        RichText::new(name).strong().color(theme::quality_color(q)),
                                    );
                                    if let Some(ref di) = db_item {
                                        resp.on_hover_ui(|ui| tooltips::render_item_tooltip(ui, di));
                                    }
                                    if !source.is_empty() {
                                        ui.label(RichText::new(format!("— {source}")).size(11.0).color(TEXT_MUTED));
                                    }
                                });
                            }
                        }
                        ui.add_space(4.0);
                    }
                } else if let Some(rankings) = v.get("bis_slots_rankings").and_then(|x| x.as_array()) {
                    for r in rankings {
                        ui.label(RichText::new(r.to_string()).size(11.5).color(TEXT_MAIN));
                    }
                }

                // Enchants & Consumables if present
                if let Some(ench) = v.get("enchants").and_then(|x| x.as_array()) {
                    if !ench.is_empty() {
                        ui.separator();
                        ui.label(RichText::new("Recommended Enchants").strong().color(GOLD));
                        for e in ench {
                            let s = e.as_str().map(|x| x.to_string()).unwrap_or_else(|| {
                                let sl = e.get("slot").and_then(|x| x.as_str()).unwrap_or("");
                                let nm = e.get("name").or_else(|| e.get("enchant")).and_then(|x| x.as_str()).unwrap_or("");
                                if sl.is_empty() && nm.is_empty() { e.to_string() } else { format!("{sl}: {nm}") }
                            });
                            ui.label(RichText::new(format!("• {s}")).size(11.5).color(TEXT_MAIN));
                        }
                    }
                }
                if let Some(cons) = v.get("consumables").and_then(|x| x.as_array()) {
                    if !cons.is_empty() {
                        ui.separator();
                        ui.label(RichText::new("Recommended Consumables").strong().color(GOLD));
                        for c in cons {
                            let s = c.as_str().map(|x| x.to_string()).unwrap_or_else(|| {
                                c.get("name").and_then(|x| x.as_str()).map(|x| x.to_string()).unwrap_or_else(|| c.to_string())
                            });
                            ui.label(RichText::new(format!("• {s}")).size(11.5).color(TEXT_MAIN));
                        }
                    }
                }
            });
        });
    }

    fn show_item_browser(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("FTS5 Search:");
                ui.add(egui::TextEdit::singleline(&mut self.item_query).hint_text("e.g. High Warlord, Crescent Staff, Shadow..."));
                ui.label("Min Quality:");
                for (q, lbl) in [(0, "All"), (2, "Uncommon+"), (3, "Rare+"), (4, "Epic+")] {
                    if ui.selectable_label(self.min_quality == q, lbl).clicked() {
                        self.min_quality = q;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Slot:");
                let slots = [
                    (None, "All"),
                    (Some(1), "Head"),
                    (Some(2), "Neck"),
                    (Some(3), "Shoulder"),
                    (Some(5), "Chest"),
                    (Some(6), "Waist"),
                    (Some(7), "Legs"),
                    (Some(8), "Feet"),
                    (Some(9), "Wrist"),
                    (Some(10), "Hands"),
                    (Some(11), "Finger"),
                    (Some(12), "Trinket"),
                    (Some(13), "1H"),
                    (Some(17), "2H"),
                    (Some(15), "Ranged"),
                    (Some(26), "Wand/Gun"),
                    (Some(16), "Back"),
                    (Some(14), "Shield"),
                ];
                for (sv, lbl) in slots {
                    if ui.selectable_label(self.slot_filter == sv, lbl).clicked() {
                        self.slot_filter = sv;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Req Lv:");
                ui.add(egui::Slider::new(&mut self.min_req, 0..=60).text("Min"));
                ui.add(egui::Slider::new(&mut self.max_req, 0..=60).text("Max"));
                if self.min_req > self.max_req {
                    self.max_req = self.min_req;
                }
            });
        });

        let key = (
            self.item_query.clone(),
            self.min_quality,
            self.slot_filter,
            self.min_req,
            self.max_req,
        );
        if self.items_cache_key != key {
            self.items_results = db.search_items(
                &self.item_query,
                self.min_quality,
                self.slot_filter,
                self.min_req,
                self.max_req,
                250,
            );
            self.items_cache_key = key;
        }

        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Showing {} matching live 1.60.1.71542 items (hover any item for WoW rarity tooltip)",
                self.items_results.len()
            ))
            .size(11.0)
            .color(TEXT_MUTED),
        );

        ScrollArea::vertical().id_salt("items_browser_scroll").show(ui, |ui| {
            egui::Grid::new("items_grid")
                .striped(true)
                .spacing([12.0, 5.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Item").strong().color(GOLD));
                    ui.label(RichText::new("Slot").strong().color(GOLD));
                    ui.label(RichText::new("iLvl").strong().color(GOLD));
                    ui.label(RichText::new("Req").strong().color(GOLD));
                    ui.label(RichText::new("Verified 1.60.1.71542 Stats").strong().color(GOLD));
                    ui.end_row();

                    for it in &self.items_results {
                        let resp = ui.label(
                            RichText::new(&it.name)
                                .strong()
                                .color(theme::quality_color(it.quality)),
                        );
                        resp.on_hover_ui(|ui| tooltips::render_item_tooltip(ui, it));
                        ui.label(RichText::new(&it.slot_name).size(11.5).color(TEXT_MUTED));
                        ui.label(RichText::new(it.item_level.to_string()).size(11.5).color(GOLD));
                        ui.label(RichText::new(it.required_level.to_string()).size(11.5).color(TEXT_MAIN));
                        let short_stats = if it.stats_summary.len() > 86 {
                            format!("{}…", it.stats_summary.chars().take(85).collect::<String>())
                        } else {
                            it.stats_summary.clone()
                        };
                        ui.label(RichText::new(short_stats).size(11.0).color(TEXT_MAIN));
                        ui.end_row();
                    }
                });
        });
    }

    fn show_item_sets(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Search 545 Item Sets:");
                ui.add(egui::TextEdit::singleline(&mut self.set_query).hint_text("e.g. Soulforge, Fang, Valor, Devout, Warlord..."));
            });
            ui.label(
                RichText::new("Note: Soulforge Armor Paladin tank Spell Power update was applied server-side Nov 17, 2026 (static ItemSparse still lists Strength alongside Spell Power).")
                    .size(11.0)
                    .color(WARN_AMBER),
            );
        });
        if self.sets_cache_key != self.set_query {
            self.sets_results = db.search_item_sets(&self.set_query, 200);
            self.sets_cache_key = self.set_query.clone();
        }
        ui.add_space(6.0);
        ui.columns(2, |cols| {
            cols[0].vertical(|ui| {
                ScrollArea::vertical().id_salt("sets_list_scroll").show(ui, |ui| {
                    for s in &self.sets_results {
                        let is_sel = self.selected_set_id == Some(s.id);
                        let resp = ui.selectable_label(
                            is_sel,
                            RichText::new(format!("{} ({} pcs, {} bonuses)", s.name, s.piece_count, s.bonus_count))
                                .color(if is_sel { GOLD } else { TEXT_MAIN }),
                        );
                        if resp.clicked() {
                            self.selected_set_id = Some(s.id);
                            self.selected_set_detail = db.item_set_detail(s.id);
                        }
                    }
                });
            });
            cols[1].vertical(|ui| {
                ScrollArea::vertical().id_salt("set_detail_scroll").show(ui, |ui| {
                    let Some(ref det) = self.selected_set_detail else {
                        ui.label("Select an Item Set to view pieces and set bonuses.");
                        return;
                    };
                    theme::card_frame().show(ui, |ui| {
                        ui.label(
                            RichText::new(det.get("name").and_then(|x| x.as_str()).unwrap_or("Set"))
                                .strong()
                                .size(15.0)
                                .color(GOLD),
                        );
                        ui.separator();
                        ui.label(RichText::new("Set Bonuses").strong().color(VERIFIED_GREEN));
                        if let Some(bonuses) = det.get("bonuses").and_then(|x| x.as_array()) {
                            for b in bonuses {
                                let th = b.get("threshold").and_then(|x| x.as_i64()).unwrap_or(0);
                                let desc = b
                                    .get("spell_description")
                                    .or_else(|| b.get("spell_name"))
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("");
                                ui.label(RichText::new(format!("({th}) Set: {desc}")).size(12.0).color(VERIFIED_GREEN));
                            }
                        }
                        ui.separator();
                        ui.label(RichText::new("Set Pieces").strong().color(VIOLET_ACCENT));
                        if let Some(pieces) = det.get("pieces").and_then(|x| x.as_array()) {
                            for p in pieces {
                                let iid = p.get("item_id").and_then(|x| x.as_i64());
                                let nm = p.get("name").and_then(|x| x.as_str()).unwrap_or("(Absent from static ItemSparse)");
                                let db_it = iid.and_then(|id| db.item_by_id(id));
                                let q = db_it.as_ref().map(|d| d.quality).unwrap_or(3);
                                let resp = ui.label(
                                    RichText::new(format!("• {} (#{})", nm, iid.unwrap_or(0)))
                                        .color(theme::quality_color(q)),
                                );
                                if let Some(ref di) = db_it {
                                    resp.on_hover_ui(|ui| tooltips::render_item_tooltip(ui, di));
                                }
                            }
                        }
                    });
                });
            });
        });
    }
}
