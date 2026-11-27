use crate::character::Actor;
use crate::constants::SAVE_SLOTS;
use crate::inventory::Backpack;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveGame {
    pub version: String,
    pub slot: usize,
    pub player: Actor,
    pub backpack: Backpack,
    pub map_name: String,
    pub zone_level: i32,
    pub monster_alive: bool,
    pub monster: Option<Actor>,
    pub log_tail: Vec<String>,
    #[serde(default)]
    pub explored: Vec<bool>,
    #[serde(default)]
    pub gold: i32,
    /// Pass 13 — world identity for deterministic unique maps.
    #[serde(default)]
    pub world_seed: u64,
    #[serde(default)]
    pub map_x: i32,
    #[serde(default)]
    pub map_y: i32,
}

pub fn saves_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let p = parent.join("saves");
            if p.exists()
                || parent.join("QuestThroughEldermere.exe").exists()
                || parent.join("quest_through_eldermere.exe").exists()
            {
                return p;
            }
            let mut cur = parent.to_path_buf();
            for _ in 0..5 {
                let candidate = cur.join("saves");
                if candidate.exists() {
                    return candidate;
                }
                if !cur.pop() {
                    break;
                }
            }
            return parent.join("saves");
        }
    }
    PathBuf::from("saves")
}

pub fn ensure_saves_dir() -> PathBuf {
    let d = saves_dir();
    let _ = fs::create_dir_all(&d);
    d
}

pub fn slot_path(slot: usize) -> PathBuf {
    ensure_saves_dir().join(format!("slot{}.json", slot + 1))
}

pub fn save_to_slot(slot: usize, game: &SaveGame) -> Result<(), String> {
    if slot >= SAVE_SLOTS {
        return Err("Invalid slot".into());
    }
    let mut g = game.clone();
    g.slot = slot;
    g.version = crate::constants::VERSION.to_string();
    let path = slot_path(slot);
    let json = serde_json::to_string_pretty(&g).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_from_slot(slot: usize) -> Result<SaveGame, String> {
    let path = slot_path(slot);
    if !path.exists() {
        return Err(format!("No save in slot {}", slot + 1));
    }
    let data = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&data).map_err(|e| e.to_string())
}

pub fn slot_occupied(slot: usize) -> bool {
    Path::new(&slot_path(slot)).exists()
}