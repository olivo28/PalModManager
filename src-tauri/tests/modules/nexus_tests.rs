use palmodmanager_lib::nexus::parse_mod_filename;

#[test]
fn test_parse_palvariety_filenames() {
    let file1 = "PalVariety Rarity 1to500 V1.0.0 4140 1 2026-08-12T20-44Z vcf5TPXlj.zip";
    let res1 = parse_mod_filename(file1);
    assert_eq!(res1.name, Some("PalVariety Rarity 1to500".to_string()));
    assert_eq!(res1.version, Some("1.0.0".to_string()));
    assert_eq!(res1.nexus_id, Some(4140));
    assert_eq!(res1.nexus_file_id, Some("vcf5TPXlj".to_string()));

    let file2 = "PalVariety Rarity Shiny4096 V1.1.3 4140 4 2026-07-27T23-52Z QXTyhgia8.zip";
    let res2 = parse_mod_filename(file2);
    assert_eq!(res2.name, Some("PalVariety Rarity Shiny4096".to_string()));
    assert_eq!(res2.version, Some("1.1.3".to_string()));
    assert_eq!(res2.nexus_id, Some(4140));
    assert_eq!(res2.nexus_file_id, Some("QXTyhgia8".to_string()));
}

#[test]
fn test_parse_library_format_filename() {
    let parsed = parse_mod_filename("Upgradable Pal Spheres - 3.5.zip");
    assert_eq!(parsed.name.as_deref(), Some("Upgradable Pal Spheres"));
    assert_eq!(parsed.version.as_deref(), Some("3.5"));

    let parsed_v = parse_mod_filename("Instant Auto Lockpick v2.zip");
    assert_eq!(parsed_v.name.as_deref(), Some("Instant Auto Lockpick"));
    assert_eq!(parsed_v.version.as_deref(), Some("2"));

    let parsed_hyphen = parse_mod_filename("Integrated Storage Reworked-4.0.1.zip");
    assert_eq!(parsed_hyphen.name.as_deref(), Some("Integrated Storage Reworked"));
    assert_eq!(parsed_hyphen.version.as_deref(), Some("4.0.1"));

    // Exact filenames from community report (Sama'el)
    let parsed_legacy = parse_mod_filename("Upgradable Pal Spheres - Legacy Version 2208 4.0 2026-09-10T21-31Z ELRMvFOyI.zip");
    assert_eq!(parsed_legacy.nexus_id, Some(2208));
    assert_eq!(parsed_legacy.version.as_deref(), Some("4.0"));

    let parsed_palschema_old = parse_mod_filename("Upgradable Pal Spheres (PalSchema) - Upgradable Pal Spheres - 3.5.zip");
    assert_eq!(parsed_palschema_old.version.as_deref(), Some("3.5"));
}

#[test]
fn test_extract_code_and_state_from_url() {
    use palmodmanager_lib::nexus_oauth::extract_code_and_state;
    let url = "palmodmanager://oauth/callback?code=AUTH_CODE_123&state=SECURE_STATE_XYZ";
    let (code, state) = extract_code_and_state(url).expect("extract code and state");
    assert_eq!(code, "AUTH_CODE_123");
    assert_eq!(state.as_deref(), Some("SECURE_STATE_XYZ"));
}

#[test]
fn test_extract_code_and_state_from_b64_json() {
    use base64::Engine;
    use palmodmanager_lib::nexus_oauth::extract_code_and_state;
    let payload = r#"{"code":"AUTH_CODE_456","state":"SECURE_STATE_ABC"}"#;
    let b64 = base64::engine::general_purpose::STANDARD.encode(payload.as_bytes());
    let (code, state) = extract_code_and_state(&b64).expect("extract from b64 json");
    assert_eq!(code, "AUTH_CODE_456");
    assert_eq!(state.as_deref(), Some("SECURE_STATE_ABC"));
}

#[test]
fn test_extract_code_without_state_returns_none() {
    use palmodmanager_lib::nexus_oauth::extract_code_and_state;
    let url = "palmodmanager://oauth/callback?code=AUTH_CODE_NO_STATE";
    let (code, state) = extract_code_and_state(url).expect("extract code");
    assert_eq!(code, "AUTH_CODE_NO_STATE");
    assert!(state.is_none());
}

