use super::*;
use hexga_core::log::{Log, LogLevel, LoggableLazy};

/// A file system that print every operation of the file system `FS` (and its result) to the standard output,
/// ex: `fs: read_bytes "a.txt" -> 5 bytes`.
///
/// To see what is read and written, ex: during the current scope with [`Fs::scope_fs`].
/// See [`FsLog`] to log them instead.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FsPrint<FS: FileSystemDyn = FileSystem> {
    fs: FS,
}

impl<FS: FileSystemDyn> FsPrint<FS> {
    pub fn new(fs: FS) -> Self {
        Self { fs }
    }

    /// The file system that is printed.
    pub fn inner(&self) -> &FS {
        &self.fs
    }

    fn trace(&self, message: impl FnOnce() -> String) {
        println!("fs: {}", message());
    }
}

/// Cloning it only clone its file system (an [`Arc`](std::sync::Arc) by default).
impl<FS: FileSystemDyn + CloneHandle> CloneHandle for FsPrint<FS> {}

/// A file system that log every operation of the file system `FS` (and its result), at a [`LogLevel`] ([`LogLevel::Info`] by default),
/// ex: `fs: read_bytes "a.txt" -> 5 bytes`.
///
/// The message is only formatted if the level is logged. See [`FsPrint`] to print them instead.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FsLog<FS: FileSystemDyn = FileSystem> {
    fs: FS,
    level: LogLevel,
}

impl<FS: FileSystemDyn> FsLog<FS> {
    /// At [`LogLevel::Info`].
    pub fn new(fs: FS) -> Self {
        Self { fs, level: LogLevel::Info }
    }

    /// The file system that is logged.
    pub fn inner(&self) -> &FS {
        &self.fs
    }

    pub fn level(&self) -> LogLevel {
        self.level
    }
    pub fn with_level(self, level: LogLevel) -> Self {
        Self { level, ..self }
    }

    fn trace(&self, message: impl FnOnce() -> String) {
        Log.lazy_log(self.level, || format!("fs: {}", message()));
    }
}

/// Cloning it only clone its file system (an [`Arc`](std::sync::Arc) by default).
impl<FS: FileSystemDyn + CloneHandle> CloneHandle for FsLog<FS> {}

/// The path between quotes, as it is displayed (without escaping the `\` of Windows).
fn quoted(path: &Path) -> String {
    format!("\"{}\"", path.display())
}

/// What an operation gave, to print it.
trait Describe {
    fn describe(&self) -> String;
}
impl Describe for () {
    fn describe(&self) -> String {
        "ok".to_owned()
    }
}
impl Describe for bool {
    fn describe(&self) -> String {
        self.to_string()
    }
}
impl Describe for Cow<'static, [u8]> {
    fn describe(&self) -> String {
        format!("{} bytes", self.len())
    }
}
impl Describe for PathBuf {
    fn describe(&self) -> String {
        quoted(self)
    }
}
impl Describe for FileType {
    fn describe(&self) -> String {
        format!("{:?}", self)
    }
}
impl Describe for IoMetadata {
    fn describe(&self) -> String {
        format!("{:?}, {} bytes", self.file_type(), self.len())
    }
}
impl Describe for IoReadDir {
    fn describe(&self) -> String {
        "listed".to_owned()
    }
}
impl Describe for IoReadFile {
    fn describe(&self) -> String {
        "opened".to_owned()
    }
}
impl Describe for IoWriteFile {
    fn describe(&self) -> String {
        "opened".to_owned()
    }
}
impl<T: Describe> Describe for IoResult<T> {
    fn describe(&self) -> String {
        match self {
            Ok(value) => value.describe(),
            Err(error) => format!("failed: {error}"),
        }
    }
}

/// Forward every operation to `self.fs`, and trace it with its result (see `trace`).
macro_rules! impl_traced_file_system {
    ($($traced:ident),*) => {
        $(
            impl<FS: FileSystemDyn> FileSystemDynRead for $traced<FS> {
                fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile> {
                    let result = self.fs.dyn_read_file_at(path);
                    self.trace(|| format!("read_file {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
                    let result = self.fs.dyn_read_bytes_at(path);
                    self.trace(|| format!("read_bytes {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
                    let result = self.fs.dyn_read_dir_at(path);
                    self.trace(|| format!("read_dir {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
                    let result = self.fs.dyn_read_link_at(path);
                    self.trace(|| format!("read_link {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata> {
                    let result = self.fs.dyn_metadata_at(path);
                    self.trace(|| format!("metadata {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
                    let result = self.fs.dyn_file_type_at(path);
                    self.trace(|| format!("file_type {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
                    let result = self.fs.dyn_try_exist_at(path);
                    self.trace(|| format!("exist {} -> {}", quoted(path), result.describe()));
                    result
                }
                /// Not an operation: not traced.
                fn dyn_default_dir(&self) -> &Path {
                    self.fs.dyn_default_dir()
                }
                /// Not an operation: not traced.
                fn dyn_temp_dir(&self) -> Option<PathBuf> {
                    self.fs.dyn_temp_dir()
                }
                fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
                    let result = self.fs.dyn_canonicalize(path);
                    self.trace(|| format!("canonicalize {} -> {}", quoted(path), result.describe()));
                    result
                }
            }

            impl<FS: FileSystemDyn> FileSystemDynWrite for $traced<FS> {
                fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
                    let result = self.fs.dyn_create_file_at(path);
                    self.trace(|| format!("create_file {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
                    let result = self.fs.dyn_append_file_at(path);
                    self.trace(|| format!("append_file {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
                    let len = value.len();
                    let result = self.fs.dyn_write_bytes_at(path, value);
                    self.trace(|| format!("write_bytes {} ({len} bytes) -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_create_dir(&self, path: &Path) -> IoResult {
                    let result = self.fs.dyn_create_dir(path);
                    self.trace(|| format!("create_dir {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_remove_at(&self, path: &Path) -> IoResult {
                    let result = self.fs.dyn_remove_at(path);
                    self.trace(|| format!("remove {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult {
                    let result = self.fs.dyn_move_to_at(from, to);
                    self.trace(|| format!("move {} to {} -> {}", quoted(from), quoted(to), result.describe()));
                    result
                }
                fn dyn_copy_at(&self, src: &Path, dest: &Path) -> IoResult {
                    let result = self.fs.dyn_copy_at(src, dest);
                    self.trace(|| format!("copy {} to {} -> {}", quoted(src), quoted(dest), result.describe()));
                    result
                }
                fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
                    let result = self.fs.dyn_set_creation_time_at(path, time);
                    self.trace(|| format!("set_creation_time {} -> {}", quoted(path), result.describe()));
                    result
                }
                fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
                    let result = self.fs.dyn_set_modification_time_at(path, time);
                    self.trace(|| format!("set_modification_time {} -> {}", quoted(path), result.describe()));
                    result
                }
            }
        )*
    };
}
impl_traced_file_system!(FsPrint, FsLog);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traced_file_systems_forward_every_operation() {
        let dir = PathBuf::from("_tmp").join("hexga_io_tests").join("traced");
        let _ = std::fs::remove_dir_all(&dir);

        for fs in [FileSystem::new(FsPrint::new(FsGlobal)), FileSystem::new(FsLog::new(FsGlobal).with_level(LogLevel::Debug))] {
            fs.write_bytes_at(dir.join("a.txt"), b"hello").unwrap();
            assert_eq!(fs.read_bytes(dir.join("a")).unwrap().as_ref(), b"hello");
            assert!(fs.exist_at(dir.join("a.txt")));
            fs.remove_at(dir.join("a.txt")).unwrap();
            assert!(fs.read_bytes_at(dir.join("a.txt")).is_err());
        }
        // Not traced, but forwarded: a sandbox stay a sandbox
        let sandboxed = FsPrint::new(FsSandboxed::new(FsGlobal, IoSandboxPathBuf::new(dir.clone())));
        assert_eq!(sandboxed.dyn_default_dir(), Path::new("/"));
    }
}
