use std::fs;
use std::path::Path;
use crate::helpers::{TestEnv, ZipBuilder};
use palmodmanager_lib::models::{AppData, DependencyMode, ModType};
use palmodmanager_lib::profiles::{create_profile, ensure_default_profile, switch_profile};

#[test]
fn test_sacred_triangle_pak_install_profile_switch_and_update() {
    let env = TestEnv::new_steam_win64();
    let prog = env.program_data.to_string_lossy().to_string();
    let game_root = env.game_root.to_string_lossy().to_string();

    let v1_zip_name = "TrianglePak 1.0.0 8101 1.0.0 2026-10-01T10-00Z tok111.zip";
    let v1_mod = env
        .install_builder(
            &ZipBuilder::new(v1_zip_name)
                .add_file("Pal/Content/Paks/~mods/TrianglePak_P.pak", b"PAK_V1"),
        )
        .expect("v1 PAK install");

    assert_eq!(v1_mod.source_zip, v1_zip_name);
    let scanned = env.scan_mods_with_db(std::slice::from_ref(&v1_mod));
    let scanned_pak = scanned.iter().find(|m| m.name == v1_mod.name).expect("scanned v1 pak");
    assert_eq!(scanned_pak.source_zip, v1_zip_name, "scan_mods must preserve source_zip");

    let mut app_data = AppData::default();
    app_data.settings.game_path = game_root.clone();
    app_data.settings.program_path = prog.clone();
    app_data.mods = vec![v1_mod.clone()];
    ensure_default_profile(&mut app_data);

    let secondary = create_profile(&mut app_data, "Secondary".to_string()).expect("create Secondary");
    switch_profile(&mut app_data, &prog, &secondary).expect("switch to Secondary");
    assert!(!Path::new(&v1_mod.game_path).exists(), "PAK must be cleared in Secondary");

    app_data.mods = env.scan_mods();
    let default_prof = app_data.profiles.iter().find(|p| p.id == "default").cloned().unwrap();
    switch_profile(&mut app_data, &prog, &default_prof).expect("switch back to default");
    assert!(Path::new(&v1_mod.game_path).exists(), "PAK must be restored in default");
    app_data.mods = env.scan_mods_with_db(std::slice::from_ref(&v1_mod));

    let v2_zip_name = "TrianglePak 2.0.0 8101 2.0.0 2026-11-01T10-00Z tok222.zip";
    let v2_zip_path = ZipBuilder::new(v2_zip_name)
        .add_file("Pal/Content/Paks/~mods/TrianglePak_P.pak", b"PAK_V2")
        .build_in(&env.temp_dir);

    let extract_target = std::env::temp_dir().join(format!("pmm_tri_pak_{}", uuid::Uuid::new_v4()));
    let extracted_dir = palmodmanager_lib::zip_handler::extract_zip_to_temp(
        v2_zip_path.to_str().unwrap(),
        &extract_target,
    )
    .expect("extract v2");
    let analysis = palmodmanager_lib::zip_handler::analyze_zip(v2_zip_path.to_str().unwrap())
        .expect("analyze v2");

    let mut target_mod = app_data
        .mods
        .iter()
        .find(|m| m.name == v1_mod.name)
        .cloned()
        .expect("restored mod in app_data");

    palmodmanager_lib::installer::update_mod(
        &mut target_mod,
        &game_root,
        &prog,
        "default",
        &extracted_dir,
        &analysis,
        v2_zip_name,
        "2026-11-01T10:00:00Z",
        false,
        false,
        None,
        None,
    )
    .expect("update_mod v2");
    let _ = fs::remove_dir_all(&extract_target);

    assert_eq!(target_mod.source_zip, v2_zip_name);
    assert!(Path::new(&target_mod.game_path).exists(), "Updated PAK must exist on disk");
    let post_update_scan = env.scan_mods_with_db(&[target_mod]);
    let final_pak = post_update_scan.iter().find(|m| m.name == v1_mod.name).expect("post-update scan");
    assert!(final_pak.enabled);
    assert_eq!(final_pak.nexus_mod_id, Some(8101));
    assert_eq!(final_pak.source_zip, v2_zip_name);
}

#[test]
fn test_sacred_triangle_hybrid_config_preserved_across_profile_switch_and_update() {
    let env = TestEnv::new_steam_win64();
    let prog = env.program_data.to_string_lossy().to_string();
    let game_root = env.game_root.to_string_lossy().to_string();

    let v1_zip_name = "TriangleHybrid 1.0.0 8102 1.0.0 2026-10-01T10-00Z hyb111.zip";
    let v1_mod = env
        .install_builder(
            &ZipBuilder::new(v1_zip_name)
                .add_text_file(
                    "Pal/Binaries/Win64/ue4ss/Mods/TriangleHybrid/Scripts/main.lua",
                    "print('v1')",
                )
                .add_text_file(
                    "Pal/Binaries/Win64/ue4ss/Mods/TriangleHybrid/config.json",
                    r#"{"user_multiplier": 1.0}"#,
                )
                .add_text_file(
                    "Pal/Binaries/Win64/ue4ss/Mods/TriangleHybrid/enabled.txt",
                    "",
                )
                .add_text_file(
                    "Pal/Binaries/Win64/ue4ss/Mods/PalSchema/mods/TriangleHybrid/metadata.json",
                    r#"{"name":"TriangleHybrid","enabled":true}"#,
                )
                .add_file(
                    "Pal/Content/Paks/LogicMods/TriangleHybrid_P.pak",
                    b"HYBRID_PAK_V1",
                ),
        )
        .expect("v1 Hybrid install");

    assert_eq!(v1_mod.mod_type, ModType::Hybrid);

    let cfg_path = env
        .game_root
        .join("Pal/Binaries/Win64/ue4ss/Mods/TriangleHybrid/config.json");
    fs::write(&cfg_path, r#"{"user_multiplier": 3.5}"#).expect("customize config");

    let mut app_data = AppData::default();
    app_data.settings.game_path = game_root.clone();
    app_data.settings.program_path = prog.clone();
    app_data.mods = vec![v1_mod.clone()];
    ensure_default_profile(&mut app_data);

    let mut empty_prof = create_profile(&mut app_data, "CleanRun".to_string()).expect("create CleanRun");
    empty_prof.dependency_mode = DependencyMode::None;
    switch_profile(&mut app_data, &prog, &empty_prof).expect("switch to CleanRun");
    assert!(!cfg_path.exists(), "Hybrid mod config must be moved out in CleanRun");

    app_data.mods = env.scan_mods();
    let default_prof = app_data.profiles.iter().find(|p| p.id == "default").cloned().unwrap();
    switch_profile(&mut app_data, &prog, &default_prof).expect("switch back to default");
    assert!(cfg_path.exists(), "Hybrid mod config must be restored in default");
    app_data.mods = env.scan_mods_with_db(std::slice::from_ref(&v1_mod));

    let v2_zip_name = "TriangleHybrid 2.0.0 8102 2.0.0 2026-11-01T10-00Z hyb222.zip";
    let v2_zip_path = ZipBuilder::new(v2_zip_name)
        .add_text_file(
            "Pal/Binaries/Win64/ue4ss/Mods/TriangleHybrid/Scripts/main.lua",
            "print('v2')",
        )
        .add_text_file(
            "Pal/Binaries/Win64/ue4ss/Mods/TriangleHybrid/config.json",
            r#"{"user_multiplier": 1.0, "new_feature": true}"#,
        )
        .add_text_file(
            "Pal/Binaries/Win64/ue4ss/Mods/TriangleHybrid/enabled.txt",
            "",
        )
        .add_text_file(
            "Pal/Binaries/Win64/ue4ss/Mods/PalSchema/mods/TriangleHybrid/metadata.json",
            r#"{"name":"TriangleHybrid","enabled":true}"#,
        )
        .add_file(
            "Pal/Content/Paks/LogicMods/TriangleHybrid_P.pak",
            b"HYBRID_PAK_V2",
        )
        .build_in(&env.temp_dir);

    let extract_target = std::env::temp_dir().join(format!("pmm_tri_hyb_{}", uuid::Uuid::new_v4()));
    let extracted_dir = palmodmanager_lib::zip_handler::extract_zip_to_temp(
        v2_zip_path.to_str().unwrap(),
        &extract_target,
    )
    .expect("extract v2 hybrid");
    let analysis = palmodmanager_lib::zip_handler::analyze_zip(v2_zip_path.to_str().unwrap())
        .expect("analyze v2 hybrid");

    let mut target_mod = app_data
        .mods
        .iter()
        .find(|m| m.name == v1_mod.name)
        .cloned()
        .expect("restored hybrid mod");

    palmodmanager_lib::installer::update_mod(
        &mut target_mod,
        &game_root,
        &prog,
        "default",
        &extracted_dir,
        &analysis,
        v2_zip_name,
        "2026-11-01T10:00:00Z",
        false,
        false,
        None,
        None,
    )
    .expect("update_mod hybrid v2");
    let _ = fs::remove_dir_all(&extract_target);

    let merged_raw = fs::read_to_string(&cfg_path).expect("read merged config");
    let merged_json: serde_json::Value = serde_json::from_str(&merged_raw).expect("valid merged json");
    assert_eq!(merged_json["user_multiplier"], 3.5, "User customization must survive profile switch + update");
    assert_eq!(merged_json["new_feature"], true, "New upstream key must be added on update");
    assert!(
        env.game_root
            .join("Pal/Content/Paks/LogicMods/TriangleHybrid_P.pak")
            .exists(),
        "Hybrid companion PAK must exist after update"
    );
}
