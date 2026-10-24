use std::fs;
use palmodmanager_lib::palschema::{
    PalSchemaMetadata, is_version_at_least_0_7_0, read_load_order, write_load_order,
};

#[test]
fn test_parse_palschema_metadata() {
    let json = r#"{
        "mod_id": "Example_Mod",
        "name": "Example Mod",
        "authors": ["Author1", "Author2"],
        "description": "A cool mod",
        "version": "1.2.0",
        "dependencies": ["other_mod"],
        "enabled": true
    }"#;

    let meta = PalSchemaMetadata::read_from_slice(json.as_bytes(), "fallback_dir").unwrap();
    assert_eq!(meta.mod_id, "example_mod");
    assert_eq!(meta.name.as_deref(), Some("Example Mod"));
    assert_eq!(meta.version.as_deref(), Some("1.2.0"));
    assert_eq!(meta.enabled, Some(true));
    assert_eq!(meta.dependencies, Some(vec!["other_mod".to_string()]));
    assert_eq!(meta.authors, Some(vec!["Author1".to_string(), "Author2".to_string()]));
}

#[test]
fn test_metadata_in_situ_toggle() {
    let temp_dir = std::env::temp_dir().join(format!("pmm_test_meta_{}", uuid::Uuid::new_v4()));
    let _ = fs::create_dir_all(&temp_dir);

    // Toggle to false when metadata doesn't exist
    assert!(PalSchemaMetadata::set_enabled_in_dir(&temp_dir, false).is_ok());
    let read1 = PalSchemaMetadata::read_from_dir(&temp_dir).unwrap();
    assert_eq!(read1.enabled, Some(false));

    // Toggle to true
    assert!(PalSchemaMetadata::set_enabled_in_dir(&temp_dir, true).is_ok());
    let read2 = PalSchemaMetadata::read_from_dir(&temp_dir).unwrap();
    assert_eq!(read2.enabled, Some(true));

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_version_at_least_0_7_0() {
    assert!(is_version_at_least_0_7_0("0.7.0"));
    assert!(is_version_at_least_0_7_0("v0.7.0"));
    assert!(is_version_at_least_0_7_0("0.7.1"));
    assert!(is_version_at_least_0_7_0("0.8.0"));
    assert!(is_version_at_least_0_7_0("1.0.0"));
    assert!(!is_version_at_least_0_7_0("0.6.9"));
    assert!(!is_version_at_least_0_7_0("0.5.2"));
    assert!(!is_version_at_least_0_7_0("unknown"));
}

#[test]
fn test_read_write_load_order() {
    let temp_file = std::env::temp_dir().join(format!("pmm_test_lo_{}.json", uuid::Uuid::new_v4()));
    let items = vec!["mod_b".to_string(), "mod_a".to_string()];

    assert!(write_load_order(&temp_file, &items).is_ok());
    let read = read_load_order(&temp_file).unwrap();
    assert_eq!(read, vec!["mod_b".to_string(), "mod_a".to_string()]);

    let _ = fs::remove_file(&temp_file);
}
