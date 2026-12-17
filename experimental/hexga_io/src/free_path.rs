use super::*;
use std::ffi::OsStr;

/// Paths where nothing exist yet, to write a new file without replacing an older one (ex: a log, an export, a screenshot).
///
/// Implemented for every file system that can be read. The paths are not resolved (like the `_at` functions).
/// Something can still be created there before it is used (ex: by another thread).
pub trait FileSystemFreePath: FileSystemRead {
    /// The path itself if nothing exists there, else the first free one with an increment before the extension:
    /// `name.ext`, then `name_1.ext`, `name_2.ext`...
    #[must_use]
    fn free_path_incremented_at<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        let path = path.as_ref();
        if !self.exist_at(path) {
            return Ok(path.to_path_buf());
        }
        let stem = path.file_stem().ok_or_else(|| IoError::new_with_path(IoErrorKind::InvalidInput, "No file name", path))?;
        (1u32..)
            .map(|increment| {
                let mut name = stem.to_os_string();
                name.push(format!("_{increment}"));
                if let Some(extension) = path.extension() {
                    name.push(".");
                    name.push(extension);
                }
                path.with_file_name(name)
            })
            .find(|free| !self.exist_at(free))
            .ok_or_else(|| IoError::new_with_path(IoErrorKind::AlreadyExists, "No free path", path))
    }

    /// In `directory`, named after the launch of the app (in UTC, see [`SinceUnixEpoch::launch_since_unix_epoch`]), with an increment if it exists
    /// (see [`Self::free_path_incremented_at`]). An empty `extension` gives no extension (ex: for a directory).
    ///
    /// Ex: `free_path_launch_time_at("logs", "log")` is `logs/2026-12-12_14-03-22.log`, then `logs/2026-12-12_14-03-22_1.log`...
    #[must_use]
    fn free_path_launch_time_at<P: AsRef<Path>, E: AsRef<OsStr>>(&self, directory: P, extension: E) -> IoResult<PathBuf> {
        self.free_path_incremented_at(directory.as_ref().join(TimeOf::<f64>::launch_since_unix_epoch().to_utc_path_name()).with_extension(extension))
    }

    /// In `directory`, named after now (in UTC, see [`SinceUnixEpoch::now_since_unix_epoch`]), with an increment if it exists
    /// (see [`Self::free_path_incremented_at`]). An empty `extension` gives no extension (ex: for a directory).
    ///
    /// Ex: `free_path_now_at("screenshots", "png")` is `screenshots/2026-12-12_14-03-22.png`.
    #[must_use]
    fn free_path_now_at<P: AsRef<Path>, E: AsRef<OsStr>>(&self, directory: P, extension: E) -> IoResult<PathBuf> {
        self.free_path_incremented_at(directory.as_ref().join(TimeOf::<f64>::now_since_unix_epoch().to_utc_path_name()).with_extension(extension))
    }

    /// In `directory`, with a quick random name (16 hexadecimal digits), tried again until nothing exists there.
    /// An empty `extension` gives no extension (ex: for a directory).
    ///
    /// Ex: `free_path_random_at("cache", "bin")` is `cache/3f9a0c21d4e8b765.bin`.
    #[must_use]
    fn free_path_random_at<P: AsRef<Path>, E: AsRef<OsStr>>(&self, directory: P, extension: E) -> IoResult<PathBuf> {
        let directory = directory.as_ref();
        let extension = extension.as_ref();
        (0..64)
            .map(|_| directory.join(format!("{:016x}", random_u64())).with_extension(extension))
            .find(|free| !self.exist_at(free))
            .ok_or_else(|| IoError::new_with_path(IoErrorKind::AlreadyExists, "No free path", directory))
    }
}
impl<T> FileSystemFreePath for T where T: FileSystemRead + ?Sized {}

/// A quick random number, different at each call (not for cryptography): a random name for a temporary file.
///
/// The random keys of [`RandomState`](std::hash::RandomState) (seeded by the platform), and a counter.
pub(crate) fn random_u64() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut hasher = std::hash::RandomState::new().build_hasher();
    hasher.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    hasher.finish()
}
