use std::fs;
use std::path::Path;
use serde::{Deserialize, Serialize};
use tauri::Emitter;
use crate::models::{AppData, ModInfo, Profile};
use crate::profiles::core::{cleanup_profile_enabled_ids, sync_current_profile_states, mod_matches_profile_entry};
use crate::profiles::utils::{ensure_profile_structure, get_profile_dir};
use crate::profiles::actions::{disable_mod_internal, enable_mod_internal};
use super::backup_restore::{backup_game_files_to_profile, restore_profile_files_to_game};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSwitchProgressPayload {
    pub stage: String,
    pub mod_name: String,
    pub current: usize,
    pub total: usize,
    pub percent: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDelta {
    pub shared_mod_ids: Vec<String>,
    pub to_disable_ids: Vec<String>,
    pub to_enable_ids: Vec<String>,
    pub mods_txt_changed: bool,
    pub palschema_flo_changed: bool,
    pub is_full_wipe_required: bool,
}

/// Computes the differential plan between the currently active profile state and target profile
pub fn compute_profile_delta(
    data: &AppData,
    current_profile: Option<&Profile>,
    target_profile: &Profile,
    program_path: &str,
) -> ProfileDelta {
    let target_dir = get_profile_dir(program_path, &target_profile.id);
    let has_full_backup_pending = ["paks", "logicmods", "ue4ss_mods", "palschema"]
        .iter()
        .any(|sub| {
            let p = target_dir.join(sub);
            p.exists() && fs::read_dir(&p).map(|mut d| d.next().is_some()).unwrap_or(false)
        });

    let is_full_wipe_required = has_full_backup_pending
        || match current_profile {
            Some(cur) => cur.dependency_mode != target_profile.dependency_mode,
            None => true,
        };

    if is_full_wipe_required {
        return ProfileDelta {
            shared_mod_ids: Vec::new(),
            to_disable_ids: Vec::new(),
            to_enable_ids: target_profile.enabled_mod_ids.clone(),
            mods_txt_changed: true,
            palschema_flo_changed: true,
            is_full_wipe_required: true,
        };
    }

    let mut shared_mod_ids = Vec::new();
    let mut to_disable_ids = Vec::new();
    let mut to_enable_ids = Vec::new();

    for m in &data.mods {
        let is_currently_active = m.enabled;
        let should_be_active = target_profile
            .enabled_mod_ids
            .iter()
            .any(|id| mod_matches_profile_entry(m, id));

        if is_currently_active && should_be_active {
            shared_mod_ids.push(m.id.clone());
        } else if is_currently_active && !should_be_active {
            to_disable_ids.push(m.id.clone());
        } else if !is_currently_active && should_be_active {
            to_enable_ids.push(m.id.clone());
        }
    }

    let game_path = &data.settings.game_path;
    let target_dir = get_profile_dir(program_path, &target_profile.id);

    let mods_txt_changed = if !game_path.is_empty() {
        let ue4ss_mods_dir = crate::dependency_checker::get_ue4ss_mods_dir(Path::new(game_path));
        let active_mods_txt = ue4ss_mods_dir.join("mods.txt");
        let target_snapshot = target_dir.join("mods.txt.snapshot");
        if target_snapshot.exists() && active_mods_txt.exists() {
            fs::read(&target_snapshot).ok() != fs::read(&active_mods_txt).ok()
        } else {
            target_snapshot.exists() || active_mods_txt.exists()
        }
    } else {
        false
    };

    let palschema_flo_changed = if !game_path.is_empty() {
        if let Some(active_order_path) = crate::palschema::get_load_order_file_path(Path::new(game_path)) {
            let target_order_path = target_dir.join("palschema_load_order.json");
            if target_order_path.exists() && active_order_path.exists() {
                fs::read(&target_order_path).ok() != fs::read(&active_order_path).ok()
            } else {
                target_order_path.exists() != active_order_path.exists()
            }
        } else {
            false
        }
    } else {
        false
    };

    ProfileDelta {
        shared_mod_ids,
        to_disable_ids,
        to_enable_ids,
        mods_txt_changed,
        palschema_flo_changed,
        is_full_wipe_required: false,
    }
}

/// Applies the computed profile delta to game files and state
pub fn apply_profile_delta(
    data: &mut AppData,
    program_path: &str,
    target_profile: &Profile,
    delta: &ProfileDelta,
    app_handle: Option<&tauri::AppHandle>,
) -> Result<Vec<ModInfo>, String> {
    let emit_progress = |stage: &str, mod_name: &str, current: usize, total: usize| {
        if let Some(handle) = app_handle {
            let percent = if total == 0 {
                100
            } else {
                ((current as f64 / total as f64) * 100.0).min(100.0) as u32
            };
            let _ = handle.emit("profile-switch-progress", ProfileSwitchProgressPayload {
                stage: stage.to_string(),
                mod_name: mod_name.to_string(),
                current,
                total,
                percent,
            });
        }
    };

    let game_path = data.settings.game_path.clone();

    // 1. Snapshot outgoing state if current profile exists
    let current_id = data.current_profile_id.clone();
    if !current_id.is_empty() {
        let current_dir = ensure_profile_structure(program_path, &current_id);
        if !game_path.is_empty() {
            let ue4ss_mods_dir = crate::dependency_checker::get_ue4ss_mods_dir(Path::new(&game_path));
            let mods_txt = ue4ss_mods_dir.join("mods.txt");
            if mods_txt.exists() {
                let _ = fs::copy(&mods_txt, current_dir.join("mods.txt.snapshot"));
            }

            if crate::palschema::is_palschema_native_flo(Path::new(&game_path)) {
                if let Some(order_file) = crate::palschema::get_load_order_file_path(Path::new(&game_path)) {
                    if order_file.exists() {
                        let _ = fs::copy(&order_file, current_dir.join("palschema_load_order.json"));
                    }
                }
            }
        }
    }

    // 2. Fall back to full restore only if required by dependency mode divergence or pending full backup
    if delta.is_full_wipe_required {
        emit_progress("restoring_full", "", 0, 1);
        if !current_id.is_empty() && !game_path.is_empty() {
            if let Some(cur_profile) = data.profiles.iter().find(|p| p.id == current_id).cloned() {
                let current_dir = ensure_profile_structure(program_path, &current_id);
                backup_game_files_to_profile(&game_path, &current_dir, &cur_profile);
            }
        }
        let target_dir = ensure_profile_structure(program_path, &target_profile.id);
        let force_palschema = data.settings.force_load_order.unwrap_or(false) && target_profile.force_load_order_palschema
            .or(data.settings.force_load_order_palschema)
            .unwrap_or(false);
        restore_profile_files_to_game(&game_path, &target_dir, target_profile, program_path, force_palschema);
        // Clear full-backup staging folders on target profile once restored so future same-mode switches use delta
        for sub in &["paks", "logicmods", "ue4ss_mods", "palschema"] {
            let sub_dir = target_dir.join(sub);
            if sub_dir.exists() {
                let _ = fs::remove_dir_all(&sub_dir);
            }
        }
        data.current_profile_id = target_profile.id.clone();
    } else {
        // Delta path: Zero I/O on delta.shared_mod_ids
        crate::logger::log(&format!(
            "apply_profile_delta: Differential switch: {} shared mods kept intact (0 I/O), {} to disable, {} to enable",
            delta.shared_mod_ids.len(),
            delta.to_disable_ids.len(),
            delta.to_enable_ids.len()
        ));

        let total_steps = delta.to_disable_ids.len() + delta.to_enable_ids.len() + 1;
        let mut current_step = 0;

        // Preserve outgoing profile's enabled_mod_ids and reconcile physically active mods
        // that may not have been registered in profile.enabled_mod_ids yet.
        let outgoing_enabled_snapshot = data
            .profiles
            .iter()
            .find(|p| p.id == current_id)
            .map(|p| {
                let mut saved = p.enabled_mod_ids.clone();
                for active_id in delta.shared_mod_ids.iter().chain(delta.to_disable_ids.iter()) {
                    if let Some(m) = data.mods.iter().find(|m| m.id == *active_id) {
                        if m.nexus_author.as_deref() == Some("UE4SS Native Mod") {
                            continue;
                        }
                        if !saved.iter().any(|entry| mod_matches_profile_entry(m, entry)) {
                            saved.push(m.id.clone());
                        }
                    }
                }
                saved
            });

        // Disabling outgoing mods
        for mod_id in &delta.to_disable_ids {
            current_step += 1;
            let mod_name = data.mods.iter().find(|m| m.id == *mod_id)
                .map(|m| m.name.clone())
                .unwrap_or_else(|| mod_id.clone());
            emit_progress("disabling", &mod_name, current_step, total_steps);
            if let Err(e) = disable_mod_internal(data, program_path, mod_id) {
                crate::logger::log(&format!("apply_profile_delta: Warning disabling mod '{}': {}", mod_id, e));
            }
        }

        if let Some(saved_enabled) = outgoing_enabled_snapshot {
            if let Some(out_prof) = data.profiles.iter_mut().find(|p| p.id == current_id) {
                for id in &saved_enabled {
                    if !out_prof
                        .installed_mod_ids
                        .iter()
                        .any(|inst| inst.eq_ignore_ascii_case(id))
                    {
                        out_prof.installed_mod_ids.push(id.clone());
                    }
                }
                out_prof.enabled_mod_ids = saved_enabled;
                if !program_path.is_empty() {
                    let out_dir = ensure_profile_structure(program_path, &current_id);
                    if let Ok(json) = serde_json::to_string_pretty(out_prof) {
                        let _ = fs::write(out_dir.join("profile.json"), json);
                    }
                }
                crate::logger::log(&format!(
                    "[Delta] Preserved {} enabled mod(s) for outgoing profile '{}'",
                    out_prof.enabled_mod_ids.len(),
                    current_id
                ));
            }
        }

        // Switch active profile ID before enabling incoming mods so enable_mod_internal reads target disabled_mods/
        data.current_profile_id = target_profile.id.clone();

        // Enabling incoming mods
        for mod_id in &delta.to_enable_ids {
            current_step += 1;
            let mod_name = data.mods.iter().find(|m| m.id == *mod_id)
                .map(|m| m.name.clone())
                .unwrap_or_else(|| mod_id.clone());
            emit_progress("enabling", &mod_name, current_step, total_steps);
            if let Err(e) = enable_mod_internal(data, program_path, mod_id) {
                crate::logger::log(&format!("apply_profile_delta: Warning enabling mod '{}': {}", mod_id, e));
            }
        }

        let target_dir = ensure_profile_structure(program_path, &target_profile.id);

        // Sync mods.txt only if changed
        if delta.mods_txt_changed && !game_path.is_empty() {
            let ue4ss_mods_dir = crate::dependency_checker::get_ue4ss_mods_dir(Path::new(&game_path));
            let mods_txt = ue4ss_mods_dir.join("mods.txt");
            let snapshot_path = target_dir.join("mods.txt.snapshot");
            if snapshot_path.exists() {
                let _ = fs::copy(&snapshot_path, &mods_txt);
            }
        }

        // Sync native load_order.json and metadata if changed
        if delta.palschema_flo_changed && !game_path.is_empty() && crate::palschema::is_palschema_native_flo(Path::new(&game_path)) {
            let profile_order = target_dir.join("palschema_load_order.json");
            if profile_order.exists() {
                if let Some(target_order_file) = crate::palschema::get_load_order_file_path(Path::new(&game_path)) {
                    let _ = fs::copy(&profile_order, &target_order_file);
                }
            }
        }
    }

    // 3. Finalize profile state and control mode
    let target_dir = ensure_profile_structure(program_path, &target_profile.id);
    data.current_profile_id = target_profile.id.clone();
    cleanup_profile_enabled_ids(data);
    sync_current_profile_states(data);

    let target_mode = target_profile.ue4ss_control_mode.as_deref()
        .unwrap_or("enabled_txt")
        .to_string();
    let _ = crate::profiles::reconcile_ue4ss_control_mode(data, program_path, &target_mode);

    if let Ok(json) = serde_json::to_string_pretty(target_profile) {
        let _ = fs::write(target_dir.join("profile.json"), json);
    }

    emit_progress("complete", &target_profile.name, 1, 1);

    Ok(data.mods.clone())
}
