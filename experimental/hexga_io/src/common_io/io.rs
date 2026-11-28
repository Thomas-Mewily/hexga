use super::*;
use std::time::SystemTime;

/// The file system of the platform (the disk).
/// Its unsandboxed paths are the platform paths: it has access to the whole file system.
/// Use [`IoSandbox`] to sandbox it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Io;

impl Handle for Io {}

impl Io {
    /// The exe file of the program (see [`std::env::current_exe`]).
    /// A root unsandboxed path (see [`GetPathRootUnsandboxed`]).
    pub fn path_exe() -> IoResult<PathBuf> {
        std::env::current_exe()
    }

    /// The folder of the exe (see [`Self::path_exe`]).
    /// A root unsandboxed path (see [`GetPathRootUnsandboxed`]).
    pub fn path_exe_dir() -> IoResult<PathBuf> {
        let mut path = Self::path_exe()?;
        if !path.pop() {
            return Err(IoError::new(IoErrorKind::NotFound, "the exe is not inside a folder"));
        }
        Ok(path)
    }

    /// The `data` folder next to the exe: the files shipped with the app.
    /// A root unsandboxed path (see [`GetPathRootUnsandboxed`]).
    pub fn path_data() -> IoResult<PathBuf> {
        Ok(Self::path_exe_dir()?.join("data"))
    }
}

impl FileSystemReadRootUnsandboxed for Io {
    fn try_exist_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<bool> {
        path.try_exists()
    }

    fn read_bytes_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        let bytes = std::fs::read(path)?;
        Ok(Cow::Owned(bytes))
    }

    fn read_dir_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        #[cfg(feature = "print_io")]
        println!("io : read at {}", path.display());

        let entries = std::fs::read_dir(path)?;
        let paths = entries.map(|entry| entry.map(|entry| entry.path().to_path_buf())).collect();
        Ok(paths)
    }

    fn resolve_paths_root_unsandboxed(&mut self, path: &Path) -> IoResult<Vec<PathBuf>> {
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

    fn file_type_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<FileType> {
        let meta = fs::metadata(path)?;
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

    fn modified_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<SystemTime> {
        fs::metadata(path)?.modified()
    }

    fn read_link_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<PathBuf> {
        path.read_link()
    }

    fn canonicalize_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> {
        match self._canonicalize(path) {
            Ok(canonized) => {
                #[cfg(feature = "print_io")]
                println!("io : canonicalize {} -> {}", path.display(), canonized.display());
                Ok(canonized)
            }
            Err(e) => {
                #[cfg(feature = "print_io")]
                println!("io : canonicalize failed {}", e);
                Err(e)
            }
        }
    }

    fn real_path_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> {
        let path = self.canonicalize_root_unsandboxed(path)?;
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
    fn _resolve_paths(&mut self, path: &Path) -> IoResult<Vec<PathBuf>> {
        let p = self.canonicalize_root_unsandboxed(path)?;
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

    fn _canonicalize(&mut self, path: &Path) -> IoResult<PathBuf> {
        let path: &Path = path;

        /*
        if path.exists()
        {
            return path.canonicalize();
        }
        */

        let mut resolved = std::env::current_dir()?;
        resolved.reserve(path.as_os_str().len());

        for component in path.components() {
            match component {
                std::path::Component::CurDir => {
                    // Skip ".". Does nothing
                    continue;
                }
                std::path::Component::ParentDir => {
                    // Pop the last component for ".."
                    if !resolved.pop() {
                        return Err(IoErrorKind::InvalidInput.into());
                    };
                }
                std::path::Component::RootDir => {
                    // Use the platform separator: pushing "/" after a Windows prefix gives `D:/`,
                    // while canonicalizing a relative path gives `D:\`.
                    // Both must be equal so that canonicalize is idempotent.
                    resolved.push(std::path::MAIN_SEPARATOR_STR);
                }
                std::path::Component::Prefix(prefix) => {
                    // Windows drive letter (e.g., "C:")
                    resolved.push(prefix.as_os_str());
                }
                std::path::Component::Normal(segment) => {
                    resolved.push(segment);
                }
            }
        }

        Ok(resolved)
    }
}

impl FileSystemWriteRootUnsandboxed for Io {
    fn write_bytes_root_unsandboxed_at(&mut self, path: &Path, value: &[u8]) -> IoResult {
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

    fn create_dir_root_unsandboxed(&mut self, path: &Path) -> IoResult {
        if path.exists() && path.is_file() {
            std::fs::remove_file(path)?;
        }

        std::fs::create_dir_all(path)?;
        Ok(())
    }

    fn remove_root_unsandboxed_at(&mut self, path: &Path) -> IoResult {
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

    fn rename_root_unsandboxed_at(&mut self, from: &Path, to: &Path) -> IoResult {
        #[cfg(feature = "print_io")]
        println!("io : rename {} -> {}", from.display(), to.display());
        std::fs::rename(from, to)
    }

    fn set_modified_root_unsandboxed_at(&mut self, path: &Path, time: SystemTime) -> IoResult {
        std::fs::File::options().write(true).open(path)?.set_modified(time)
    }
}
