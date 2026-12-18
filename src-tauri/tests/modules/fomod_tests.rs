use std::fs;
use std::path::Path;
use std::io::Write;
use palmodmanager_lib::commands::fomod::version::resolve_fomod_version_consensus;
use palmodmanager_lib::commands::fomod::parser::{parse_fomod_config, parse_fomod_info};
use palmodmanager_lib::commands::fomod::manifest_builder::build_fomod_install_manifest_internal;
use palmodmanager_lib::commands::fomod::deducer::deduce_fomod_choices_from_disk;
use palmodmanager_lib::commands::fomod::types::*;
use palmodmanager_lib::models::{ModInfo, ModType};

// --- Version Consensus Tests ---

#[test]
fn test_consensus_xml_api_over_bad_zip() {
    let res = resolve_fomod_version_consensus(Some("2.2"), Some("4"), Some("2.2"));
    assert_eq!(res, "2.2");
}

#[test]
fn test_consensus_zip_api_over_stale_xml() {
    let res = resolve_fomod_version_consensus(Some("1.0"), Some("2.2"), Some("2.2"));
    assert_eq!(res, "2.2");
}

#[test]
fn test_consensus_zip_xml_when_api_missing() {
    let res = resolve_fomod_version_consensus(Some("2.2"), Some("2.2"), None);
    assert_eq!(res, "2.2");
}

#[test]
fn test_disagreement_picks_highest() {
    let res = resolve_fomod_version_consensus(Some("2.2"), Some("2.1"), Some("2.0"));
    assert_eq!(res, "2.2");

    let res = resolve_fomod_version_consensus(Some("2.2"), Some("3.0"), None);
    assert_eq!(res, "3.0");
}

#[test]
fn test_v_prefix_normalization() {
    let res = resolve_fomod_version_consensus(Some("2.2"), Some("v2.2"), None);
    assert_eq!(res, "2.2");
}

#[test]
fn test_single_candidate() {
    let res = resolve_fomod_version_consensus(Some("2.2"), None, None);
    assert_eq!(res, "2.2");

    let res = resolve_fomod_version_consensus(None, Some("1.5.0"), None);
    assert_eq!(res, "1.5.0");
}

// --- XML Parsing Tests ---

#[test]
fn test_parse_fomod_info() {
    let xml = r#"<fomod>
        <Name>Better Base Building</Name>
        <Author>OkaRei</Author>
        <Version>1.0.0</Version>
        <Description>Modifies base building boundaries</Description>
        <Website>https://nexusmods.com/palworld/mods/5544</Website>
    </fomod>"#;

    let info = parse_fomod_info(xml);
    assert_eq!(info.name, "Better Base Building");
    assert_eq!(info.author, "OkaRei");
    assert_eq!(info.version, "1.0.0");
    assert_eq!(info.description, "Modifies base building boundaries");
    assert_eq!(info.website, "https://nexusmods.com/palworld/mods/5544");
}

#[test]
fn test_parse_fomod_config_steps_and_flags() {
    let xml = r#"<config>
        <moduleName>Sample Mod</moduleName>
        <requiredInstallFiles>
            <file source="main.pak" destination="Pal/Content/Paks/~mods" priority="10" />
        </requiredInstallFiles>
        <installSteps order="Explicit">
            <installStep name="Settings">
                <group name="Variant Choice" type="SelectExactlyOne">
                    <plugins>
                        <plugin name="Option A">
                            <description>First option</description>
                            <typeDescriptor>
                                <type name="Recommended" />
                            </typeDescriptor>
                            <files>
                                <file source="opt_a.pak" destination="Pal/Content/Paks/~mods" />
                            </files>
                            <conditionFlags>
                                <flag name="Variant">A</flag>
                            </conditionFlags>
                        </plugin>
                    </plugins>
                </group>
            </installStep>
        </installSteps>
    </config>"#;

    let config = parse_fomod_config(xml).expect("parse failed");
    assert_eq!(config.module_name, "Sample Mod");
    assert_eq!(config.required_install_files.len(), 1);
    assert_eq!(config.required_install_files[0].source, "main.pak");
    assert_eq!(config.install_steps.len(), 1);

    let step = &config.install_steps[0];
    assert_eq!(step.name, "Settings");
    assert_eq!(step.groups.len(), 1);

    let group = &step.groups[0];
    assert_eq!(group.name, "Variant Choice");
    assert_eq!(group.group_type, "SelectExactlyOne");
    assert_eq!(group.plugins.len(), 1);

    let plugin = &group.plugins[0];
    assert_eq!(plugin.name, "Option A");
    assert_eq!(plugin.type_descriptor, "Recommended");
    assert_eq!(plugin.condition_flags.len(), 1);
    assert_eq!(plugin.condition_flags[0].name, "Variant");
    assert_eq!(plugin.condition_flags[0].value, "A");
}

#[test]
fn test_extract_attr_with_apostrophes_and_entities() {
    let xml = r#"<config>
        <installSteps>
            <installStep name="Presets">
                <optionalFileGroups>
                    <group name="Presets" type="SelectExactlyOne">
                        <plugins>
                            <plugin name="1.5 X Base Size With Everything - Let's Crank It Up A Little...">
                                <description>1.5 X Base Size With Everything - Let's Crank It Up A Little...</description>
                            </plugin>
                            <plugin name="2 X Base Size With Everything - Now We're Cooking!">
                                <description>2 X Base Size With Everything - Now We're Cooking!</description>
                            </plugin>
                            <plugin name='Single Quoted Option With "Double Quotes" Inside'>
                                <description>Works seamlessly</description>
                            </plugin>
                        </plugins>
                    </group>
                </optionalFileGroups>
            </installStep>
        </installSteps>
    </config>"#;

    let config = parse_fomod_config(xml).expect("parse failed");
    assert_eq!(config.install_steps.len(), 1);
    let plugins = &config.install_steps[0].groups[0].plugins;
    assert_eq!(plugins.len(), 3);
    assert_eq!(plugins[0].name, "1.5 X Base Size With Everything - Let's Crank It Up A Little...");
    assert_eq!(plugins[1].name, "2 X Base Size With Everything - Now We're Cooking!");
    assert_eq!(plugins[2].name, "Single Quoted Option With \"Double Quotes\" Inside");
}

// --- Manifest Builder Tests ---

#[test]
fn test_build_fomod_install_manifest() {
    let game_path = Path::new("C:/Games/Palworld");
    let selected_files = vec![
        FomodFileEntry {
            source: "mod/paks/mod.pak".to_string(),
            destination: "Pal/Content/Paks/~mods".to_string(),
            priority: 0,
            is_folder: false,
        },
        FomodFileEntry {
            source: "mod/palschema/table.json".to_string(),
            destination: "Pal/Binaries/Win64/ue4ss/Mods/PalSchema/mods/BetterBaseBuilding".to_string(),
            priority: 5,
            is_folder: false,
        },
    ];

    let manifest = build_fomod_install_manifest_internal(
        game_path,
        &selected_files,
        "Better Base Building",
        None,
        Some(5544),
        "1.0.0".to_string(),
        Some("OkaRei".to_string()),
        Some("Description".to_string()),
        None,
    ).expect("manifest build failed");

    assert_eq!(manifest.display_name, "Better Base Building");
    assert_eq!(manifest.folder_name, "Better_Base_Building");
    assert_eq!(manifest.routes.len(), 2);
    assert_eq!(manifest.mod_type, ModType::Hybrid);
    assert!(manifest.has_pak);
    assert!(manifest.has_palschema);
    assert_eq!(manifest.nexus_mod_id, Some(5544));
    assert_eq!(manifest.fomod_choices, None);
}

#[test]
fn test_build_fomod_install_manifest_with_choices() {
    let game_path = Path::new("C:/Games/Palworld");
    let selected_files = vec![
        FomodFileEntry {
            source: "mod/paks/mod.pak".to_string(),
            destination: "Pal/Content/Paks/~mods".to_string(),
            priority: 0,
            is_folder: false,
        },
    ];

    let mut choices = std::collections::HashMap::new();
    choices.insert("Base Dimensions".to_string(), vec!["2x Range".to_string()]);

    let manifest = build_fomod_install_manifest_internal(
        game_path,
        &selected_files,
        "Better Base Building",
        None,
        Some(5544),
        "2.2.0".to_string(),
        Some("OkaRei".to_string()),
        Some("Description".to_string()),
        Some(choices.clone()),
    ).expect("manifest build failed");

    assert_eq!(manifest.fomod_choices, Some(choices));
}

// --- Deducer Tests ---

#[test]
fn test_deduce_fomod_choices_matching_filenames() {
    let temp_dir = std::env::temp_dir().join(format!("test_deduce_{}", uuid::Uuid::new_v4()));
    let mod_dir = temp_dir.join("PalSchema").join("mods").join("BetterBaseBuilding");
    fs::create_dir_all(&mod_dir.join("blueprints")).unwrap();

    let ranch_file = mod_dir.join("blueprints").join("BuildingResize Ranch X 0.5.jsonc");
    fs::write(&ranch_file, "{\"Scale\": 0.5}").unwrap();

    // Create a test zip file
    let zip_path = temp_dir.join("test_fomod.zip");
    {
        let file = fs::File::create(&zip_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();

        zip.start_file("options/ranch/0.4/BetterBaseBuilding/blueprints/BuildingResize Ranch X 0.4.jsonc", options).unwrap();
        zip.write_all(b"{\"Scale\": 0.4}").unwrap();

        zip.start_file("options/ranch/0.5/BetterBaseBuilding/blueprints/BuildingResize Ranch X 0.5.jsonc", options).unwrap();
        zip.write_all(b"{\"Scale\": 0.5}").unwrap();

        zip.finish().unwrap();
    }

    let config = FomodConfig {
        module_name: "BetterBaseBuilding".to_string(),
        module_image: None,
        info: None,
        required_install_files: vec![],
        install_steps: vec![FomodStep {
            name: "Resizes".to_string(),
            visible: None,
            groups: vec![FomodGroup {
                name: "Ranch".to_string(),
                group_type: "SelectExactlyOne".to_string(),
                plugins: vec![
                    FomodPlugin {
                        id: "1".to_string(),
                        name: "0.4x".to_string(),
                        description: "".to_string(),
                        image: None,
                        image_base64: None,
                        type_descriptor: "Optional".to_string(),
                        files: vec![FomodFileEntry {
                            source: "options/ranch/0.4".to_string(),
                            destination: "Pal/Binaries/Win64/ue4ss/Mods/PalSchema/mods".to_string(),
                            priority: 0,
                            is_folder: true,
                        }],
                        condition_flags: vec![],
                    },
                    FomodPlugin {
                        id: "2".to_string(),
                        name: "0.5x (recommended)".to_string(),
                        description: "".to_string(),
                        image: None,
                        image_base64: None,
                        type_descriptor: "Optional".to_string(),
                        files: vec![FomodFileEntry {
                            source: "options/ranch/0.5".to_string(),
                            destination: "Pal/Binaries/Win64/ue4ss/Mods/PalSchema/mods".to_string(),
                            priority: 0,
                            is_folder: true,
                        }],
                        condition_flags: vec![],
                    },
                ],
            }],
        }],
        conditional_file_installs: vec![],
        banner_base64: None,
    };

    let mod_info = ModInfo {
        id: "test".to_string(),
        name: "BetterBaseBuilding".to_string(),
        mod_type: ModType::PalSchema,
        nexus_mod_id: None,
        nexus_url: None,
        nexus_author: None,
        nexus_summary: None,
        nexus_picture_url: None,
        nexus_endorsements: None,
        nexus_downloads: None,
        version: "2.1".to_string(),
        install_date: "".to_string(),
        source_zip: "".to_string(),
        config_path: None,
        config_paths: None,
        config_type: None,
        enabled: true,
        game_path: mod_dir.to_string_lossy().to_string(),
        disabled_path: "".to_string(),
        pak_destination: None,
        has_enabled_txt: false,
        mods_txt_order: None,
        extra_files: vec![],
        nexus_description: None,
        nexus_version_cached: None,
        nexus_cached_at: None,
        nexus_category: None,
        nexus_tags: vec![],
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
    };

    let deduced = deduce_fomod_choices_from_disk(&temp_dir, &mod_info, &config, &zip_path);
    assert_eq!(deduced.get("Ranch"), Some(&vec!["0.5x (recommended)".to_string()]));

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_parse_fomod_dependency_type_default_recommended() {
    let xml = r#"
    <config>
        <moduleName>Ranching Variety</moduleName>
        <installSteps>
            <installStep name="Modified Vanilla Ranchers">
                <optionalFileGroups>
                    <group name="Ranchers" type="SelectAny">
                        <plugins>
                            <plugin name="Caprity">
                                <description>Ranch products</description>
                                <typeDescriptor>
                                    <dependencyType>
                                        <defaultType name="Recommended"/>
                                        <patterns>
                                            <pattern>
                                                <dependencies operator="And">
                                                    <flagDependency flag="mode" value="Minimal"/>
                                                </dependencies>
                                                <type name="Optional"/>
                                            </pattern>
                                        </patterns>
                                    </dependencyType>
                                </typeDescriptor>
                            </plugin>
                        </plugins>
                    </group>
                </optionalFileGroups>
            </installStep>
        </installSteps>
    </config>
    "#;

    let config = parse_fomod_config(xml).expect("parse failed");
    assert_eq!(config.install_steps.len(), 1);
    assert_eq!(config.install_steps[0].groups[0].plugins[0].type_descriptor, "Recommended");
}

#[test]
fn test_deduce_fomod_choices_duplicate_group_names_across_steps() {
    let temp_dir = std::env::temp_dir().join(format!("test_deduce_dup_{}", uuid::Uuid::new_v4()));
    let mod_dir = temp_dir.join("PalSchema").join("mods").join("RanchingVariety");
    fs::create_dir_all(&mod_dir.join("raw")).unwrap();
    fs::write(mod_dir.join("raw").join("caprity.json"), "{\"ranch\": \"caprity\"}").unwrap();
    fs::write(mod_dir.join("raw").join("mozza.json"), "{\"ranch\": \"mozza\"}").unwrap();

    let zip_path = temp_dir.join("ranching_fomod.zip");
    {
        let file = fs::File::create(&zip_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();

        zip.start_file("vanilla/caprity/raw/caprity.json", options).unwrap();
        zip.write_all(b"{\"ranch\": \"caprity\"}").unwrap();
        zip.start_file("meat/mozza/raw/mozza.json", options).unwrap();
        zip.write_all(b"{\"ranch\": \"mozza\"}").unwrap();
        zip.finish().unwrap();
    }

    let make_step = |step_name: &str, plugin_name: &str, src: &str| FomodStep {
        name: step_name.to_string(),
        visible: None,
        groups: vec![FomodGroup {
            name: "Options".to_string(),
            group_type: "SelectAny".to_string(),
            plugins: vec![FomodPlugin {
                id: plugin_name.to_string(),
                name: plugin_name.to_string(),
                description: String::new(),
                image: None,
                image_base64: None,
                type_descriptor: "Recommended".to_string(),
                files: vec![FomodFileEntry {
                    source: src.to_string(),
                    destination: "Pal/Binaries/Win64/ue4ss/Mods/PalSchema/mods/RanchingVariety".to_string(),
                    priority: 0,
                    is_folder: true,
                }],
                condition_flags: vec![],
            }],
        }],
    };

    let config = FomodConfig {
        module_name: "RanchingVariety".to_string(),
        module_image: None,
        info: None,
        required_install_files: vec![],
        install_steps: vec![
            make_step("Modified Vanilla Ranchers", "Caprity", "vanilla/caprity"),
            make_step("New Meat Ranchers", "Mozza", "meat/mozza"),
        ],
        conditional_file_installs: vec![],
        banner_base64: None,
    };

    let mod_info = ModInfo {
        id: "ranch_test".to_string(),
        name: "RanchingVariety".to_string(),
        mod_type: ModType::PalSchema,
        nexus_mod_id: None,
        nexus_url: None,
        nexus_author: None,
        nexus_summary: None,
        nexus_picture_url: None,
        nexus_endorsements: None,
        nexus_downloads: None,
        version: "1.0.0".to_string(),
        install_date: String::new(),
        source_zip: String::new(),
        config_path: None,
        config_paths: None,
        config_type: None,
        enabled: true,
        game_path: mod_dir.to_string_lossy().to_string(),
        disabled_path: String::new(),
        pak_destination: None,
        has_enabled_txt: false,
        mods_txt_order: None,
        extra_files: vec![],
        nexus_description: None,
        nexus_version_cached: None,
        nexus_cached_at: None,
        nexus_category: None,
        nexus_tags: vec![],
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
    };

    let deduced = deduce_fomod_choices_from_disk(&temp_dir, &mod_info, &config, &zip_path);
    assert_eq!(deduced.get("Modified Vanilla Ranchers::Options"), Some(&vec!["Caprity".to_string()]));
    assert_eq!(deduced.get("New Meat Ranchers::Options"), Some(&vec!["Mozza".to_string()]));
    assert!(deduced.get("Options").is_none(), "Duplicate group names must use step-scoped keys");

    let _ = fs::remove_dir_all(&temp_dir);
}
