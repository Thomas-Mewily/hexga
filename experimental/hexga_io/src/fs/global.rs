use super::*;
use std::time::SystemTime;

/// The global file system of the platform (the disk), without sandbox: it has access to the whole file system.
/// Its paths are the platform paths (relative to the current directory of the process, or absolute).
///
/// Most of the time, use [`Fs`] instead: the swappable file system used by default, that can be sandboxed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FsGlobal;

impl Handle for FsGlobal {}

impl FileSystemDynRead for FsGlobal {
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        path.try_exists()
    }

    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        let bytes = std::fs::read(path)?;
        Ok(Cow::Owned(bytes))
    }

    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
        #[cfg(feature = "print_io")]
        println!("io : read at {}", path.display());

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
            .with_created(meta.created().ok())
            .with_modified(meta.modified().ok())
            .with_accessed(meta.accessed().ok()))
    }

    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        path.read_link()
    }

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

impl FsGlobal {
    /// Open the file to change its times.
    fn _set_times(path: &Path, times: std::fs::FileTimes) -> IoResult {
        std::fs::File::options().write(true).open(path)?.set_times(times)
    }
}

impl FileSystemDynWrite for FsGlobal {
    fn dyn_write_bytes_at(&self, path: &Path, value: &[u8]) -> IoResult {
        #[cfg(feature = "print_io")]
        println!("io : write at {}", path.display());

        if let Some(parent) = path.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent)?;
        }

        std::fs::write(path, value)?;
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
        #[cfg(feature = "print_io")]
        println!("io : remove at {}", path.display());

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
        #[cfg(feature = "print_io")]
        println!("io : rename {} -> {}", from.display(), to.display());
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
        return Self::_set_times(path, std::fs::FileTimes::new().set_created(time));
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let _ = (path, time);
            Err(IoError::new(IoErrorKind::Unsupported, "Can't change the creation time on this platform"))
        }
    }

    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        Self::_set_times(path, std::fs::FileTimes::new().set_modified(time))
    }
}
