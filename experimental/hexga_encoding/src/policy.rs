//! Save / load a `T` through a marker type (a policy).
//!
//! A generic container (like a grid) can implement [`Save`] / [`Load`] / [`MediaType`] once,
//! and redirect them to a marker type parameter `P: SavePolicy<Self>`.
//!
//! This is needed because of the orphan rule: another crate can't implement [`Save`] for the container,
//! but it can implement these policies for its own marker.
//!
//! [`DefaultPolicy`] holds the defaults, which are also the defaults of [`Save`] and [`Load`].
use super::*;

/// How a `T` is saved: the customizable part of [`Save`], and its [`MediaType`].
pub trait SavePolicy<T: ?Sized> {
    /// See [`MediaType::media_type`].
    fn media_type() -> &'static str {
        "application"
    }

    /// See [`Save::save_custom_extensions`].
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        std::iter::empty()
    }

    /// See [`Save::save_to_writer_with_custom_extension`].
    fn save_to_writer_with_custom_extension<'ext, W>(value: &T, writer: W, extension: Option<&'ext extension>) -> EncodeResult<DeducedExtension<'ext>>
    where
        W: Write,
    {
        let _ = (value, writer, extension);
        Err(EncodeError::Unimplemented)
    }
}

/// How a `T` is loaded: the customizable part of [`Load`].
pub trait LoadPolicy<T> {
    /// See [`Load::load_custom_extensions`].
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        std::iter::empty()
    }

    /// See [`Load::load_from_reader_with_custom_extension`].
    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<T>
    where
        R: Read,
    {
        let _ = (reader, extension);
        Err(EncodeError::Unimplemented)
    }
}

/// The default policy: no custom extension, only the serde formats.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DefaultPolicy;

impl<T: ?Sized> SavePolicy<T> for DefaultPolicy {}
impl<T> LoadPolicy<T> for DefaultPolicy {}
