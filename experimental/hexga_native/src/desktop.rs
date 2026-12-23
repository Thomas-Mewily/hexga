//! Windows, macOS, Linux...: the apps of the platform open the files and the links, and the files are on the disk.
use super::*;
use hexga_io::FsGlobal;
//use std::process::Command;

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

pub(crate) fn download(name: &Path) -> IoResult<PathBuf> {
    let dir = download_dir().ok_or_else(|| IoError::new(IoErrorKind::NotFound, "No download folder"))?;
    FsGlobal.free_path_incremented_at(dir.join(name))
}

pub(crate) fn write(path: &Path, bytes: Cow<'static, [u8]>) -> IoResult {
    FsGlobal.write_bytes_at(path, bytes)
}

/// The path of a picked file: on the disk.
#[cfg(feature = "dialog")]
pub(crate) async fn picked(file: rfd::FileHandle) -> Option<PathBuf> {
    Some(file.path().to_path_buf())
}
