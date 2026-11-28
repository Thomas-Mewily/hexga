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

/// The portable path of a value: the same on all platforms, so it can be shared / serialized.
///
/// Always `/` separated, canonicalized, and without the extension.
/// It is relative to the root of the file system of the value (absolute for the global file system).
///
/// See [`GetPlatformPath`] for the path on the current platform.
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

/// The path of a value on the current platform: absolute, including the root of its file system and the extension.
///
/// Not portable. Use it to convert a path from one file system to another one.
///
/// See [`GetPath`] for the portable path.
pub trait GetPlatformPath {
    fn get_platform_path(&self) -> Option<PathBuf>;
}

/// See [`GetPlatformPath`].
pub trait SetPlatformPath {
    /// Change the path without moving the old file.
    ///
    /// Fail if the platform path is not inside the file system of the value.
    fn set_platform_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult;

    /// Change the path and move the old file.
    ///
    /// Fail if the platform path is not inside the file system of the value.
    fn rename_platform_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult;
}

/*
impl<P> GetPath for P where P: AsRef<Path>
{
    fn get_path(&self) -> Option<&Path> {
        Some(self.as_ref())
    }
}
*/

/// See [`GetPath`]. The path can be given with or without its extension.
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
