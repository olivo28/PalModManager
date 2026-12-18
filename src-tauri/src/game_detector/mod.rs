use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::fs;

pub mod installation_store;

/// Palworld Steam Application ID
pub const PALWORLD_STEAM_APP_ID: &str = "1623730";

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DetectedInstallation {
    pub path: String,
    pub platform: String,
}

/// Validates whether a given path string points to a Palworld installation.
/// Returns Ok(canonical_path) if valid, or Err(descriptive_error) if not.
pub fn validate_game_path_str(path: &str) -> Result<String, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Path is empty".to_string());
    }

    let p = PathBuf::from(trimmed);
    if !p.exists() {
        return Err("Path does not exist on disk".to_string());
    }

    match crate::dependency_checker::detect_game_root(&p) {
        Some(root) => Ok(root.to_string_lossy().into_owned()),
        None => Err("Path does not look like a Palworld installation (missing Pal/Content/Paks and Pal/Binaries)".to_string()),
    }
}

#[tauri::command]
pub fn validate_game_path(path: String) -> Result<String, String> {
    validate_game_path_str(&path)
}

#[tauri::command]
pub async fn auto_detect_game_path() -> Result<Option<String>, String> {
    let detected = tauri::async_runtime::spawn_blocking(auto_detect_palworld_path)
        .await
        .map_err(|e| format!("Auto-detect worker failed: {}", e))?;

    if let Some(ref p) = detected {
        crate::logger::log(&format!("[GameDetector] Auto-detected Palworld installation at '{}'", p));
    } else {
        crate::logger::log("[GameDetector] No Palworld installation found via auto-detection");
    }
    Ok(detected)
}

#[tauri::command]
pub async fn detect_all_game_paths() -> Result<Vec<DetectedInstallation>, String> {
    let installations = tauri::async_runtime::spawn_blocking(detect_all_palworld_installations)
        .await
        .map_err(|e| format!("Multi-install detection worker failed: {}", e))?;

    let summary: Vec<String> = installations
        .iter()
        .map(|i| format!("{} ({})", i.platform, i.path))
        .collect();
    crate::logger::log(&format!(
        "[GameDetector] Found {} Palworld installation(s): [{}]",
        installations.len(),
        summary.join(", ")
    ));
    Ok(installations)
}

fn canonical_dedup_key(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let trimmed = s.trim_end_matches('/');
    #[cfg(target_os = "windows")]
    {
        trimmed.to_lowercase()
    }
    #[cfg(not(target_os = "windows"))]
    {
        trimmed.to_string()
    }
}

/// Discovers all valid Palworld installations across Steam VDF libraries and standard drive paths.
/// Always orders Steam installations before Xbox Game Pass installations.
pub fn detect_all_palworld_installations() -> Vec<DetectedInstallation> {
    let mut seen = HashSet::new();
    let mut steam_installs = Vec::new();
    let mut xbox_installs = Vec::new();

    let mut register_candidate = |candidate: PathBuf| {
        if !candidate.exists() {
            return;
        }
        if let Some(root) = crate::dependency_checker::detect_game_root(&candidate) {
            let key = canonical_dedup_key(&root);
            if seen.insert(key) {
                let is_xbox = crate::dependency_checker::is_wingdk_root(&root);
                let item = DetectedInstallation {
                    path: root.to_string_lossy().into_owned(),
                    platform: if is_xbox { "Xbox".to_string() } else { "Steam".to_string() },
                };
                if is_xbox {
                    xbox_installs.push(item);
                } else {
                    steam_installs.push(item);
                }
            }
        }
    };

    for vdf_path in get_steam_vdf_locations() {
        if vdf_path.is_file() {
            for found in parse_vdf_find_all_palworld(&vdf_path) {
                register_candidate(found);
            }
        }
    }

    for candidate in get_candidate_game_paths() {
        register_candidate(candidate);
    }

    steam_installs.extend(xbox_installs);
    steam_installs
}

/// Automatically searches for Palworld installations across Steam libraries and default drive locations.
pub fn auto_detect_palworld_path() -> Option<String> {
    detect_all_palworld_installations()
        .into_iter()
        .next()
        .map(|i| i.path)
}

/// Returns active local drive letters (fixed or removable) on Windows, skipping network/cloud/optical drives
/// whose `Path::exists()` probes can stall the OS for seconds.
#[cfg(target_os = "windows")]
pub fn get_local_windows_drives() -> Vec<char> {
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalDrives() -> u32;
        fn GetDriveTypeW(lp_root_path_name: *const u16) -> u32;
    }

    let mask = unsafe { GetLogicalDrives() };
    let mut drives = Vec::new();

    for idx in 2u32..26u32 {
        if (mask & (1 << idx)) == 0 {
            continue;
        }
        let letter = (b'A' + idx as u8) as char;
        let root_utf16: [u16; 4] = [letter as u16, b':' as u16, b'\\' as u16, 0];
        let drive_type = unsafe { GetDriveTypeW(root_utf16.as_ptr()) };
        if drive_type == DRIVE_FIXED || drive_type == DRIVE_REMOVABLE {
            drives.push(letter);
        }
    }

    if drives.is_empty() {
        drives.push('C');
    }
    drives
}

/// Discovers common steamapps/libraryfolders.vdf paths across operating systems.
fn get_steam_vdf_locations() -> Vec<PathBuf> {
    let mut locations = Vec::new();

    #[cfg(target_os = "windows")]
    {
        // Try reading Steam installation path from Windows Registry
        if let Ok(reg_path) = get_steam_path_from_registry() {
            locations.push(PathBuf::from(reg_path).join("steamapps").join("libraryfolders.vdf"));
        }

        // Standard Windows Steam directories
        locations.push(PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\libraryfolders.vdf"));
        locations.push(PathBuf::from(r"C:\Program Files\Steam\steamapps\libraryfolders.vdf"));
        locations.push(PathBuf::from(r"C:\Steam\steamapps\libraryfolders.vdf"));

        // Check active local drives for Steam\steamapps\libraryfolders.vdf
        for drive_char in get_local_windows_drives() {
            locations.push(PathBuf::from(format!(r"{}:\Steam\steamapps\libraryfolders.vdf", drive_char)));
            locations.push(PathBuf::from(format!(r"{}:\SteamLibrary\steamapps\libraryfolders.vdf", drive_char)));
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let home_p = PathBuf::from(home);
            locations.push(home_p.join(".local/share/Steam/steamapps/libraryfolders.vdf"));
            locations.push(home_p.join(".steam/steam/steamapps/libraryfolders.vdf"));
            locations.push(home_p.join(".steam/root/steamapps/libraryfolders.vdf"));
            locations.push(PathBuf::from("/home/deck/.local/share/Steam/steamapps/libraryfolders.vdf"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let home_p = PathBuf::from(home);
            locations.push(home_p.join("Library/Application Support/Steam/steamapps/libraryfolders.vdf"));
        }
    }

    locations
}

#[cfg(target_os = "windows")]
fn get_steam_path_from_registry() -> Result<String, ()> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let steam_key = hkcu.open_subkey(r"Software\Valve\Steam").map_err(|_| ())?;
    steam_key.get_value::<String, _>("SteamPath").map_err(|_| ())
}

/// Parses a Steam libraryfolders.vdf file to extract all valid Palworld directories.
fn parse_vdf_find_all_palworld(vdf_path: &Path) -> Vec<PathBuf> {
    let mut results = Vec::new();
    let Ok(content) = fs::read_to_string(vdf_path) else {
        return results;
    };
    let mut current_lib_path: Option<PathBuf> = None;
    let mut has_palworld_app = false;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("\"path\"") {
            if let Some(path_val) = extract_vdf_quoted_value(trimmed) {
                let clean_path = path_val.replace(r"\\", r"\");
                current_lib_path = Some(PathBuf::from(clean_path));
                has_palworld_app = false;
            }
        }

        if trimmed.contains(PALWORLD_STEAM_APP_ID) {
            has_palworld_app = true;
        }

        if (trimmed == "}" || has_palworld_app) && current_lib_path.is_some() {
            if let Some(ref lib) = current_lib_path {
                let candidate = lib.join("steamapps").join("common").join("Palworld");
                if candidate.exists() {
                    if let Some(root) = crate::dependency_checker::detect_game_root(&candidate) {
                        if !results.contains(&root) {
                            results.push(root);
                        }
                    }
                }
            }
            if trimmed == "}" {
                current_lib_path = None;
                has_palworld_app = false;
            }
        }
    }

    results
}

/// Helper to extract the second quoted string in a line like: `"path" "D:\\SteamLibrary"`
pub fn extract_vdf_quoted_value(line: &str) -> Option<String> {
    let quotes: Vec<usize> = line.match_indices('"').map(|(i, _)| i).collect();
    if quotes.len() >= 4 {
        let val = &line[quotes[2] + 1..quotes[3]];
        return Some(val.to_string());
    }
    None
}

/// Common candidate directories across various drives and gaming platforms.
fn get_candidate_game_paths() -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut candidates = Vec::new();

    #[cfg(target_os = "windows")]
    {
        let local_drives = get_local_windows_drives();

        // Pass 1: Scan all Steam library locations across active local drives before checking Xbox paths
        for d in &local_drives {
            candidates.push(PathBuf::from(format!(r"{}:\SteamLibrary\steamapps\common\Palworld", d)));
            candidates.push(PathBuf::from(format!(r"{}:\Steam\steamapps\common\Palworld", d)));
            candidates.push(PathBuf::from(format!(r"{}:\Program Files (x86)\Steam\steamapps\common\Palworld", d)));
            candidates.push(PathBuf::from(format!(r"{}:\Program Files\Steam\steamapps\common\Palworld", d)));
            candidates.push(PathBuf::from(format!(r"{}:\Games\Steam\steamapps\common\Palworld", d)));
            candidates.push(PathBuf::from(format!(r"{}:\Games\SteamLibrary\steamapps\common\Palworld", d)));
            candidates.push(PathBuf::from(format!(r"{}:\Games\Palworld", d)));
        }

        // Pass 2: Scan Xbox Game Pass locations across active local drives
        for d in &local_drives {
            candidates.push(PathBuf::from(format!(r"{}:\XboxGames\Palworld\Content", d)));
            candidates.push(PathBuf::from(format!(r"{}:\XboxGames\Palworld", d)));
            candidates.push(PathBuf::from(format!(r"{}:\ModifiableWindowsApps\Palworld", d)));
            candidates.push(PathBuf::from(format!(r"{}:\Games\XboxGames\Palworld\Content", d)));
            candidates.push(PathBuf::from(format!(r"{}:\Games\XboxGames\Palworld", d)));
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let home_p = PathBuf::from(home);
            candidates.push(home_p.join(".local/share/Steam/steamapps/common/Palworld"));
            candidates.push(home_p.join(".steam/steam/steamapps/common/Palworld"));
            candidates.push(PathBuf::from("/home/deck/.local/share/Steam/steamapps/common/Palworld"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let home_p = PathBuf::from(home);
            candidates.push(home_p.join("Library/Application Support/Steam/steamapps/common/Palworld"));
        }
    }

    candidates
}
