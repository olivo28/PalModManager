use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;
use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tauri::{AppHandle, Emitter};

static WATCHER_PAUSED: AtomicBool = AtomicBool::new(false);

pub fn pause_watcher() {
    WATCHER_PAUSED.store(true, Ordering::SeqCst);
}

pub fn resume_watcher() {
    WATCHER_PAUSED.store(false, Ordering::SeqCst);
}

pub struct WatcherPauseGuard;

impl Drop for WatcherPauseGuard {
    fn drop(&mut self) {
        resume_watcher();
    }
}

pub fn pause_watcher_guard() -> WatcherPauseGuard {
    pause_watcher();
    WatcherPauseGuard
}

pub fn start_fs_watcher(
    app_handle: AppHandle,
    paths_to_watch: Vec<PathBuf>,
    workshop_root: Option<PathBuf>,
) {
    let normalized_workshop_root = workshop_root.map(|p| {
        p.to_string_lossy()
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_lowercase()
    });
    std::thread::spawn(move || {
        let (tx, rx) = channel();

        let mut watcher = match RecommendedWatcher::new(
            move |res| {
                if let Ok(event) = res {
                    let _ = tx.send(event);
                }
            },
            Config::default(),
        ) {
            Ok(w) => w,
            Err(e) => {
                crate::logger::log(&format!("Failed to create filesystem watcher: {:?}", e));
                return;
            }
        };

        for path in &paths_to_watch {
            if path.exists() {
                if let Err(e) = watcher.watch(path, RecursiveMode::Recursive) {
                    crate::logger::log(&format!("Watcher failed to watch {:?}: {:?}", path, e));
                } else {
                    crate::logger::log(&format!("Filesystem watcher active on {:?}", path));
                }
            }
        }

        let mut pending_paths: Vec<String> = Vec::new();
        let mut last_event_time = std::time::Instant::now();

        loop {
            match rx.recv_timeout(Duration::from_millis(150)) {
                Ok(event) => {
                    if WATCHER_PAUSED.load(Ordering::Relaxed) {
                        pending_paths.clear();
                        continue;
                    }
                    let should_track = match event.kind {
                        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_) | EventKind::Any => true,
                        _ => true, // Track all FS events for safety
                    };
                    if should_track {
                        for p in event.paths {
                            let p_str = p.to_string_lossy().to_string();
                            if !p_str.ends_with('~') 
                                && !p_str.ends_with(".tmp") 
                                && !p_str.ends_with(".lock") 
                                && !p_str.ends_with("modinfo.pmm.json") 
                                && !p_str.ends_with(".pmm.json") {
                                if !pending_paths.contains(&p_str) {
                                    pending_paths.push(p_str);
                                }
                            }
                        }
                        last_event_time = std::time::Instant::now();
                    }
                }
                Err(_) => {
                    if WATCHER_PAUSED.load(Ordering::Relaxed) {
                        pending_paths.clear();
                        continue;
                    }
                    if !pending_paths.is_empty() && last_event_time.elapsed() >= Duration::from_millis(150) {
                        if let Some(ref ws_root) = normalized_workshop_root {
                            let has_workshop_change = pending_paths.iter().any(|p| {
                                let norm = p.replace('\\', "/").to_lowercase();
                                norm == *ws_root || norm.starts_with(&format!("{}/", ws_root))
                            });
                            if has_workshop_change {
                                crate::logger::log("[Watcher] Workshop directory changed; emitting workshop-directory-changed");
                                let _ = app_handle.emit("workshop-directory-changed", ());
                            }
                        }

                        let payload = serde_json::json!({
                            "paths": pending_paths.clone(),
                        });
                        crate::logger::log(&format!("Emitting fs:file-changed for {} paths", pending_paths.len()));
                        let _ = app_handle.emit("fs:file-changed", payload);
                        pending_paths.clear();
                    }
                }
            }
        }
    });
}
