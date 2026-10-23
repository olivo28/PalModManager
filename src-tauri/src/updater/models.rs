use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunningDistribution {
    WindowsInstalled,
    WindowsPortable,
    LinuxAppImage,
    LinuxDeb,
    MacOsArm,
    MacOsIntel,
    Unknown,
}

impl RunningDistribution {
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::WindowsInstalled => "Windows Installer (x64)",
            Self::WindowsPortable => "Windows Portable (.exe)",
            Self::LinuxAppImage => "Linux AppImage (x86_64)",
            Self::LinuxDeb => "Linux Debian / Ubuntu (.deb)",
            Self::MacOsArm => "macOS Apple Silicon (ARM64)",
            Self::MacOsIntel => "macOS Intel (x64)",
            Self::Unknown => "Generic OS Package",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAssetInfo {
    pub name: String,
    pub download_url: String,
    pub size_bytes: u64,
    pub size_formatted: String,
    pub distribution: RunningDistribution,
    pub content_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateInfo {
    pub has_update: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_name: String,
    pub release_notes: String,
    pub published_at: String,
    pub html_url: String,
    pub target_asset: Option<UpdateAssetInfo>,
    pub running_distribution: RunningDistribution,
    pub running_distribution_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressPayload {
    pub transferred_bytes: u64,
    pub total_bytes: u64,
    pub percentage: f64,
    pub speed_mbps: f64,
    pub stage: String, // "downloading", "verifying", "ready_to_apply", "error"
    pub error: Option<String>,
}

/// Helper to format raw byte counts into human-readable strings (e.g. "34.2 MB")
pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}
