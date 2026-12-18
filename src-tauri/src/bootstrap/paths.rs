use std::path::PathBuf;
use crate::{db, logger, models::AppData, safety_backup};

pub fn load_initial_app_data() -> AppData {
    #[cfg(target_os = "windows")]
    let program_path = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("PalModManager");

    #[cfg(not(target_os = "windows"))]
    let program_path = std::env::var("HOME")
        .map(|h| PathBuf::from(h).join(".local").join("share"))
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("PalModManager");

    let default_program_path = program_path.clone();

    // Check if executable directory contains a portable sentinel or local data.json
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|parent| parent.to_path_buf()));

    let is_portable_boot = exe_dir.as_ref().map(|dir| {
        dir.join("portable.txt").is_file()
            || dir.join(".portable").is_file()
            || dir.join("data.json").is_file()
    }).unwrap_or(false);

    let mut active_program_path = if is_portable_boot {
        let p_dir = exe_dir.unwrap();
        logger::log(&format!("Portable environment detected alongside executable: {}", p_dir.display()));
        p_dir
    } else {
        default_program_path.clone()
    };

    logger::log(&format!("Loading database from {}", active_program_path.display()));
    let start_db = std::time::Instant::now();
    let mut data = db::load_db(&active_program_path.to_string_lossy());

    // Auto-create initial snapshot if game path is configured
    if !data.settings.game_path.is_empty() {
        let _ = safety_backup::create_initial_safety_backup(&data.settings.game_path, &active_program_path.to_string_lossy(), false);
    }

    logger::log(&format!("Database loaded successfully in {:?}", start_db.elapsed()));

    if !is_portable_boot {
        if let Some(ref custom_path) = data.settings.custom_data_path {
            if !custom_path.is_empty() {
                let target_dir = if custom_path == "__portable__" {
                    std::env::current_exe()
                        .ok()
                        .and_then(|p| p.parent().map(|parent| parent.to_path_buf()))
                        .unwrap_or_else(|| default_program_path.clone())
                } else {
                    PathBuf::from(custom_path)
                };
                logger::log(&format!("Redirecting database location to custom path: {}", target_dir.display()));
                active_program_path = target_dir;
                let custom_data = db::load_db(&active_program_path.to_string_lossy());
                data = custom_data;
            }
        }
    } else {
        data.settings.custom_data_path = Some("__portable__".to_string());
    }

    if data.settings.program_path != active_program_path.to_string_lossy().to_string() {
        data.settings.program_path = active_program_path.to_string_lossy().to_string();
        let _ = db::save_db(&active_program_path.to_string_lossy(), &data);
    }

    data
}
