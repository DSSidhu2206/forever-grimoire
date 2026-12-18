use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserState {
    pub selected_combo_id: String,
    pub active_spec_slot: usize, // 0 = Primary, 1 = Dual Spec (Lv 40, 50g)
    /// Keyed by "{class_slug}_{slot}" -> map of talent_id -> points spent
    pub talent_builds: BTreeMap<String, BTreeMap<i32, i32>>,
    pub completed_milestones: BTreeSet<String>,
    pub current_level: i32,
    pub current_gold: f32,
    pub notes: String,
}

impl Default for UserState {
    fn default() -> Self {
        Self {
            selected_combo_id: "horde_undead_priest".to_string(),
            active_spec_slot: 0,
            talent_builds: BTreeMap::new(),
            completed_milestones: BTreeSet::new(),
            current_level: 1,
            current_gold: 0.0,
            notes: String::new(),
        }
    }
}

impl UserState {
    pub fn state_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = PathBuf::from(appdata).join("forever-grimoire");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join("user_state.json");
        }
        PathBuf::from("forever_grimoire_state.json")
    }

    pub fn load() -> Self {
        let p = Self::state_path();
        if let Ok(raw) = std::fs::read_to_string(&p) {
            if let Ok(st) = serde_json::from_str(&raw) {
                return st;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let p = Self::state_path();
        if let Ok(raw) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, raw);
        }
    }

    pub fn build_key(&self, class_slug: &str) -> String {
        format!("{}_slot{}", class_slug, self.active_spec_slot)
    }

    pub fn points_for(&self, class_slug: &str, talent_id: i32) -> i32 {
        self.talent_builds
            .get(&self.build_key(class_slug))
            .and_then(|m| m.get(&talent_id).copied())
            .unwrap_or(0)
    }

    pub fn total_points_in_class(&self, class_slug: &str) -> i32 {
        self.talent_builds
            .get(&self.build_key(class_slug))
            .map(|m| m.values().sum())
            .unwrap_or(0)
    }

    pub fn set_points(&mut self, class_slug: &str, talent_id: i32, pts: i32) {
        let key = self.build_key(class_slug);
        let entry = self.talent_builds.entry(key).or_default();
        if pts <= 0 {
            entry.remove(&talent_id);
        } else {
            entry.insert(talent_id, pts);
        }
        self.save();
    }

    pub fn reset_class_build(&mut self, class_slug: &str) {
        let key = self.build_key(class_slug);
        self.talent_builds.remove(&key);
        self.save();
    }
}
