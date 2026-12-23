//! Where a file is saved: [`SaveTarget`].
use super::*;

/// Where a file is saved: chosen in a save as dialog ([`Native::save_file`]), or in the download folder
/// ([`Native::download`]). Nothing is written until [`Self::write`] or [`Self::save`].
///
/// On the web, the browser downloads the file when it is written.
///
/// ```ignore
/// let target = Native.download("level.ron")?;
/// target.save(&level)?; // encoded with the extension of the file: in ron
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SaveTarget {
    path: PathBuf,
}

impl SaveTarget {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Where the file is written, on the disk. On the web: only the name of the file (the browser chooses where it goes).
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the file (replacing the one that is there). On the web: the browser downloads it.
    ///
    /// Not with [`Fs`]: the path was chosen by the user, even outside of a sandbox.
    pub fn write<B: Into<Cow<'static, [u8]>>>(&self, bytes: B) -> IoResult {
        platform::write(&self.path, bytes.into())
    }

    /// Encodes the value with the extension of the file (a `.png` for an image, a `.ron`...), then writes it (see
    /// [`Self::write`]).
    pub fn save<T: SaveExtension + ?Sized>(&self, value: &T) -> FileResult {
        let extension = self.path.extension().and_then(|extension| extension.to_str());
        let at_path = |error: FileError| error.with_path(Some(self.path.clone()));
        let (bytes, _) = value.save_to_bytes_with_extension(extension).map_err(|error| at_path(FileError::new(error)))?;
        self.write(bytes).map_err(|error| at_path(FileError::new(error)))
    }
}
