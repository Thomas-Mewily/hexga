use super::*;
use std::time::SystemTime;

/// The global file system of the platform (the disk), without sandbox: it has access to the whole file system.
/// Its paths are the platform paths (relative to the current directory, or absolute).
///
/// Most of the time, use [`Fs`] instead: the swappable file system used by default, that can be sandboxed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Io;

impl Handle for Io {}

impl Io {
    /// The exe file of the program (see [`std::env::current_exe`]).
    /// A path of [`Io`] (absolute).
    pub fn path_exe() -> IoResult<PathBuf> {
        std::env::current_exe()
    }

    /// The folder of the exe (see [`Self::path_exe`]).
    /// A path of [`Io`] (absolute).
    pub fn path_exe_dir() -> IoResult<PathBuf> {
        let mut path = Self::path_exe()?;
        if !path.pop() {
            return Err(IoError::new(IoErrorKind::NotFound, "the exe is not inside a folder"));
        }
        Ok(path)
    }

    /// The `data` folder next to the exe: the files shipped with the app.
    /// A path of [`Io`] (absolute).
    pub fn path_data() -> IoResult<PathBuf> {
        Ok(Self::path_exe_dir()?.join("data"))
    }
}

impl FileSystemDynRead for Io {
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        path.try_exists()
    }

    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        let bytes = std::fs::read(path)?;
        Ok(Cow::Owned(bytes))
    }

    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        #[cfg(feature = "print_io")]
        println!("io : read at {}", path.display());

        let entries = std::fs::read_dir(path)?;
        let paths = entries.map(|entry| entry.map(|entry| entry.path().to_path_buf())).collect();
        Ok(paths)
    }

    fn dyn_resolve_paths(&self, path: &Path) -> IoResult<Vec<PathBuf>> {
        match self._resolve_paths(path) {
            Ok(v) => {
                #[cfg(feature = "print_io")]
                println!(
                    "io : resolving {} -> [{}]",
                    path.display(),
                    v.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
                );
                Ok(v)
            }
            Err(e) => {
                #[cfg(feature = "print_io")]
                println!("io : resolving failed {}", e);
                Err(e)
            }
        }
    }

    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
        // Doesn't follow the symbolic links: otherwise it is never one
        let meta = fs::symlink_metadata(path)?;
        let file_type = meta.file_type();

        if file_type.is_dir() {
            return Ok(Some(FileKind::Dir));
        }
        if file_type.is_file() {
            return Ok(Some(FileKind::File));
        }
        if file_type.is_symlink() {
            return Ok(Some(FileKind::Symlink));
        }
        Ok(None)
    }

    fn dyn_modified_at(&self, path: &Path) -> IoResult<SystemTime> {
        fs::metadata(path)?.modified()
    }

    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        path.read_link()
    }

    /// Relative to the current directory of the process.
    fn dyn_absolute(&self, path: &Path) -> IoResult<PathBuf> {
        match path.as_os_str().is_empty() {
            // `std::path::absolute` reject an empty path
            true => std::env::current_dir(),
            false => std::path::absolute(path),
        }
    }

    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        let path = self.normalize_lexically(path)?;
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

impl Io {
    fn _resolve_paths(&self, path: &Path) -> IoResult<Vec<PathBuf>> {
        let p = self.normalize_lexically(path)?;
        if p.extension().is_some() {
            return Ok(vec![p]);
        }

        let parent = match p.parent() {
            Some(p) => p,
            None => return Ok(vec![p]),
        };
        let stem = p.file_stem().unwrap_or(p.as_os_str());

        let parent = match std::fs::read_dir(parent) {
            Ok(dir) => dir,
            Err(_e) => return Ok(vec![p]),
        };

        let matches: Vec<PathBuf> = parent
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|candidate| candidate.file_stem() == Some(stem))
            .collect();
        Ok(matches)
    }
}

impl FileSystemDynWrite for Io {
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

    fn dyn_rename_at(&self, from: &Path, to: &Path) -> IoResult {
        #[cfg(feature = "print_io")]
        println!("io : rename {} -> {}", from.display(), to.display());
        std::fs::rename(from, to)
    }

    fn dyn_set_modified_at(&self, path: &Path, time: SystemTime) -> IoResult {
        std::fs::File::options().write(true).open(path)?.set_modified(time)
    }
}
