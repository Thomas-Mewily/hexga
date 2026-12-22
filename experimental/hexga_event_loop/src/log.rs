pub use hexga_core::log::*;

/// The settings of the logger of an app (used by [`Log::init_if_needed_with`] unless logging is already configured):
/// quiet gpu crates and winit, and a log file in the diagnostics of the run on native (see [`hexga_io::PathDiagnostics::log_path`]).
/// On the web, the info too, even in release: there is no `RUST_LOG` to ask for it, and the console is where it is read.
pub fn app_log_config() -> LogConfig
{
    let config = LogConfig::default()
        .filter_module("wgpu_core", LogLevel::Error)
        .filter_module("wgpu_hal", LogLevel::Error)
        .filter_module("naga", LogLevel::Error)
        .filter_module("gilrs", LogLevel::Warn)
        .filter_module("winit", LogLevel::None)
        .parse_env();
    #[cfg(not(target_arch = "wasm32"))]
    {
        use hexga_io::{Path, PathDiagnostics};
        config.file_path(Path::log_path())
    }
    #[cfg(target_arch = "wasm32")]
    {
        config.filter_level(LogLevel::Info)
    }
}
