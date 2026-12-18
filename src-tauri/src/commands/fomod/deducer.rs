use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use crate::models::ModInfo;
use super::types::{FomodConfig, FomodPlugin};

#[derive(Debug, Clone)]
pub struct DiskFileInfo {
    pub relative_path: String,
    pub file_name: String,
    pub size: u64,
    pub full_path: PathBuf,
}

/// Gathers all files installed on disk for the given mod
pub fn collect_mod_disk_files(game_path: &Path, mod_info: &ModInfo) -> Vec<DiskFileInfo> {
    let mut files = Vec::new();
    let mut roots = Vec::new();

    if !mod_info.game_path.is_empty() {
        let p = crate::config_merge::resolve_path_in_game(game_path, &mod_info.game_path);
        if p.exists() {
            roots.push(p);
        }
    }
    if !mod_info.disabled_path.is_empty() {
        let p = crate::config_merge::resolve_path_in_game(game_path, &mod_info.disabled_path);
        if p.exists() && !roots.contains(&p) {
            roots.push(p);
        }
    }
    for extra in &mod_info.extra_files {
        let p = crate::config_merge::resolve_path_in_game(game_path, extra);
        if p.exists() && !roots.contains(&p) {
            roots.push(p);
        }
    }

    for root in roots {
        if root.is_file() {
            let file_name = root.file_name().unwrap_or_default().to_string_lossy().to_string();
            let size = root.metadata().map(|m| m.len()).unwrap_or(0);
            files.push(DiskFileInfo {
                relative_path: file_name.clone(),
                file_name,
                size,
                full_path: root.clone(),
            });
        } else if root.is_dir() {
            for entry in walkdir::WalkDir::new(&root).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    let full_path = entry.path().to_path_buf();
                    let file_name = full_path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    let relative_path = full_path
                        .strip_prefix(&root)
                        .map(|p| p.to_string_lossy().replace('\\', "/"))
                        .unwrap_or_else(|_| file_name.clone());
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);

                    files.push(DiskFileInfo {
                        relative_path,
                        file_name,
                        size,
                        full_path,
                    });
                }
            }
        }
    }

    files
}

/// Correlates files currently installed on disk with the candidate options inside the FOMOD ZIP
pub fn deduce_fomod_choices_from_disk(
    game_path: &Path,
    mod_info: &ModInfo,
    config: &FomodConfig,
    zip_path: &Path,
) -> HashMap<String, Vec<String>> {
    let mut deduced_choices: HashMap<String, Vec<String>> = HashMap::new();

    let disk_files = collect_mod_disk_files(game_path, mod_info);
    if disk_files.is_empty() {
        crate::logger::log(&format!("[fomod_deducer] No files on disk found for mod '{}'", mod_info.name));
        return deduced_choices;
    }

    // Open zip archive to index entry names and uncompressed sizes
    let Ok(zip_file) = fs::File::open(zip_path) else {
        crate::logger::log(&format!("[fomod_deducer] Failed to open zip at {:?}", zip_path));
        return deduced_choices;
    };
    let mut archive = match zip::ZipArchive::new(zip_file) {
        Ok(a) => a,
        Err(e) => {
            crate::logger::log(&format!("[fomod_deducer] Failed to read zip archive: {}", e));
            return deduced_choices;
        }
    };

    // Index zip entries by normalized path -> (index, uncompressed_size)
    let mut zip_index: HashMap<String, (usize, u64)> = HashMap::new();
    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index(i) {
            let name = file.name().replace('\\', "/").trim_start_matches('/').to_lowercase();
            if !file.is_dir() && !name.is_empty() {
                zip_index.insert(name, (i, file.size()));
            }
        }
    }

    // Count group name occurrences across all steps so duplicate names get step-scoped keys
    let mut group_name_counts: HashMap<String, usize> = HashMap::new();
    for step in &config.install_steps {
        for group in &step.groups {
            *group_name_counts.entry(group.name.clone()).or_insert(0) += 1;
        }
    }

    let mut used_keys: std::collections::HashSet<String> = std::collections::HashSet::new();
    for step in &config.install_steps {
        for group in &step.groups {
            let is_duplicate = group_name_counts.get(&group.name).copied().unwrap_or(0) > 1;
            let choice_key = if is_duplicate {
                let base_key = format!("{}::{}", step.name, group.name);
                let mut key = base_key.clone();
                let mut suffix = 2usize;
                while used_keys.contains(&key) {
                    key = format!("{}#{}", base_key, suffix);
                    suffix += 1;
                }
                used_keys.insert(key.clone());
                key
            } else {
                group.name.clone()
            };

            let mut plugin_scores: Vec<(&FomodPlugin, u32)> = Vec::new();

            for plugin in &group.plugins {
                if plugin.type_descriptor == "NotUsable" {
                    continue;
                }

                let mut score = 0u32;

                for file_entry in &plugin.files {
                    let clean_source = file_entry.source.replace('\\', "/").trim_start_matches('/').trim_end_matches('/').to_lowercase();
                    
                    // Skip common fallback folders since they don't represent unique plugin options
                    if clean_source == "common" {
                        continue;
                    }

                    if file_entry.is_folder {
                        let prefix = format!("{}/", clean_source);
                        let matching_entries: Vec<(String, usize, u64)> = zip_index
                            .iter()
                            .filter(|(k, _)| k.starts_with(&prefix))
                            .map(|(k, v)| (k.clone(), v.0, v.1))
                            .collect();

                        for (entry_path, zip_idx, entry_size) in matching_entries {
                            let entry_file_name = Path::new(&entry_path)
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_lowercase();

                            for df in &disk_files {
                                if df.file_name.to_lowercase() == entry_file_name {
                                    score += 10;
                                    if df.size == entry_size {
                                        score += 100;
                                        // Quick byte comparison for small files (< 2MB)
                                        if df.size < 2 * 1024 * 1024 {
                                            if let Ok(mut zf) = archive.by_index(zip_idx) {
                                                let mut z_bytes = Vec::with_capacity(entry_size as usize);
                                                if zf.read_to_end(&mut z_bytes).is_ok() {
                                                    if let Ok(d_bytes) = fs::read(&df.full_path) {
                                                        if z_bytes == d_bytes {
                                                            score += 1000;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        // Standalone file entry
                        let entry_file_name = Path::new(&clean_source)
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_lowercase();

                        let zip_meta = zip_index.get(&clean_source);

                        for df in &disk_files {
                            if df.file_name.to_lowercase() == entry_file_name {
                                score += 10;
                                if let Some(&(zip_idx, entry_size)) = zip_meta {
                                    if df.size == entry_size {
                                        score += 100;
                                        if df.size < 2 * 1024 * 1024 {
                                            if let Ok(mut zf) = archive.by_index(zip_idx) {
                                                let mut z_bytes = Vec::with_capacity(entry_size as usize);
                                                if zf.read_to_end(&mut z_bytes).is_ok() {
                                                    if let Ok(d_bytes) = fs::read(&df.full_path) {
                                                        if z_bytes == d_bytes {
                                                            score += 1000;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                if score > 0 {
                    plugin_scores.push((plugin, score));
                }
            }

            if plugin_scores.is_empty() {
                continue;
            }

            let is_single = group.group_type == "SelectExactlyOne" || group.group_type == "SelectAtMostOne";
            if is_single {
                plugin_scores.sort_by(|a, b| b.1.cmp(&a.1));
                let best = plugin_scores[0].0;
                deduced_choices.insert(choice_key, vec![best.name.clone()]);
            } else {
                let chosen_names: Vec<String> = plugin_scores.iter().map(|(p, _)| p.name.clone()).collect();
                deduced_choices.insert(choice_key, chosen_names);
            }
        }
    }

    crate::logger::log(&format!(
        "[fomod_deducer] Successfully deduced {} group choices from disk for mod '{}'",
        deduced_choices.len(),
        mod_info.name
    ));

    deduced_choices
}

