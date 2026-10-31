// Prevents initial console window on Windows
#![windows_subsystem = "windows"]

fn main() {
    #[cfg(target_os = "linux")]
    {
        // Disable WebKitGTK DMA-BUF renderer by default to avoid blank screens on Nvidia/Wayland
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }

    palmodmanager_lib::run();
}

