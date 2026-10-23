use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;
use tauri::{AppHandle, Emitter};

use super::models::UpdateProgressPayload;

/// Resolves a safe temporary download destination path
pub fn get_update_temp_dir() -> PathBuf {
    let base = std::env::temp_dir().join("PalModManager_Updates");
    let _ = fs::create_dir_all(&base);
    base
}

/// Downloads the specified asset URL by streaming chunks and emitting progress events
pub async fn download_update_asset(
    app: &AppHandle,
    download_url: &str,
    target_filename: &str,
) -> Result<PathBuf, String> {
    let temp_dir = get_update_temp_dir();
    let dest_path = temp_dir.join(target_filename);

    // If previous incomplete download exists, remove it
    if dest_path.is_file() {
        let _ = fs::remove_file(&dest_path);
    }

    crate::logger::log(&format!(
        "Auto-Updater: Starting chunked download from {} to {}",
        download_url,
        dest_path.display()
    ));

    let client = reqwest::Client::builder()
        .user_agent(format!(
            "PalModManager/{} Updater",
            env!("CARGO_PKG_VERSION")
        ))
        .build()
        .map_err(|e| format!("Failed to create download client: {}", e))?;

    let mut response = client
        .get(download_url)
        .send()
        .await
        .map_err(|e| format!("Network error starting download: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Download server returned HTTP {}", response.status()));
    }

    let total_bytes = response.content_length().unwrap_or(0);
    let mut file = File::create(&dest_path)
        .map_err(|e| format!("Failed to create destination file: {}", e))?;

    let mut transferred_bytes: u64 = 0;
    let start_time = Instant::now();
    let mut last_emit = Instant::now();
    let mut last_transferred = 0u64;

    while let Some(chunk) = response.chunk().await.map_err(|e| format!("Download stream error: {}", e))? {
        file.write_all(&chunk)
            .map_err(|e| format!("Failed to write chunk to disk: {}", e))?;

        transferred_bytes += chunk.len() as u64;

        // Emit progress every ~100ms or on completion
        if last_emit.elapsed().as_millis() >= 100 || transferred_bytes == total_bytes {
            let elapsed_secs = last_emit.elapsed().as_secs_f64();
            let chunk_bytes = transferred_bytes.saturating_sub(last_transferred);
            let speed_mbps = if elapsed_secs > 0.0 {
                (chunk_bytes as f64 / (1024.0 * 1024.0)) / elapsed_secs
            } else {
                0.0
            };

            let percentage = if total_bytes > 0 {
                ((transferred_bytes as f64 / total_bytes as f64) * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };

            let _ = app.emit(
                "app-update-progress",
                UpdateProgressPayload {
                    transferred_bytes,
                    total_bytes,
                    percentage,
                    speed_mbps,
                    stage: "downloading".to_string(),
                    error: None,
                },
            );

            last_emit = Instant::now();
            last_transferred = transferred_bytes;
        }
    }

    file.flush()
        .map_err(|e| format!("Failed to flush downloaded file: {}", e))?;

    crate::logger::log(&format!(
        "Auto-Updater: Download completed successfully ({} bytes) in {:.2}s",
        transferred_bytes,
        start_time.elapsed().as_secs_f64()
    ));

    // Emit final ready-to-apply event
    let _ = app.emit(
        "app-update-progress",
        UpdateProgressPayload {
            transferred_bytes,
            total_bytes,
            percentage: 100.0,
            speed_mbps: 0.0,
            stage: "ready_to_apply".to_string(),
            error: None,
        },
    );

    Ok(dest_path)
}
