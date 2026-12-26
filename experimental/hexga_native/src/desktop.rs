//! Windows, macOS, Linux, Android...: the apps of the platform open the files and the links, and the files are on the disk.
use super::*;
use copypasta::{ClipboardContext, ClipboardProvider};
use hexga_io::FsGlobal;
use std::cell::RefCell;
#[cfg(any(windows, target_os = "macos"))]
use std::process::Command;

thread_local! {
    /// The clipboard, opened the first time it is used. Kept: on Linux, the text copied is lost when it is closed.
    static CLIPBOARD: RefCell<Option<ClipboardContext>> = const { RefCell::new(None) };
}

fn with_clipboard<T>(f: impl FnOnce(&mut ClipboardContext) -> Result<T, Box<dyn std::error::Error + Send + Sync>>) -> IoResult<T> {
    let error = |error: Box<dyn std::error::Error + Send + Sync>| IoError::other(format!("Clipboard: {error}"));
    CLIPBOARD.with_borrow_mut(|clipboard| {
        if clipboard.is_none() {
            *clipboard = Some(ClipboardContext::new().map_err(error)?);
        }
        let clipboard = clipboard.as_mut().expect("opened just before");
        f(clipboard).map_err(error)
    })
}

pub(crate) fn get_clipboard() -> Option<String> {
    with_clipboard(|clipboard| clipboard.get_contents()).ok()
}

pub(crate) fn set_clipboard(text: String) -> IoResult {
    with_clipboard(|clipboard| clipboard.set_contents(text))
}

/// The path on the disk: an absolute one as it is, a relative one as [`Fs`] reads it.
fn on_disk(path: &Path) -> IoResult<PathBuf> {
    match path.is_absolute() {
        true => Ok(path.to_path_buf()),
        false => Fs.canonicalize(path),
    }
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

/// The path of a picked file: on the disk.
#[cfg(all(feature = "dialog", not(target_os = "android")))]
pub(crate) async fn picked(file: rfd::FileHandle) -> Option<PathBuf> {
    Some(file.path().to_path_buf())
}
