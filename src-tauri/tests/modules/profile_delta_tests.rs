use std::path::Path;
use crate::helpers::{TestEnv, ZipBuilder};
use palmodmanager_lib::models::{AppData, DependencyMode, ModInfo, ModType, Profile};
use palmodmanager_lib::profiles::lifecycle::delta::compute_profile_delta;
use palmodmanager_lib::profiles::{
    create_profile, ensure_default_profile, switch_profile,
};
use palmodmanager_lib::commands::dependency::vault::sanitize_vault_filename;

fn create_dummy_mod(id: &str, name: &str, enabled: bool) -> ModInfo {
    ModInfo {
        id: id.to_string(),
        name: name.to_string(),
        mod_type: ModType::Pak,
        nexus_mod_id: None,
        nexus_url: None,
        nexus_author: None,
        nexus_summary: None,
        nexus_picture_url: None,
        nexus_endorsements: None,
        nexus_downloads: None,
        version: "1.0.0".to_string(),
        install_date: "2026-10-24T00:00:00Z".to_string(),
        source_zip: "dummy.zip".to_string(),
        config_path: None,
        config_paths: None,
        config_type: None,
        enabled,
        game_path: String::new(),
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
        custom_notes: None,
        original_name: None,
        custom_name: None,
        fomod_choices: None,
        palschema_mod_id: None,
    }
}

#[test]
fn test_compute_profile_delta_shared_untouched() {
    let mut data = AppData {
        mods: vec![
            create_dummy_mod("mod_shared", "Shared Mod", true),
            create_dummy_mod("mod_outgoing", "Outgoing Mod", true),
            create_dummy_mod("mod_incoming", "Incoming Mod", false),
        ],
        current_profile_id: "profile_a".to_string(),
        ..Default::default()
    };

    let profile_a = Profile {
        id: "profile_a".to_string(),
        name: "Profile A".to_string(),
        created_at: String::new(),
        installed_mod_ids: vec!["mod_shared".to_string(), "mod_outgoing".to_string()],
        enabled_mod_ids: vec!["mod_shared".to_string(), "mod_outgoing".to_string()],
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
        ue4ss_control_mode: Some("enabled_txt".to_string()),
    };

    let profile_b = Profile {
        id: "profile_b".to_string(),
        name: "Profile B".to_string(),
        created_at: String::new(),
        installed_mod_ids: vec!["mod_shared".to_string(), "mod_incoming".to_string()],
        enabled_mod_ids: vec!["mod_shared".to_string(), "mod_incoming".to_string()],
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
        ue4ss_control_mode: Some("enabled_txt".to_string()),
    };

    data.profiles = vec![profile_a.clone(), profile_b.clone()];

    let delta = compute_profile_delta(&data, Some(&profile_a), &profile_b, "C:\\DummyProgramPath");

    assert!(!delta.is_full_wipe_required, "Compatible dependency modes should not require full wipe");
    assert_eq!(delta.shared_mod_ids, vec!["mod_shared".to_string()], "Shared mods must be identified with 0 I/O");
    assert_eq!(delta.to_disable_ids, vec!["mod_outgoing".to_string()], "Outgoing mod must be scheduled for disable");
    assert_eq!(delta.to_enable_ids, vec!["mod_incoming".to_string()], "Incoming mod must be scheduled for enable");
}

#[test]
fn test_sanitize_vault_filename_blocks_traversal() {
    assert!(sanitize_vault_filename("UE4SS-v1.0.zip").is_ok());
    assert!(sanitize_vault_filename("PalSchema - 0.6.4.zip").is_ok());

    assert!(sanitize_vault_filename("../evil.zip").is_err());
    assert!(sanitize_vault_filename("..\\evil.zip").is_err());
    assert!(sanitize_vault_filename("foo/bar.zip").is_err());
    assert!(sanitize_vault_filename("..").is_err());
    assert!(sanitize_vault_filename("/etc/passwd").is_err());
    assert!(sanitize_vault_filename("C:\\Windows\\System32\\cmd.exe").is_err());
}

#[test]
fn test_switch_profile_default_standard_to_empty_none_and_back_preserves_mods() {
    let env = TestEnv::new_steam_win64();
    let pak_mod = env
        .install_builder(
            &ZipBuilder::new("TestPakMod-1.0-1001-1-0-1700000000.zip")
                .add_file("Pal/Content/Paks/~mods/TestPakMod_P.pak", b"PAK_DATA"),
        )
        .expect("PAK mod install");
    let ue4ss_mod = env
        .install_builder(
            &ZipBuilder::new("TestUe4ssMod-1.0-1002-1-0-1700000000.zip")
                .add_text_file("Pal/Binaries/Win64/ue4ss/Mods/TestUe4ssMod/Scripts/main.lua", "print('hi')")
                .add_text_file("Pal/Binaries/Win64/ue4ss/Mods/TestUe4ssMod/enabled.txt", ""),
        )
        .expect("UE4SS mod install");

    let prog = env.program_data.to_string_lossy().to_string();
    let mut app_data = AppData::default();
    app_data.settings.game_path = env.game_root.to_string_lossy().to_string();
    app_data.settings.program_path = prog.clone();
    app_data.mods = vec![pak_mod.clone(), ue4ss_mod.clone()];
    ensure_default_profile(&mut app_data);

    if let Some(def) = app_data.profiles.iter_mut().find(|p| p.id == "default") {
        def.dependency_mode = DependencyMode::Standard;
        def.ue4ss_enabled = true;
    }

    let empty_prof = create_profile(&mut app_data, "Empty".to_string()).expect("create Empty");
    assert_eq!(empty_prof.dependency_mode, DependencyMode::None);

    // Switch Default (Standard) -> Empty (None)
    switch_profile(&mut app_data, &prog, &empty_prof).expect("switch to Empty");
    assert!(!Path::new(&pak_mod.game_path).exists(), "PAK must be cleared in Empty");
    assert!(!Path::new(&ue4ss_mod.game_path).exists(), "UE4SS mod must be cleared in Empty");

    // Simulate profile_commands disk scan while in Empty (returns empty)
    app_data.mods = env.scan_mods();

    let default_prof = app_data
        .profiles
        .iter()
        .find(|p| p.id == "default")
        .cloned()
        .expect("default profile");

    // Switch back Empty (None) -> Default (Standard)
    switch_profile(&mut app_data, &prog, &default_prof).expect("switch back to Default");
    assert!(Path::new(&pak_mod.game_path).exists(), "PAK must be restored on return to Default");
    assert!(Path::new(&ue4ss_mod.game_path).exists(), "UE4SS mod must be restored on return to Default");
}

#[test]
fn test_switch_profile_same_mode_roundtrip_preserves_outgoing_enabled_and_restores_from_disabled() {
    let env = TestEnv::new_steam_win64();
    let pak_mod = env
        .install_builder(
            &ZipBuilder::new("DeltaRoundtrip-1.0-2001-1-0-1700000000.zip")
                .add_file("Pal/Content/Paks/~mods/DeltaRoundtrip_P.pak", b"PAK_DATA"),
        )
        .expect("PAK mod install");

    let prog = env.program_data.to_string_lossy().to_string();
    let mut app_data = AppData::default();
    app_data.settings.game_path = env.game_root.to_string_lossy().to_string();
    app_data.settings.program_path = prog.clone();
    app_data.mods = vec![pak_mod.clone()];
    ensure_default_profile(&mut app_data);

    if let Some(def) = app_data.profiles.iter_mut().find(|p| p.id == "default") {
        def.dependency_mode = DependencyMode::Standard;
        def.ue4ss_enabled = true;
    }

    let mut empty_std = create_profile(&mut app_data, "EmptyStd".to_string()).expect("create EmptyStd");
    empty_std.dependency_mode = DependencyMode::Standard;
    empty_std.ue4ss_enabled = true;
    if let Some(p) = app_data.profiles.iter_mut().find(|p| p.id == empty_std.id) {
        p.dependency_mode = DependencyMode::Standard;
        p.ue4ss_enabled = true;
    }

    // Switch Default -> EmptyStd (differential path)
    switch_profile(&mut app_data, &prog, &empty_std).expect("switch to EmptyStd");
    assert!(!Path::new(&pak_mod.game_path).exists(), "PAK must be parked when switching to EmptyStd");

    let def_after_leave = app_data.profiles.iter().find(|p| p.id == "default").unwrap();
    assert!(
        !def_after_leave.enabled_mod_ids.is_empty(),
        "Outgoing profile enabled_mod_ids must NOT be wiped by delta switch"
    );

    // Simulate profile_commands scan in EmptyStd (data.mods loses Default's mods)
    app_data.mods.clear();

    let default_prof = def_after_leave.clone();
    switch_profile(&mut app_data, &prog, &default_prof).expect("switch back to Default");

    assert!(
        Path::new(&pak_mod.game_path).exists(),
        "PAK must be physically restored from Default's disabled_mods"
    );
    let restored = app_data.mods.iter().find(|m| m.name == pak_mod.name).expect("restored mod in state");
    assert!(restored.enabled, "Restored mod must be enabled");
    assert!(!restored.game_path.is_empty(), "Restored mod must have non-empty game_path");
}
