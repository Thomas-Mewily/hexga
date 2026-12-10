use super::*;

/// A value read with a [`Sampler`]: a texture, an image... The sampler says how it is read between 2 pixels, and outside of it.
///
/// It dereferences to the value, so the value can be used (and changed) through it.
///
/// Only the value is serialized or saved: it is how the data is stored, the sampler is how it is used. It is the default one
/// ([`Sampler::default`]) when loaded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Sampled<T> {
    pub value: T,
    pub sampler: Sampler,
}

impl<T> Sampled<T> {
    pub const fn new(value: T, sampler: Sampler) -> Self {
        Self { value, sampler }
    }

    /// Same value, read with another sampler (ex: [`Sampler::NEAREST`]).
    pub fn with_sampler(self, sampler: Sampler) -> Self {
        Self { sampler, ..self }
    }
    pub fn set_sampler(&mut self, sampler: Sampler) -> &mut Self {
        self.sampler = sampler;
        self
    }
}

impl<T: CloneHandle> CloneHandle for Sampled<T> {}

impl<T> Deref for Sampled<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
impl<T> DerefMut for Sampled<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

/// Read with the default sampler ([`Sampler::default`]).
impl<T> From<T> for Sampled<T> {
    fn from(value: T) -> Self {
        Self::new(value, Sampler::default())
    }
}

impl<S, T, const N: usize> GetPosition<T, N> for Sampled<S>
where
    S: GetPosition<T, N>,
    T: Number,
{
    fn pos(&self) -> Vector<T, N> {
        self.value.pos()
    }
}
impl<S, T, const N: usize> GetSize<T, N> for Sampled<S>
where
    S: GetSize<T, N>,
    T: Number,
{
    fn size(&self) -> Vector<T, N> {
        self.value.size()
    }
}

impl<T: Load> Load for Sampled<T> {
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        T::load_custom_extensions()
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        Self: Sized,
        R: std::io::Read,
    {
        T::load_from_reader_with_custom_extension(reader, extension).map(Self::from)
    }
}
#[cfg(feature = "serde")]
impl<T: Serialize> Serialize for Sampled<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.value.serialize(serializer)
    }
}

// TODO: how to serialize the sampling ?! 
#[cfg(feature = "serde")]
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Sampled<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        T::deserialize(deserializer).map(Self::from)
    }
}
impl<T: Save> Save for Sampled<T> {
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        T::save_custom_extensions()
    }
    fn save_to_writer_with_custom_extension<'ext, W>(&self, writer: W, extension: Option<&'ext extension>) -> EncodeResult<hexga::encoding::DeducedExtension<'ext>>
    where
        W: std::io::Write,
    {
        self.value.save_to_writer_with_custom_extension(writer, extension)
    }
}
