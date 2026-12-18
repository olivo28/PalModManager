use tauri::Manager;
use crate::{db, models::AppSettings, state::AppState};

pub fn restore_main_window_geometry(app: &tauri::App, settings: &AppSettings) {
    if let Some(window) = app.get_webview_window("main") {
        let is_max = settings.window_maximized.unwrap_or(false);
        let current_mon = window.current_monitor().ok().flatten();
        let (mon_w, mon_h) = current_mon.as_ref().map(|m| {
            let sf = m.scale_factor();
            (m.size().width as f64 / sf, m.size().height as f64 / sf)
        }).unwrap_or((1920.0, 1080.0));

        let (target_w, target_h) = match (settings.window_width, settings.window_height) {
            (Some(w), Some(h)) if w > 100.0 && h > 100.0 && w < (mon_w - 50.0) && h < (mon_h - 50.0) => (w, h),
            _ => (1100.0, 700.0),
        };
        let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize::new(target_w, target_h)));

        if !is_max {
            if let (Some(x), Some(y)) = (settings.window_x, settings.window_y) {
                let is_on_screen = if let Ok(monitors) = window.available_monitors() {
                    monitors.into_iter().any(|m| {
                        let m_pos = m.position();
                        let m_size = m.size();
                        let sf = m.scale_factor();
                        let m_log_x = m_pos.x as f64 / sf;
                        let m_log_y = m_pos.y as f64 / sf;
                        let m_log_w = m_size.width as f64 / sf;
                        let m_log_h = m_size.height as f64 / sf;
                        x >= m_log_x - 100.0
                            && x < m_log_x + m_log_w - 100.0
                            && y >= m_log_y - 50.0
                            && y < m_log_y + m_log_h - 50.0
                    })
                } else {
                    false
                };
                if is_on_screen {
                    let _ = window.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, y)));
                } else {
                    let _ = window.center();
                }
            } else {
                let _ = window.center();
            }
        } else {
            let _ = window.center();
            let _ = window.maximize();
        }
        let _ = window.show();
    }
}

pub fn handle_main_window_event(window: &tauri::Window, event: &tauri::WindowEvent) {
    if window.label() != "main" {
        return;
    }

    match event {
        tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_) => {
            let is_max = window.is_maximized().unwrap_or(false);
            let is_min = window.is_minimized().unwrap_or(false);
            let state = window.state::<AppState>();
            let lock_res = state.data.lock();
            if let Ok(mut data) = lock_res {
                data.settings.window_maximized = Some(is_max);
                if !is_max && !is_min {
                    if let Ok(size) = window.inner_size() {
                        if let Ok(scale_factor) = window.scale_factor() {
                            let logical = size.to_logical::<f64>(scale_factor);
                            let is_screen_sized = window.current_monitor().ok().flatten().map(|m| {
                                let sf = m.scale_factor();
                                let mw = m.size().width as f64 / sf;
                                let mh = m.size().height as f64 / sf;
                                logical.width >= (mw - 40.0) && logical.height >= (mh - 60.0)
                            }).unwrap_or(false);

                            if !is_screen_sized && logical.width > 100.0 && logical.height > 100.0 {
                                data.settings.window_width = Some(logical.width);
                                data.settings.window_height = Some(logical.height);
                            }
                        }
                    }
                    if let Ok(pos) = window.outer_position() {
                        if let Ok(scale_factor) = window.scale_factor() {
                            let logical_pos = pos.to_logical::<f64>(scale_factor);
                            if logical_pos.x > -10000.0 && logical_pos.y > -10000.0 {
                                data.settings.window_x = Some(logical_pos.x);
                                data.settings.window_y = Some(logical_pos.y);
                            }
                        }
                    }
                }
            }
        }
        tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed => {
            let state = window.state::<AppState>();
            let lock_res = state.data.lock();
            if let Ok(data) = lock_res {
                let data_clone = data.clone();
                drop(data);
                let _ = db::save_db(&data_clone.settings.program_path, &data_clone);
            }
        }
        _ => {}
    }
}
