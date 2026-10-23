use std::path::PathBuf;
use super::models::RunningDistribution;

/// Accurately detects which variant/distribution of PalModManager is currently executing
pub fn detect_running_distribution(custom_data_path: Option<&str>) -> RunningDistribution {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;

    match os {
        "windows" => {
            // 1. Explicit portable flag in settings
            if let Some(custom) = custom_data_path {
                if custom == "__portable__" {
                    return RunningDistribution::WindowsPortable;
                }
            }

            // 2. Sentinel files next to the current executable
            if let Ok(exe_path) = std::env::current_exe() {
                if let Some(exe_dir) = exe_path.parent() {
                    let has_portable_txt = exe_dir.join("portable.txt").is_file();
                    let has_dot_portable = exe_dir.join(".portable").is_file();
                    let has_local_data = exe_dir.join("data.json").is_file();

                    if has_portable_txt || has_dot_portable || has_local_data {
                        return RunningDistribution::WindowsPortable;
                    }

                    // Check if installed NSIS directory (contains uninstaller or in Programs)
                    let has_uninstaller = exe_dir.join("Uninstall PalModManager.exe").is_file();
                    let path_str = exe_dir.to_string_lossy().to_lowercase();
                    let in_program_files = path_str.contains("program files")
                        || path_str.contains("programs\\palmodmanager")
                        || path_str.contains("appdata\\local\\programs");

                    if has_uninstaller || in_program_files {
                        return RunningDistribution::WindowsInstalled;
                    }
                }
            }

            // Default on Windows is standard installed package
            RunningDistribution::WindowsInstalled
        }
        "linux" => {
            // 1. Running inside an AppImage container
            if std::env::var("APPIMAGE").is_ok() {
                return RunningDistribution::LinuxAppImage;
            }

            // 2. Check if current executable is an AppImage filename
            if let Ok(exe_path) = std::env::current_exe() {
                if let Some(name) = exe_path.file_name().and_then(|n| n.to_str()) {
                    if name.ends_with(".AppImage") {
                        return RunningDistribution::LinuxAppImage;
                    }
                }
            }

            // 3. System package install fallback
            RunningDistribution::LinuxAppImage
        }
        "macos" => {
            if arch == "aarch64" {
                RunningDistribution::MacOsArm
            } else {
                RunningDistribution::MacOsIntel
            }
        }
        _ => RunningDistribution::Unknown,
    }
}

/// Helper to get current executable directory
pub fn get_executable_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf()))
}
