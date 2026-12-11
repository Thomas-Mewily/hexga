pub use hexga_core::log::*;

/// Installs the event loop's default target filters unless logging is already configured.
pub fn init_if_needed()
{
    #[cfg(not(target_arch = "wasm32"))]
    let _ = std::fs::create_dir_all("diagnostics/logs");

    init_if_needed_with(|| {
        let config = LogConfig::default()
            .filter_module("wgpu_core", LogLevel::Error)
            .filter_module("wgpu_hal", LogLevel::Error)
            .filter_module("naga", LogLevel::Error)
            .parse_env();
        #[cfg(not(target_arch = "wasm32"))]
        {
            config.file_path("diagnostics/logs/app.log")
        }
        #[cfg(target_arch = "wasm32")]
        {
            config
        }
    });
}
