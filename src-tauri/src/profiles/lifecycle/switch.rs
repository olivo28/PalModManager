use std::path::Path;
use crate::models::{AppData, ModInfo, Profile};
use super::delta::{compute_profile_delta, apply_profile_delta};

pub fn switch_profile(
    data: &mut AppData,
    program_path: &str,
    target_profile: &Profile,
) -> Result<Vec<ModInfo>, String> {
    switch_profile_with_handle(data, program_path, target_profile, None)
}

pub fn switch_profile_with_handle(
    data: &mut AppData,
    program_path: &str,
    target_profile: &Profile,
    app_handle: Option<&tauri::AppHandle>,
) -> Result<Vec<ModInfo>, String> {
    crate::logger::log(&format!(
        "switch_profile: Switching to profile '{}' (id: {}, ue4ss_enabled: {}, dependency_mode: {:?})",
        target_profile.name, target_profile.id, target_profile.ue4ss_enabled, target_profile.dependency_mode
    ));

    // Preload any mods parked inside target profile's disabled_mods/ so compute_profile_delta sees them
    if !program_path.is_empty() && target_profile.id != data.current_profile_id {
        let target_disabled_dir = Path::new(program_path)
            .join("profiles")
            .join(&target_profile.id)
            .join("disabled_mods");
        if target_disabled_dir.exists() {
            let mut parked_mods = Vec::new();
            crate::commands::mod_commands::scan::scan_disabled_mods(&target_disabled_dir, &mut parked_mods);
            for mut pm in parked_mods {
                pm.enabled = false;
                if !data.mods.iter().any(|m| m.id.eq_ignore_ascii_case(&pm.id) || m.name.eq_ignore_ascii_case(&pm.name)) {
                    data.mods.push(pm);
                }
            }
        }
    }

    let current_profile = {
        let current_id = &data.current_profile_id;
        data.profiles.iter().find(|p| p.id == *current_id).cloned()
    };

    let delta = compute_profile_delta(data, current_profile.as_ref(), target_profile, program_path);
    apply_profile_delta(data, program_path, target_profile, &delta, app_handle)
}
