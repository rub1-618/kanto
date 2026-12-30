use crate::core::*;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Serialize, Deserialize, Clone)]
pub struct Turn {
    pub role: String,
    pub content: String
}

pub fn save(history: &[Turn]) -> Result<(), String> {
    let history_file = get_history_path().map_err(|err| mangle_error(err.to_string()))?;
    let content = serde_json::to_string_pretty(history).map_err(|err| mangle_error(err.to_string()))?;
    let tmp = history_file.with_extension("json.tmp");
    fs::write(&tmp, content).map_err(|err| mangle_error(err.to_string()))?;
    fs::rename(tmp, history_file).map_err(|err| mangle_error(err.to_string()))?;
    Ok(())
}

pub fn load() -> Result<Vec<Turn>, String> {
    let history_file = get_history_path().map_err(|err| mangle_error(err.to_string()))?;
    let content = match fs::read_to_string(history_file) {
        Ok(s) => s,
        Err(e) => {
            if e.kind() == std::io::ErrorKind::NotFound {
                return Ok(Vec::new());
            } else {
                return Err(mangle_error(format!("Unable to parse the history file: {e}")));
            }
        }
    };

    serde_json::from_str(&content)
        .map_err(|e| mangle_error(format!("Unable to parse loaded json: {e}")))
}

pub fn get_history_path() -> Result<PathBuf, String> {
    let home = std::env::var("HOME").map_err(|err| mangle_error(err.to_string()))?;
    Ok(PathBuf::from(home).join(KANTO_HISTORY_FILE))
}