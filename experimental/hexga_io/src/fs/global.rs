use super::*;

/// The global file system of the platform (the disk), without sandbox: it has access to the whole file system.
/// Its paths are the platform paths (relative to the current directory of the process, or absolute).
///
/// Most of the time, use [`Fs`] instead: the swappable file system used by default, that can be sandboxed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FsGlobal;

impl CloneHandle for FsGlobal {}

impl FileSystemDynRead for FsGlobal {
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile> {
        Ok(Box::new(std::fs::File::open(path)?))
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        path.try_exists()
    }

    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        let bytes = std::fs::read(path)?;
        Ok(Cow::Owned(bytes))
    }

    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
        let entries = std::fs::read_dir(path)?;
        Ok(Box::new(entries.map(|entry| entry.map(|entry| entry.path()))))
    }


    /// The type of a symbolic link is [`FileKind::Symlink`], but its size and times are the ones of its target (if it exist).
    fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata> {
        let link = std::fs::symlink_metadata(path)?;
        let file_type = link.file_type();
        let file_type = match () {
            _ if file_type.is_dir() => Some(FileKind::Dir),
            _ if file_type.is_file() => Some(FileKind::File),
            _ if file_type.is_symlink() => Some(FileKind::Symlink),
            _ => None,
        };
        let meta = match link.is_symlink() {
            true => std::fs::metadata(path).unwrap_or(link),
            false => link,
        };
        Ok(IoMetadata::new(file_type, meta.len())
            .with_created(meta.created().ok().map(SystemTime::from))
            .with_modified(meta.modified().ok().map(SystemTime::from))
            .with_accessed(meta.accessed().ok().map(SystemTime::from)))
    }

    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        path.read_link()
    }

    /// See [`std::env::temp_dir`]. `None` on the web: there is no disk.
    fn dyn_temp_dir(&self) -> Option<PathBuf> {
        match cfg!(all(target_arch = "wasm32", target_os = "unknown")) {
            true => None,
            false => Some(std::env::temp_dir()),
        }
    }


    /// Absolute, and the symbolic links are followed (as far as the path exist).
    ///
    /// On Windows: `/` separated, and without the `\\?\` prefix of [`std::fs::canonicalize`] (`D:/dir/file.txt`),
    /// unless the prefix is needed (ex: a file named `CON`, or a network path).
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        // Relative to the current directory of the process
        let path = match path.as_os_str().is_empty() {
            // `std::path::absolute` reject an empty path
            true => std::env::current_dir()?,
            false => std::path::absolute(path)?,
        };
        let path = NormalizeLexically::normalize_lexically(&*path)?;
        let mut existing = path.as_path();
        let mut missing = Vec::new();
        loop {
            match std::fs::canonicalize(existing) {
                Ok(mut real) => {
                    real.extend(missing.into_iter().rev());
                    #[cfg(windows)]
                    let real = without_verbatim(&real).unwrap_or(real);
                    return Ok(real);
                }
                // Exist but can't be followed (ex: a broken symbolic link): where it point is unknown
                Err(e) if std::fs::symlink_metadata(existing).is_ok() => return Err(e),
                Err(e) => match (existing.parent(), existing.file_name()) {
                    (Some(parent), Some(name)) => {
                        missing.push(name);
                        existing = parent;
                    }
                    _ => return Err(e),
                },
            }
        }
    }
}

/// `\\?\D:\dir\file.txt` (the form of [`std::fs::canonicalize`] on Windows) as `D:/dir/file.txt`.
///
/// `None` if the `\\?\` prefix is needed: without it, Windows changes some names (see [`is_plain_name`]).
/// Also `None` for the other prefixes (ex: a network path `\\?\UNC\server\share`).
#[cfg(windows)]
fn without_verbatim(path: &Path) -> Option<PathBuf> {
    use std::path::{Component, Prefix};

    let mut components = path.components();
    let disk = match (components.next()?, components.next()?) {
        (Component::Prefix(prefix), Component::RootDir) => match prefix.kind() {
            Prefix::VerbatimDisk(disk) | Prefix::Disk(disk) => disk,
            _ => return None,
        },
        _ => return None,
    };
    let mut simplified = std::ffi::OsString::from(format!("{}:/", char::from(disk)));
    for (idx, component) in components.enumerate() {
        match component {
            Component::Normal(name) if is_plain_name(name) => {
                if idx != 0 {
                    simplified.push("/");
                }
                simplified.push(name);
            }
            _ => return None,
        }
    }
    Some(PathBuf::from(simplified))
}

/// A name that Windows uses as it is without the `\\?\\` prefix: valid on every platform (see [`CrossplatformPath::is_crossplatform_name`]).
/// Without the prefix, Windows changes the other ones (ex: `CON`, `nul.txt`, `b.`).
#[cfg(windows)]
fn is_plain_name(name: &std::ffi::OsStr) -> bool {
    crate::crossplatform::is_crossplatform_name(name)
}

impl FsGlobal {
    /// Open the file to change its times.
    fn _set_times(path: &Path, times: std::fs::FileTimes) -> IoResult {
        std::fs::File::options().write(true).open(path)?.set_times(times)
    }
}

impl FileSystemDynWrite for FsGlobal {
    /// With the `fs_atomic_create` feature: written in a temporary file (see [`TMP_DIR_NAME`]), that replace the file when it is dropped,
    /// so the file is never half written. If it is dropped while panicking, the file is not replaced.
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        #[cfg(feature = "fs_atomic_create")]
        if let Some(tmp) = atomic_tmp_path(path) {
            let file = create_in_tmp_dir(&tmp, |tmp| std::fs::File::create(tmp))?;
            return Ok(Box::new(AtomicFile {
                file: Some(file),
                tmp,
                path: path.to_path_buf(),
            }));
        }
        Ok(Box::new(std::fs::File::create(path)?))
    }
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        Ok(Box::new(std::fs::File::options().append(true).create(true).open(path)?))
    }
    /// With the `fs_atomic_create` feature: written in a temporary file (see [`TMP_DIR_NAME`]), that replace the file,
    /// so the file is never half written (renaming is atomic).
    fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent)?;
        }

        #[cfg(feature = "fs_atomic_create")]
        if let Some(tmp) = atomic_tmp_path(path) {
            let written = create_in_tmp_dir(&tmp, |tmp| {
                let mut file = std::fs::File::create(tmp)?;
                std::io::Write::write_all(&mut file, &value)?;
                file.sync_all()
            });
            return commit_tmp(written, &tmp, path);
        }

        std::fs::write(path, &value)?;
        Ok(())
    }

    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        if path.exists() && path.is_file() {
            std::fs::remove_file(path)?;
        }

        std::fs::create_dir_all(path)?;
        Ok(())
    }

    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        if path.is_dir() {
            std::fs::remove_dir_all(path)?;
        } else if path.is_file() {
            std::fs::remove_file(path)?;
        } else if !path.exists() {
            return Ok(());
        }
        Ok(())
    }

    fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult {
        std::fs::rename(from, to)
    }

    /// The files are copied by the platform (see [`std::fs::copy`]), the directories entry by entry.
    fn dyn_copy_at(&self, src: &Path, dest: &Path) -> IoResult {
        copy_with(self, src, dest, &|src, dest| {
            if let Some(parent) = dest.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(src, dest)?;
            Ok(())
        })
    }

    /// Only on Windows and macOS: [`IoErrorKind::Unsupported`] on the other platforms.
    fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        #[cfg(windows)]
        use std::os::windows::fs::FileTimesExt;
        #[cfg(target_os = "macos")]
        use std::os::macos::fs::FileTimesExt;

        #[cfg(any(windows, target_os = "macos"))]
        return Self::_set_times(path, std::fs::FileTimes::new().set_created(time.into()));
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let _ = (path, time);
            Err(IoError::new(IoErrorKind::Unsupported, "Can't change the creation time on this platform"))
        }
    }

    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        Self::_set_times(path, std::fs::FileTimes::new().set_modified(time.into()))
    }
}


/// Where a file is written before replacing `path` (see the `fs_atomic_create` feature): `dir/.tmp/name.<random>`.
///
/// `None` if the file is already a temporary one (in a `.tmp` directory), is a marker (see [`RESERVED_DIR_MARKER_NAME`]: empty,
/// nothing to write), or has no name.
#[cfg(feature = "fs_atomic_create")]
fn atomic_tmp_path(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?;
    let parent = path.parent().unwrap_or(Path::new(""));
    if parent.file_name() == Some(std::ffi::OsStr::new(TMP_DIR_NAME)) || name == RESERVED_DIR_MARKER_NAME {
        return None;
    }
    let mut tmp = name.to_os_string();
    tmp.push(format!(".{:016x}", random_u64()));
    Some(parent.join(TMP_DIR_NAME).join(tmp))
}

/// `create` the temporary file, in its `.tmp` directory. If it is missing, it is created and marked
/// (see [`RESERVED_DIR_MARKER_NAME`]): it can be removed. An existing one without marker is not hexga's: it is used, but never removed.
///
/// Tried again if the directory was removed in the meantime (see [`remove_tmp_dir`]: another write in the same directory finished).
/// A real `PermissionDenied` is returned after a few tries.
#[cfg(feature = "fs_atomic_create")]
fn create_in_tmp_dir<R>(tmp: &Path, mut create: impl FnMut(&Path) -> IoResult<R>) -> IoResult<R> {
    let dir = tmp.parent().unwrap_or(Path::new(""));
    let mut tries = 0;
    loop {
        let marked = match dir.exists() {
            true => Ok(()),
            false => std::fs::create_dir_all(dir).and_then(|()| std::fs::File::create(dir.join(RESERVED_DIR_MARKER_NAME)).map(drop)),
        };
        match marked.and_then(|()| create(tmp)) {
            // Windows: a directory being removed can't be written (`PermissionDenied`) until it is gone
            Err(e) if matches!(e.kind(), IoErrorKind::NotFound | IoErrorKind::PermissionDenied) && tries < 32 => {
                tries += 1;
                std::thread::yield_now();
            }
            Err(e) => {
                let _ = std::fs::remove_file(tmp);
                remove_tmp_dir(tmp);
                return Err(e);
            }
            ok => return ok,
        }
    }
}

/// Replace `path` by the temporary file if it was `written`, otherwise remove it.
#[cfg(feature = "fs_atomic_create")]
fn commit_tmp(written: IoResult, tmp: &Path, path: &Path) -> IoResult {
    let result = written.and_then(|()| std::fs::rename(tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    remove_tmp_dir(tmp);
    result
}

/// Remove the `.tmp` directory of the temporary file, only if it is marked (see [`RESERVED_DIR_MARKER_NAME`]),
/// and contains nothing else (another write can be using it).
#[cfg(feature = "fs_atomic_create")]
fn remove_tmp_dir(tmp: &Path) {
    let Some(dir) = tmp.parent() else { return };
    let marker = dir.join(RESERVED_DIR_MARKER_NAME);
    if !marker.is_file() {
        return;
    }
    let only_marker = std::fs::read_dir(dir).is_ok_and(|mut entries| entries.all(|entry| entry.is_ok_and(|entry| entry.file_name() == RESERVED_DIR_MARKER_NAME)));
    if only_marker && std::fs::remove_file(&marker).is_ok() && std::fs::remove_dir(dir).is_err() {
        // Used by another write in the meantime: still hexga's
        let _ = std::fs::File::create(&marker);
    }
}

/// A file written in a temporary file, that replace the file when it is dropped (see [`FsGlobal::dyn_create_file_at`]).
#[cfg(feature = "fs_atomic_create")]
struct AtomicFile {
    /// `None` once dropped.
    file: Option<std::fs::File>,
    tmp: PathBuf,
    path: PathBuf,
}

#[cfg(feature = "fs_atomic_create")]
impl AtomicFile {
    fn file(&mut self) -> &mut std::fs::File {
        self.file.as_mut().expect("the file is only taken when dropped")
    }
}

#[cfg(feature = "fs_atomic_create")]
impl std::io::Write for AtomicFile {
    fn write(&mut self, buf: &[u8]) -> IoResult<usize> {
        self.file().write(buf)
    }
    fn write_all(&mut self, buf: &[u8]) -> IoResult {
        self.file().write_all(buf)
    }
    fn flush(&mut self) -> IoResult {
        self.file().flush()
    }
}

#[cfg(feature = "fs_atomic_create")]
impl std::io::Seek for AtomicFile {
    fn seek(&mut self, pos: std::io::SeekFrom) -> IoResult<u64> {
        self.file().seek(pos)
    }
}

#[cfg(feature = "fs_atomic_create")]
impl Drop for AtomicFile {
    fn drop(&mut self) {
        let Some(file) = self.file.take() else { return };
        // Half written: the file is not replaced
        let written = match std::thread::panicking() {
            true => Err(IoError::new(IoErrorKind::Interrupted, "panicked while writing")),
            false => file.sync_all(),
        };
        // Closed before being renamed (Windows can't rename an opened file)
        drop(file);
        let _ = commit_tmp(written, &self.tmp, &self.path);
    }
}

#[cfg(all(test, feature = "fs_atomic_create"))]
mod atomic_tests {
    use super::*;

    /// A new empty directory in the temporary directory of the platform.
    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hexga_io_{name}_{:016x}", random_u64()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn writing_is_atomic_and_leaves_no_tmp_dir() {
        let dir = test_dir("atomic_write");
        let path = dir.join("save.txt");
        FsGlobal.write_bytes_at(&path, b"old".as_slice()).unwrap();
        FsGlobal.write_bytes_at(&path, b"new".as_slice()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        assert!(!dir.join(TMP_DIR_NAME).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_created_file_replaces_the_old_one_when_dropped() {
        let dir = test_dir("atomic_create");
        let path = dir.join("save.txt");
        FsGlobal.write_bytes_at(&path, b"old".as_slice()).unwrap();
        let mut file = FsGlobal.create_file_at(&path).unwrap();
        file.write_all(b"new").unwrap();
        // Not replaced while it is written
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        drop(file);
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        assert!(!dir.join(TMP_DIR_NAME).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_dropped_while_panicking_is_not_replaced() {
        let dir = test_dir("atomic_panic");
        let path = dir.join("save.txt");
        FsGlobal.write_bytes_at(&path, b"old".as_slice()).unwrap();
        let panicked = std::panic::catch_unwind(|| {
            let mut file = FsGlobal.create_file_at(&path).unwrap();
            file.write_all(b"half").unwrap();
            panic!("while writing");
        });
        assert!(panicked.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        assert!(!dir.join(TMP_DIR_NAME).exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn canonicalize_without_verbatim_prefix() {
        let real = FsGlobal.dyn_canonicalize(Path::new("Cargo.toml")).unwrap();
        let real = real.to_str().unwrap();
        assert!(!real.starts_with(r"\\?\") && !real.contains('\\'), "{real}");
        assert!(real.ends_with("/Cargo.toml"), "{real}");
        // The missing part is kept, also `/` separated
        let missing = FsGlobal.dyn_canonicalize(Path::new("missing/file.txt")).unwrap();
        assert!(missing.to_str().unwrap().ends_with("/missing/file.txt"), "{}", missing.display());
    }

    #[test]
    fn verbatim_prefix_kept_if_needed() {
        let simplified = |path: &str| without_verbatim(Path::new(path)).map(|path| path.to_str().unwrap().to_owned());
        assert_eq!(simplified(r"\\?\D:\a\b.txt").as_deref(), Some("D:/a/b.txt"));
        assert_eq!(simplified(r"\\?\D:\").as_deref(), Some("D:/"));
        // Windows would change them without the prefix
        assert_eq!(simplified(r"\\?\D:\a\CON"), None);
        assert_eq!(simplified(r"\\?\D:\a\nul.txt"), None);
        assert_eq!(simplified(r"\\?\D:\a\com1"), None);
        assert_eq!(simplified(r"\\?\D:\a\b."), None);
        assert_eq!(simplified(r"\\?\D:\a\b "), None);
        assert_eq!(simplified(r"\\?\UNC\server\share\a"), None);
        // Not a device
        assert_eq!(simplified(r"\\?\D:\console\com10").as_deref(), Some("D:/console/com10"));
    }
}
