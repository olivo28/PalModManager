use palmodmanager_lib::models::{AppData, DependencyMode, ModInfo, ModType, Profile};
use palmodmanager_lib::profiles::lifecycle::delta::compute_profile_delta;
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
