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

/// A name that Windows uses as it is without the `\\?\` prefix: not a device (ex: `CON`, `nul.txt`, `COM1`),
/// no trailing `.` or space (they are removed), and without the characters `<>:"/\|?*` or the control characters.
#[cfg(windows)]
fn is_plain_name(name: &std::ffi::OsStr) -> bool {
    let Some(name) = name.to_str() else { return false };
    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ').to_ascii_uppercase();
    let is_device = match stem.as_str() {
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" => true,
        _ => match stem.strip_prefix("COM").or_else(|| stem.strip_prefix("LPT")) {
            Some(number) => {
                let mut chars = number.chars();
                matches!((chars.next(), chars.next()), (Some('0'..='9' | '¹' | '²' | '³'), None))
            }
            None => false,
        },
    };
    !name.is_empty()
        && !is_device
        && !name.ends_with(['.', ' '])
        && !name.chars().any(|c| c < ' ' || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
}

impl FsGlobal {
    /// Open the file to change its times.
    fn _set_times(path: &Path, times: std::fs::FileTimes) -> IoResult {
        std::fs::File::options().write(true).open(path)?.set_times(times)
    }
}

impl FileSystemDynWrite for FsGlobal {
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        Ok(Box::new(std::fs::File::create(path)?))
    }
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        Ok(Box::new(std::fs::File::options().append(true).create(true).open(path)?))
    }
    fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
        if let Some(parent) = path.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent)?;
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
