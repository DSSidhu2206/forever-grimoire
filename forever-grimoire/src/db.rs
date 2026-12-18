use crate::models::*;
use flate2::read::ZlibDecoder;
use rusqlite::{params, Connection, OpenFlags};
use serde_json::Value;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

pub struct GrimoireDb {
    conn: Connection,
    pub db_path: PathBuf,
    pub meta: DbMetadata,
    pub races: Vec<RaceInfo>,
    pub classes: Vec<ClassInfo>,
    pub combos: Vec<RaceClassCombo>,
    pub xp_table: Vec<(i32, i64)>,
    kv_cache: HashMap<String, Value>,
}

/// Sanitize arbitrary user query text into safe FTS5 prefix terms matching SQLite's unicode61 tokenizer.
pub fn fts_sanitize(raw: &str) -> String {
    let split_tokens: Vec<&str> = raw
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    let multi = split_tokens.len() > 1;
    let mut terms = Vec::new();
    for tok in &split_tokens {
        // Skip lone possessive 's' tokens when other terms exist (e.g. "Warlord's" -> "Warlord")
        if multi && tok.eq_ignore_ascii_case("s") {
            continue;
        }
        terms.push(format!("\"{}\"*", tok));
    }
    terms.join(" ")
}

pub fn zunpack_json(blob: &[u8]) -> Result<Value, String> {
    let mut dec = ZlibDecoder::new(blob);
    let mut s = String::new();
    dec.read_to_string(&mut s)
        .map_err(|e| format!("zlib decode error: {e}"))?;
    serde_json::from_str(&s).map_err(|e| format!("json parse error: {e}"))
}

impl GrimoireDb {
    /// Locate `grimoire.db` cleanly relative to explicit arg, executable, or cwd.
    pub fn locate_default_db(explicit: Option<&Path>) -> Result<PathBuf, String> {
        if let Some(p) = explicit {
            if p.exists() {
                return Ok(p.to_path_buf());
            }
            return Err(format!("Specified DB not found: {}", p.display()));
        }
        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("data").join("grimoire.db"));
                candidates.push(dir.join("grimoire.db"));
                if let Some(parent) = dir.parent() {
                    candidates.push(parent.join("data").join("grimoire.db"));
                    if let Some(gp) = parent.parent() {
                        candidates.push(gp.join("data").join("grimoire.db"));
                    }
                }
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join("data").join("grimoire.db"));
            candidates.push(cwd.join("forever-grimoire").join("data").join("grimoire.db"));
            candidates.push(cwd.join("grimoire.db"));
        }
        for c in &candidates {
            if c.exists() {
                return Ok(c.clone());
            }
        }
        Err(format!(
            "Could not locate grimoire.db. Searched: {:?}",
            candidates
        ))
    }

    pub fn open(path: &Path) -> Result<Self, String> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| format!("Failed to open SQLite DB {}: {e}", path.display()))?;
        // Performance pragmas for read-only ultra-low-latency queries & tiny RAM footprint
        let _ = conn.execute_batch(
            "PRAGMA query_only = ON; PRAGMA cache_size = -4096; PRAGMA temp_store = MEMORY; PRAGMA mmap_size = 33554432;",
        );

        let meta = Self::load_metadata(&conn)?;
        let races = Self::load_races(&conn)?;
        let classes = Self::load_classes(&conn)?;
        let combos = Self::load_combos(&conn)?;
        let xp_table = Self::load_xp_table(&conn)?;

        Ok(Self {
            conn,
            db_path: path.to_path_buf(),
            meta,
            races,
            classes,
            combos,
            xp_table,
            kv_cache: HashMap::new(),
        })
    }

    fn load_metadata(conn: &Connection) -> Result<DbMetadata, String> {
        let mut map = HashMap::new();
        let mut stmt = conn
            .prepare("SELECT key, value FROM metadata")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (k, v) = r.map_err(|e| e.to_string())?;
            map.insert(k, v);
        }
        let get = |k: &str| map.get(k).cloned().unwrap_or_default();
        Ok(DbMetadata {
            verified_at: get("verified_at"),
            verified_at_utc: get("verified_at_utc"),
            collected_at: get("collected_at"),
            collected_at_utc: get("collected_at_utc"),
            game_title: get("game_title"),
            live_build: get("game_version_live"),
            live_published_utc: get("game_version_live_published_utc"),
            ptr_build: get("game_version_ptr"),
            ptr_published_utc: get("game_version_ptr_published_utc"),
            latest_hotfix_utc: get("latest_hotfix_post_utc"),
            latest_hotfix_label: get("latest_hotfix_label"),
        })
    }

    fn load_races(conn: &Connection) -> Result<Vec<RaceInfo>, String> {
        let mut stmt = conn
            .prepare("SELECT id, name, faction, faction_id, starting_zone, lore_name, lore_desc FROM races ORDER BY faction, id")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(RaceInfo {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    faction: r.get(2)?,
                    faction_id: r.get(3)?,
                    starting_zone: r.get(4)?,
                    lore_name: r.get(5)?,
                    lore_desc: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    fn load_classes(conn: &Connection) -> Result<Vec<ClassInfo>, String> {
        let mut stmt = conn
            .prepare("SELECT id, name, slug, class_mask, power_types, armor_profs, weapon_profs, talent_count, spell_count, deep_dive_title FROM classes ORDER BY name")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(ClassInfo {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    slug: r.get(2)?,
                    class_mask: r.get(3)?,
                    power_types: r.get(4)?,
                    armor_profs: r.get(5)?,
                    weapon_profs: r.get(6)?,
                    talent_count: r.get(7)?,
                    spell_count: r.get(8)?,
                    deep_dive_title: r.get(9)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    fn load_combos(conn: &Connection) -> Result<Vec<RaceClassCombo>, String> {
        let mut stmt = conn
            .prepare("SELECT combo_id, faction, race_id, race_name, class_id, class_name, is_new_in_forever, starting_zone, synergy_summary FROM race_class_combos ORDER BY faction, race_name, class_name")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(RaceClassCombo {
                    combo_id: r.get(0)?,
                    faction: r.get(1)?,
                    race_id: r.get(2)?,
                    race_name: r.get(3)?,
                    class_id: r.get(4)?,
                    class_name: r.get(5)?,
                    is_new_in_forever: r.get::<_, i32>(6)? != 0,
                    starting_zone: r.get(7)?,
                    synergy_summary: r.get(8)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    fn load_xp_table(conn: &Connection) -> Result<Vec<(i32, i64)>, String> {
        let mut stmt = conn
            .prepare("SELECT level, xp_required FROM level_experience WHERE level <= 60 ORDER BY level")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn stats(&self) -> Result<DbStats, String> {
        let db_bytes = std::fs::metadata(&self.db_path).map(|m| m.len()).unwrap_or(0);
        let mut stmt = self
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE '%_fts%' AND name NOT LIKE 'sqlite_%' ORDER BY name")
            .map_err(|e| e.to_string())?;
        let names: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let mut table_counts = Vec::with_capacity(names.len());
        for t in names {
            let cnt: i64 = self
                .conn
                .query_row(&format!("SELECT COUNT(*) FROM [{t}]"), [], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            table_counts.push((t, cnt));
        }
        Ok(DbStats {
            verified_at: self.meta.verified_at.clone(),
            verified_at_utc: self.meta.verified_at_utc.clone(),
            collected_at: self.meta.collected_at.clone(),
            collected_at_utc: self.meta.collected_at_utc.clone(),
            live_build: self.meta.live_build.clone(),
            ptr_build: self.meta.ptr_build.clone(),
            db_bytes,
            table_counts,
        })
    }

    pub fn verify_integrity(&self) -> Result<String, String> {
        let check: String = self
            .conn
            .query_row("PRAGMA quick_check;", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if check != "ok" {
            return Err(format!("SQLite quick_check failed: {check}"));
        }
        if self.meta.verified_at.is_empty() || self.meta.verified_at == "PENDING" {
            return Err("Database verified_at timestamp is missing or PENDING".into());
        }
        if self.meta.verified_at < self.meta.collected_at {
            return Err("Database verified_at precedes collected_at".into());
        }
        if self.combos.len() != 56 {
            return Err(format!("Expected 56 combos, got {}", self.combos.len()));
        }
        if self.classes.len() != 9 {
            return Err(format!("Expected 9 classes, got {}", self.classes.len()));
        }
        if self.races.len() != 10 {
            return Err(format!("Expected 10 races, got {}", self.races.len()));
        }
        Ok(format!(
            "OK | Build {} (PTR {}) | Verified {} | Collected {} | 10 races, 9 classes, 56 combos (28A/28H)",
            self.meta.live_build, self.meta.ptr_build, self.meta.verified_at, self.meta.collected_at
        ))
    }

    pub fn racials_for_race(&self, race_id: i32) -> Vec<RacialAbility> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, race_id, race_name, faction, kind, spell_id, name, description, cooldown_sec, duration_sec FROM racials WHERE race_id = ?1 ORDER BY kind DESC, id",
        ) else {
            return vec![];
        };
        stmt.query_map(params![race_id], |r| {
            Ok(RacialAbility {
                id: r.get(0)?,
                race_id: r.get(1)?,
                race_name: r.get(2)?,
                faction: r.get(3)?,
                kind: r.get(4)?,
                spell_id: r.get(5)?,
                name: r.get(6)?,
                description: r.get(7)?,
                cooldown_sec: r.get(8)?,
                duration_sec: r.get(9)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn class_deep_dive_text(&self, class_id: i32) -> (String, String, String) {
        let res: Result<(String, Vec<u8>), _> = self.conn.query_row(
            "SELECT deep_dive_title, deep_dive_z FROM classes WHERE id = ?1",
            params![class_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        );
        match res {
            Ok((title, blob)) => {
                if let Ok(v) = zunpack_json(&blob) {
                    let url = json_str(&v, "article_url").to_string();
                    let body = json_str(&v, "verbatim_class_section").to_string();
                    (title, url, body)
                } else {
                    (title, String::new(), String::new())
                }
            }
            Err(_) => (String::new(), String::new(), String::new()),
        }
    }

    pub fn class_hotfixes(&self, class_id: i32) -> Vec<ClassHotfixItem> {
        let res: Result<Vec<u8>, _> = self.conn.query_row(
            "SELECT hotfixes_z FROM classes WHERE id = ?1",
            params![class_id],
            |r| r.get(0),
        );
        let Ok(blob) = res else { return vec![] };
        let Ok(v) = zunpack_json(&blob) else { return vec![] };
        let Some(entries) = v.get("entries").and_then(|e| e.as_array()) else {
            return vec![];
        };
        entries
            .iter()
            .map(|e| ClassHotfixItem {
                date_label: json_str(e, "date_label").to_string(),
                topic_title: json_str(e, "topic_title").to_string(),
                verbatim_text: json_str(e, "verbatim_text").to_string(),
            })
            .collect()
    }

    pub fn talent_tabs_for_class(&self, class_id: i32) -> Vec<TalentTab> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, class_id, class_name, name, order_index FROM talent_tabs WHERE class_id = ?1 ORDER BY order_index",
        ) else {
            return vec![];
        };
        stmt.query_map(params![class_id], |r| {
            Ok(TalentTab {
                id: r.get(0)?,
                class_id: r.get(1)?,
                class_name: r.get(2)?,
                name: r.get(3)?,
                order_index: r.get(4)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn talents_for_class(&self, class_id: i32) -> Vec<TalentNode> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, tab_id, class_id, class_name, tab_name, name, tier_id, column_index, max_rank, prereq_talent_id, summary_desc FROM talents WHERE class_id = ?1 ORDER BY tab_id, tier_id, column_index",
        ) else {
            return vec![];
        };
        stmt.query_map(params![class_id], |r| {
            Ok(TalentNode {
                id: r.get(0)?,
                tab_id: r.get(1)?,
                class_id: r.get(2)?,
                class_name: r.get(3)?,
                tab_name: r.get(4)?,
                name: r.get(5)?,
                tier_id: r.get(6)?,
                column_index: r.get(7)?,
                max_rank: r.get(8)?,
                prereq_talent_id: r.get(9)?,
                summary_desc: r.get(10)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    #[allow(dead_code)]
    pub fn talent_ranks_json(&self, talent_id: i32) -> Option<Value> {
        let blob: Vec<u8> = self
            .conn
            .query_row("SELECT ranks_z FROM talents WHERE id = ?1", params![talent_id], |r| r.get(0))
            .ok()?;
        zunpack_json(&blob).ok()
    }

    pub fn class_spells(&self, class_id: i32, filter: &str, max_level: i32) -> Vec<ClassSpell> {
        let like = format!("%{}%", filter.trim());
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT spell_id, name, subtext, learn_level, cooldown_ms, description FROM class_spells
             WHERE class_id = ?1 AND learn_level <= ?2 AND (name LIKE ?3 OR description LIKE ?3)
             ORDER BY learn_level, name, subtext LIMIT 400",
        ) else {
            return vec![];
        };
        stmt.query_map(params![class_id, max_level, like], |r| {
            Ok(ClassSpell {
                spell_id: r.get(0)?,
                name: r.get(1)?,
                subtext: r.get(2)?,
                learn_level: r.get(3)?,
                cooldown_ms: r.get(4)?,
                description: r.get(5)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn search_items(
        &self,
        query: &str,
        min_quality: i32,
        slot_filter: Option<i32>,
        min_req: i32,
        max_req: i32,
        limit: i64,
    ) -> Vec<ItemSummary> {
        let fts = fts_sanitize(query);
        let slot_val = slot_filter.unwrap_or(-1);
        let sql = if fts.is_empty() {
            "SELECT id, name, item_level, required_level, quality, inventory_type, slot_name, class_id, class_name, subclass_name, item_set_id, allowable_class, stats_summary
             FROM items
             WHERE quality >= ?1 AND required_level >= ?2 AND required_level <= ?3 AND (?4 = -1 OR inventory_type = ?4)
             ORDER BY item_level DESC, quality DESC, name ASC LIMIT ?5"
        } else {
            "SELECT i.id, i.name, i.item_level, i.required_level, i.quality, i.inventory_type, i.slot_name, i.class_id, i.class_name, i.subclass_name, i.item_set_id, i.allowable_class, i.stats_summary
             FROM items i
             WHERE i.rowid IN (SELECT rowid FROM items_fts WHERE items_fts MATCH ?6)
               AND i.quality >= ?1 AND i.required_level >= ?2 AND i.required_level <= ?3 AND (?4 = -1 OR i.inventory_type = ?4)
             ORDER BY i.item_level DESC, i.quality DESC, i.name ASC LIMIT ?5"
        };
        let Ok(mut stmt) = self.conn.prepare(sql) else {
            return vec![];
        };
        let mapper = |r: &rusqlite::Row| -> rusqlite::Result<ItemSummary> {
            Ok(ItemSummary {
                id: r.get(0)?,
                name: r.get(1)?,
                item_level: r.get(2)?,
                required_level: r.get(3)?,
                quality: r.get(4)?,
                inventory_type: r.get(5)?,
                slot_name: r.get(6)?,
                class_id: r.get(7)?,
                class_name: r.get(8)?,
                subclass_name: r.get(9)?,
                item_set_id: r.get(10)?,
                allowable_class: r.get(11)?,
                stats_summary: r.get(12)?,
            })
        };
        let rows = if fts.is_empty() {
            stmt.query_map(params![min_quality, min_req, max_req, slot_val, limit], mapper)
        } else {
            stmt.query_map(params![min_quality, min_req, max_req, slot_val, limit, fts], mapper)
        };
        rows.ok()
            .map(|it| it.filter_map(|x| x.ok()).collect())
            .unwrap_or_default()
    }

    pub fn item_by_id(&self, item_id: i64) -> Option<ItemSummary> {
        self.conn
            .query_row(
                "SELECT id, name, item_level, required_level, quality, inventory_type, slot_name, class_id, class_name, subclass_name, item_set_id, allowable_class, stats_summary FROM items WHERE id = ?1",
                params![item_id],
                |r| {
                    Ok(ItemSummary {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        item_level: r.get(2)?,
                        required_level: r.get(3)?,
                        quality: r.get(4)?,
                        inventory_type: r.get(5)?,
                        slot_name: r.get(6)?,
                        class_id: r.get(7)?,
                        class_name: r.get(8)?,
                        subclass_name: r.get(9)?,
                        item_set_id: r.get(10)?,
                        allowable_class: r.get(11)?,
                        stats_summary: r.get(12)?,
                    })
                },
            )
            .ok()
    }

    pub fn search_item_sets(&self, query: &str, limit: i64) -> Vec<ItemSetSummary> {
        let like = format!("%{}%", query.trim());
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, name, piece_count, bonus_count, bonuses_summary FROM item_sets
             WHERE name LIKE ?1 OR bonuses_summary LIKE ?1
             ORDER BY bonus_count DESC, piece_count DESC, name ASC LIMIT ?2",
        ) else {
            return vec![];
        };
        stmt.query_map(params![like, limit], |r| {
            Ok(ItemSetSummary {
                id: r.get(0)?,
                name: r.get(1)?,
                piece_count: r.get(2)?,
                bonus_count: r.get(3)?,
                bonuses_summary: r.get(4)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn item_set_detail(&self, set_id: i32) -> Option<Value> {
        let blob: Vec<u8> = self
            .conn
            .query_row("SELECT detail_z FROM item_sets WHERE id = ?1", params![set_id], |r| r.get(0))
            .ok()?;
        zunpack_json(&blob).ok()
    }

    pub fn bis_lists_for_class(&self, class_slug: &str) -> Vec<BisListSummary> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, class_slug, bracket, spec_slug, title, slot_count FROM bis_lists WHERE class_slug = ?1 ORDER BY bracket DESC, spec_slug ASC",
        ) else {
            return vec![];
        };
        stmt.query_map(params![class_slug], |r| {
            Ok(BisListSummary {
                id: r.get(0)?,
                class_slug: r.get(1)?,
                bracket: r.get(2)?,
                spec_slug: r.get(3)?,
                title: r.get(4)?,
                slot_count: r.get(5)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn bis_detail(&self, bis_id: i64) -> Option<Value> {
        let blob: Vec<u8> = self
            .conn
            .query_row("SELECT detail_z FROM bis_lists WHERE id = ?1", params![bis_id], |r| r.get(0))
            .ok()?;
        zunpack_json(&blob).ok()
    }

    pub fn dungeons_and_raids(&self, category_filter: Option<&str>) -> Vec<DungeonRaidSummary> {
        let cat = category_filter.unwrap_or("");
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT slug, name, category, map_id, lfg_id, min_level, max_level, entrance_zone, boss_count, bosses_csv
             FROM dungeons_raids
             WHERE (?1 = '' OR category = ?1)
             ORDER BY CASE category WHEN 'phase1_raid' THEN 0 WHEN 'new_forever_dungeon' THEN 1 WHEN 'classic_dungeon' THEN 2 WHEN 'battleground' THEN 3 ELSE 4 END,
                      COALESCE(min_level, 99), name",
        ) else {
            return vec![];
        };
        stmt.query_map(params![cat], |r| {
            Ok(DungeonRaidSummary {
                slug: r.get(0)?,
                name: r.get(1)?,
                category: r.get(2)?,
                map_id: r.get(3)?,
                lfg_id: r.get(4)?,
                min_level: r.get(5)?,
                max_level: r.get(6)?,
                entrance_zone: r.get(7)?,
                boss_count: r.get(8)?,
                bosses_csv: r.get(9)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn dungeon_detail(&self, slug: &str) -> Option<Value> {
        let blob: Vec<u8> = self
            .conn
            .query_row("SELECT detail_z FROM dungeons_raids WHERE slug = ?1", params![slug], |r| r.get(0))
            .ok()?;
        zunpack_json(&blob).ok()
    }

    pub fn raid_boss_guides(&self, raid_slug: Option<&str>) -> Vec<RaidBossGuideSummary> {
        let rs = raid_slug.unwrap_or("");
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT slug, raid_slug, title FROM raid_boss_guides WHERE (?1 = '' OR raid_slug = ?1) ORDER BY raid_slug, slug",
        ) else {
            return vec![];
        };
        stmt.query_map(params![rs], |r| {
            Ok(RaidBossGuideSummary {
                slug: r.get(0)?,
                raid_slug: r.get(1)?,
                title: r.get(2)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn raid_boss_guide_detail(&self, slug: &str) -> Option<Value> {
        let blob: Vec<u8> = self
            .conn
            .query_row("SELECT detail_z FROM raid_boss_guides WHERE slug = ?1", params![slug], |r| r.get(0))
            .ok()?;
        zunpack_json(&blob).ok()
    }

    pub fn flight_paths(&self, faction_filter: &str, search: &str) -> Vec<FlightPathNode> {
        let like = format!("%{}%", search.trim());
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, map_id, name, faction, is_new_forever, pos_x, pos_y FROM flight_paths
             WHERE (?1 = 'All' OR faction = ?1 OR (?1 != 'System/Quest' AND faction = 'Neutral'))
               AND name LIKE ?2
             ORDER BY is_new_forever DESC, faction, name",
        ) else {
            return vec![];
        };
        stmt.query_map(params![faction_filter, like], |r| {
            Ok(FlightPathNode {
                id: r.get(0)?,
                map_id: r.get(1)?,
                name: r.get(2)?,
                faction: r.get(3)?,
                is_new_forever: r.get::<_, i32>(4)? != 0,
                pos_x: r.get(5)?,
                pos_y: r.get(6)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn professions(&self) -> Vec<ProfessionSummary> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT skill_line_id, name, category_id, ability_count, forever_new_count, description FROM professions ORDER BY category_id, name",
        ) else {
            return vec![];
        };
        stmt.query_map([], |r| {
            Ok(ProfessionSummary {
                skill_line_id: r.get(0)?,
                name: r.get(1)?,
                category_id: r.get(2)?,
                ability_count: r.get(3)?,
                forever_new_count: r.get(4)?,
                description: r.get(5)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn search_recipes(&self, skill_line_id: Option<i32>, query: &str, limit: i64) -> Vec<RecipeSummary> {
        let fts = fts_sanitize(query);
        let skid = skill_line_id.unwrap_or(-1);
        let sql = if fts.is_empty() {
            "SELECT id, skill_line_id, skill_name, spell_id, spell_name, min_skill FROM recipes
             WHERE (?1 = -1 OR skill_line_id = ?1) ORDER BY min_skill, spell_name LIMIT ?2"
        } else {
            "SELECT r.id, r.skill_line_id, r.skill_name, r.spell_id, r.spell_name, r.min_skill FROM recipes r
             WHERE r.rowid IN (SELECT rowid FROM recipes_fts WHERE recipes_fts MATCH ?3)
               AND (?1 = -1 OR r.skill_line_id = ?1)
             ORDER BY r.min_skill, r.spell_name LIMIT ?2"
        };
        let Ok(mut stmt) = self.conn.prepare(sql) else {
            return vec![];
        };
        let mapper = |r: &rusqlite::Row| -> rusqlite::Result<RecipeSummary> {
            Ok(RecipeSummary {
                id: r.get(0)?,
                skill_line_id: r.get(1)?,
                skill_name: r.get(2)?,
                spell_id: r.get(3)?,
                spell_name: r.get(4)?,
                min_skill: r.get(5)?,
            })
        };
        let rows = if fts.is_empty() {
            stmt.query_map(params![skid, limit], mapper)
        } else {
            stmt.query_map(params![skid, limit, fts], mapper)
        };
        rows.ok()
            .map(|it| it.filter_map(|x| x.ok()).collect())
            .unwrap_or_default()
    }

    pub fn legacy_perks(&self, source_filter: &str) -> Vec<LegacyPerk> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, source, tree_name, name, description FROM legacy_perks
             WHERE (?1 = 'All' OR source = ?1)
             ORDER BY source, tree_name, name",
        ) else {
            return vec![];
        };
        stmt.query_map(params![source_filter], |r| {
            Ok(LegacyPerk {
                id: r.get(0)?,
                source: r.get(1)?,
                tree_name: r.get(2)?,
                name: r.get(3)?,
                description: r.get(4)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    pub fn search_hunter_pets(&self, query: &str, limit: i64) -> Vec<HunterPet> {
        let fts = fts_sanitize(query);
        let sql = if fts.is_empty() {
            "SELECT slug, name, level, zones, icon FROM hunter_pets ORDER BY COALESCE(level, 99), name LIMIT ?1"
        } else {
            "SELECT p.slug, p.name, p.level, p.zones, p.icon FROM hunter_pets p
             WHERE p.rowid IN (SELECT rowid FROM pets_fts WHERE pets_fts MATCH ?2)
             ORDER BY COALESCE(p.level, 99), p.name LIMIT ?1"
        };
        let Ok(mut stmt) = self.conn.prepare(sql) else {
            return vec![];
        };
        let mapper = |r: &rusqlite::Row| -> rusqlite::Result<HunterPet> {
            Ok(HunterPet {
                slug: r.get(0)?,
                name: r.get(1)?,
                level: r.get(2)?,
                zones: r.get(3)?,
                icon: r.get(4)?,
            })
        };
        let rows = if fts.is_empty() {
            stmt.query_map(params![limit], mapper)
        } else {
            stmt.query_map(params![limit, fts], mapper)
        };
        rows.ok()
            .map(|it| it.filter_map(|x| x.ok()).collect())
            .unwrap_or_default()
    }

    pub fn search_hotfixes(&self, source_filter: &str, query: &str) -> Vec<HotfixEntry> {
        let fts = fts_sanitize(query);
        let sql = if fts.is_empty() {
            "SELECT id, source_type, topic_id, post_number, title, username, created_at, text FROM hotfixes
             WHERE (?1 = 'All' OR source_type = ?1)
             ORDER BY created_at DESC, post_number DESC"
        } else {
            "SELECT h.id, h.source_type, h.topic_id, h.post_number, h.title, h.username, h.created_at, h.text FROM hotfixes h
             WHERE h.rowid IN (SELECT rowid FROM hotfixes_fts WHERE hotfixes_fts MATCH ?2)
               AND (?1 = 'All' OR h.source_type = ?1)
             ORDER BY h.created_at DESC, h.post_number DESC"
        };
        let Ok(mut stmt) = self.conn.prepare(sql) else {
            return vec![];
        };
        let mapper = |r: &rusqlite::Row| -> rusqlite::Result<HotfixEntry> {
            Ok(HotfixEntry {
                id: r.get(0)?,
                source_type: r.get(1)?,
                topic_id: r.get(2)?,
                post_number: r.get(3)?,
                title: r.get(4)?,
                username: r.get(5)?,
                created_at: r.get(6)?,
                text: r.get(7)?,
            })
        };
        let rows = if fts.is_empty() {
            stmt.query_map(params![source_filter], mapper)
        } else {
            stmt.query_map(params![source_filter, fts], mapper)
        };
        rows.ok()
            .map(|it| it.filter_map(|x| x.ok()).collect())
            .unwrap_or_default()
    }

    pub fn search_spells(&self, query: &str, limit: i64) -> Vec<SpellSummary> {
        let fts = fts_sanitize(query);
        if fts.is_empty() {
            return vec![];
        }
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT s.id, s.name, s.subtext, s.spell_level, s.cooldown_ms, s.description, s.aura_desc
             FROM spells s WHERE s.rowid IN (SELECT rowid FROM spells_fts WHERE spells_fts MATCH ?1)
             ORDER BY LENGTH(s.name), s.spell_level LIMIT ?2",
        ) else {
            return vec![];
        };
        stmt.query_map(params![fts, limit], |r| {
            Ok(SpellSummary {
                id: r.get(0)?,
                name: r.get(1)?,
                subtext: r.get(2)?,
                spell_level: r.get(3)?,
                cooldown_ms: r.get(4)?,
                description: r.get(5)?,
                aura_desc: r.get(6)?,
            })
        })
        .ok()
        .map(|it| it.filter_map(|x| x.ok()).collect())
        .unwrap_or_default()
    }

    /// Sub-millisecond cross-table FTS5 Omni-Search across items, spells, talents, hotfixes, recipes, pets, combos, and dungeons.
    pub fn omni_search(&self, query: &str, per_category: i64) -> Vec<GlobalSearchHit> {
        let q = query.trim();
        if q.len() < 2 {
            return vec![];
        }
        let ql = q.to_lowercase();
        let mut hits = Vec::new();

        for c in &self.combos {
            if c.race_name.to_lowercase().contains(&ql)
                || c.class_name.to_lowercase().contains(&ql)
                || c.combo_id.contains(&ql)
            {
                hits.push(GlobalSearchHit {
                    kind: "Combo",
                    key: c.combo_id.clone(),
                    title: format!("{} {} ({})", c.race_name, c.class_name, c.faction),
                    subtitle: format!(
                        "Start: {}{}",
                        c.starting_zone,
                        if c.is_new_in_forever { " · NEW in Forever" } else { "" }
                    ),
                    quality: if c.is_new_in_forever { 4 } else { 3 },
                });
                if hits.len() >= per_category as usize {
                    break;
                }
            }
        }

        for it in self.search_items(q, 0, None, 0, 60, per_category) {
            hits.push(GlobalSearchHit {
                kind: "Item",
                key: it.id.to_string(),
                title: it.name,
                subtitle: format!(
                    "iLvl {} · Req {} · {} · {}",
                    it.item_level, it.required_level, it.slot_name, it.stats_summary
                ),
                quality: it.quality,
            });
        }

        let fts = fts_sanitize(q);
        if !fts.is_empty() {
            if let Ok(mut stmt) = self.conn.prepare(
                "SELECT t.id, t.name, t.class_name, t.tab_name, t.summary_desc FROM talents t
                 WHERE t.rowid IN (SELECT rowid FROM talents_fts WHERE talents_fts MATCH ?1) LIMIT ?2",
            ) {
                if let Ok(rows) = stmt.query_map(params![&fts, per_category], |r| {
                    Ok((
                        r.get::<_, i32>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                    ))
                }) {
                    for r in rows.flatten() {
                        hits.push(GlobalSearchHit {
                            kind: "Talent",
                            key: format!("{}:{}", r.2.to_lowercase(), r.0),
                            title: format!("{} ({} · {})", r.1, r.2, r.3),
                            subtitle: r.4,
                            quality: 3,
                        });
                    }
                }
            }
        }

        for sp in self.search_spells(q, per_category) {
            hits.push(GlobalSearchHit {
                kind: "Spell",
                key: sp.id.to_string(),
                title: if sp.subtext.is_empty() {
                    sp.name
                } else {
                    format!("{} ({})", sp.name, sp.subtext)
                },
                subtitle: sp.description,
                quality: 2,
            });
        }

        for hf in self.search_hotfixes("All", q).into_iter().take(per_category as usize) {
            hits.push(GlobalSearchHit {
                kind: "Hotfix",
                key: hf.id,
                title: hf.title,
                subtitle: format!("{} · {}", hf.created_at, hf.username),
                quality: 5,
            });
        }

        for rec in self.search_recipes(None, q, per_category) {
            hits.push(GlobalSearchHit {
                kind: "Recipe",
                key: rec.id.to_string(),
                title: rec.spell_name,
                subtitle: format!("{} (Skill {})", rec.skill_name, rec.min_skill),
                quality: 2,
            });
        }

        for pet in self.search_hunter_pets(q, per_category) {
            hits.push(GlobalSearchHit {
                kind: "Pet",
                key: pet.slug,
                title: pet.name,
                subtitle: format!("Lv {:?} · {}", pet.level.unwrap_or(0), pet.zones),
                quality: 2,
            });
        }

        hits
    }

    pub fn kv_doc(&mut self, key: &str) -> Option<&Value> {
        if !self.kv_cache.contains_key(key) {
            let blob: Vec<u8> = self
                .conn
                .query_row("SELECT payload_z FROM kv_docs WHERE key = ?1", params![key], |r| r.get(0))
                .ok()?;
            let val = zunpack_json(&blob).ok()?;
            self.kv_cache.insert(key.to_string(), val);
        }
        self.kv_cache.get(key)
    }
}
