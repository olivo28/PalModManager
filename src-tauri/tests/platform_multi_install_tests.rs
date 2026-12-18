use std::fs;
use std::path::{Path, PathBuf};

use palmodmanager_lib::dependency_checker::{build_game_profile, get_binaries_dir, is_wingdk_root};
use palmodmanager_lib::game_detector::installation_store::switch_installation_state;
use palmodmanager_lib::models::{AppData, DependencyMode, ModInfo, ModType, Profile};

struct TempTestDir(PathBuf);

impl TempTestDir {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("{}_{}", prefix, uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).expect("create temp test dir");
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempTestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn make_sample_mod(id: &str, name: &str, game_path: &str) -> ModInfo {
    ModInfo {
        id: id.to_string(),
        name: name.to_string(),
        mod_type: ModType::Pak,
        nexus_mod_id: Some(1234),
        nexus_url: None,
        nexus_author: Some("Olivo28".to_string()),
        nexus_summary: None,
        nexus_picture_url: None,
        nexus_endorsements: None,
        nexus_downloads: None,
        version: "1.0.0".to_string(),
        install_date: "2026-12-17T00:00:00Z".to_string(),
        source_zip: "mod.zip".to_string(),
        config_path: None,
        config_paths: None,
        config_type: None,
        enabled: true,
        game_path: game_path.to_string(),
        disabled_path: String::new(),
        pak_destination: None,
        has_enabled_txt: false,
        mods_txt_order: None,
        extra_files: Vec::new(),
        nexus_description: None,
        nexus_version_cached: None,
        nexus_cached_at: None,
        nexus_category: None,
        nexus_tags: Vec::new(),
        github_repo: None,
        github_version: None,
        github_cached_at: None,
        update_date: None,
        library_zip: None,
        ignored_version: None,
        nexus_file_id: None,
        ignored_keys: None,
        has_pending_update: None,
        origin_load_method: None,
        custom_notes: Some("Custom note".to_string()),
        original_name: Some(name.to_string()),
        custom_name: Some(format!("{} Custom", name)),
        fomod_choices: None,
        palschema_mod_id: None,
    }
}

fn make_sample_profile(id: &str, name: &str, mod_ids: Vec<String>) -> Profile {
    Profile {
        id: id.to_string(),
        name: name.to_string(),
        created_at: "2026-12-17T00:00:00Z".to_string(),
        installed_mod_ids: mod_ids.clone(),
        enabled_mod_ids: mod_ids,
        ue4ss_enabled: true,
        palschema_enabled: false,
        dependency_mode: DependencyMode::Standard,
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

#[test]
fn steam_with_stray_wingdk_folder_detects_as_steam() {
    let tmp = TempTestDir::new("pmm_steam_stray_wingdk");
    let root = tmp.path();

    fs::create_dir_all(root.join("Pal/Content/Paks")).unwrap();
    fs::create_dir_all(root.join("Pal/Binaries/Win64")).unwrap();
    fs::create_dir_all(root.join("Pal/Binaries/WinGDK")).unwrap();
    fs::write(root.join("Pal/Binaries/Win64/Palworld-Win64-Shipping.exe"), b"MZ").unwrap();

    assert!(!is_wingdk_root(root), "Stray empty WinGDK folder must not override real Win64 exe");
    assert_eq!(
        get_binaries_dir(root).file_name().and_then(|n| n.to_str()),
        Some("Win64")
    );
    assert_eq!(build_game_profile(root).platform, "Steam");
}

#[test]
fn xbox_with_wingdk_shipping_exe_detects_as_xbox() {
    let tmp = TempTestDir::new("pmm_xbox_wingdk");
    let root = tmp.path();

    fs::create_dir_all(root.join("Pal/Content/Paks")).unwrap();
    fs::create_dir_all(root.join("Pal/Binaries/WinGDK")).unwrap();
    fs::write(root.join("Pal/Binaries/WinGDK/Palworld-WinGDK-Shipping.exe"), b"MZ").unwrap();

    assert!(is_wingdk_root(root), "Real WinGDK exe must detect as Xbox/WinGDK");
    assert_eq!(
        get_binaries_dir(root).file_name().and_then(|n| n.to_str()),
        Some("WinGDK")
    );
    assert_eq!(build_game_profile(root).platform, "Xbox");
}

#[test]
fn installation_store_roundtrip_isolates_two_paths() {
    let tmp = TempTestDir::new("pmm_install_store");
    let program_dir = tmp.path().join("program_data");
    let path_a = tmp.path().join("SteamPalworld").to_string_lossy().into_owned();
    let path_b = tmp.path().join("XboxPalworld").to_string_lossy().into_owned();

    let mut data = AppData::default();
    data.settings.program_path = program_dir.to_string_lossy().into_owned();
    data.settings.game_path = path_a.clone();
    data.settings.language = Some("es".to_string());
    data.mods = vec![make_sample_mod("mod-a", "SteamMod", &path_a)];
    data.profiles = vec![make_sample_profile("default", "Default", vec!["mod-a".to_string()])];
    data.current_profile_id = "default".to_string();

    // Switch A -> B: A should be snapshotted, B gets isolated fresh workspace with default_<hash>
    let restored_b = switch_installation_state(&mut data, &path_b);
    assert!(!restored_b);
    assert_eq!(data.settings.game_path, path_b);
    assert!(data.mods.is_empty(), "Installation B must not inherit mods from A");
    assert_eq!(data.profiles.len(), 1);
    assert!(
        data.current_profile_id.starts_with("default_"),
        "Installation B profile ID must be isolated from 'default', got '{}'",
        data.current_profile_id
    );
    assert_eq!(data.settings.language.as_deref(), Some("es"));

    // Add a mod in B
    data.mods.push(make_sample_mod("mod-b", "XboxMod", &path_b));
    data.profiles[0].installed_mod_ids.push("mod-b".to_string());

    // Switch B -> A: A should be restored with its exact mod & profile
    let restored_a = switch_installation_state(&mut data, &path_a);
    assert!(restored_a);
    assert_eq!(data.settings.game_path, path_a);
    assert_eq!(data.mods.len(), 1);
    assert_eq!(data.mods[0].id, "mod-a");
    assert_eq!(data.mods[0].custom_name.as_deref(), Some("SteamMod Custom"));
    assert_eq!(data.current_profile_id, "default");
    assert_eq!(data.settings.language.as_deref(), Some("es"));

    // Switch A -> B again: B should restore its own mod-b
    let restored_b_again = switch_installation_state(&mut data, &path_b);
    assert!(restored_b_again);
    assert_eq!(data.mods.len(), 1);
    assert_eq!(data.mods[0].id, "mod-b");
}

#[test]
fn installation_store_same_path_does_not_reset() {
    let tmp = TempTestDir::new("pmm_install_same_path");
    let program_dir = tmp.path().join("program_data");
    let path_a = tmp.path().join("SteamPalworld").to_string_lossy().into_owned();
    let path_a_trailing = format!("{}/", path_a);

    let mut data = AppData::default();
    data.settings.program_path = program_dir.to_string_lossy().into_owned();
    data.settings.game_path = path_a.clone();
    data.mods = vec![make_sample_mod("mod-a", "SteamMod", &path_a)];
    data.profiles = vec![make_sample_profile("default", "Default", vec!["mod-a".to_string()])];
    data.current_profile_id = "default".to_string();

    let restored = switch_installation_state(&mut data, &path_a_trailing);
    assert!(!restored);
    assert_eq!(data.mods.len(), 1);
    assert_eq!(data.mods[0].id, "mod-a");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_local_drives_excludes_nonexistent_letters() {
    let drives = palmodmanager_lib::game_detector::get_local_windows_drives();
    assert!(!drives.is_empty(), "Expected at least one local drive on Windows");
    assert!(
        drives.len() < 24,
        "Drive filter should exclude nonexistent/remote letters instead of scanning all 24 C..Z letters"
    );
    assert!(drives.iter().all(|d| d.is_ascii_uppercase()));
}
