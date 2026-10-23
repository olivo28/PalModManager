pub mod models;
pub mod detector;
pub mod check;
pub mod download;
pub mod apply;

use tauri::{AppHandle, State};
use crate::state::AppState;
pub use models::*;

/// Command checking for application updates
#[tauri::command]
pub async fn check_app_update_command(state: State<'_, AppState>) -> Result<AppUpdateInfo, String> {
    let custom_data_path = {
        let app_data = state.data.lock().unwrap();
        app_data.settings.custom_data_path.clone()
    };

    check::check_for_app_update(custom_data_path.as_deref()).await
}

/// Command streaming download and applying the update
#[tauri::command]
pub async fn download_and_apply_update_command(
    app: AppHandle,
    state: State<'_, AppState>,
    download_url: String,
    filename: String,
) -> Result<(), String> {
    let distribution = {
        let app_data = state.data.lock().unwrap();
        detector::detect_running_distribution(app_data.settings.custom_data_path.as_deref())
    };

    let downloaded_path = download::download_update_asset(&app, &download_url, &filename).await?;
    apply::apply_update(&downloaded_path, distribution)
}

/// Command returning active running distribution info
#[tauri::command]
pub fn get_running_distribution_command(state: State<'_, AppState>) -> Result<RunningDistribution, String> {
    let app_data = state.data.lock().unwrap();
    Ok(detector::detect_running_distribution(app_data.settings.custom_data_path.as_deref()))
}
