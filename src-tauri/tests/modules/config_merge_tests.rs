use std::path::PathBuf;
use palmodmanager_lib::config_merge::{
    generate_config_diff, merge_lua, snapshot_configs, apply_config_merge, ConfigSnapshot,
};

#[test]
fn test_merge_lua_preserves_user_settings() {
    let old_lua = r#"
local Config = {
    ["ShowTimer"] = false,
    ["Scale"] = 1.5,
    ["PosX"] = 250,
    ["PosY"] = 400,
}
return Config
"#;

    let new_lua = r#"
local Config = {
    ["ShowTimer"] = true,
    ["Scale"] = 1.0,
    ["PosX"] = 100,
    ["PosY"] = 200,
    ["NewAuthorFeature"] = true,
}
return Config
"#;

    let diff = generate_config_diff(old_lua, new_lua, "lua").expect("diff should succeed");
    let (user_changed, added, removed) = diff;
    assert_eq!(user_changed.len(), 4);
    assert_eq!(added.len(), 1);
    assert_eq!(added[0], "NewAuthorFeature");
    assert_eq!(removed.len(), 0);

    let merged = merge_lua(old_lua, new_lua, &[]).expect("merge should succeed");
    assert!(merged.contains("[\"ShowTimer\"] = false"));
    assert!(merged.contains("[\"Scale\"] = 1.5"));
    assert!(merged.contains("[\"PosX\"] = 250"));
    assert!(merged.contains("[\"PosY\"] = 400"));
    assert!(merged.contains("[\"NewAuthorFeature\"] = true"));
}

#[test]
fn test_merge_lua_respects_ignored_keys() {
    let old_lua = r#"
Config = {}
Config.Enabled = false
Config.Version = "1.0.0"
"#;
    let new_lua = r#"
Config = {}
Config.Enabled = true
Config.Version = "2.0.0"
"#;
    let ignored = vec!["Version".to_string(), "Config.Version".to_string()];
    let merged = merge_lua(old_lua, new_lua, &ignored).expect("merge should succeed");
    assert!(merged.contains("Config.Enabled = false"));
    assert!(merged.contains("Config.Version = \"2.0.0\""));
}

#[test]
fn test_snapshot_configs_lua_only_when_configured() {
    let temp_dir = std::env::temp_dir().join(format!("pmm_test_{}", uuid::Uuid::new_v4()));
    let scripts_dir = temp_dir.join("Scripts");
    std::fs::create_dir_all(&scripts_dir).unwrap();

    // Create main.lua, config.lua, and .nexus.json
    std::fs::write(scripts_dir.join("main.lua"), "-- main script").unwrap();
    std::fs::write(scripts_dir.join("config.lua"), "return { Setting = 1 }").unwrap();
    std::fs::write(temp_dir.join(".nexus.json"), "{}").unwrap();

    // Scenario 1: No custom_config configured -> main.lua and config.lua must NOT be snapshotted
    let snap1 = snapshot_configs(&temp_dir, None);
    assert!(!snap1.entries.iter().any(|(p, _)| p.to_string_lossy().contains("main.lua")));
    assert!(!snap1.entries.iter().any(|(p, _)| p.to_string_lossy().contains("config.lua")));
    assert!(!snap1.entries.iter().any(|(p, _)| p.to_string_lossy().contains(".nexus.json")));

    // Scenario 2: custom_config set to "config.lua" -> ONLY config.lua snapshotted, NEVER main.lua
    let snap2 = snapshot_configs(&temp_dir, Some("Scripts/config.lua"));
    assert!(!snap2.entries.iter().any(|(p, _)| p.to_string_lossy().contains("main.lua")));
    assert!(!snap2.entries.iter().any(|(p, _)| p.to_string_lossy().contains(".nexus.json")));
    assert!(snap2.entries.iter().any(|(p, _)| p.to_string_lossy().contains("config.lua")));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_apply_config_merge_skips_ignored_file() {
    let temp_dir = std::env::temp_dir().join(format!("pmm_test_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let cfg_file = temp_dir.join("config.json");
    std::fs::write(&cfg_file, r#"{"setting": "new_from_author"}"#).unwrap();

    let snap = ConfigSnapshot {
        entries: vec![(PathBuf::from("config.json"), r#"{"setting": "old_user_value"}"#.to_string())],
    };

    // If "config.json" is in ignored_keys, it must NOT be merged (keeps new_from_author)
    apply_config_merge(&temp_dir, &snap, &["config.json".to_string()]);
    let content = std::fs::read_to_string(&cfg_file).unwrap();
    assert!(content.contains("new_from_author"));
    assert!(!content.contains("old_user_value"));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_merge_lua_preserves_comparison_operators() {
    let old_lua = r#"
Config = {}
Config.Speed = 100
"#;
    let new_lua = r#"
Config = {}
Config.Speed = 50
if Config.Speed == 50 then
    print("default speed")
end
if Config.Mode ~= "debug" then
    print("normal")
end
"#;
    let merged = merge_lua(old_lua, new_lua, &[]).expect("merge should succeed");
    // Should update Config.Speed = 100
    assert!(merged.contains("Config.Speed = 100"));
    // Must NEVER mangle conditional comparisons into assignments
    assert!(merged.contains("if Config.Speed == 50 then"));
    assert!(merged.contains("if Config.Mode ~= \"debug\" then"));
    assert!(!merged.contains("if Config.Speed = 100 then"));
}

#[test]
fn test_snapshot_configs_strictly_blacklists_main_lua() {
    let temp_dir = std::env::temp_dir().join(format!("pmm_test_{}", uuid::Uuid::new_v4()));
    let scripts_dir = temp_dir.join("Scripts");
    std::fs::create_dir_all(&scripts_dir).unwrap();

    std::fs::write(scripts_dir.join("main.lua"), "-- main entry point").unwrap();
    std::fs::write(temp_dir.join("main.lua"), "-- root main entry point").unwrap();

    // Even if explicitly requested as custom_config, main.lua must NEVER be snapshotted
    let snap = snapshot_configs(&temp_dir, Some("main.lua"));
    assert_eq!(snap.entries.len(), 0);

    let snap2 = snapshot_configs(&temp_dir, Some("Scripts/main.lua"));
    assert_eq!(snap2.entries.len(), 0);

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_snapshot_configs_rejects_palschema_datatables_and_blueprints() {
    let temp_dir = std::env::temp_dir().join(format!("pmm_test_{}", uuid::Uuid::new_v4()));
    let tables_dir = temp_dir.join("tables");
    let blueprints_dir = temp_dir.join("blueprints");
    let raw_dir = temp_dir.join("raw");
    let config_dir = temp_dir.join("config");
    std::fs::create_dir_all(&tables_dir).unwrap();
    std::fs::create_dir_all(&blueprints_dir).unwrap();
    std::fs::create_dir_all(&raw_dir).unwrap();
    std::fs::create_dir_all(&config_dir).unwrap();

    // Data tables, blueprints, and raw game data
    std::fs::write(tables_dir.join("DT_ItemData.json"), r#"{"Rows": []}"#).unwrap();
    std::fs::write(blueprints_dir.join("BP_PalPlayer.json"), r#"{"Components": []}"#).unwrap();
    std::fs::write(raw_dir.join("RawData.json"), r#"{"Data": 123}"#).unwrap();
    std::fs::write(temp_dir.join("ModData.json"), r#"{"Items": []}"#).unwrap();

    // Legitimate config files
    std::fs::write(config_dir.join("settings.json"), r#"{"DropRate": 2.0}"#).unwrap();
    std::fs::write(temp_dir.join("user_config.json"), r#"{"Multiplier": 5}"#).unwrap();

    let snap = snapshot_configs(&temp_dir, None);
    assert!(!snap.entries.iter().any(|(p, _)| p.to_string_lossy().contains("DT_ItemData.json")));
    assert!(!snap.entries.iter().any(|(p, _)| p.to_string_lossy().contains("BP_PalPlayer.json")));
    assert!(!snap.entries.iter().any(|(p, _)| p.to_string_lossy().contains("RawData.json")));
    assert!(!snap.entries.iter().any(|(p, _)| p.to_string_lossy().contains("ModData.json")));

    assert!(snap.entries.iter().any(|(p, _)| p.to_string_lossy().contains("settings.json")));
    assert!(snap.entries.iter().any(|(p, _)| p.to_string_lossy().contains("user_config.json")));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_delta_no_changes() {
    use serde_json::json;
    use palmodmanager_lib::profiles::compute_json_delta;

    let a = json!({ "name": "Palworld", "hp": 100 });
    let b = json!({ "name": "Palworld", "hp": 100 });
    assert_eq!(compute_json_delta(&a, &b), None);
}

#[test]
fn test_delta_single_field_change() {
    use serde_json::json;
    use palmodmanager_lib::profiles::{compute_json_delta, apply_json_delta};

    let orig = json!({ "name": "Palworld", "hp": 100, "speed": 1.0 });
    let modified = json!({ "name": "Palworld", "hp": 250, "speed": 1.0 });

    let delta = compute_json_delta(&orig, &modified).expect("delta expected");
    assert_eq!(delta, json!({ "hp": 250 }));

    let mut base = orig.clone();
    apply_json_delta(&mut base, &delta).expect("apply delta");
    assert_eq!(base, modified);
}

#[test]
fn test_delta_nested_object() {
    use serde_json::json;
    use palmodmanager_lib::profiles::{compute_json_delta, apply_json_delta};

    let orig = json!({
        "settings": {
            "difficulty": "normal",
            "rates": { "exp": 1.0, "capture": 1.0 }
        },
        "unrelated": "data"
    });

    let modified = json!({
        "settings": {
            "difficulty": "hard",
            "rates": { "exp": 2.5, "capture": 1.0 }
        },
        "unrelated": "data"
    });

    let delta = compute_json_delta(&orig, &modified).expect("delta expected");
    assert_eq!(delta, json!({
        "settings": {
            "difficulty": "hard",
            "rates": { "exp": 2.5 }
        }
    }));

    let mut base = orig.clone();
    apply_json_delta(&mut base, &delta).expect("apply delta");
    assert_eq!(base, modified);
}

#[test]
fn test_delta_field_addition_and_deletion() {
    use serde_json::json;
    use palmodmanager_lib::profiles::{compute_json_delta, apply_json_delta};

    let orig = json!({ "a": 1, "b": 2 });
    let modified = json!({ "a": 1, "c": 3 });

    let delta = compute_json_delta(&orig, &modified).expect("delta expected");
    assert_eq!(delta, json!({ "b": null, "c": 3 }));

    let mut base = orig.clone();
    apply_json_delta(&mut base, &delta).expect("apply delta");
    assert_eq!(base, modified);
}

