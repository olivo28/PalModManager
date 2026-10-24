use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ChangelogPayload {
    pub current_version: String,
    pub markdown: String,
}

// Embedded fallbacks ensuring 100% fail-safe display across packaged production binaries
const EMBEDDED_CHANGELOG_V1_7: &str = include_str!("../../../docs/changelogs/CHANGELOG v1.7.md");
const EMBEDDED_CHANGELOG_V1_6: &str = include_str!("../../../docs/changelogs/CHANGELOG v1.6.md");

/// Locates the candidate changelogs directory on disk across development roots and exe paths
fn find_changelogs_dir() -> Option<PathBuf> {
    let candidate_dirs = [
        PathBuf::from("docs/changelogs"),
        PathBuf::from("../docs/changelogs"),
        PathBuf::from("../../docs/changelogs"),
    ];

    for candidate in &candidate_dirs {
        if candidate.is_dir() {
            return Some(candidate.clone());
        }
    }

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            let exe_candidates = [
                parent.join("docs").join("changelogs"),
                parent.join("..").join("docs").join("changelogs"),
            ];
            for candidate in &exe_candidates {
                if candidate.is_dir() {
                    return Some(candidate.clone());
                }
            }
        }
    }

    None
}

/// Normalizes locale string to supported folder name ("en", "es", "pt", "zh-CN", "ja", "ko")
fn normalize_language_code(lang: Option<&str>) -> &'static str {
    match lang.map(|s| s.trim()) {
        Some("es") => "es",
        Some("pt") => "pt",
        Some("zh-CN") | Some("zh") | Some("zh_CN") => "zh-CN",
        Some("ja") => "ja",
        Some("ko") => "ko",
        _ => "en",
    }
}

/// Extracts a numeric sorting key from changelog filenames like "CHANGELOG v1.7.md"
fn extract_version_order(filename: &str) -> (u32, u32) {
    let clean = filename
        .trim_start_matches("CHANGELOG v")
        .trim_end_matches(".md");
    let parts: Vec<&str> = clean.split('.').collect();
    let major = parts.get(0).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let minor = parts.get(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    (major, minor)
}

/// Helper to read all CHANGELOG v*.md files in a directory into a map of filename -> content
fn read_changelog_files_in_dir(dir: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.starts_with("CHANGELOG v") && name.ends_with(".md") {
                        if let Ok(content) = fs::read_to_string(&path) {
                            map.insert(name.to_string(), content);
                        }
                    }
                }
            }
        }
    }
    map
}

/// Tauri command providing full application changelog notes in user's active language
#[tauri::command]
pub fn get_app_changelog(language: Option<String>) -> Result<ChangelogPayload, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let target_lang = normalize_language_code(language.as_deref());

    // 1. Try reading live markdown changelog files from disk
    if let Some(base_dir) = find_changelogs_dir() {
        // Collect English / root base changelogs first (canonical list of all version family files)
        let en_dir = base_dir.join("en");
        let base_map = if en_dir.is_dir() {
            let mut m = read_changelog_files_in_dir(&en_dir);
            // Also merge any root files if not in en/
            for (k, v) in read_changelog_files_in_dir(&base_dir) {
                m.entry(k).or_insert(v);
            }
            m
        } else {
            read_changelog_files_in_dir(&base_dir)
        };

        // If target language is non-English, read the localized files
        let lang_map = if target_lang != "en" {
            let lang_dir = base_dir.join(target_lang);
            if lang_dir.is_dir() {
                read_changelog_files_in_dir(&lang_dir)
            } else {
                HashMap::new()
            }
        } else {
            HashMap::new()
        };

        // Combine: take localized version if available, otherwise fallback to English for that version
        let mut all_versions: Vec<String> = base_map.keys().cloned().collect();
        for k in lang_map.keys() {
            if !all_versions.contains(k) {
                all_versions.push(k.clone());
            }
        }

        if !all_versions.is_empty() {
            // Sort descending so newer versions appear first (1.7, 1.6, 1.5...)
            all_versions.sort_by(|a, b| {
                let order_a = extract_version_order(a);
                let order_b = extract_version_order(b);
                order_b.cmp(&order_a)
            });

            let mut combined_markdown = String::new();
            for filename in all_versions {
                let content_opt = lang_map.get(&filename).or_else(|| base_map.get(&filename));
                if let Some(content) = content_opt {
                    let trimmed = content.trim();
                    if !trimmed.is_empty() {
                        if !combined_markdown.is_empty() {
                            combined_markdown.push_str("\n\n---\n\n");
                        }
                        combined_markdown.push_str(trimmed);
                    }
                }
            }

            if !combined_markdown.trim().is_empty() {
                return Ok(ChangelogPayload {
                    current_version,
                    markdown: combined_markdown,
                });
            }
        }
    }

    // 2. Fallback to bundled compile-time markdown
    let mut fallback = String::new();
    fallback.push_str(EMBEDDED_CHANGELOG_V1_7.trim());
    fallback.push_str("\n\n---\n\n");
    fallback.push_str(EMBEDDED_CHANGELOG_V1_6.trim());

    Ok(ChangelogPayload {
        current_version,
        markdown: fallback,
    })
}
