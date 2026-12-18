fn main() {
    tauri_build::build();

    #[cfg(target_os = "windows")]
    {
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
            let manifest_path = std::path::Path::new(&manifest_dir)
                .join("tests")
                .join("test_manifest.xml");
            if manifest_path.exists() {
                println!("cargo:rerun-if-changed={}", manifest_path.display());
                println!("cargo:rustc-link-arg-tests=/MANIFEST:EMBED");
                println!(
                    "cargo:rustc-link-arg-tests=/MANIFESTINPUT:{}",
                    manifest_path.display()
                );
            }
        }
    }
}
