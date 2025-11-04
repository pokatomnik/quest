use std::{collections::HashMap, error::Error, fs, path::PathBuf};

use bincode::{Decode, Encode};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Encode, Decode, Debug)]
pub struct State {
    pub hero: super::hero::Hero,
}

impl State {
    fn default() -> Self {
        Self {
            hero: super::hero::Hero {
                inventory_items: HashMap::new(),
            },
        }
    }

    fn storage_path() -> Option<PathBuf> {
        let home_dir = std::env::home_dir();
        if home_dir.is_none() {
            return None;
        }
        let data_dir = home_dir.unwrap().join(".quest");
        let create_data_dir_result = std::fs::create_dir_all(&data_dir);
        if create_data_dir_result.is_err() {
            return None;
        }
        return Some(data_dir.join("state.bin"));
    }

    pub fn load() -> Self {
        let storage_path = State::storage_path();
        if storage_path.is_none() {
            return Self::default();
        }
        let bytes = fs::read(State::storage_path().unwrap());
        if bytes.is_err() {
            return Self::default();
        }
        let bytes = bytes.unwrap();
        let deserialize_result = bincode::decode_from_slice(&bytes, bincode::config::standard());
        if deserialize_result.is_err() {
            return Self::default();
        }
        let (state, _) = deserialize_result.unwrap();
        state
    }

    pub fn save(&self) -> Result<(), Box<dyn Error>> {
        let storage_path = State::storage_path();
        if storage_path.is_none() {
            return Err("Failed to save state".into());
        }

        let bytes = bincode::encode_to_vec(self, bincode::config::standard())?;
        fs::write(storage_path.unwrap(), bytes)?;
        Ok(())
    }
}
