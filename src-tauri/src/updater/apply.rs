use std::fs;
use std::path::Path;
use super::models::RunningDistribution;

/// Executes or applies the downloaded update based on active distribution
pub fn apply_update(
    file_path: &Path,
    distribution: RunningDistribution,
) -> Result<(), String> {
    crate::logger::log(&format!(
        "Auto-Updater: Applying update for {:?} with asset: {}",
        distribution,
        file_path.display()
    ));

    match distribution {
        RunningDistribution::WindowsInstalled => {
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                const DETACHED_PROCESS: u32 = 0x00000008;

                let mut cmd = std::process::Command::new(file_path);
                cmd.creation_flags(DETACHED_PROCESS);
                cmd.spawn()
                    .map_err(|e| format!("Failed to spawn setup installer: {}", e))?;

                crate::logger::log("Auto-Updater: Installer launched. Exiting current PalModManager instance.");
                std::process::exit(0);
            }
            #[cfg(not(target_os = "windows"))]
            {
                return Err("Windows installer cannot be applied on this platform".to_string());
            }
        }
        RunningDistribution::WindowsPortable => {
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                const DETACHED_PROCESS: u32 = 0x00000008;

                let current_exe = std::env::current_exe()
                    .map_err(|e| format!("Failed to resolve current executable path: {}", e))?;

                let pid = std::process::id();
                let script_path = std::env::temp_dir().join(format!("pmm_swap_{}.bat", pid));

                let bat_script = format!(
                    "@echo off\r\n\
                    timeout /t 1 /nobreak >nul\r\n\
                    :waitloop\r\n\
                    tasklist /fi \"PID eq {pid}\" 2>nul | find \"{pid}\" >nul\r\n\
                    if not errorlevel 1 (\r\n\
                        timeout /t 1 /nobreak >nul\r\n\
                        goto waitloop\r\n\
                    )\r\n\
                    copy /y \"{new_exe}\" \"{target_exe}\" >nul\r\n\
                    start \"\" \"{target_exe}\"\r\n\
                    del \"%~f0\"\r\n",
                    pid = pid,
                    new_exe = file_path.to_string_lossy(),
                    target_exe = current_exe.to_string_lossy()
                );

                fs::write(&script_path, bat_script)
                    .map_err(|e| format!("Failed to create swap script: {}", e))?;

                let mut cmd = std::process::Command::new("cmd.exe");
                cmd.args(["/c", &script_path.to_string_lossy()]);
                cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
                cmd.spawn()
                    .map_err(|e| format!("Failed to launch swap script: {}", e))?;

                crate::logger::log("Auto-Updater: Swap script spawned. Exiting portable instance.");
                std::process::exit(0);
            }
            #[cfg(not(target_os = "windows"))]
            {
                return Err("Windows portable update cannot be applied on non-Windows".to_string());
            }
        }
        RunningDistribution::LinuxAppImage => {
            #[cfg(target_family = "unix")]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(file_path)
                    .map_err(|e| format!("Failed reading file permissions: {}", e))?
                    .permissions();
                perms.set_mode(0o755);
                fs::set_permissions(file_path, perms)
                    .map_err(|e| format!("Failed setting chmod +x on AppImage: {}", e))?;

                // If running as an AppImage, replace original or launch new
                if let Ok(appimage_env) = std::env::var("APPIMAGE") {
                    let original = std::path::PathBuf::from(appimage_env);
                    if let Ok(_) = fs::copy(file_path, &original) {
                        let _ = std::process::Command::new(&original).spawn();
                        std::process::exit(0);
                    }
                }

                // Fallback: spawn downloaded AppImage directly
                let _ = std::process::Command::new(file_path).spawn()
                    .map_err(|e| format!("Failed launching new AppImage: {}", e))?;
                std::process::exit(0);
            }
            #[cfg(not(target_family = "unix"))]
            {
                return Err("Linux AppImage cannot be applied on this OS".to_string());
            }
        }
        RunningDistribution::LinuxDeb | RunningDistribution::MacOsArm | RunningDistribution::MacOsIntel => {
            // Open installer with system default utility
            open::that(file_path)
                .map_err(|e| format!("Failed opening system installer file: {}", e))?;
            Ok(())
        }
        RunningDistribution::Unknown => {
            open::that(file_path)
                .map_err(|e| format!("Failed opening downloaded update file: {}", e))?;
            Ok(())
        }
    }
}
