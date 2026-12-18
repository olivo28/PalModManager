use std::fs;
use std::path::{Path, PathBuf};
use crate::models::{AppData, DependencyMode, ModInfo, Profile};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstallationSnapshot {
    pub game_path: String,
    pub platform: String,
    pub saved_at: String,
    pub mods: Vec<ModInfo>,
    pub profiles: Vec<Profile>,
    pub current_profile_id: String,
}

pub fn normalize_path_key(game_path: &str) -> String {
    let normalized = game_path.trim().replace('\\', "/");
    let trimmed = normalized.trim_end_matches('/');
    #[cfg(target_os = "windows")]
    {
        trimmed.to_lowercase()
    }
    #[cfg(not(target_os = "windows"))]
    {
        trimmed.to_string()
    }
}

/// Deterministic FNV-1a 64-bit hash so snapshot filenames remain short and cross-platform safe.
pub fn path_hash_hex(game_path: &str) -> String {
    let key = normalize_path_key(game_path);
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in key.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

pub fn snapshot_file_path(program_path: &str, game_path: &str) -> PathBuf {
    PathBuf::from(program_path)
        .join("installations")
        .join(format!("{}.json", path_hash_hex(game_path)))
}

fn detect_platform_label(game_path: &str) -> String {
    let path = Path::new(game_path);
    let root = crate::dependency_checker::detect_game_root(path).unwrap_or_else(|| path.to_path_buf());
    if crate::dependency_checker::is_wingdk_root(&root) {
        "Xbox".to_string()
    } else if root.join("Pal").join("Binaries").join("Win64").exists() {
        "Steam".to_string()
    } else {
        "Unknown".to_string()
    }
}

fn build_fresh_default_profile(profile_id: String) -> Profile {
    Profile {
        id: profile_id,
        name: "Default".to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
        installed_mod_ids: Vec::new(),
        enabled_mod_ids: Vec::new(),
        ue4ss_enabled: false,
        palschema_enabled: false,
        dependency_mode: DependencyMode::None,
        mod_folders: Vec::new(),
        load_order_metadata: None,
        force_load_order_ue4ss: None,
        force_load_order_palschema: None,
        hide_native_mods: None,
        ue4ss_version: None,
        palschema_version: None,
        altermatic_version: None,
        unipalui_version: None,
        compatibility_patches: None,
        ue4ss_control_mode: None,
    }
}

pub fn save_installation_snapshot(program_path: &str, data: &AppData) -> Result<(), String> {
    if program_path.trim().is_empty() || data.settings.game_path.trim().is_empty() {
        return Ok(());
    }

    let snap_path = snapshot_file_path(program_path, &data.settings.game_path);
    if let Some(parent) = snap_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create installations snapshot dir: {}", e))?;
    }

    let snapshot = InstallationSnapshot {
        game_path: data.settings.game_path.clone(),
        platform: detect_platform_label(&data.settings.game_path),
        saved_at: chrono::Utc::now().to_rfc3339(),
        mods: data.mods.clone(),
        profiles: data.profiles.clone(),
        current_profile_id: data.current_profile_id.clone(),
    };

    let json = serde_json::to_string_pretty(&snapshot)
        .map_err(|e| format!("Failed to serialize installation snapshot: {}", e))?;

    let tmp_path = snap_path.with_extension("json.tmp");
    fs::write(&tmp_path, &json)
        .map_err(|e| format!("Failed to write temp snapshot: {}", e))?;

    if let Err(rename_err) = fs::rename(&tmp_path, &snap_path) {
        let _ = fs::remove_file(&tmp_path);
        fs::write(&snap_path, &json)
            .map_err(|e| format!("Failed to write snapshot ({} / {}): {}", rename_err, e, snap_path.display()))?;
    }

    crate::logger::log(&format!(
        "[InstallationStore] Saved snapshot for '{}' (mods: {}, profiles: {})",
        data.settings.game_path,
        data.mods.len(),
        data.profiles.len()
    ));
    Ok(())
}

pub fn load_installation_snapshot(program_path: &str, game_path: &str) -> Option<InstallationSnapshot> {
    if program_path.trim().is_empty() || game_path.trim().is_empty() {
        return None;
    }

    let snap_path = snapshot_file_path(program_path, game_path);
    if !snap_path.is_file() {
        return None;
    }

    let contents = match fs::read_to_string(&snap_path) {
        Ok(c) => c,
        Err(e) => {
            crate::logger::log(&format!(
                "[InstallationStore] [WARN] Failed to read snapshot '{}': {}",
                snap_path.display(),
                e
            ));
            return None;
        }
    };

    match serde_json::from_str::<InstallationSnapshot>(&contents) {
        Ok(snap) => Some(snap),
        Err(e) => {
            crate::logger::log(&format!(
                "[InstallationStore] [WARN] Failed to parse snapshot '{}': {}",
                snap_path.display(),
                e
            ));
            None
        }
    }
}

/// Persists the outgoing installation's mods/profiles and restores or initializes the incoming one.
/// Returns true if an existing snapshot was restored, false otherwise.
pub fn switch_installation_state(data: &mut AppData, new_game_path: &str) -> bool {
    let old_key = normalize_path_key(&data.settings.game_path);
    let new_key = normalize_path_key(new_game_path);

    if !old_key.is_empty() && old_key == new_key {
        data.settings.game_path = new_game_path.to_string();
        return false;
    }

    let program_path = data.settings.program_path.clone();

    if !old_key.is_empty() {
        if let Err(e) = save_installation_snapshot(&program_path, data) {
            crate::logger::log(&format!("[InstallationStore] [ERROR] Could not save outgoing snapshot: {}", e));
        }
    }

    data.settings.game_path = new_game_path.to_string();

    if let Some(snap) = load_installation_snapshot(&program_path, new_game_path) {
        data.mods = snap.mods;
        data.profiles = snap.profiles;
        data.current_profile_id = snap.current_profile_id;

        if data.profiles.is_empty() {
            let hash_hex = path_hash_hex(new_game_path);
            let fallback_id = if old_key.is_empty() {
                "default".to_string()
            } else {
                format!("default_{}", &hash_hex[..8])
            };
            if !program_path.trim().is_empty() {
                crate::profiles::utils::ensure_profile_structure(&program_path, &fallback_id);
            }
            data.profiles.push(build_fresh_default_profile(fallback_id.clone()));
            data.current_profile_id = fallback_id;
        } else if !data.profiles.iter().any(|p| p.id == data.current_profile_id) {
            data.current_profile_id = data.profiles[0].id.clone();
        }

        crate::logger::log(&format!(
            "[InstallationStore] Restored snapshot for '{}' (mods: {}, profiles: {})",
            new_game_path,
            data.mods.len(),
            data.profiles.len()
        ));
        return true;
    }

    // First-time path assignment keeps any existing in-memory/migrated mods & profiles intact.
    if old_key.is_empty() {
        return false;
    }

    // Use a per-installation profile ID prefix so disabled mods and archived configs never collide on disk.
    let hash_hex = path_hash_hex(new_game_path);
    let initial_profile_id = format!("default_{}", &hash_hex[..8]);
    if !program_path.trim().is_empty() {
        crate::profiles::utils::ensure_profile_structure(&program_path, &initial_profile_id);
    }

    data.mods = Vec::new();
    data.profiles = vec![build_fresh_default_profile(initial_profile_id.clone())];
    data.current_profile_id = initial_profile_id.clone();

    crate::logger::log(&format!(
        "[InstallationStore] Initialized fresh workspace for '{}' (profile_id: '{}')",
        new_game_path,
        initial_profile_id
    ));
    false
}
