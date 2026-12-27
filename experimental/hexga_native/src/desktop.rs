//! Windows, macOS, Linux, Android...: the apps of the platform open the files and the links, and the files are on the disk.
use hexga_math::prelude::*;
use super::*;
#[cfg(not(target_os = "android"))]
pub(crate) use clipboard::*;
#[cfg(target_os = "android")]
pub(crate) use no_clipboard::*;
use hexga_io::FsGlobal;
#[cfg(any(windows, target_os = "macos"))]
use std::process::Command;

#[cfg(not(target_os = "android"))]
pub(crate) mod clipboard {
    use super::*;
    use arboard::{Clipboard, ImageData};
    use hexga_spatial::prelude::*;
    use std::cell::RefCell;

    thread_local! {
        /// The clipboard, opened the first time it is used. Kept: on Linux, what is copied is lost when it is closed.
        static CLIPBOARD: RefCell<Option<Clipboard>> = const { RefCell::new(None) };
    }

    fn with_clipboard<T>(f: impl FnOnce(&mut Clipboard) -> Result<T, arboard::Error>) -> IoResult<T> {
        let error = |error: arboard::Error| IoError::other(format!("Clipboard: {error}"));
        CLIPBOARD.with_borrow_mut(|clipboard| {
            if clipboard.is_none() {
                *clipboard = Some(Clipboard::new().map_err(error)?);
            }
            let clipboard = clipboard.as_mut().expect("opened just before");
            f(clipboard).map_err(error)
        })
    }

    pub(crate) fn get_clipboard() -> Option<String> {
        with_clipboard(|clipboard| clipboard.get_text()).ok()
    }

    pub(crate) fn set_clipboard(text: String) -> IoResult {
        with_clipboard(|clipboard| clipboard.set_text(text))
    }

    pub(crate) fn get_clipboard_image() -> Option<Image> {
        let image = with_clipboard(|clipboard| clipboard.get_image()).ok()?;
        // Its top row first, like the pixels of an [`Image`].
        let pixels: Vec<ColorU8> = image.bytes.chunks_exact(4).map(|pixel| ColorU8::rgba(pixel[0], pixel[1], pixel[2], pixel[3])).collect();
        Image::from_vec(vec2i(image.width as _, image.height as _), pixels)
    }

    pub(crate) fn set_clipboard_image(image: &Image) -> IoResult {
        let size = image.size();
        let bytes: Vec<u8> = image.pixels().iter().flat_map(|pixel| [pixel.r, pixel.g, pixel.b, pixel.a]).collect();
        with_clipboard(|clipboard| clipboard.set_image(ImageData { width: size.x as _, height: size.y as _, bytes: bytes.into() }))
    }
}

/// Android has no clipboard for an app without Java.
#[cfg(target_os = "android")]
pub(crate) mod no_clipboard {
    use super::*;

    fn unsupported() -> IoResult {
        Err(IoError::new(IoErrorKind::Unsupported, "No clipboard on Android"))
    }
    pub(crate) fn get_clipboard() -> Option<String> {
        None
    }
    pub(crate) fn set_clipboard(_text: String) -> IoResult {
        unsupported()
    }
    pub(crate) fn get_clipboard_image() -> Option<Image> {
        None
    }
    pub(crate) fn set_clipboard_image(_image: &Image) -> IoResult {
        unsupported()
    }
}

/// The path on the disk: an absolute one as it is, a relative one as [`Fs`] reads it. With the separators of the platform: the file
/// explorer of Windows only knows `\` (with a `/`, it opens another folder), and [`Fs`] gives `/`.
fn on_disk(path: &Path) -> IoResult<PathBuf> {
    let path = match path.is_absolute() {
        true => path.to_path_buf(),
        false => Fs.canonicalize(path)?,
    };
    Ok(path.components().collect())
}

pub(crate) fn open(path: &Path) -> IoResult {
    open::that_detached(on_disk(path)?)
}

pub(crate) fn open_url(url: &str) -> IoResult {
    open::that_detached(url)
}

pub(crate) fn reveal(path: &Path) -> IoResult {
    let path = on_disk(path)?;
    if !path.exists() {
        return Err(IoError::new_with_path(IoErrorKind::NotFound, "Nothing to show", &path));
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Explorer reads its arguments itself: `/select,"path"` as it is.
        wait_in_background(Command::new("explorer").raw_arg(format!("/select,\"{}\"", path.display())).spawn()?);
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        wait_in_background(Command::new("open").arg("-R").arg(&path).spawn()?);
        Ok(())
    }
    // No standard way to select it: its directory.
    #[cfg(not(any(windows, target_os = "macos")))]
    open::that_detached(path.parent().unwrap_or(&path))
}

/// Without blocking the app: the process ends by itself, and is waited for so it doesn't stay as a zombie.
#[cfg(any(windows, target_os = "macos"))]
fn wait_in_background(mut child: std::process::Child) {
    std::thread::spawn(move || child.wait());
}

pub(crate) fn download_dir() -> Option<PathBuf> {
    dirs::download_dir()
}

pub(crate) fn locale() -> Option<String> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
        }
        // LOCALE_NAME_MAX_LENGTH, with the 0 at the end.
        let mut name = [0u16; 85];
        // SAFETY: the buffer has the length given, the name is written in it.
        let len = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32) };
        // Without its 0.
        if len > 1 {
            return Some(String::from_utf16_lossy(&name[..len as usize - 1]));
        }
    }
    // The apps opened from the Finder have no `LANG`: the settings of the system, like `fr_FR`.
    #[cfg(target_os = "macos")]
    if let Ok(output) = Command::new("defaults").args(["read", "-g", "AppleLocale"]).output() {
        let locale = String::from_utf8_lossy(&output.stdout).trim().replace('_', "-");
        if output.status.success() && !locale.is_empty() {
            return Some(locale);
        }
    }
    // The language chosen in the settings, else the one of the phone when it was new.
    #[cfg(target_os = "android")]
    for property in ["persist.sys.locale", "ro.product.locale"] {
        if let Ok(output) = std::process::Command::new("getprop").arg(property).output() {
            let locale = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if output.status.success() && !locale.is_empty() {
                return Some(locale);
            }
        }
    }
    // POSIX: `fr_FR.UTF-8` becomes `fr-FR`. `C` and `POSIX` say nothing.
    let value = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().filter_map(|name| std::env::var(name).ok()).find(|value| !value.is_empty())?;
    let tag = value.split(['.', '@']).next().unwrap_or_default().replace('_', "-");
    (!tag.is_empty() && tag != "C" && tag != "POSIX").then_some(tag)
}

pub(crate) fn download(name: &Path) -> IoResult<PathBuf> {
    let dir = download_dir().ok_or_else(|| IoError::new(IoErrorKind::NotFound, "No download folder"))?;
    FsGlobal.free_path_incremented_at(dir.join(name))
}

pub(crate) fn write(path: &Path, bytes: Cow<'static, [u8]>) -> IoResult {
    FsGlobal.write_bytes_at(path, bytes)
}

#[cfg(test)]
mod tests {
    use hexga_spatial::prelude::*;
    use super::*;

    #[test]
    #[cfg(windows)]
    fn a_path_on_the_disk_has_the_separators_of_windows() {
        assert_eq!(on_disk(Path::new("D:/a/b.png")).unwrap().to_str(), Some(r"D:\a\b.png"));
        let relative = on_disk(Path::new("Cargo.toml")).unwrap();
        let relative = relative.to_str().unwrap();
        assert!(relative.ends_with(r"\Cargo.toml") && relative.find('/').is_none(), "{relative}");
    }

    /// Replaces the clipboard of the user: only when asked, `cargo test -p hexga_native -- --ignored`.
    #[test]
    #[ignore]
    #[cfg(not(target_os = "android"))]
    fn an_image_goes_through_the_clipboard() {
        let image = Image::from_fn(vec2i(3, 2), |pos| ColorU8::rgba(pos.x as u8 * 50, pos.y as u8 * 90, 7, 255));
        set_clipboard_image(&image).unwrap();
        assert_eq!(get_clipboard_image().unwrap().pixels(), image.pixels());
        assert_eq!(get_clipboard(), None);
    }
}

/// The path of a picked file: on the disk.
#[cfg(all(feature = "dialog", not(target_os = "android")))]
pub(crate) async fn picked(file: rfd::FileHandle) -> Option<PathBuf> {
    Some(file.path().to_path_buf())
}
