#![allow(dead_code)]
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct DbMetadata {
    /// Always displayed ABOVE collected_at per data provenance contract
    pub verified_at: String,
    pub verified_at_utc: String,
    pub collected_at: String,
    pub collected_at_utc: String,
    pub game_title: String,
    pub live_build: String,
    pub live_published_utc: String,
    pub ptr_build: String,
    pub ptr_published_utc: String,
    pub latest_hotfix_utc: String,
    pub latest_hotfix_label: String,
}

#[derive(Debug, Clone)]
pub struct RaceInfo {
    pub id: i32,
    pub name: String,
    pub faction: String,
    pub faction_id: i32,
    pub starting_zone: String,
    pub lore_name: String,
    pub lore_desc: String,
}

#[derive(Debug, Clone)]
pub struct RacialAbility {
    pub id: i64,
    pub race_id: i32,
    pub race_name: String,
    pub faction: String,
    pub kind: String,
    pub spell_id: Option<i64>,
    pub name: String,
    pub description: String,
    pub cooldown_sec: Option<f64>,
    pub duration_sec: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub id: i32,
    pub name: String,
    pub slug: String,
    pub class_mask: i64,
    pub power_types: String,
    pub armor_profs: String,
    pub weapon_profs: String,
    pub talent_count: i32,
    pub spell_count: i32,
    pub deep_dive_title: String,
}

#[derive(Debug, Clone)]
pub struct RaceClassCombo {
    pub combo_id: String,
    pub faction: String,
    pub race_id: i32,
    pub race_name: String,
    pub class_id: i32,
    pub class_name: String,
    pub is_new_in_forever: bool,
    pub starting_zone: String,
    pub synergy_summary: String,
}

#[derive(Debug, Clone)]
pub struct TalentTab {
    pub id: i32,
    pub class_id: i32,
    pub class_name: String,
    pub name: String,
    pub order_index: i32,
}

#[derive(Debug, Clone)]
pub struct TalentNode {
    pub id: i32,
    pub tab_id: i32,
    pub class_id: i32,
    pub class_name: String,
    pub tab_name: String,
    pub name: String,
    pub tier_id: i32,
    pub column_index: i32,
    pub max_rank: i32,
    pub prereq_talent_id: i32,
    pub summary_desc: String,
}

#[derive(Debug, Clone)]
pub struct ClassSpell {
    pub spell_id: i64,
    pub name: String,
    pub subtext: String,
    pub learn_level: i32,
    pub cooldown_ms: i64,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct SpellSummary {
    pub id: i64,
    pub name: String,
    pub subtext: String,
    pub spell_level: i32,
    pub cooldown_ms: i64,
    pub description: String,
    pub aura_desc: String,
}

#[derive(Debug, Clone)]
pub struct ItemSummary {
    pub id: i64,
    pub name: String,
    pub item_level: i32,
    pub required_level: i32,
    pub quality: i32,
    pub inventory_type: i32,
    pub slot_name: String,
    pub class_id: i32,
    pub class_name: String,
    pub subclass_name: String,
    pub item_set_id: i32,
    pub allowable_class: i64,
    pub stats_summary: String,
}

#[derive(Debug, Clone)]
pub struct ItemSetSummary {
    pub id: i32,
    pub name: String,
    pub piece_count: i32,
    pub bonus_count: i32,
    pub bonuses_summary: String,
}

#[derive(Debug, Clone)]
pub struct BisListSummary {
    pub id: i64,
    pub class_slug: String,
    pub bracket: String,
    pub spec_slug: String,
    pub title: String,
    pub slot_count: i32,
}

#[derive(Debug, Clone)]
pub struct DungeonRaidSummary {
    pub slug: String,
    pub name: String,
    pub category: String,
    pub map_id: Option<i32>,
    pub lfg_id: Option<i32>,
    pub min_level: Option<i32>,
    pub max_level: Option<i32>,
    pub entrance_zone: String,
    pub boss_count: i32,
    pub bosses_csv: String,
}

#[derive(Debug, Clone)]
pub struct RaidBossGuideSummary {
    pub slug: String,
    pub raid_slug: String,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct FlightPathNode {
    pub id: i32,
    pub map_id: i32,
    pub name: String,
    pub faction: String,
    pub is_new_forever: bool,
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct ProfessionSummary {
    pub skill_line_id: i32,
    pub name: String,
    pub category_id: i32,
    pub ability_count: i32,
    pub forever_new_count: i32,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct RecipeSummary {
    pub id: i64,
    pub skill_line_id: i32,
    pub skill_name: String,
    pub spell_id: i64,
    pub spell_name: String,
    pub min_skill: i32,
}

#[derive(Debug, Clone)]
pub struct LegacyPerk {
    pub id: String,
    pub source: String,
    pub tree_name: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct HunterPet {
    pub slug: String,
    pub name: String,
    pub level: Option<i32>,
    pub zones: String,
    pub icon: String,
}

#[derive(Debug, Clone)]
pub struct HotfixEntry {
    pub id: String,
    pub source_type: String,
    pub topic_id: i64,
    pub post_number: i32,
    pub title: String,
    pub username: String,
    pub created_at: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct GlobalSearchHit {
    pub kind: &'static str,
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub quality: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbStats {
    pub verified_at: String,
    pub verified_at_utc: String,
    pub collected_at: String,
    pub collected_at_utc: String,
    pub live_build: String,
    pub ptr_build: String,
    pub db_bytes: u64,
    pub table_counts: Vec<(String, i64)>,
}

#[derive(Debug, Clone)]
pub struct ClassHotfixItem {
    pub date_label: String,
    pub topic_title: String,
    pub verbatim_text: String,
}

#[derive(Debug, Clone)]
pub struct BisSlotEntry {
    pub slot: String,
    pub item_name: String,
    pub item_id: Option<i64>,
    pub source: String,
    pub rank_label: String,
}

/// Helper to safely pull string fields out of decompressed JSON details
pub fn json_str<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("")
}
