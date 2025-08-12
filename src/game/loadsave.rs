use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct GameState {
    pub board: [[u16; 4]; 4],
}

pub fn save_state(path: &str, state: &GameState) {
    if let Ok(json) = serde_json::to_string(state) {
        if let Some(parent) = Path::new(path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = fs::write(path, json);
    }
}

pub fn load_state(path: &str) -> Option<GameState> {
    if let Ok(data) = fs::read_to_string(path) {
        if let Ok(state) = serde_json::from_str::<GameState>(&data) {
            return Some(state);
        }
    }
    None
}
