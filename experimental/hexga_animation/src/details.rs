//! How an animation is serialized, saved and loaded (`S`), like the `S` of a grid.
//!
//! [`AnimationOf`] redirects serde, [`Save`], [`Load`] and [`MediaType`] to its `S` marker
//! (see [`SerializeAs`], [`DeserializeAs`], [`SaveAs`] and [`LoadAs`]).
//! A marker only implements what it supports: an animation has a trait only when its marker supports it.
use super::*;
use hexga_encoding::{DeducedExtension, LoadAs, SaveAs};
use std::io::{Read, Write};

#[cfg(feature = "serde")]
impl<T, S> Serialize for AnimationOf<T, S>
where
    for<'a> S: SerializeAs<&'a Self>,
    for<'a> <S as SerializeAs<&'a Self>>::View: Serialize,
{
    fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
    where
        Ser: Serializer,
    {
        S::view(self).serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T, S> Deserialize<'de> for AnimationOf<T, S>
where
    S: DeserializeAs<'de, Self>,
{
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        S::deserialize(deserializer)
    }
}

impl<T, S> MediaType for AnimationOf<T, S>
where
    S: SaveAs<Self>,
{
    fn media_type() -> &'static str {
        S::media_type()
    }
}

impl<T, S> Save for AnimationOf<T, S>
where
    S: SaveAs<Self>,
    Self: CfgSerialize,
{
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        S::save_custom_extensions()
    }

    fn save_to_writer_with_custom_extension<'ext, W>(&self, writer: W, extension: Option<&'ext extension>) -> EncodeResult<DeducedExtension<'ext>>
    where
        W: Write,
    {
        S::save_to_writer_with_custom_extension(self, writer, extension)
    }
}

impl<T, S> Load for AnimationOf<T, S>
where
    S: LoadAs<Self>,
    Self: for<'de> CfgDeserialize<'de>,
{
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        S::load_custom_extensions()
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        Self: Sized,
        R: Read,
    {
        S::load_from_reader_with_custom_extension(reader, extension)
    }
}

/// The default encoding of an animation: the sequence of its frames (`[{ value, duration }]`),
/// saved and loaded with the serde formats only.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[doc(hidden)]
pub struct SerdeAnimation;

impl<G> SaveAs<G> for SerdeAnimation {}
impl<G> LoadAs<G> for SerdeAnimation {}

impl<'a, T> SerializeAs<&'a AnimationOf<T, SerdeAnimation>> for SerdeAnimation {
    type View = &'a [AnimationFrame<T>];
    fn view(animation: &'a AnimationOf<T, SerdeAnimation>) -> Self::View {
        animation.frames()
    }
}

#[cfg(feature = "serde")]
impl<'de, T> DeserializeAs<'de, AnimationOf<T, SerdeAnimation>> for SerdeAnimation
where
    T: Deserialize<'de>,
{
    fn deserialize<De>(deserializer: De) -> Result<AnimationOf<T, SerdeAnimation>, De::Error>
    where
        De: Deserializer<'de>,
    {
        Vec::<AnimationFrame<T>>::deserialize(deserializer).map(AnimationOf::from)
    }
}
