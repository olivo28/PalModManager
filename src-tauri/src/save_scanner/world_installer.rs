use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use super::discovery::{detect_palworld_save_roots, extract_metadata_from_world};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamAccountOption {
    pub account_id: String,
    pub path: String,
    pub world_count: usize,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveArchiveInspection {
    pub archive_path: String,
    pub detected_world_name: Option<String>,
    pub world_id_hint: Option<String>,
    pub has_level_sav: bool,
    pub has_level_meta: bool,
    pub has_world_options: bool,
    pub player_saves_count: usize,
    pub total_files_count: usize,
    pub uncompressed_bytes: u64,
    pub accounts: Vec<SteamAccountOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveInstallResult {
    pub success: bool,
    pub world_id: String,
    pub target_path: String,
    pub backup_path: Option<String>,
    pub files_extracted: usize,
    pub message: String,
}

/// Detects all active Steam / local account folders under Palworld SaveGames
pub fn detect_steam_accounts() -> Vec<SteamAccountOption> {
    let mut accounts = Vec::new();
    let roots = detect_palworld_save_roots();

    for root in roots {
        if !root.exists() {
            continue;
        }

        let read_dir = match fs::read_dir(&root) {
            Ok(rd) => rd,
            Err(_) => continue,
        };

        for entry in read_dir.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let folder_name = entry.file_name().to_string_lossy().to_string();
            let lower = folder_name.to_lowercase();
            // Skip backup folders or cache
            if lower.contains("backup") || lower.contains(".palworld") || lower == "temp" {
                continue;
            }

            // Count worlds inside this account folder
            let mut world_count = 0;
            if let Ok(sub_entries) = fs::read_dir(&path) {
                for sub in sub_entries.flatten() {
                    let sub_p = sub.path();
                    if sub_p.is_dir() && sub_p.join("Level.sav").exists() {
                        world_count += 1;
                    }
                }
            }

            accounts.push(SteamAccountOption {
                account_id: folder_name,
                path: path.to_string_lossy().to_string(),
                world_count,
                is_default: false,
            });
        }
    }

    // Mark the account with the most worlds (or first) as default
    if let Some(best) = accounts.iter_mut().max_by_key(|a| a.world_count) {
        best.is_default = true;
    } else if let Some(first) = accounts.first_mut() {
        first.is_default = true;
    }

    accounts
}

/// Inspects a savegame archive to extract summary metadata and detect player saves
pub fn inspect_savegame_archive(zip_path: &str) -> Result<SaveArchiveInspection, String> {
    crate::logger::log(&format!("inspect_savegame_archive: Scanning {}", zip_path));
    let analysis = crate::zip_handler::analyze_zip(zip_path)?;

    let mut has_level_sav = false;
    let mut has_level_meta = false;
    let mut has_world_options = false;
    let mut player_saves_count = 0;
    let mut world_id_hint = None;

    for file in &analysis.files {
        let norm = file.to_lowercase().replace('\\', "/");
        if norm.ends_with("level.sav") {
            has_level_sav = true;
            // Check if immediate parent is a 32-char hex folder
            let parts: Vec<&str> = norm.split('/').collect();
            if parts.len() >= 2 {
                let candidate = parts[parts.len() - 2];
                if candidate.len() == 32 && candidate.chars().all(|c| c.is_ascii_hexdigit()) {
                    world_id_hint = Some(candidate.to_uppercase());
                }
            }
        }
        if norm.ends_with("levelmeta.sav") {
            has_level_meta = true;
        }
        if norm.ends_with("worldoption.sav") {
            has_world_options = true;
        }
        if norm.contains("players/") && norm.ends_with(".sav") {
            player_saves_count += 1;
        }
    }

    let detected_world_name = analysis.root_folder.clone().or_else(|| {
        Path::new(zip_path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
    });

    let accounts = detect_steam_accounts();

    Ok(SaveArchiveInspection {
        archive_path: zip_path.to_string(),
        detected_world_name,
        world_id_hint,
        has_level_sav,
        has_level_meta,
        has_world_options,
        player_saves_count,
        total_files_count: analysis.files.len(),
        uncompressed_bytes: 0,
        accounts,
    })
}

/// Installs a savegame archive either as a new isolated slot or overwriting an existing world
pub fn install_savegame_archive(
    zip_path: &str,
    target_account_id: &str,
    target_world_id: Option<&str>,
    program_path: &str,
) -> Result<SaveInstallResult, String> {
    crate::logger::log(&format!(
        "install_savegame_archive: zip={}, target_account={}, overwrite_slot={:?}",
        zip_path, target_account_id, target_world_id
    ));

    // 1. Locate the target account directory
    let accounts = detect_steam_accounts();
    let account = accounts
        .iter()
        .find(|a| a.account_id == target_account_id)
        .ok_or_else(|| format!("Target account '{}' not found", target_account_id))?;

    let account_path = PathBuf::from(&account.path);
    if !account_path.exists() {
        return Err(format!("Account folder does not exist: {}", account.path));
    }

    // 2. Determine target world directory and execute pre-overwrite safety backup if necessary
    let mut backup_path_str = None;
    let (final_world_id, dest_world_dir) = if let Some(twid) = target_world_id {
        let trimmed = twid.trim();
        if trimmed.is_empty() {
            return Err("Target world ID cannot be empty".to_string());
        }
        let target_dir = account_path.join(trimmed);
        if target_dir.exists() {
            crate::logger::log(&format!(
                "install_savegame_archive: Creating mandatory pre-overwrite backup of {}",
                target_dir.display()
            ));
            let backup_zip = super::repair::create_manual_world_backup(
                &target_dir.to_string_lossy(),
                program_path,
                None,
            )?;
            backup_path_str = Some(backup_zip);
        }
        (trimmed.to_string(), target_dir)
    } else {
        // Generate new unique 32-character uppercase Hex GUID
        let mut new_guid;
        let mut target_dir;
        loop {
            new_guid = uuid::Uuid::new_v4().simple().to_string().to_uppercase();
            target_dir = account_path.join(&new_guid);
            if !target_dir.exists() {
                break;
            }
        }
        (new_guid, target_dir)
    };

    // 3. Extract archive to a clean temporary directory
    let temp_root = PathBuf::from(program_path).join("temp");
    let _ = fs::create_dir_all(&temp_root);
    let temp_dir_name = format!("save_install_{}", uuid::Uuid::new_v4().simple());
    let temp_dir = temp_root.join(temp_dir_name);

    let extract_res = crate::zip_handler::extract_zip_to_temp(zip_path, &temp_dir);
    if let Err(e) = extract_res {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err(format!("Failed to decompress world archive: {}", e));
    }

    // 4. Locate relative save root within extracted files (where Level.sav is placed)
    let mut save_source_root = None;
    for entry in WalkDir::new(&temp_dir).into_iter().flatten() {
        if entry.file_type().is_file() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name == "level.sav" {
                if let Some(parent) = entry.path().parent() {
                    save_source_root = Some(parent.to_path_buf());
                    break;
                }
            }
        }
    }

    let source_dir = save_source_root.unwrap_or_else(|| temp_dir.clone());
    fs::create_dir_all(&dest_world_dir).map_err(|e| {
        let _ = fs::remove_dir_all(&temp_dir);
        format!("Failed to create destination folder: {}", e)
    })?;

    // 5. Copy normalized world files into destination
    let mut files_extracted = 0;
    for entry in WalkDir::new(&source_dir).into_iter().flatten() {
        let p = entry.path();
        if p.is_file() {
            if let Ok(rel) = p.strip_prefix(&source_dir) {
                let target_file = dest_world_dir.join(rel);
                if let Some(parent) = target_file.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if fs::copy(p, &target_file).is_ok() {
                    files_extracted += 1;
                }
            }
        }
    }

    // 6. Cleanup temp files
    let _ = fs::remove_dir_all(&temp_dir);

    if files_extracted == 0 {
        return Err("No world files could be extracted from archive".to_string());
    }

    // 7. Extract world name if LevelMeta exists for custom metadata
    let level_meta = dest_world_dir.join("LevelMeta.sav");
    let level_sav = dest_world_dir.join("Level.sav");
    let (detected_name, _, _, _, _, _, _, _) =
        extract_metadata_from_world(&dest_world_dir, &level_meta, &level_sav);

    if !detected_name.is_empty() {
        let mut custom = super::discovery::load_world_custom_meta(&dest_world_dir);
        if custom.nickname.is_none() {
            custom.nickname = Some(detected_name);
            let _ = super::discovery::save_world_custom_meta(&dest_world_dir, &custom);
        }
    }

    // 8. Invalidate discovery cache so scanner and saves view instantly reflect new world
    super::discovery::invalidate_save_world_cache(None);

    crate::logger::log(&format!(
        "install_savegame_archive: Successfully installed {} files into {}",
        files_extracted,
        dest_world_dir.display()
    ));

    Ok(SaveInstallResult {
        success: true,
        world_id: final_world_id,
        target_path: dest_world_dir.to_string_lossy().to_string(),
        backup_path: backup_path_str,
        files_extracted,
        message: "World installed successfully".to_string(),
    })
}
