use crate::core::*;
use std::{fs, path::PathBuf};

pub fn ensure_directories() -> Result<(), String> {
    
    let home = std::env::var("HOME").map_err(|err| mangle_error(err.to_string()))?;
    let home_dir = PathBuf::from(home);

    // ~/.local/share/kanto
    let main_dir = home_dir.join(KANTO_MAIN_DIR);
    if !main_dir.exists() {
        fs::create_dir_all(main_dir)
            .map_err(|e|
                mangle_error(format!("unable to setup '~/.local/share/kanto/': {e}"))
            )?;
    }
    
    // ~/.local/share/kanto/mem
    let mem_dir = home_dir.join(KANTO_MEM_DIR);
    if !mem_dir.exists() {
        fs::create_dir_all(mem_dir)
            .map_err(|e|
                mangle_error(format!("unable to setup '~/.local/share/kanto/mem/': {e}"))
        )?;
    }

    Ok(())
}