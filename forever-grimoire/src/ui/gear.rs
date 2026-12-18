use crate::db::GrimoireDb;
use crate::models::{BisListSummary, ItemSetSummary, ItemSummary};
use crate::state::UserState;
use crate::theme::{self, GOLD, GOLD_BRIGHT, TEXT_MAIN, TEXT_MUTED, TEXT_SECONDARY, VERIFIED_GREEN, VIOLET_ACCENT, WARN_AMBER};
use crate::ui::{art, tooltips};
use egui::{vec2, ScrollArea, Ui};
use serde_json::Value;

pub struct GearViewState {
    pub sub_tab: usize,
    cached_bis_class: String,
    bis_lists: Vec<BisListSummary>,
    selected_bis_id: i64,
    cached_bis_detail: Option<Value>,
    pub item_query: String,
    pub min_quality: i32,
    pub slot_filter: Option<i32>,
    pub min_req: i32,
    pub max_req: i32,
    items_cache_key: (String, i32, Option<i32>, i32, i32),
    items_results: Vec<ItemSummary>,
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
            min_quality: 3,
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

        theme::gilded_card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::display_text("ARMORY, BiS & ITEM DATABASE", 16.5, GOLD_BRIGHT));
                ui.add_space(10.0);
                if theme::pill_button(ui, "Spec BiS Lists (Lv 30/40/60)", self.sub_tab == 0).clicked() {
                    self.sub_tab = 0;
                }
                if theme::pill_button(ui, "19,470 Live Items (FTS5)", self.sub_tab == 1).clicked() {
                    self.sub_tab = 1;
                }
                if theme::pill_button(ui, "545 Item Sets", self.sub_tab == 2).clicked() {
                    self.sub_tab = 2;
                }
            });
        });

        ui.add_space(8.0);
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
                ui.label(theme::display_text(format!("{} SPECS:", class_slug.to_uppercase()), 12.5, GOLD));
                for b in &self.bis_lists {
                    let lbl = format!("{} · {}", b.bracket.replace("level_", "Lv "), b.spec_slug);
                    if theme::pill_button(ui, &lbl, self.selected_bis_id == b.id).clicked() {
                        self.selected_bis_id = b.id;
                        self.cached_bis_detail = db.bis_detail(b.id);
                    }
                }
            });
        });

        ui.add_space(8.0);
        ScrollArea::vertical().id_salt("bis_detail_scroll").show(ui, |ui| {
            let Some(ref v) = self.cached_bis_detail else {
                ui.label(theme::body_text("Select a spec BiS list above.", 12.5, TEXT_MUTED));
                return;
            };
            theme::card_frame().show(ui, |ui| {
                let title = v.get("title").and_then(|x| x.as_str()).unwrap_or("Spec BiS");
                let src = v.get("source_url").and_then(|x| x.as_str()).unwrap_or("");
                ui.label(theme::display_text(title.to_uppercase(), 14.5, GOLD_BRIGHT));
                if !src.is_empty() {
                    ui.label(theme::mono_text(format!("Verified Source: {src}"), 10.0, TEXT_MUTED));
                }
                art::gold_divider(ui);

                if let Some(slots) = v.get("slots_detailed").and_then(|x| x.as_array()) {
                    ui.columns(2, |cols| {
                        for (sidx, s) in slots.iter().enumerate() {
                            let slot_name = s
                                .get("slot")
                                .or_else(|| s.get("slot_name"))
                                .and_then(|x| x.as_str())
                                .unwrap_or("Slot");
                            cols[sidx % 2].vertical(|ui| {
                                theme::recessed_frame().show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(theme::display_text(slot_name.to_uppercase(), 11.5, GOLD));
                                    ui.add_space(3.0);
                                    if let Some(items) = s.get("items").and_then(|x| x.as_array()) {
                                        for (idx, it) in items.iter().take(4).enumerate() {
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
                                                theme::badge(
                                                    ui,
                                                    if idx == 0 { "BiS" } else { "Alt" },
                                                    if idx == 0 { VERIFIED_GREEN } else { TEXT_MUTED },
                                                );
                                                let resp = ui.label(theme::semi_text(name, 12.2, theme::quality_color(q)));
                                                if let Some(ref di) = db_item {
                                                    resp.on_hover_ui(|ui| tooltips::render_item_tooltip(ui, di));
                                                }
                                            });
                                            if !source.is_empty() {
                                                ui.label(theme::body_text(format!("   Source: {source}"), 10.5, TEXT_MUTED));
                                            }
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                            });
                        }
                    });
                }

                // Enchants & Consumables side-by-side footer
                let ench_arr = v.get("enchants").and_then(|x| x.as_array());
                let cons_arr = v.get("consumables").and_then(|x| x.as_array());
                if ench_arr.is_some_and(|a| !a.is_empty()) || cons_arr.is_some_and(|a| !a.is_empty()) {
                    art::gold_divider(ui);
                    ui.columns(2, |cols| {
                        if let Some(ench) = ench_arr {
                            cols[0].vertical(|ui| {
                                theme::recessed_frame().show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(theme::display_text("RECOMMENDED ENCHANTS", 12.0, VIOLET_ACCENT));
                                    ui.add_space(4.0);
                                    for e in ench {
                                        let line = format_clean_entry(e);
                                        ui.label(theme::body_text(format!("• {line}"), 11.5, TEXT_MAIN));
                                    }
                                });
                            });
                        }
                        if let Some(cons) = cons_arr {
                            cols[1].vertical(|ui| {
                                theme::recessed_frame().show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(theme::display_text("RECOMMENDED CONSUMABLES", 12.0, VERIFIED_GREEN));
                                    ui.add_space(4.0);
                                    for c in cons {
                                        let line = format_clean_entry(c);
                                        ui.label(theme::body_text(format!("• {line}"), 11.5, TEXT_MAIN));
                                    }
                                });
                            });
                        }
                    });
                }
            });
        });
    }

    fn show_item_browser(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text("FTS5 Search:", 12.0, GOLD));
                ui.add(
                    egui::TextEdit::singleline(&mut self.item_query)
                        .desired_width(280.0)
                        .hint_text("e.g. Premier High Warlord, Crescent Staff, Shadow..."),
                );
                ui.add_space(8.0);
                ui.label(theme::semi_text("Quality:", 12.0, GOLD));
                for (q, lbl) in [(0, "All"), (2, "Uncommon+"), (3, "Rare+"), (4, "Epic+")] {
                    if theme::pill_button(ui, lbl, self.min_quality == q).clicked() {
                        self.min_quality = q;
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text("Slot:", 11.5, TEXT_SECONDARY));
                for (sv, lbl) in [
                    (None, "All"), (Some(1), "Head"), (Some(2), "Neck"), (Some(3), "Shoulder"),
                    (Some(5), "Chest"), (Some(6), "Waist"), (Some(7), "Legs"), (Some(8), "Feet"),
                    (Some(9), "Wrist"), (Some(10), "Hands"), (Some(11), "Finger"), (Some(12), "Trinket"),
                    (Some(13), "1H"), (Some(17), "2H"), (Some(15), "Ranged"), (Some(26), "Wand/Gun"),
                    (Some(16), "Back"), (Some(14), "Shield"),
                ] {
                    if theme::pill_button(ui, lbl, self.slot_filter == sv).clicked() {
                        self.slot_filter = sv;
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(theme::semi_text("Required Level:", 11.5, TEXT_SECONDARY));
                ui.add(egui::Slider::new(&mut self.min_req, 0..=60).text("Min"));
                ui.add(egui::Slider::new(&mut self.max_req, 0..=60).text("Max"));
                if self.min_req > self.max_req {
                    self.max_req = self.min_req;
                }
            });
        });

        let key = (self.item_query.clone(), self.min_quality, self.slot_filter, self.min_req, self.max_req);
        if self.items_cache_key != key {
            self.items_results = db.search_items(&self.item_query, self.min_quality, self.slot_filter, self.min_req, self.max_req, 250);
            self.items_cache_key = key;
        }

        ui.add_space(6.0);
        theme::card_frame().show(ui, |ui| {
            ui.label(theme::body_text(
                format!("Showing {} matching live 1.60.1.71542 items — hover any item name for authentic WoW tooltip", self.items_results.len()),
                11.0,
                TEXT_MUTED,
            ));
            art::gold_divider(ui);
            ScrollArea::vertical().id_salt("items_browser_scroll").show(ui, |ui| {
                egui::Grid::new("items_grid").striped(true).spacing([14.0, 6.0]).show(ui, |ui| {
                    ui.label(theme::display_text("ITEM", 11.5, GOLD));
                    ui.label(theme::display_text("SLOT", 11.5, GOLD));
                    ui.label(theme::display_text("iLVL", 11.5, GOLD));
                    ui.label(theme::display_text("REQ", 11.5, GOLD));
                    ui.label(theme::display_text("VERIFIED 1.60.1.71542 STATS", 11.5, GOLD));
                    ui.end_row();

                    for it in &self.items_results {
                        let resp = ui.label(theme::semi_text(&it.name, 12.2, theme::quality_color(it.quality)));
                        resp.on_hover_ui(|ui| tooltips::render_item_tooltip(ui, it));
                        ui.label(theme::body_text(&it.slot_name, 11.5, TEXT_SECONDARY));
                        ui.label(theme::semi_text(it.item_level.to_string(), 11.5, GOLD));
                        ui.label(theme::body_text(it.required_level.to_string(), 11.5, TEXT_MAIN));
                        let short_stats = if it.stats_summary.len() > 86 {
                            format!("{}...", it.stats_summary.chars().take(85).collect::<String>())
                        } else {
                            it.stats_summary.clone()
                        };
                        ui.label(theme::body_text(short_stats, 11.2, VERIFIED_GREEN));
                        ui.end_row();
                    }
                });
            });
        });
    }

    fn show_item_sets(&mut self, ui: &mut Ui, db: &GrimoireDb) {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::semi_text("Search 545 Item Sets:", 12.0, GOLD));
                ui.add(egui::TextEdit::singleline(&mut self.set_query).desired_width(260.0).hint_text("e.g. Soulforge, Fang, Valor, Devout, Warlord..."));
                theme::badge(ui, "Soulforge Armor: Nov 17 Server-Side Spell Power Fix", WARN_AMBER);
            });
        });
        if self.sets_cache_key != self.set_query {
            self.sets_results = db.search_item_sets(&self.set_query, 200);
            self.sets_cache_key = self.set_query.clone();
        }
        ui.add_space(8.0);
        let left_w = 340.0_f32.min(ui.available_width() * 0.36);
        let right_w = (ui.available_width() - left_w - 14.0).max(360.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(left_w, ui.available_height()), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                theme::card_frame().show(ui, |ui| {
                    ScrollArea::vertical().id_salt("sets_list_scroll").show(ui, |ui| {
                        for s in &self.sets_results {
                            let is_sel = self.selected_set_id == Some(s.id);
                            if ui
                                .selectable_label(
                                    is_sel,
                                    theme::semi_text(
                                        format!("{}  ({} pcs · {} bonuses)", s.name, s.piece_count, s.bonus_count),
                                        12.0,
                                        if is_sel { GOLD_BRIGHT } else { TEXT_MAIN },
                                    ),
                                )
                                .clicked()
                            {
                                self.selected_set_id = Some(s.id);
                                self.selected_set_detail = db.item_set_detail(s.id);
                            }
                        }
                    });
                });
            });
            ui.add_space(6.0);
            ui.allocate_ui_with_layout(vec2(right_w, ui.available_height()), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                ScrollArea::vertical().id_salt("set_detail_scroll").show(ui, |ui| {
                    let Some(ref det) = self.selected_set_detail else {
                        theme::card_frame().show(ui, |ui| {
                            ui.label(theme::body_text("Select an Item Set on the left to inspect set pieces and bonuses.", 12.5, TEXT_MUTED));
                        });
                        return;
                    };
                    theme::gilded_card_frame().show(ui, |ui| {
                        ui.label(theme::display_text(
                            det.get("name").and_then(|x| x.as_str()).unwrap_or("Item Set").to_uppercase(),
                            16.0,
                            GOLD_BRIGHT,
                        ));
                        art::gold_divider(ui);
                        ui.label(theme::display_text("SET BONUSES", 12.0, VERIFIED_GREEN));
                        ui.add_space(4.0);
                        if let Some(bonuses) = det.get("bonuses").and_then(|x| x.as_array()) {
                            for b in bonuses {
                                let th = b.get("threshold").and_then(|x| x.as_i64()).unwrap_or(0);
                                let desc = b.get("spell_description").or_else(|| b.get("spell_name")).and_then(|x| x.as_str()).unwrap_or("");
                                ui.label(theme::body_text(format!("({th}) Set: {desc}"), 12.2, VERIFIED_GREEN));
                            }
                        }
                        art::gold_divider(ui);
                        ui.label(theme::display_text("SET PIECES", 12.0, VIOLET_ACCENT));
                        ui.add_space(4.0);
                        if let Some(pieces) = det.get("pieces").and_then(|x| x.as_array()) {
                            for p in pieces {
                                let iid = p.get("item_id").and_then(|x| x.as_i64());
                                let nm = p.get("name").and_then(|x| x.as_str()).unwrap_or("(Absent from static ItemSparse)");
                                let db_it = iid.and_then(|id| db.item_by_id(id));
                                let q = db_it.as_ref().map(|d| d.quality).unwrap_or(3);
                                let resp = ui.label(theme::semi_text(format!("• {} (#{})", nm, iid.unwrap_or(0)), 12.2, theme::quality_color(q)));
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

fn format_clean_entry(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.to_string();
    }
    if let Some(m) = v.as_object() {
        let slot = m.get("slot").and_then(|x| x.as_str()).unwrap_or("");
        let name = m.get("name").or_else(|| m.get("enchant")).or_else(|| m.get("item")).and_then(|x| x.as_str()).unwrap_or("");
        let note = m.get("effect").or_else(|| m.get("note")).and_then(|x| x.as_str()).unwrap_or("");
        if !slot.is_empty() && !name.is_empty() {
            return if note.is_empty() { format!("{slot}: {name}") } else { format!("{slot}: {name} ({note})") };
        }
        if !name.is_empty() {
            return if note.is_empty() { name.to_string() } else { format!("{name} — {note}") };
        }
    }
    v.to_string()
}
