use serde::Deserialize;
use super::detector::detect_running_distribution;
use super::models::{format_bytes, AppUpdateInfo, RunningDistribution, UpdateAssetInfo};

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    content_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: Option<String>,
    published_at: Option<String>,
    assets: Vec<GitHubAsset>,
    prerelease: Option<bool>,
    draft: Option<bool>,
}

/// Parses a SemVer triple (major, minor, patch) from strings like "v1.7.3", "1.7.4-beta1", etc.
pub fn parse_semver(version_str: &str) -> (u32, u32, u32) {
    let clean = version_str.trim().trim_start_matches('v');
    let base = clean.split('-').next().unwrap_or(clean);
    let parts: Vec<&str> = base.split('.').collect();

    let major = parts.get(0).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let minor = parts.get(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let patch = parts.get(2).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);

    (major, minor, patch)
}

/// Checks whether latest version is strictly newer than current version
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let cur = parse_semver(current);
    let lat = parse_semver(latest);
    lat > cur
}

/// Resolves the optimal release asset matching the active runtime distribution
fn match_asset_for_distribution(
    assets: &[GitHubAsset],
    distribution: RunningDistribution,
) -> Option<UpdateAssetInfo> {
    let arch = std::env::consts::ARCH;

    let matched = match distribution {
        RunningDistribution::WindowsInstalled => {
            // Find installer ending with _x64-setup.exe or containing setup.exe
            assets
                .iter()
                .find(|a| {
                    let lower = a.name.to_lowercase();
                    lower.ends_with("_x64-setup.exe") || (lower.contains("setup") && lower.ends_with(".exe"))
                })
        }
        RunningDistribution::WindowsPortable => {
            // Find standalone PalModManager.exe (prioritized) or Portable.zip
            assets
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case("PalModManager.exe"))
                .or_else(|| {
                    assets.iter().find(|a| {
                        let lower = a.name.to_lowercase();
                        lower.ends_with(".exe") && !lower.contains("setup")
                    })
                })
                .or_else(|| {
                    assets.iter().find(|a| {
                        let lower = a.name.to_lowercase();
                        lower.contains("portable") && lower.ends_with(".zip")
                    })
                })
        }
        RunningDistribution::LinuxAppImage => {
            // Find AppImage matching architecture
            if arch == "aarch64" {
                assets
                    .iter()
                    .find(|a| a.name.ends_with(".AppImage") && (a.name.contains("arm64") || a.name.contains("aarch64")))
                    .or_else(|| assets.iter().find(|a| a.name.ends_with(".AppImage")))
            } else {
                assets
                    .iter()
                    .find(|a| a.name.ends_with(".AppImage") && (a.name.contains("amd64") || a.name.contains("x86_64")))
                    .or_else(|| assets.iter().find(|a| a.name.ends_with(".AppImage")))
            }
        }
        RunningDistribution::LinuxDeb => {
            assets.iter().find(|a| a.name.ends_with(".deb"))
        }
        RunningDistribution::MacOsArm => {
            assets
                .iter()
                .find(|a| a.name.ends_with(".dmg") && (a.name.contains("aarch64") || a.name.contains("arm64")))
                .or_else(|| assets.iter().find(|a| a.name.ends_with(".dmg")))
        }
        RunningDistribution::MacOsIntel => {
            assets
                .iter()
                .find(|a| a.name.ends_with(".dmg") && (a.name.contains("x64") || a.name.contains("x86_64")))
                .or_else(|| assets.iter().find(|a| a.name.ends_with(".dmg")))
        }
        RunningDistribution::Unknown => None,
    };

    matched.map(|a| UpdateAssetInfo {
        name: a.name.clone(),
        download_url: a.browser_download_url.clone(),
        size_bytes: a.size,
        size_formatted: format_bytes(a.size),
        distribution,
        content_type: a.content_type.clone().unwrap_or_else(|| "application/octet-stream".to_string()),
    })
}

/// Checks GitHub for PalModManager updates
pub async fn check_for_app_update(custom_data_path: Option<&str>) -> Result<AppUpdateInfo, String> {
    let env_sim = std::env::var("PMM_SIMULATE_VERSION").ok();
    let current_version = env_sim.as_deref().unwrap_or(env!("CARGO_PKG_VERSION"));
    let distribution = detect_running_distribution(custom_data_path);

    let client = reqwest::Client::builder()
        .user_agent(format!(
            "PalModManager/{} ({}; {})",
            current_version,
            std::env::consts::OS,
            std::env::consts::ARCH
        ))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let url = "https://api.github.com/repos/olivo28/PalModManager/releases/latest";
    let resp = client
        .get(url)
        .header("Accept", "application/vnd.github.v3+json")
        .send()
        .await
        .map_err(|e| format!("Network request to GitHub failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub API returned HTTP {}", resp.status()));
    }

    let release = resp
        .json::<GitHubRelease>()
        .await
        .map_err(|e| format!("Failed to parse GitHub release payload: {}", e))?;

    let latest_tag = release.tag_name.trim().trim_start_matches('v').to_string();
    let has_update = is_newer_version(current_version, &latest_tag);
    let target_asset = match_asset_for_distribution(&release.assets, distribution);

    Ok(AppUpdateInfo {
        has_update,
        current_version: current_version.to_string(),
        latest_version: latest_tag,
        release_name: release.name.unwrap_or_else(|| format!("PalModManager v{}", release.tag_name)),
        release_notes: release.body.unwrap_or_default(),
        published_at: release.published_at.unwrap_or_default(),
        html_url: release.html_url.unwrap_or_else(|| format!("https://github.com/olivo28/PalModManager/releases/tag/{}", release.tag_name)),
        target_asset,
        running_distribution: distribution,
        running_distribution_label: distribution.display_label().to_string(),
    })
}
