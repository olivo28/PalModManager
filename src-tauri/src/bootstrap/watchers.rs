use std::path::{Path, PathBuf};
use tauri::Emitter;
use crate::{dependency_checker, diagnostics::crash as crash_diagnostics, logger, usmap, watcher, workshop};

pub fn spawn_reflection_prewarm(prog_path: String, game_path: String) {
    std::thread::Builder::new()
        .name("pmm-reflection-prewarm".into())
        .spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(400));
            logger::log("Pre-warming reflection databases in background...");
            let _ = usmap::get_or_load_schema(&prog_path);
            let _ = usmap::get_or_load_sdk_index(&prog_path, &game_path);
            let _ = usmap::get_or_load_datatable_index(&prog_path);
            let _ = usmap::get_or_load_blueprint_index(&prog_path);
            let _ = usmap::load_palschema_definitions_for_monaco(&prog_path, &game_path, true);
            logger::log("Reflection databases pre-warmed successfully.");
        })
        .ok();
}

pub fn dispatch_startup_deep_links(app_handle: &tauri::AppHandle) {
    for arg in std::env::args() {
        if arg.starts_with("palmodmanager://") {
            logger::log(&format!("setup: Application launched directly with deep link: {}", arg));
            let handle = app_handle.clone();
            let url_clone = arg.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(1200));
                let _ = handle.emit("nexus-oauth-deep-link", url_clone);
            });
        } else if arg.starts_with("nxm://") {
            logger::log(&format!("setup: Application launched directly with NXM link: {}", arg));
            let handle = app_handle.clone();
            let url_clone = arg.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(1200));
                let _ = handle.emit("nexus-nxm-download", url_clone);
            });
        }
    }
}

pub fn init_runtime_watchers(
    app_handle: tauri::AppHandle,
    game_dir: &str,
    prog_path: &str,
    crash_watcher_enabled: bool,
) {
    let mut watch_paths = Vec::new();
    let mut workshop_root: Option<PathBuf> = None;

    if !game_dir.is_empty() {
        let gp = Path::new(game_dir);
        let game_profile = dependency_checker::build_game_profile(gp);

        // Watch standard / detected UE4SS mods directory (and its mods.txt)
        if game_profile.ue4ss_mods_dir.exists() {
            watch_paths.push(game_profile.ue4ss_mods_dir.clone());
        } else if game_profile.binaries_dir.exists() {
            watch_paths.push(game_profile.binaries_dir.clone());
        }

        // Also ensure standard win64 ue4ss folder is watched if present
        let win64_ue4ss = gp.join("Pal").join("Binaries").join("Win64").join("ue4ss");
        if win64_ue4ss.exists() && !watch_paths.contains(&win64_ue4ss) {
            watch_paths.push(win64_ue4ss);
        }

        // Watch Paks (~mods, LogicMods)
        let paks_dir = gp.join("Pal").join("Content").join("Paks");
        if paks_dir.exists() {
            watch_paths.push(paks_dir);
        }

        // Watch NativeMods
        let native_mods = gp.join("Mods").join("NativeMods");
        if native_mods.exists() {
            watch_paths.push(native_mods);
        }

        // Native Steam Workshop content directory (steamapps/workshop/content/1623730)
        let ws_settings = workshop::read_pal_mod_settings(game_dir);
        if !ws_settings.workshop_root.is_empty() {
            let ws_path = PathBuf::from(&ws_settings.workshop_root);
            if ws_path.exists() {
                watch_paths.push(ws_path.clone());
                workshop_root = Some(ws_path);
            }
        } else {
            let default_ws = gp
                .parent().and_then(|p| p.parent()).and_then(|p| p.parent())
                .map(|p| p.join("workshop").join("content").join("1623730"));
            if let Some(ws_path) = default_ws {
                if ws_path.exists() {
                    watch_paths.push(ws_path.clone());
                    workshop_root = Some(ws_path);
                }
            }
        }
    }

    if !prog_path.is_empty() {
        let p = Path::new(prog_path);
        watch_paths.push(p.join("mods-library"));
    }

    watcher::start_fs_watcher(app_handle.clone(), watch_paths, workshop_root);

    if !game_dir.is_empty() {
        crash_diagnostics::watcher::set_crash_watcher_enabled(crash_watcher_enabled);
        crash_diagnostics::watcher::start_crash_watcher(
            app_handle,
            PathBuf::from(game_dir),
        );
    }
}
