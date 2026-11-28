use super::*;

pub(crate) mod prelude {
    pub use super::{Load, LoadExtension, LoadFrom, LoadGlobal};
}

pub trait Load: Sized + for<'de> CfgDeserialize<'de> {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        std::iter::empty()
    }
    fn load_prefered_extension() -> &'static extension {
        Self::load_custom_extensions().next().unwrap_or(Extension::PREFERED)
    }

    /// The path is relative to the home of the current sandbox (see [`FileSystemRead`]).
    fn load_from_fs_at<FS: FileSystem, P: AsRef<Path>>(fs: &mut FS, path: P) -> FileResult<Self> {
        let path = path.as_ref();
        let bytes = fs.read_bytes_at(path).map_err(|e| FileError::new(e).with_path(Some(path.to_path_buf())))?;
        Self::load_from_bytes_at(&bytes, path)
    }

    /// Decode the bytes of the file at this path, using its extension.
    fn load_from_bytes_at(bytes: &[u8], path: &Path) -> FileResult<Self> {
        let extension = path.extension().and_then(|v| v.to_str());
        Self::load_from_bytes_with_extension(bytes, extension).map_err(|e| e.at_path(Some(path.to_path_buf())))
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        R: Read,
    {
        let _ = (reader, extension);
        Err(EncodeError::Unimplemented)
    }
}

pub trait LoadExtension: Load + for<'de> CfgDeserialize<'de> {
    fn load_extensions() -> impl Iterator<Item = &'static extension> {
        #[cfg(feature = "serde")]
        return Self::load_custom_extensions().chain(AnyFormat::ALL.iter().map(|v| v.extension()));

        #[cfg(not(feature = "serde"))]
        return Self::load_custom_extensions();
    }

    fn load_from_bytes(bytes: &[u8]) -> EncodeResult<Self>
    where
        Self: Sized,
    {
        Self::load_from_reader_with_extension(bytes, None)
    }

    fn load_from_bytes_with_extension(bytes: &[u8], extension: Option<&extension>) -> EncodeResult<Self>
    where
        Self: Sized,
    {
        Self::load_from_reader_with_extension(bytes, extension)
    }

    fn load_from_reader<R>(reader: R) -> EncodeResult<Self>
    where
        Self: Sized,
        R: Read,
    {
        Self::load_from_reader_with_extension(reader, None)
    }

    fn load_from_reader_with_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        Self: Sized,
        R: Read,
    {
        if Self::load_custom_extensions().any(|e| Some(e) == extension) {
            return Self::load_from_reader_with_custom_extension(reader, extension);
        }
        if extension.is_none() {
            return Self::load_from_reader_with_custom_extension(reader, Some(Self::load_prefered_extension()));
        }

        #[cfg(feature = "serde")]
        {
            if let Some(ex) = extension {
                return AnyFormat::try_from(ex).unwrap_or_default().from_reader(reader);
            }
        }

        #[allow(unreachable_code)]
        return Err(EncodeError::load_unsupported_extension::<Self>(extension.map(|e| e.to_owned().into())));
    }

    /// Also return the resolved path if it is different than the passed path.
    #[doc(hidden)]
    fn load_from_fs_resolved<FS: FileSystem, P: AsRef<Path>>(fs: &mut FS, path: P) -> FileResult<(Self, Option<PathBuf>)>
    where
        Self: Sized,
    {
        let mut path = path.as_ref();
        let mut resolved = None;

        if let Ok(resolve) = fs.resolve_path(path)
            && resolve != path
        {
            resolved = Some(resolve);
            path = resolved.as_ref().unwrap();
        }

        Self::load_from_fs_at(fs, path).map(|v| (v, resolved))
    }

    fn load_from_fs<FS: FileSystem, P: AsRef<Path>>(fs: &mut FS, path: P) -> FileResult<Self>
    where
        Self: Sized,
    {
        Self::load_from_fs_resolved(fs, path).map(|(value, _path)| value)
    }
}
impl<T> LoadExtension for T where T: Load + for<'de> CfgDeserialize<'de> {}

// TODO: Should use a singleton for the global file system.
pub trait LoadGlobal: LoadExtension {
    fn load<P: AsRef<Path>>(path: P) -> FileResult<Self>
    where
        Self: Sized,
    {
        Self::load_from_fs(&mut Io, path)
    }
}
impl<T> LoadGlobal for T where T: LoadExtension + Sized {}

pub trait LoadFrom: From<Self::Source> {
    type Source: Load + Into<Self>;
}
impl<S> Load for S
where
    S: LoadFrom + for<'de> CfgDeserialize<'de>,
{
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        S::Source::load_custom_extensions()
    }

    fn load_from_fs_at<FS: FileSystem, P: AsRef<Path>>(fs: &mut FS, path: P) -> FileResult<Self> {
        S::Source::load_from_fs_at(fs, path).map(|v| v.into())
    }

    fn load_from_bytes_at(bytes: &[u8], path: &Path) -> FileResult<Self> {
        S::Source::load_from_bytes_at(bytes, path).map(|v| v.into())
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        Self: Sized,
        R: Read,
    {
        S::Source::load_from_reader_with_custom_extension(reader, extension).map(|v| v.into())
    }
}
