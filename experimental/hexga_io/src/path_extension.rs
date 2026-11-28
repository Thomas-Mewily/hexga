use std::ffi::{OsStr, OsString};

use super::*;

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
        use std::path::Component;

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

/// The path of a value, **relative to the home of its sandbox** (see [`IoSandbox`]).
/// A path starting with `/` start at the root of its sandbox.
///
/// It is portable: the same on all platforms, so it can be shared / serialized.
/// Always `/` separated, canonicalized, and without the extension.
///
/// The other kinds of path:
/// - [`GetPathRoot`]: relative to the root of its sandbox,
/// - [`GetPathRootUnsandboxed`]: relative to the root of its file system, without sandbox.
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

/// The path of a value, **relative to the root of its sandbox** (see [`IoSandbox`]).
///
/// It is portable: always `/` separated, canonicalized, and without the extension.
/// It doesn't change when the home of the sandbox change. Without root, it is the unsandboxed path.
///
/// See [`GetPath`] for the path relative to the home of the sandbox, and the other kinds of path.
pub trait GetPathRoot {
    fn get_path_root(&self) -> Option<PathBuf>;
}

/// The path of a value, **relative to the root of its file system, without sandbox** (see [`IoSandbox`]).
///
/// Not portable: the exact path in the file system, with its extension.
/// For [`Io`], it is the absolute path on the current platform.
///
/// See [`GetPath`] for the path relative to the home of the sandbox, and the other kinds of path.
pub trait GetPathRootUnsandboxed {
    fn get_path_root_unsandboxed(&self) -> Option<PathBuf>;
}

/// See [`GetPathRoot`]. The path can be given with or without its extension.
pub trait SetPathRoot {
    /// Change the path without moving the old file.
    fn set_path_root<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult;

    /// Change the path and move the old file.
    fn rename_path_root<P: AsRef<Path>>(&mut self, to: P) -> IoResult;
}

/// See [`GetPathRootUnsandboxed`]. The path can be given with or without its extension.
///
/// The path is unsandboxed, but it is still checked by the sandbox of the value: it can't go outside of its root.
pub trait SetPathRootUnsandboxed {
    /// Change the path without moving the old file.
    fn set_path_root_unsandboxed<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult;

    /// Change the path and move the old file.
    fn rename_path_root_unsandboxed<P: AsRef<Path>>(&mut self, to: P) -> IoResult;
}

/*
impl<P> GetPath for P where P: AsRef<Path>
{
    fn get_path(&self) -> Option<&Path> {
        Some(self.as_ref())
    }
}
*/

/// See [`GetPath`]: relative to the home of the sandbox of the value. The path can be given with or without its extension.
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
