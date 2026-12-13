//! The cursors of Windows, read from their files: to show them at another size than the system does.
use super::*;
use winit::window::CursorIcon as SystemIcon;

/// The images of a cursor of the system, at one size.
pub(super) struct SystemCursor {
    /// The width the file gives for them: an image can have a margin around it.
    pub(super) size: usize,
    /// With the time each one is shown: many for an animated cursor.
    pub(super) frames: Vec<(Arc<CursorImage>, Duration)>,
}

impl SystemCursor {
    /// The image shown at this time: the animation repeats.
    pub(super) fn frame_at(&self, time: Duration) -> Option<Arc<CursorImage>> {
        let total: float = self.frames.iter().map(|(_, duration)| duration.secs()).sum();
        let mut time = if total > 0. { time.secs() % total } else { 0. };
        for (image, duration) in &self.frames {
            if time < duration.secs() {
                return Some(image.clone());
            }
            time -= duration.secs();
        }
        self.frames.last().map(|(image, _)| image.clone())
    }
}

/// The cursor that the system shows for this icon, with the images of `size` pixels, or the closest ones it has. `None`
/// when it can't be read (only the ones of Windows can).
pub(super) fn load(icon: SystemIcon, size: usize) -> Option<SystemCursor> {
    let file = read(icon)?;
    let (size, frames) = if file.starts_with(b"RIFF") {
        cursor_image::decode_ani(&file, size)?
    } else {
        let (image, size) = cursor_image::decode(&file, size)?;
        (size, vec![(Arc::new(image), Duration::from_secs(1.))])
    };
    Some(SystemCursor { size, frames })
}

/// The file of the cursor scheme of the user.
#[cfg(windows)]
fn read(icon: SystemIcon) -> Option<Vec<u8>> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    use SystemIcon as I;
    // The name in the registry, like `winit` chooses the cursor, and the file of Windows when the registry has none.
    let (name, default) = match icon {
        I::Pointer => ("Hand", "aero_link.cur"),
        I::Crosshair => ("Crosshair", "cross_r.cur"),
        I::Text | I::VerticalText => ("IBeam", "beam_r.cur"),
        I::NotAllowed | I::NoDrop => ("No", "aero_unavail.cur"),
        I::Grab | I::Grabbing | I::Move | I::AllScroll => ("SizeAll", "aero_move.cur"),
        I::EResize | I::WResize | I::EwResize | I::ColResize => ("SizeWE", "aero_ew.cur"),
        I::NResize | I::SResize | I::NsResize | I::RowResize => ("SizeNS", "aero_ns.cur"),
        I::NeResize | I::SwResize | I::NeswResize => ("SizeNESW", "aero_nesw.cur"),
        I::NwResize | I::SeResize | I::NwseResize => ("SizeNWSE", "aero_nwse.cur"),
        I::Wait => ("Wait", "aero_busy.ani"),
        I::Progress => ("AppStarting", "aero_working.ani"),
        I::Help => ("Help", "aero_helpsel.cur"),
        _ => ("Arrow", "aero_arrow.cur"),
    };
    let chosen: Option<String> = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Control Panel\Cursors").ok().and_then(|cursors| cursors.get_value(name).ok());
    let path = match chosen.filter(|path| !path.is_empty()) {
        Some(path) => expand(&path),
        None => expand(&format!(r"%SystemRoot%\Cursors\{default}")),
    };
    std::fs::read(path).ok()
}

#[cfg(not(windows))]
fn read(_icon: SystemIcon) -> Option<Vec<u8>> {
    None
}

/// Replaces the variables, written between two `%` (ex: `%SystemRoot%`).
#[cfg(windows)]
fn expand(path: &str) -> String {
    path.split('%').enumerate().map(|(i, part)| if i % 2 == 1 { std::env::var(part).unwrap_or_default() } else { part.to_owned() }).collect()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn the_cursors_of_windows_are_read_at_the_closest_size() {
        for (wanted, size) in [(32, 32), (40, 48), (64, 64), (1000, 128), (1, 32)] {
            assert_eq!(load(SystemIcon::Default, wanted).unwrap().size, size, "{wanted}");
        }
        let arrow = load(SystemIcon::Default, 64).unwrap();
        assert_eq!(arrow.frames.len(), 1);
        assert_eq!(arrow.frames[0].0.image.width(), 64);

        let wait = load(SystemIcon::Wait, 48).unwrap();
        assert!(wait.frames.len() > 1);
        let first = wait.frame_at(Duration::default()).unwrap();
        assert!(!Arc::ptr_eq(&first, &wait.frame_at(wait.frames[0].1).unwrap()));
        let total = wait.frames.iter().map(|(_, duration)| duration.secs()).sum::<float>();
        assert!(Arc::ptr_eq(&first, &wait.frame_at(Duration::from_secs(total * 2. + 0.001)).unwrap()));
    }
}
