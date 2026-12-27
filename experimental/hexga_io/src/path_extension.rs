use std::ffi::{OsStr, OsString};
use std::path::Component;
use std::sync::OnceLock;

use super::*;

/// The common paths of the program, on the disk ([`FsGlobal`]), absolute.
///
/// Implemented for [`PathBuf`] (`PathBuf::exe_dir()`), and for what can be built at those paths
/// (ex: a sandbox: `FsSandboxed::data_dir()`).
pub trait PathCommon: Sized {
    /// The exe file of the program (see [`std::env::current_exe`]).
    fn exe() -> IoResult<Self>;

    /// The folder of the exe (see [`Self::exe`]).
    fn exe_dir() -> IoResult<Self>;

    /// The `data` folder next to the exe: the files shipped with the app.
    fn data_dir() -> IoResult<Self>;

    /// The current directory of the process (see [`std::env::current_dir`]).
    fn current() -> Self;
}

impl PathCommon for PathBuf {
    fn exe() -> IoResult<Self> {
        std::env::current_exe()
    }

    fn exe_dir() -> IoResult<Self> {
        let mut path = Self::exe()?;
        if !path.pop() {
            return Err(IoError::new(IoErrorKind::NotFound, "the exe is not inside a folder"));
        }
        Ok(path)
    }

    fn data_dir() -> IoResult<Self> {
        Ok(Self::exe_dir()?.join("data"))
    }

    /// Empty if it can't be found: the relative paths are then relative to the current directory, wherever it is.
    fn current() -> Self {
        std::env::current_dir().unwrap_or_default()
    }
}

/// Where the diagnostics of the app are written (its logs, the exports of its profiler and of its allocations), in the
/// current directory: a directory for each run of the app, named after its launch, with a directory for each kind of
/// diagnostic inside.
///
/// ```text
/// diagnostics/
///     2026-12-12_14-03-22/    the run (see `run_dir`)
///         logs/app.log
///         profiler/           the first export of each kind
///         alloc/
///         file_system/
///         texture_packer/
///         screenshots/        the screenshots of the run, named after when they were taken
///         profiler_1/         the next export of the same run
/// ```
///
/// Every export of a run goes in its directory, however long the exports take: they don't get another name when the
/// clock goes past a second.
///
/// Implemented for [`Path`]: `Path::log_path()`.
pub trait PathDiagnostics {
    /// `diagnostics`: contains all the diagnostics, of every run.
    fn diagnostics_dir() -> &'static Path;

    /// The diagnostics of this run: `diagnostics/<launch>` (see [`FileSystemFreePath::free_path_launch_time_at`]).
    ///
    /// The same during the whole run: computed the first time, with an increment if it already exists (ex: another app
    /// launched in the same second).
    fn run_dir() -> &'static Path;

    /// `diagnostics/<launch>/logs`
    fn log_dir() -> &'static Path;

    /// The file of the logs of this run: `diagnostics/<launch>/logs/app.log`.
    fn log_path() -> &'static Path;

    /// `diagnostics/<launch>/profiler`: the exports of the timeline of the profiler.
    fn profiler_dir() -> &'static Path;

    /// `diagnostics/<launch>/alloc`: the exports of the allocations.
    fn alloc_dir() -> &'static Path;

    /// `diagnostics/<launch>/file_system`: the exports of what the file system has.
    fn file_system_dir() -> &'static Path;

    /// `diagnostics/<launch>/texture_packer`: the exports of the textures on the gpu, and how they are packed.
    fn texture_packer_dir() -> &'static Path;

    /// `diagnostics/<launch>/screenshots`: the screenshots taken while the app runs (`F12` in `hexga_engine`).
    fn screenshot_dir() -> &'static Path;
}

/// A directory of [`PathDiagnostics::run_dir`], computed once.
macro_rules! run_subdir {
    ($name:literal) => {{
        static PATH: OnceLock<PathBuf> = OnceLock::new();
        PATH.get_or_init(|| Self::run_dir().join($name))
    }};
}

impl PathDiagnostics for Path {
    fn diagnostics_dir() -> &'static Path {
        Path::new("diagnostics")
    }

    fn run_dir() -> &'static Path {
        static PATH: OnceLock<PathBuf> = OnceLock::new();
        PATH.get_or_init(|| {
            let launch = TimeOf::<f64>::launch_since_unix_epoch().to_utc_path_name();
            Fs.free_path_launch_time_at(Self::diagnostics_dir(), "").unwrap_or_else(|_| Self::diagnostics_dir().join(launch))
        })
    }

    fn log_dir() -> &'static Path {
        run_subdir!("logs")
    }

    fn log_path() -> &'static Path {
        run_subdir!("logs/app.log")
    }

    fn profiler_dir() -> &'static Path {
        run_subdir!("profiler")
    }

    fn alloc_dir() -> &'static Path {
        run_subdir!("alloc")
    }

    fn file_system_dir() -> &'static Path {
        run_subdir!("file_system")
    }

    fn texture_packer_dir() -> &'static Path {
        run_subdir!("texture_packer")
    }

    fn screenshot_dir() -> &'static Path {
        run_subdir!("screenshots")
    }
}

/// Where the configuration of the user is kept, relative to the app (to its current directory): what the user chose, kept
/// between the runs, unlike the [`PathDiagnostics`].
///
/// ```text
/// config/
///     shortcut.ron      the keys of the shortcuts (`AppShortcut` of `hexga_event_loop`), remapped in the debug menu of `hexga_engine`
///     default_ui.ron    which design of the ui is used when the app starts, chosen in the same menu
///     ui/               the designs of the ui made in the same menu
/// ```
///
/// Implemented for [`Path`]: `Path::config_dir()`.
pub trait PathConfig {
    /// `config`: the configuration of the user.
    fn config_dir() -> &'static Path;
    /// `config/shortcut.ron`: the keys of the shortcuts.
    fn shortcut_path() -> &'static Path;
    /// `config/ui`: the designs of the ui made in the debug menu, a file for each one.
    fn ui_design_dir() -> &'static Path;
    /// `config/default_ui.ron`: which design of the ui is used when the app starts.
    fn default_ui_design_path() -> &'static Path;
}
impl PathConfig for Path {
    fn config_dir() -> &'static Path {
        Path::new("config")
    }
    fn shortcut_path() -> &'static Path {
        Path::new("config/shortcut.ron")
    }
    fn ui_design_dir() -> &'static Path {
        Path::new("config/ui")
    }
    fn default_ui_design_path() -> &'static Path {
        Path::new("config/default_ui.ron")
    }
}

/// The path can't be normalized lexically: a `..` would go above its root (see [`NormalizeLexically`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NormalizeError;

impl std::fmt::Display for NormalizeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("parent reference `..` points outside of base directory")
    }
}
impl std::error::Error for NormalizeError {}

impl From<NormalizeError> for IoError {
    fn from(error: NormalizeError) -> Self {
        IoError::new(IoErrorKind::InvalidInput, error)
    }
}

/// Normalize a path without accessing the file system (like the unstable [`Path::normalize_lexically`] of std).
pub trait NormalizeLexically {
    /// Remove the `.` and resolve the `..` lexically: it doesn't need the file to exist, and doesn't follow the symbolic links
    /// (`a/link/..` is `a`, even if the link point elsewhere).
    ///
    /// The path stays relative if it is relative. Fail if a `..` would go above the root
    /// (or above the start of a relative path: `../a` and `a/../..` fail).
    fn normalize_lexically(&self) -> Result<PathBuf, NormalizeError>;
}

impl NormalizeLexically for Path {
    fn normalize_lexically(&self) -> Result<PathBuf, NormalizeError> {
        let mut lexical = PathBuf::new();
        let mut iter = self.components().peekable();

        // Find the root, if any, and add it to the lexical path.
        // The Windows path `C:\` is a single root, even if `components` split it in two: (Prefix, RootDir).
        let root = match iter.peek() {
            Some(Component::ParentDir) => return Err(NormalizeError),
            Some(p @ Component::RootDir) | Some(p @ Component::CurDir) => {
                lexical.push(p);
                iter.next();
                lexical.as_os_str().len()
            }
            Some(Component::Prefix(prefix)) => {
                lexical.push(prefix.as_os_str());
                iter.next();
                if let Some(p @ Component::RootDir) = iter.peek() {
                    lexical.push(p);
                    iter.next();
                }
                lexical.as_os_str().len()
            }
            None => return Ok(PathBuf::new()),
            Some(Component::Normal(_)) => 0,
        };

        for component in iter {
            match component {
                // Only the first component can be a root or a prefix
                Component::RootDir | Component::Prefix(_) => return Err(NormalizeError),
                Component::CurDir => continue,
                Component::ParentDir => {
                    // Can't go above the root
                    if lexical.as_os_str().len() == root {
                        return Err(NormalizeError);
                    }
                    lexical.pop();
                }
                Component::Normal(path) => lexical.push(path),
            }
        }
        Ok(lexical)
    }
}

/// Convert a path to a portable path (see [`GetPath`]), without accessing the file system.
pub trait ToPortablePath {
    /// Lexically canonicalized (`.` and `..` are resolved), always `/` separated, and without the extension.
    fn to_portable_path(&self) -> PathBuf;
}
impl<P> ToPortablePath for P
where
    P: AsRef<Path> + ?Sized,
{
    fn to_portable_path(&self) -> PathBuf {
        let mut portable = OsString::new();
        let mut rooted = false;
        let mut parts: Vec<&OsStr> = Vec::new();

        for component in self.as_ref().components() {
            match component {
                Component::Prefix(prefix) => portable.push(prefix.as_os_str()),
                Component::RootDir => rooted = true,
                Component::CurDir => {}
                Component::ParentDir => match parts.last() {
                    Some(last) if *last != OsStr::new("..") => {
                        parts.pop();
                    }
                    // Can't go above the root
                    _ if rooted => {}
                    _ => parts.push(OsStr::new("..")),
                },
                Component::Normal(part) => parts.push(part),
            }
        }

        if rooted {
            portable.push("/");
        }
        for (idx, part) in parts.iter().enumerate() {
            if idx != 0 {
                portable.push("/");
            }
            portable.push(part);
        }

        let mut portable = PathBuf::from(portable);
        portable.set_extension("");
        portable
    }
}

/// The path of a value in its file system (ex: relative to the home of a [`FsSandboxed`]).
///
/// It is portable: the same on all platforms, so it can be shared / serialized.
/// Always `/` separated, canonicalized, and without the extension.
pub trait GetPath {
    fn get_path(&self) -> Option<PathBuf>;
}

impl GetPath for Path {
    fn get_path(&self) -> Option<PathBuf> {
        Some(self.to_portable_path())
    }
}
impl GetPath for Option<&Path> {
    fn get_path(&self) -> Option<PathBuf> {
        self.map(|p| p.get_path()).flatten()
    }
}
impl<E> GetPath for Result<&Path, E> {
    fn get_path(&self) -> Option<PathBuf> {
        match self {
            Ok(p) => p.get_path(),
            Err(_) => None,
        }
    }
}

impl GetPath for PathBuf {
    fn get_path(&self) -> Option<PathBuf> {
        Some(self.to_portable_path())
    }
}
impl GetPath for Option<&PathBuf> {
    fn get_path(&self) -> Option<PathBuf> {
        self.map(|p| p.get_path()).flatten()
    }
}
impl<E> GetPath for Result<&PathBuf, E> {
    fn get_path(&self) -> Option<PathBuf> {
        match self {
            Ok(p) => p.get_path(),
            Err(_) => None,
        }
    }
}

impl GetPath for &str {
    fn get_path(&self) -> Option<PathBuf> {
        Some(self.to_portable_path())
    }
}
impl GetPath for Option<&str> {
    fn get_path(&self) -> Option<PathBuf> {
        self.map(|p| p.to_portable_path())
    }
}
impl<E> GetPath for Result<&str, E> {
    fn get_path(&self) -> Option<PathBuf> {
        match self {
            Ok(p) => Some(p.to_portable_path()),
            Err(_) => None,
        }
    }
}

/*
impl<P> GetPath for P where P: AsRef<Path>
{
    fn get_path(&self) -> Option<&Path> {
        Some(self.as_ref())
    }
}
*/

/// See [`GetPath`]: a path in the file system of the value. The path can be given with or without its extension.
pub trait SetPath {
    /// Change the path without moving the old file.
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult;

    /// Change the path and move the old file.
    /// Do not change the file path if the renaming failed.
    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult;
}
impl SetPath for PathBuf {
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        if let Some(new_path) = path {
            *self = new_path.as_ref().to_owned();
        }
        Ok(())
    }

    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.set_path(Some(to))
    }
}
impl SetPath for String {
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        if let Some(new_path) = path {
            *self = new_path
                .as_ref()
                .to_str()
                .map(|s| s.to_string())
                .ok_or_else(|| IoError::new(IoErrorKind::InvalidFilename, "Path contains invalid UTF-8"))?;
        }
        Ok(())
    }
    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.set_path(Some(to))
    }
}

/// The [media type](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types/Common_types) of a file, from its
/// extension (case ignored): `image/png`, `text/plain`... `application/octet-stream` when it isn't known.
///
/// Implemented for [`Path`]: `Path::new("ferris.png").mime_type()`.
pub trait PathMimeType {
    fn mime_type(&self) -> &'static str;
}
impl PathMimeType for Path {
    fn mime_type(&self) -> &'static str {
        let Some(extension) = self.extension().and_then(OsStr::to_str) else {
            return "application/octet-stream";
        };
        match extension.to_ascii_lowercase().as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "bmp" => "image/bmp",
            "ico" => "image/x-icon",
            "svg" => "image/svg+xml",
            "txt" | "ron" | "toml" | "md" | "rs" | "csv" | "log" => "text/plain",
            "json" => "application/json",
            "html" | "htm" => "text/html",
            "css" => "text/css",
            "js" => "text/javascript",
            "wasm" => "application/wasm",
            "pdf" => "application/pdf",
            "zip" => "application/zip",
            "ttf" => "font/ttf",
            "otf" => "font/otf",
            "wav" => "audio/wav",
            "mp3" => "audio/mpeg",
            "ogg" => "audio/ogg",
            "mp4" => "video/mp4",
            _ => "application/octet-stream",
        }
    }
}

/*
pub trait PathExtension
{
    //fn extension_or_empty(&self) -> &str;
    fn exists<F>(&self, fs: &mut F) -> bool where F: FsRead;
}
impl PathExtension for Path
{
    fn exists<F>(&self, fs: &mut F) -> bool where F: FsRead { fs.exist(self) }

    /*
    fn extension_or_empty(&self) -> &str
    {
        match self.extension()
        {
            Some(ex) => match ex.to_str()
            {
                Some(e) => e,
                None => "",
            },
            None => "",
        }
    }*/
}
*/

/*
pub trait FsPath : AsRef<Path> //+ Into<PathBuf> {}
impl<P> FsPath for P where P: AsRef<Path> //+ Into<PathBuf> {}
*/

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mime_type_comes_from_the_extension() {
        assert_eq!(Path::new("assets/ferris.PNG").mime_type(), "image/png");
        assert_eq!(Path::new("notes.md").mime_type(), "text/plain");
        assert_eq!(Path::new("no_extension").mime_type(), "application/octet-stream");
        assert_eq!(Path::new("archive.unknown").mime_type(), "application/octet-stream");
    }

    #[test]
    fn the_log_path_stays_the_same() {
        let log = Path::log_path();
        assert_eq!(log, Path::log_path());
        assert!(log.starts_with(Path::log_dir()) && log.extension().unwrap() == "log");
    }

    #[test]
    fn every_diagnostic_of_a_run_is_in_its_directory() {
        let run = Path::run_dir();
        assert_eq!(run, Path::run_dir());
        assert_eq!(run.parent(), Some(Path::diagnostics_dir()));
        for dir in [Path::log_dir(), Path::profiler_dir(), Path::alloc_dir(), Path::file_system_dir(), Path::texture_packer_dir()] {
            assert_eq!(dir.parent(), Some(run), "{}", dir.display());
        }
    }
}
