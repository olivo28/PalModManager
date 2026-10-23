use serde::{Deserialize, Serialize};

pub fn deserialize_string_or_number<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<serde_json::Value>::deserialize(deserializer)?;
    match opt {
        Some(serde_json::Value::String(s)) => {
            let trimmed = s.trim().to_string();
            if trimmed.is_empty() { Ok(None) } else { Ok(Some(trimmed)) }
        }
        Some(serde_json::Value::Number(n)) => Ok(Some(n.to_string())),
        _ => Ok(None),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModType {
    #[serde(rename = "ue4ss")]
    Ue4ss,
    #[serde(rename = "palschema")]
    PalSchema,
    #[serde(rename = "pak")]
    Pak,
    #[serde(rename = "logicmods")]
    LogicMods,
    #[serde(rename = "hybrid")]
    Hybrid,
    #[serde(rename = "altermatic")]
    Altermatic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModInfo {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub mod_type: ModType,
    pub nexus_mod_id: Option<u32>,
    pub nexus_url: Option<String>,
    pub nexus_author: Option<String>,
    pub nexus_summary: Option<String>,
    pub nexus_picture_url: Option<String>,
    pub nexus_endorsements: Option<u32>,
    pub nexus_downloads: Option<u32>,
    pub version: String,
    pub install_date: String,
    pub source_zip: String,
    pub config_path: Option<String>,
    #[serde(default)]
    pub config_paths: Option<Vec<String>>,
    pub config_type: Option<String>,
    pub enabled: bool,
    pub game_path: String,
    pub disabled_path: String,
    pub pak_destination: Option<String>,
    pub has_enabled_txt: bool,
    pub mods_txt_order: Option<u32>,
    #[serde(default)]
    pub extra_files: Vec<String>,
    #[serde(default)]
    pub nexus_description: Option<String>,
    #[serde(default)]
    pub nexus_version_cached: Option<String>,
    #[serde(default)]
    pub nexus_cached_at: Option<String>,
    #[serde(default)]
    pub nexus_category: Option<String>,
    #[serde(default)]
    pub nexus_tags: Vec<String>,
    #[serde(default)]
    pub github_repo: Option<String>,
    #[serde(default)]
    pub github_version: Option<String>,
    #[serde(default)]
    pub github_cached_at: Option<String>,
    #[serde(default)]
    pub update_date: Option<String>,
    #[serde(default)]
    pub library_zip: Option<String>,
    #[serde(default)]
    pub ignored_version: Option<String>,
    #[serde(default, deserialize_with = "deserialize_string_or_number")]
    pub nexus_file_id: Option<String>,
    #[serde(default)]
    pub ignored_keys: Option<Vec<String>>,
    #[serde(default)]
    pub has_pending_update: Option<bool>,
    #[serde(default)]
    pub origin_load_method: Option<String>,
    #[serde(default)]
    pub custom_notes: Option<String>,
    #[serde(default)]
    pub original_name: Option<String>,
    #[serde(default)]
    pub custom_name: Option<String>,
    #[serde(default)]
    pub fomod_choices: Option<std::collections::HashMap<String, Vec<String>>>,
    #[serde(default)]
    pub palschema_mod_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NexusAccountInfo {
    pub user_id: Option<u64>,
    pub username: Option<String>,
    pub avatar_url: Option<String>,
    pub is_premium: bool,
    pub is_supporter: bool,
    #[serde(default)]
    pub roles: Vec<String>,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub token_expires_at: Option<i64>,
    pub kudos: Option<u32>,
    pub profile_views: Option<u32>,
    pub endorsements_given: Option<u32>,
    pub joined_date: Option<String>,
    pub last_active_date: Option<String>,
    pub about_me: Option<String>,
    pub mod_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NexusUserEndorsement {
    #[serde(alias = "mod_id")]
    pub mod_id: u32,
    #[serde(alias = "domain_name")]
    pub domain_name: String,
    pub date: Option<String>,
    pub version: Option<String>,
    pub status: Option<String>,
    #[serde(default)]
    pub mod_title: Option<String>,
    #[serde(default)]
    pub picture_url: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NexusUserTrackedMod {
    #[serde(alias = "mod_id")]
    pub mod_id: u32,
    #[serde(alias = "domain_name")]
    pub domain_name: String,
    #[serde(default)]
    pub mod_title: Option<String>,
    #[serde(default)]
    pub picture_url: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NexusUserAuthoredMod {
    pub mod_id: u32,
    pub name: String,
    pub summary: Option<String>,
    pub version: Option<String>,
    pub downloads: Option<u32>,
    pub endorsements: Option<u32>,
    pub picture_url: Option<String>,
    pub game_name: Option<String>,
    pub domain_name: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub game_path: String,
    pub program_path: String,
    #[serde(default)]
    pub hide_native_mods: Option<bool>,
    #[serde(default)]
    pub debug_console: Option<bool>,
    #[serde(default)]
    pub force_load_order: Option<bool>,
    #[serde(default)]
    pub force_load_order_ue4ss: Option<bool>,
    #[serde(default)]
    pub force_load_order_palschema: Option<bool>,
    #[serde(default)]
    pub custom_data_path: Option<String>,
    #[serde(default)]
    pub window_width: Option<f64>,
    #[serde(default)]
    pub window_height: Option<f64>,
    #[serde(default)]
    pub window_x: Option<f64>,
    #[serde(default)]
    pub window_y: Option<f64>,
    #[serde(default)]
    pub window_maximized: Option<bool>,
    #[serde(default)]
    pub toolbar_scale: Option<f64>,
    #[serde(default)]
    pub ui_scale: Option<f64>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub nexus_account: Option<NexusAccountInfo>,
    #[serde(default)]
    pub nexus_endorsements_cache: Option<Vec<NexusUserEndorsement>>,
    #[serde(default)]
    pub nexus_tracked_cache: Option<Vec<NexusUserTrackedMod>>,
    #[serde(default)]
    pub nexus_authored_cache: Option<Vec<NexusUserAuthoredMod>>,
    #[serde(default)]
    pub nexus_cache_timestamp: Option<i64>,
    #[serde(default)]
    pub dns_resolver: Option<String>,
    #[serde(default)]
    pub cache_remote_images: Option<bool>,
    #[serde(default)]
    pub folder_expand_mode: Option<String>,
    #[serde(default)]
    pub ue4ss_control_mode: Option<String>,
    #[serde(default)]
    pub ue4ss_build_flavor: Option<String>,
    #[serde(default)]
    pub enable_crash_watcher: Option<bool>,
    #[serde(default)]
    pub check_app_updates_on_startup: Option<bool>,
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModFolder {
    pub id: String,
    pub name: String,
    pub mod_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DependencyMode {
    Standard,
    Workshop,
    None,
}

fn default_dependency_mode() -> DependencyMode {
    DependencyMode::None
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub created_at: String,
    /// All mods installed in this profile — always visible in the mod list
    #[serde(default)]
    pub installed_mod_ids: Vec<String>,
    /// Subset of installed_mod_ids that are currently active/enabled
    #[serde(default)]
    pub enabled_mod_ids: Vec<String>,
    #[serde(default)]
    pub ue4ss_enabled: bool,
    #[serde(default)]
    pub palschema_enabled: bool,
    #[serde(default = "default_dependency_mode")]
    pub dependency_mode: DependencyMode,
    #[serde(default)]
    pub mod_folders: Vec<ModFolder>,
    #[serde(default)]
    pub load_order_metadata: Option<Vec<(String, bool)>>,
    #[serde(default)]
    pub force_load_order_ue4ss: Option<bool>,
    #[serde(default)]
    pub force_load_order_palschema: Option<bool>,
    #[serde(default)]
    pub hide_native_mods: Option<bool>,
    #[serde(default)]
    pub ue4ss_version: Option<String>,
    #[serde(default)]
    pub palschema_version: Option<String>,
    #[serde(default)]
    pub altermatic_version: Option<String>,
    #[serde(default)]
    pub unipalui_version: Option<String>,
    #[serde(default)]
    pub compatibility_patches: Option<Vec<String>>,
    #[serde(default)]
    pub ue4ss_control_mode: Option<String>,
}

pub const CURRENT_DB_SCHEMA_VERSION: u32 = 2;

fn default_schema_version() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppData {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub mods: Vec<ModInfo>,
    pub settings: AppSettings,
    #[serde(default)]
    pub profiles: Vec<Profile>,
    #[serde(default = "default_profile_id")]
    pub current_profile_id: String,
}

fn default_profile_id() -> String {
    "default".to_string()
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_DB_SCHEMA_VERSION,
            mods: Vec::new(),
            settings: AppSettings {
                game_path: String::new(),
                program_path: String::new(),
                hide_native_mods: Some(false),
                debug_console: Some(false),
                force_load_order: Some(false),
                force_load_order_ue4ss: Some(false),
                force_load_order_palschema: Some(false),
                custom_data_path: None,
                window_width: None,
                window_height: None,
                window_x: None,
                window_y: None,
                window_maximized: None,
                toolbar_scale: Some(1.0),
                ui_scale: Some(1.0),
                language: None,
                nexus_account: None,
                nexus_endorsements_cache: None,
                nexus_tracked_cache: None,
                nexus_authored_cache: None,
                nexus_cache_timestamp: None,
                dns_resolver: Some("auto".to_string()),
                cache_remote_images: Some(true),
                folder_expand_mode: Some("always_expanded".to_string()),
                ue4ss_control_mode: Some("enabled_txt".to_string()),
                ue4ss_build_flavor: Some("standard".to_string()),
                enable_crash_watcher: Some(true),
                check_app_updates_on_startup: Some(true),
            },
            profiles: Vec::new(),
            current_profile_id: "default".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RouteType {
    Ue4ss,
    PalSchema,
    Pak,
    LogicMods,
    Companion,
    Passthrough,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileRoute {
    pub zip_path: String,
    pub dest_path: String,
    pub route_type: RouteType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackerRoute {
    pub zip_path: String,
    pub route_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PmmMetadata {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default, alias = "nexusAuthor", alias = "nexus_author")]
    pub author: Option<String>,
    #[serde(default, alias = "nexusSummary", alias = "nexus_summary", alias = "nexusDescription", alias = "nexus_description")]
    pub description: Option<String>,
    #[serde(default, rename = "type", alias = "modType", alias = "mod_type")]
    pub mod_type: Option<String>,
    #[serde(default, alias = "nexusModId", alias = "nexus_mod_id", alias = "modId")]
    pub nexus_mod_id: Option<u32>,
    #[serde(default, alias = "nexusFileId", alias = "nexus_file_id", alias = "fileId", deserialize_with = "deserialize_string_or_number")]
    pub nexus_file_id: Option<String>,
    #[serde(default, alias = "nexusPictureUrl", alias = "nexus_picture_url", alias = "pictureUrl")]
    pub nexus_picture_url: Option<String>,
    #[serde(default, alias = "nexusUrl", alias = "nexus_url")]
    pub nexus_url: Option<String>,
    #[serde(default, alias = "customNotes", alias = "custom_notes", alias = "notes")]
    pub custom_notes: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub routes: Option<Vec<PackerRoute>>,
    #[serde(default, alias = "originalName", alias = "original_name")]
    pub original_name: Option<String>,
    #[serde(default, alias = "customName", alias = "custom_name", alias = "changedName", alias = "changed_name")]
    pub custom_name: Option<String>,
    #[serde(default, alias = "folderName", alias = "folder_name")]
    pub folder_name: Option<String>,
    #[serde(default, alias = "installedFolders", alias = "installed_folders")]
    pub installed_folders: Option<Vec<String>>,
    #[serde(default, alias = "sourceZip", alias = "source_zip")]
    pub source_zip: Option<String>,
    #[serde(default, alias = "installedFiles", alias = "installed_files", alias = "files")]
    pub installed_files: Option<Vec<String>>,
    #[serde(default, alias = "extraFiles", alias = "extra_files")]
    pub extra_files: Option<Vec<String>>,
    #[serde(default, alias = "fomodChoices", alias = "fomod_choices")]
    pub fomod_choices: Option<std::collections::HashMap<String, Vec<String>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallManifest {
    pub folder_name: String,
    pub display_name: String,
    pub mod_type: ModType,
    pub routes: Vec<FileRoute>,
    pub nexus_mod_id: Option<u32>,
    #[serde(default, deserialize_with = "deserialize_string_or_number")]
    pub nexus_file_id: Option<String>,
    pub has_pak: bool,
    pub has_ue4ss: bool,
    pub has_palschema: bool,
    pub version: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub picture_url: Option<String>,
    #[serde(default)]
    pub fomod_choices: Option<std::collections::HashMap<String, Vec<String>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum WorkshopInstallType {
    UE4SSFramework,
    UE4SSMod,
    LuaMod,
    PalSchemaMod,
    PakMod,
    Unknown(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopMod {
    pub workshop_id: u64,
    pub package_name: String,
    pub mod_name: String,
    pub version: String,
    pub author: String,
    pub thumbnail_path: Option<String>,
    pub dependencies: Vec<String>,
    pub install_type: WorkshopInstallType,
    pub install_target: String,
    pub is_active: bool,
    pub is_installed: bool,
    pub is_framework: bool,
    pub last_install_time: Option<String>,
    pub last_update_time: Option<String>,
    pub has_pending_update: bool,
    #[serde(default)]
    pub installed_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopState {
    pub workshop_root: String,
    pub global_enabled: bool,
    pub active_mod_list: Vec<String>,
    pub mods: Vec<WorkshopMod>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PalModSettings {
    pub global_enabled: bool,
    pub workshop_root: String,
    pub config_version: String,
    pub active_mod_list: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopOnlineModItem {
    pub workshop_id: u64,
    pub mod_name: String,
    pub package_name: String,
    pub local_time_updated: u64,
    pub remote_time_updated: u64,
    pub has_remote_update: bool,
    pub is_downloaded_to_disk: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopOnlineCheckResult {
    pub total_checked: usize,
    pub pending_steam_downloads: Vec<WorkshopOnlineModItem>,
    pub ready_to_install_updates: Vec<WorkshopOnlineModItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyVaultEntry {
    pub dep_type: String,       // "ue4ss" | "palschema"
    pub version: String,        // "28.08.2026", "0.6.5", etc.
    pub filename: String,       // "UE4SS - 28.08.2026.zip"
    pub file_path: String,      // absolute path
    pub file_size: u64,         // size in bytes
    pub modified_time: String,  // ISO formatted datetime
    pub is_installed: bool,     // matches active version
    pub is_custom: bool,        // user custom zip
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeOrphanFile {
    pub relative_path: String,
    pub absolute_path: String,
    pub file_name: String,
    pub is_config: bool,
    pub default_keep: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeOrphansResult {
    pub mod_id: String,
    pub mod_name: String,
    pub orphan_files: Vec<UpgradeOrphanFile>,
}
