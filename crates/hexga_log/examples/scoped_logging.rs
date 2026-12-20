//! Run with `cargo run -p hexga_log --example scoped_logging`.

use hexga_log::{LogConfig, Log, LogLevel, LoggableExt, LoggableLazyExt, ScopeWith, SetEnableExt, info};

fn main() -> Result<(), hexga_log::InitError>
{
    LogConfig::default().filter_level(LogLevel::Info).try_init()?;

    info!("Ready");
    Log.info("some info");

    Log.disable();
    Log.lazy_info(|| "info but lazy, never called in this case");
    Log.enable();

    // Todo Log.lazy_scope
    Log.scope_fn_with("request 42", |_| {
        info!("Accepted");
        Log.scope_fn_with("database", |_| {
            info!("Saved");
        });
        info!("Completed");
    });
    info!("Idle");

    Ok(())
}
