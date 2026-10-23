use std::fs;
use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::State;
use crate::installer;
use crate::nexus;
use crate::state::AppState;
use crate::zip_handler;

#[tauri::command]
pub async fn analyze_zip(zip_path: String, state: State<'_, AppState>) -> Result<Value, String> {
    crate::logger::log(&format!("analyze_zip: Analyzing archive '{}'", zip_path));
    let _ = state; // state unused here now

    let analysis = zip_handler::analyze_zip(&zip_path)?;

    let mut nexus_id = zip_handler::extract_nexus_id_from_path(&zip_path)
        .or_else(|| {
            let filename = Path::new(&zip_path)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            nexus::extract_nexus_id(&filename)
        });

    let detected_type = match analysis.detected_type {
        zip_handler::DetectedModType::Ue4ss => "ue4ss",
        zip_handler::DetectedModType::PalSchema => "palschema",
        zip_handler::DetectedModType::Pak => "pak",
        zip_handler::DetectedModType::LogicMods => "logicmods",
        zip_handler::DetectedModType::Hybrid => "hybrid",
        zip_handler::DetectedModType::Altermatic => "altermatic",
        zip_handler::DetectedModType::SaveGame => "savegame",
        zip_handler::DetectedModType::Unknown => "unknown",
    };

    let mut modinfo_data = None;
    if analysis.has_info_json {
        let info_file_path = analysis.files.iter().find(|f| f.to_lowercase().ends_with("modinfo.pmm.json"))
            .or_else(|| analysis.files.iter().find(|f| f.to_lowercase().ends_with("modinfo.json")))
            .or_else(|| analysis.files.iter().find(|f| f.to_lowercase().ends_with("info.json")));
        if let Some(target_file) = info_file_path {
            if let Some(content) = zip_handler::read_archive_file(&zip_path, target_file) {
                if let Ok(val) = serde_json::from_str::<Value>(&content) {
                    modinfo_data = Some(val);
                }
            }
        }
        if modinfo_data.is_none() {
            let meta_file_path = analysis.files.iter().find(|f| {
                let lower = f.to_lowercase().replace('\\', "/");
                lower == "metadata.json" || lower.ends_with("/metadata.json")
            });
            if let Some(target_file) = meta_file_path {
                if let Some(content) = zip_handler::read_archive_file(&zip_path, target_file) {
                    if let Ok(meta) = serde_json::from_str::<crate::palschema::PalSchemaMetadata>(&content) {
                        modinfo_data = Some(serde_json::json!({
                            "name": meta.name.clone().unwrap_or_else(|| meta.mod_id.clone()),
                            "folderName": meta.name.clone().unwrap_or_else(|| meta.mod_id.clone()),
                            "version": meta.version.clone().unwrap_or_else(|| "1.0.0".to_string()),
                            "author": meta.authors.as_ref().map(|a| a.join(", ")),
                            "description": meta.description,
                            "palschemaModId": meta.mod_id,
                        }));
                    }
                }
            }
        }
    }

    let mut sidecar_data: Option<Value> = None;
    let pmm_sidecar = PathBuf::from(format!("{}.pmm.json", zip_path));
    let pmm_sidecar_alt = Path::new(&zip_path).with_extension("pmm.json");
    if pmm_sidecar.exists() {
        if let Ok(c) = fs::read_to_string(&pmm_sidecar) {
            sidecar_data = serde_json::from_str(&c).ok();
        }
    } else if pmm_sidecar_alt.exists() {
        if let Ok(c) = fs::read_to_string(&pmm_sidecar_alt) {
            sidecar_data = serde_json::from_str(&c).ok();
        }
    }

    if nexus_id.is_none() {
        if let Some(ref info) = modinfo_data {
            if let Some(id) = info.get("nexusModId").and_then(|id| id.as_u64()).or_else(|| info.get("nexus_mod_id").and_then(|id| id.as_u64())) {
                nexus_id = Some(id as u32);
            } else if let Some(id_str) = info.get("nexusModId").and_then(|id| id.as_str()).or_else(|| info.get("nexus_mod_id").and_then(|id| id.as_str())) {
                if let Ok(id) = id_str.parse::<u32>() {
                    nexus_id = Some(id);
                }
            }
        }
        if nexus_id.is_none() {
            if let Some(ref sc) = sidecar_data {
                if let Some(id) = sc.get("nexusModId").or_else(|| sc.get("modId")).and_then(|id| id.as_u64()) {
                    nexus_id = Some(id as u32);
                } else if let Some(id_str) = sc.get("nexusModId").or_else(|| sc.get("modId")).and_then(|id| id.as_str()) {
                    if let Ok(id) = id_str.parse::<u32>() {
                        nexus_id = Some(id);
                    }
                }
            }
        }
    }

    let filename = Path::new(&zip_path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let parsed_nexus = nexus::parse_mod_filename(&filename);

    let fomod_info = if analysis.has_fomod {
        zip_handler::read_archive_file(&zip_path, "fomod/info.xml")
            .or_else(|| zip_handler::read_archive_file(&zip_path, "fomod/Info.xml"))
            .or_else(|| zip_handler::read_archive_file(&zip_path, "fomod\\info.xml"))
            .map(|xml| crate::commands::fomod::parser::parse_fomod_info(&xml))
    } else {
        None
    };

    let fomod_xml_ver = fomod_info.as_ref().map(|fi| fi.version.as_str());
    let sidecar_ver = sidecar_data.as_ref().and_then(|sc| {
        sc.get("version").or_else(|| sc.get("nexusVersion")).and_then(|v| v.as_str())
    });
    let zip_filename_ver = parsed_nexus.version.as_deref();

    let detected_version = if analysis.has_fomod {
        Some(crate::commands::fomod::version::resolve_fomod_version_consensus(
            fomod_xml_ver,
            zip_filename_ver,
            sidecar_ver,
        ))
    } else {
        let from_info = modinfo_data.as_ref().and_then(|info| {
            info.get("version").and_then(|v| v.as_str()).map(|s| s.to_string())
        });
        if from_info.is_some() {
            from_info
        } else if let Some(from_sc) = sidecar_ver {
            Some(from_sc.to_string())
        } else {
            parsed_nexus.version.clone()
        }
    };

    let mut nexus_info = if let Some(ref sc) = sidecar_data {
        let pic = sc.get("nexusPictureUrl").or_else(|| sc.get("pictureUrl")).and_then(|v| v.as_str());
        let name = sc.get("nexusName").or_else(|| sc.get("name")).and_then(|v| v.as_str());
        let author = sc.get("nexusAuthor").or_else(|| sc.get("author")).and_then(|v| v.as_str());
        let summary = sc.get("nexusSummary").or_else(|| sc.get("summary")).or_else(|| sc.get("description")).and_then(|v| v.as_str());
        let ver = detected_version.as_deref()
            .or_else(|| sc.get("version").or_else(|| sc.get("nexusVersion")).and_then(|v| v.as_str()));
        if pic.is_some() || name.is_some() || author.is_some() {
            Some(serde_json::json!({
                "modId": nexus_id.unwrap_or(0),
                "name": name.unwrap_or(""),
                "author": author.unwrap_or(""),
                "summary": summary.unwrap_or(""),
                "pictureUrl": pic.unwrap_or(""),
                "version": ver.unwrap_or(""),
                "downloads": sc.get("downloads").and_then(|v| v.as_u64()).unwrap_or(0),
                "endorsements": sc.get("endorsements").and_then(|v| v.as_u64()).unwrap_or(0),
            }))
        } else {
            None
        }
    } else {
        None
    };

    if nexus_info.is_none() {
        if let Some(ref fi) = fomod_info {
            if !fi.name.is_empty() || !fi.author.is_empty() || !fi.description.is_empty() {
                nexus_info = Some(serde_json::json!({
                    "modId": nexus_id.unwrap_or(0),
                    "name": fi.name,
                    "author": fi.author,
                    "summary": fi.description,
                    "pictureUrl": "",
                    "version": detected_version.as_deref().unwrap_or(""),
                    "downloads": 0,
                    "endorsements": 0,
                }));
            }
        }
    }

    Ok(serde_json::json!({
        "zipPath": zip_path,
        "detectedType": detected_type,
        "hasLua": analysis.has_lua,
        "hasJson": analysis.has_json,
        "hasPalSchemaJson": analysis.has_palschema_json,
        "hasPak": analysis.has_pak,
        "hasAltermatic": analysis.has_altermatic,
        "hasInfoJson": analysis.has_info_json,
        "hasFomod": analysis.has_fomod,
        "pakDestinationHint": analysis.pak_destination_hint,
        "rootFolder": analysis.root_folder,
        "fileCount": analysis.files.len(),
        "nexusModId": nexus_id,
        "nexusFileId": parsed_nexus.nexus_file_id,
        "detectedVersion": detected_version,
        "nexusInfo": nexus_info,
        "modinfo": modinfo_data,
        "files": analysis.files,
    }))
}

#[tauri::command]
pub async fn check_mod_exists_command(
    zip_path: String,
    state: State<'_, AppState>,
) -> Result<Value, String> {
    let analysis = zip_handler::analyze_zip(&zip_path)?;
    let filename = Path::new(&zip_path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let nexus_id = nexus::extract_nexus_id(&filename);

    let mut metadata_folder_name = None;
    if analysis.has_info_json {
        let info_file_path = analysis.files.iter().find(|f| f.to_lowercase().ends_with("modinfo.pmm.json"))
            .or_else(|| analysis.files.iter().find(|f| f.to_lowercase().ends_with("modinfo.json")))
            .or_else(|| analysis.files.iter().find(|f| f.to_lowercase().ends_with("info.json")));
        if let Some(target_file) = info_file_path {
            if let Some(content) = zip_handler::read_archive_file(&zip_path, target_file) {
                if let Ok(val) = serde_json::from_str::<Value>(&content) {
                    if let Some(name) = val.get("folderName").and_then(|v| v.as_str()) {
                        metadata_folder_name = Some(name.to_string());
                    } else if let Some(name) = val.get("name").and_then(|v| v.as_str()) {
                        metadata_folder_name = Some(name.to_string());
                    }
                }
            }
        }
    }

    if metadata_folder_name.is_none() {
        let meta_file_path = analysis.files.iter().find(|f| {
            let lower = f.to_lowercase().replace('\\', "/");
            lower == "metadata.json" || lower.ends_with("/metadata.json")
        });
        if let Some(target_file) = meta_file_path {
            if let Some(content) = zip_handler::read_archive_file(&zip_path, target_file) {
                if let Ok(meta) = serde_json::from_str::<crate::palschema::PalSchemaMetadata>(&content) {
                    metadata_folder_name = meta.name.clone().or_else(|| Some(meta.mod_id.clone()));
                }
            }
        }
    }

    let folder_name = metadata_folder_name.unwrap_or_else(|| {
        let detected = zip_handler::detect_folder_name_from_files(&analysis.files, &filename);
        if detected.is_empty() || detected == "UnresolvedMod" {
            installer::clean_zip_name(&filename)
        } else {
            detected
        }
    });

    let data = state.data.lock().map_err(|e| e.to_string())?;

    let mod_type = match analysis.detected_type {
        zip_handler::DetectedModType::Ue4ss => crate::models::ModType::Ue4ss,
        zip_handler::DetectedModType::PalSchema => crate::models::ModType::PalSchema,
        zip_handler::DetectedModType::Pak => crate::models::ModType::Pak,
        zip_handler::DetectedModType::LogicMods => crate::models::ModType::LogicMods,
        zip_handler::DetectedModType::Hybrid => crate::models::ModType::Hybrid,
        zip_handler::DetectedModType::Altermatic => crate::models::ModType::Altermatic,
        _ => crate::models::ModType::Pak,
    };

    let profile_mods = crate::commands::mod_commands::filter_mods_for_current_profile_pub(&data);
    let existing = installer::check_mod_exists(&folder_name, &mod_type, nexus_id, &profile_mods);

    Ok(serde_json::json!({
        "exists": existing.is_some(),
        "modInfo": existing,
        "modFolderName": folder_name,
    }))
}
