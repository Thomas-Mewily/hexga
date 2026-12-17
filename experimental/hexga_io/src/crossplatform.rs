//! The paths valid on every platform (see [`CrossplatformPath`]), checked before writing with the features:
//!
//! - `fs_crossplatform_name`: every name is valid on every platform (see [`CrossplatformPath::is_crossplatform_name`]).
//! - `fs_crossplatform_len`: the path is not too long for most platforms (see [`CROSSPLATFORM_PATH_MAX_LEN`]).
//! - `fs_crossplatform`: both (enabled by default).
use super::*;
use std::ffi::OsStr;
use std::path::Component;

/// The longest path, in bytes, valid on most platforms (checked with the `fs_crossplatform_len` feature).
///
/// The path is the one given to the file system (ex: relative to the current directory of [`Fs`]):
/// what it is joined to can't be known by every file system.
pub const CROSSPLATFORM_PATH_MAX_LEN: usize = 255;

/// The names reserved by a platform (the devices of Windows), whatever their case and extension: `con`, `Con.txt` and `CON.tar.gz` are `CON`.
///
/// `&str` and not `&Path`: [`Path::new`] is not `const`.
pub const CROSSPLATFORM_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$", //
    "COM0", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "COM¹", "COM²", "COM³", //
    "LPT0", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9", "LPT¹", "LPT²", "LPT³",
];

/// The characters invalid in a name on a platform (Windows), with the control characters (`'\0'` to `'\x1F'`, see [`char::is_ascii_control`]).
pub const CROSSPLATFORM_INVALID_CHARS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// A path valid on every platform: an intersection of what they accept.
///
/// Implemented for every path (`"save/slot1.ron".is_crossplatform()`).
pub trait CrossplatformPath {
    /// A name (of a file or of a directory) valid on every platform:
    /// - not empty,
    /// - without control character (ex: `\0`) or one of [`CROSSPLATFORM_INVALID_CHARS`],
    /// - not ending with `.` or a space (Windows removes them),
    /// - not reserved (see [`CROSSPLATFORM_RESERVED_NAMES`]).
    ///
    /// The path must be a single name: `a/b` is not a name.
    fn is_crossplatform_name(&self) -> bool;

    /// Every name of the path is valid on every platform (see [`Self::is_crossplatform_name`]), and it is not empty.
    /// The root and the prefix (ex: `C:`) are not names.
    fn has_crossplatform_names(&self) -> bool;

    /// Not longer than [`CROSSPLATFORM_PATH_MAX_LEN`] bytes.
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
        self.as_ref().as_os_str().len() <= CROSSPLATFORM_PATH_MAX_LEN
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
                format!("The path is longer than {CROSSPLATFORM_PATH_MAX_LEN} bytes"),
                path,
            ));
        }
        let _ = path;
        Ok(())
    }
}

/// See [`CrossplatformPath::is_crossplatform_name`]. Also used by [`FsGlobal`] on Windows: such a name doesn't need the `\\?\` prefix.
pub(crate) fn is_crossplatform_name(name: &OsStr) -> bool {
    let Some(name) = name.to_str() else { return false };
    // `CON.txt` and `CON .txt` are `CON`
    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    let is_reserved = CROSSPLATFORM_RESERVED_NAMES.iter().any(|reserved| reserved.eq_ignore_ascii_case(stem));
    !name.is_empty()
        && !is_reserved
        && !name.ends_with(['.', ' '])
        && !name.chars().any(|c| c.is_ascii_control() || CROSSPLATFORM_INVALID_CHARS.contains(&c))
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
    fn crossplatform_paths() {
        assert!("save/slot 1.ron".is_crossplatform());
        assert!("/save/./../save/slot.ron".is_crossplatform());
        assert!(!"save/aux/slot.ron".is_crossplatform());
        assert!(!"".is_crossplatform());
        assert!("a".repeat(CROSSPLATFORM_PATH_MAX_LEN).is_crossplatform());
        assert!(!"a".repeat(CROSSPLATFORM_PATH_MAX_LEN + 1).is_crossplatform());
        #[cfg(windows)]
        assert!(r"C:\save\slot.ron".is_crossplatform());
    }
}
