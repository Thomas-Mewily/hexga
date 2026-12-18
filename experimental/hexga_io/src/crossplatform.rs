//! The paths valid on every platform (see [`CrossplatformPath`]), checked before writing with the features:
//!
//! - `fs_crossplatform_name`: every name is valid on every platform (see [`CrossplatformPath::is_crossplatform_name`]).
//! - `fs_crossplatform_len`: the path is not too long for most platforms (see [`CrossplatformPath::CROSSPLATFORM_MAX_LEN`]).
//! - `fs_crossplatform`: both (enabled by default).
//!
//! The limits are constants of [`Path`] (with [`CrossplatformPath`]): `Path::CROSSPLATFORM_MAX_LEN`...
use super::*;
use std::ffi::OsStr;
use std::path::Component;

/// A path valid on every platform: an intersection of what they accept.
///
/// Implemented for every path (`"save/slot1.ron".is_crossplatform()`). Its constants are the limits:
/// `Path::CROSSPLATFORM_MAX_LEN`...
pub trait CrossplatformPath {
    /// The longest path, in bytes, valid on most platforms (checked with the `fs_crossplatform_len` feature).
    ///
    /// The path is the one given to the file system (ex: relative to the current directory of [`Fs`]):
    /// what it is joined to can't be known by every file system.
    const CROSSPLATFORM_MAX_LEN: usize = 255;

    /// The names reserved by a platform (the devices of Windows), whatever their case and extension: `con`, `Con.txt` and `CON.tar.gz` are `CON`.
    ///
    /// `&str` and not `&Path`: [`Path::new`] is not `const`.
    const CROSSPLATFORM_RESERVED_NAMES: &'static [&'static str] = &[
        "CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$", //
        "COM0", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "COM¹", "COM²", "COM³", //
        "LPT0", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9", "LPT¹", "LPT²", "LPT³",
    ];

    /// The characters invalid in a name on a platform (Windows), with the control characters (`'\0'` to `'\x1F'`, see [`char::is_ascii_control`]).
    const CROSSPLATFORM_INVALID_CHARS: &'static [char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

    /// A name (of a file or of a directory) valid on every platform:
    /// - not empty,
    /// - without control character (ex: `\0`) or one of [`Self::CROSSPLATFORM_INVALID_CHARS`],
    /// - not ending with `.` or a space (Windows removes them),
    /// - not reserved (see [`Self::CROSSPLATFORM_RESERVED_NAMES`]).
    ///
    /// The path must be a single name: `a/b` is not a name.
    fn is_crossplatform_name(&self) -> bool;

    /// Every name of the path is valid on every platform (see [`Self::is_crossplatform_name`]), and it is not empty.
    /// The root and the prefix (ex: `C:`) are not names.
    fn has_crossplatform_names(&self) -> bool;

    /// Not longer than [`Self::CROSSPLATFORM_MAX_LEN`] bytes.
    fn has_crossplatform_len(&self) -> bool;

    /// Valid on every platform: its names (see [`Self::has_crossplatform_names`]) and its length (see [`Self::has_crossplatform_len`]).
    fn is_crossplatform(&self) -> bool {
        self.has_crossplatform_names() && self.has_crossplatform_len()
    }

    /// The checks of the enabled features (`fs_crossplatform_name`, `fs_crossplatform_len`), done before writing.
    /// Fail with [`IoErrorKind::InvalidFilename`]. Always `Ok` without them.
    fn check_crossplatform(&self) -> IoResult;
}

impl<P> CrossplatformPath for P
where
    P: AsRef<Path> + ?Sized,
{
    fn is_crossplatform_name(&self) -> bool {
        let name = self.as_ref().as_os_str();
        match crate::file_system::file_name(name) {
            Ok(name) => is_crossplatform_name(name),
            Err(_) => false,
        }
    }

    fn has_crossplatform_names(&self) -> bool {
        let path = self.as_ref();
        !path.as_os_str().is_empty()
            && path.components().all(|component| match component {
                Component::Normal(name) => is_crossplatform_name(name),
                _ => true,
            })
    }

    fn has_crossplatform_len(&self) -> bool {
        self.as_ref().as_os_str().len() <= Self::CROSSPLATFORM_MAX_LEN
    }

    fn check_crossplatform(&self) -> IoResult {
        let path = self.as_ref();
        #[cfg(feature = "fs_crossplatform_name")]
        if !path.has_crossplatform_names() {
            return Err(IoError::new_with_path(IoErrorKind::InvalidFilename, "A name of the path is not valid on every platform", path));
        }
        #[cfg(feature = "fs_crossplatform_len")]
        if !path.has_crossplatform_len() {
            return Err(IoError::new_with_path(
                IoErrorKind::InvalidFilename,
                format!("The path is longer than {} bytes", Self::CROSSPLATFORM_MAX_LEN),
                path,
            ));
        }
        let _ = path;
        Ok(())
    }
}

/// Where an embedded file is written (see [`embbed_dir!`](crate::embbed_dir)). A path of Windows, like the folder of the
/// crate on the computer that built the binary (`env!("CARGO_MANIFEST_DIR")`), is the same path on every platform:
/// `D:\game\asset` is written at `/game/asset`, where an [`FsMemory`] reads `D:\game\asset` back. As it is on Windows.
#[doc(hidden)]
pub fn embedded_path(path: &Path) -> std::borrow::Cow<'_, Path> {
    #[cfg(not(windows))]
    if let Some(portable) = path.to_str().and_then(windows_path_on_every_platform) {
        return std::borrow::Cow::Owned(PathBuf::from(portable));
    }
    std::borrow::Cow::Borrowed(path)
}

/// A path of Windows (`C:\dir\file`) as a path of every platform (`/dir/file`): `\` is a separator, and the drive is the
/// root. `None` if it has neither.
#[cfg_attr(windows, allow(dead_code))]
pub(crate) fn windows_path_on_every_platform(path: &str) -> Option<String> {
    let after_drive = path.get(..2).filter(|drive| is_windows_drive(drive)).map(|_| &path[2..]);
    if after_drive.is_none() && !path.contains('\\') {
        return None;
    }
    let portable = after_drive.unwrap_or(path).replace('\\', "/");
    Some(match after_drive {
        Some(_) if !portable.starts_with('/') => format!("/{portable}"),
        _ => portable,
    })
}

/// `C:`: a drive of Windows.
#[cfg_attr(windows, allow(dead_code))]
pub(crate) fn is_windows_drive(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// See [`CrossplatformPath::is_crossplatform_name`]. Also used by [`FsGlobal`] on Windows: such a name doesn't need the `\\?\` prefix.
pub(crate) fn is_crossplatform_name(name: &OsStr) -> bool {
    let Some(name) = name.to_str() else { return false };
    // `CON.txt` and `CON .txt` are `CON`
    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    let is_reserved = Path::CROSSPLATFORM_RESERVED_NAMES.iter().any(|reserved| reserved.eq_ignore_ascii_case(stem));
    !name.is_empty()
        && !is_reserved
        && !name.ends_with(['.', ' '])
        && !name.chars().any(|c| c.is_ascii_control() || Path::CROSSPLATFORM_INVALID_CHARS.contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossplatform_names() {
        for valid in ["notes.txt", ".tmp", ".corrupted", "console", "com10", "LPT", "a b", "été.png"] {
            assert!(valid.is_crossplatform_name(), "{valid}");
        }
        for invalid in ["", "CON", "con.txt", "Com1", "LPT³.tar.gz", "nul .txt", "a.", "a ", "a:b", "a*", "a?", "a\0b", "a\nb", "a/b", "..", "."] {
            assert!(!invalid.is_crossplatform_name(), "{invalid:?}");
        }
    }

    #[test]
    fn a_path_of_windows_is_a_path_of_every_platform() {
        assert_eq!(windows_path_on_every_platform(r"D:\game\asset").as_deref(), Some("/game/asset"));
        assert_eq!(windows_path_on_every_platform(r"D:\game\hexga_animation/asset/larry.png").as_deref(), Some("/game/hexga_animation/asset/larry.png"));
        assert_eq!(windows_path_on_every_platform("C:").as_deref(), Some("/"));
        assert_eq!(windows_path_on_every_platform(r"asset\larry.png").as_deref(), Some("asset/larry.png"));
        assert_eq!(windows_path_on_every_platform("asset/larry.png"), None);
        assert_eq!(windows_path_on_every_platform("/a:b"), None);
        // As it is on Windows, where it is already a path of the platform.
        let expected = if cfg!(windows) { r"D:\game\asset" } else { "/game/asset" };
        assert_eq!(&*embedded_path(Path::new(r"D:\game\asset")), Path::new(expected));
        assert_eq!(&*embedded_path(Path::new("asset/larry.png")), Path::new("asset/larry.png"));
    }

    #[test]
    fn crossplatform_paths() {
        assert!("save/slot 1.ron".is_crossplatform());
        assert!("/save/./../save/slot.ron".is_crossplatform());
        assert!(!"save/aux/slot.ron".is_crossplatform());
        assert!(!"".is_crossplatform());
        assert!("a".repeat(Path::CROSSPLATFORM_MAX_LEN).is_crossplatform());
        assert!(!"a".repeat(Path::CROSSPLATFORM_MAX_LEN + 1).is_crossplatform());
        #[cfg(windows)]
        assert!(r"C:\save\slot.ron".is_crossplatform());
    }
}
