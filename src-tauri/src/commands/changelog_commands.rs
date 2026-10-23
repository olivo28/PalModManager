use std::fs;
use std::path::PathBuf;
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

/// Tauri command providing full application changelog notes
#[tauri::command]
pub fn get_app_changelog() -> Result<ChangelogPayload, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();

    // 1. Try reading live markdown changelog files from disk
    if let Some(dir) = find_changelogs_dir() {
        if let Ok(entries) = fs::read_dir(&dir) {
            let mut md_files: Vec<(PathBuf, String)> = Vec::new();
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let filename = path.file_name().and_then(|n| n.to_str()).map(|s| s.to_string());
                    if let Some(name) = filename {
                        if name.starts_with("CHANGELOG v") && name.ends_with(".md") {
                            md_files.push((path, name));
                        }
                    }
                }
            }

            if !md_files.is_empty() {
                // Sort descending so newer version family files appear first
                md_files.sort_by(|a, b| {
                    let order_a = extract_version_order(&a.1);
                    let order_b = extract_version_order(&b.1);
                    order_b.cmp(&order_a)
                });

                let mut combined_markdown = String::new();
                for (path, _) in md_files {
                    if let Ok(content) = fs::read_to_string(&path) {
                        if !combined_markdown.is_empty() {
                            combined_markdown.push_str("\n\n---\n\n");
                        }
                        combined_markdown.push_str(content.trim());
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
