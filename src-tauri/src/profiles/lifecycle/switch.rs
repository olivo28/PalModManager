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

    let current_profile = {
        let current_id = &data.current_profile_id;
        data.profiles.iter().find(|p| p.id == *current_id).cloned()
    };

    let delta = compute_profile_delta(data, current_profile.as_ref(), target_profile, program_path);
    apply_profile_delta(data, program_path, target_profile, &delta, app_handle)
}
