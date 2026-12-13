//! The size of the cursors wished by the user of the system.
use super::*;

/// 1 is the normal size. `None`: the system doesn't tell it.
pub(super) fn system_cursor_scale() -> Option<float> {
    read().filter(|scale| scale.is_finite() && *scale > 0.)
}

/// The accessibility setting "Mouse pointer size": 32 is the normal one.
#[cfg(windows)]
fn read() -> Option<float> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let cursors = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Control Panel\Cursors").ok()?;
    let size: u32 = cursors.get_value("CursorBaseSize").ok()?;
    Some(size as float / 32.)
}

/// The accessibility setting "Pointer size": 1 is the normal one, and is not written.
#[cfg(target_os = "macos")]
fn read() -> Option<float> {
    output("defaults", &["read", "com.apple.universalaccess", "mouseDriverCursorSize"])?.parse().ok()
}

/// The size in pixels of the X cursor theme, or of GNOME: 24 is the normal one.
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
fn read() -> Option<float> {
    let size = std::env::var("XCURSOR_SIZE").ok().or_else(|| output("gsettings", &["get", "org.gnome.desktop.interface", "cursor-size"]))?;
    Some(size.trim().parse::<float>().ok()? / 24.)
}

/// The web, Android, iOS...
#[cfg(not(any(windows, all(unix, not(any(target_os = "ios", target_os = "android"))))))]
fn read() -> Option<float> {
    None
}

/// What this command prints, if it succeeds.
#[cfg(all(unix, not(any(target_os = "ios", target_os = "android"))))]
fn output(command: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(command).args(args).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    output.status.success().then(|| text.trim().to_owned())
}
