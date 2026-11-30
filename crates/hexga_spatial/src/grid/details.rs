//! How a grid is formatted (`F`), serialized, saved and loaded (`S`).
//!
//! [`GridOf`] redirects the std fmt traits, serde, [`Save`], [`Load`] and [`MediaType`] to its `F` and `S` markers.
//! A marker only implements what it supports: a grid has a trait only when its marker supports it.
//!
//! This redirection is needed because of the orphan rule: another crate (like `hexga_image`) can't implement
//! `Debug` or `Save` for `GridOf`, but it can implement these policies for its own markers.
//! [`SavePolicy`] and [`LoadPolicy`] come from `hexga_encoding`.
use hexga_encoding::{LoadPolicy, SavePolicy};

use super::*;
use std::io::{Read, Write};

/// Redirects formatting to a view built from the value.
///
/// The view implements the std fmt traits it supports (all of them, some or none).
/// `R` is usually a reference: `FmtPolicy<&'a G>`.
pub trait FmtPolicy<R> {
    type View;
    fn view(value: R) -> Self::View;
}

/// Redirects [`Serialize`] to a view built from the value.
///
/// `R` is usually a reference: `SerializePolicy<&'a G>`.
pub trait SerializePolicy<R> {
    type View;
    fn view(value: R) -> Self::View;
}

/// How a `G` is deserialized.
#[cfg(feature = "serde")]
pub trait DeserializePolicy<'de, G> {
    fn deserialize<De>(deserializer: De) -> Result<G, De::Error>
    where
        De: Deserializer<'de>;
}

map_on_std_fmt!(
    ($trait_name :ident) =>
    {
        impl<T, Idx, const N: usize, B, F, S, A: Allocator> fmt::$trait_name for GridOf<T, Idx, N, B, F, S, A>
        where
            Idx: Integer,
            for<'a> F: FmtPolicy<&'a Self>,
            for<'a> <F as FmtPolicy<&'a Self>>::View: fmt::$trait_name,
        {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::$trait_name::fmt(&F::view(self), f)
            }
        }
    }
);

#[cfg(feature = "serde")]
impl<T, Idx, const N: usize, B, F, S, A: Allocator> Serialize for GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    for<'a> S: SerializePolicy<&'a Self>,
    for<'a> <S as SerializePolicy<&'a Self>>::View: Serialize,
{
    fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
    where
        Ser: Serializer,
    {
        S::view(self).serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T, Idx, const N: usize, B, F, S, A: Allocator> Deserialize<'de> for GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    S: DeserializePolicy<'de, Self>,
{
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        S::deserialize(deserializer)
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator> MediaType for GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    S: SavePolicy<Self>,
{
    fn media_type() -> &'static str {
        S::media_type()
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator> Save for GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    S: SavePolicy<Self>,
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

impl<T, Idx, const N: usize, B, F, S, A: Allocator> Load for GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    S: LoadPolicy<Self>,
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


/// The default formatting of a grid: the values laid out in rows, for every std fmt trait the values implement.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[doc(hidden)]
pub struct FmtGrid;

impl<'a, T, Idx, const N: usize, B, S, A> FmtPolicy<&'a GridOf<T, Idx, N, B, FmtGrid, S, A>> for FmtGrid
where
    Idx: Integer,
    B: GridBijection<Idx, N>,
    A: Allocator + Clone,
{
    type View = GridView<'a, GridOf<T, Idx, N, B, FmtGrid, S, A>, T, Idx, N>;
    fn view(grid: &'a GridOf<T, Idx, N, B, FmtGrid, S, A>) -> Self::View {
        grid.view()
    }
}

/// The default encoding of a grid.
///
/// Serialized as `{ size, values }`, with the values in the order of [`BijectionVectorToUsize`] whatever the grid bijection is:
/// the bijection is an implementation detail, it doesn't change the serialized grid.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[doc(hidden)]
pub struct SerdeGrid;

impl<G> SavePolicy<G> for SerdeGrid {}
impl<G> LoadPolicy<G> for SerdeGrid {}

/// The view serialized by `SerdeGrid`.
#[doc(hidden)]
pub struct GridSerializeView<'a, G>(pub &'a G);

impl<'a, T, Idx, const N: usize, B, F, A> SerializePolicy<&'a GridOf<T, Idx, N, B, F, SerdeGrid, A>> for SerdeGrid
where
    Idx: Integer,
    A: Allocator,
{
    type View = GridSerializeView<'a, GridOf<T, Idx, N, B, F, SerdeGrid, A>>;
    fn view(grid: &'a GridOf<T, Idx, N, B, F, SerdeGrid, A>) -> Self::View {
        GridSerializeView(grid)
    }
}

#[cfg(feature = "serde")]
impl<'a, T, Idx, const N: usize, B, F, A> Serialize for GridSerializeView<'a, GridOf<T, Idx, N, B, F, SerdeGrid, A>>
where
    Idx: Integer + Serialize,
    T: Serialize,
    B: GridBijection<Idx, N>,
    A: Allocator + Clone,
{
    fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
    where
        Ser: Serializer,
    {
        /// The values in the order of [`BijectionVectorToUsize`].
        struct CanonicalValues<'a, G>(&'a G);

        impl<'a, T, Idx, const N: usize, B, F, A> Serialize for CanonicalValues<'a, GridOf<T, Idx, N, B, F, SerdeGrid, A>>
        where
            Idx: Integer,
            T: Serialize,
            B: GridBijection<Idx, N>,
            A: Allocator + Clone,
        {
            fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
            where
                Ser: Serializer,
            {
                let grid = self.0;
                let size = grid.size();
                serializer.collect_seq((0..grid.len()).map(|index| unsafe {
                    let pos = <BijectionVectorToUsize as BijectionFn<Vector<Idx, N>>>::to_source_unchecked(&size, index);
                    grid.get_unchecked(pos)
                }))
            }
        }

        let mut grid = serializer.serialize_struct("Grid", 2)?;
        grid.serialize_field("size", &self.0.size())?;
        grid.serialize_field("values", &CanonicalValues(self.0))?;
        grid.end()
    }
}

#[cfg(feature = "serde")]
impl<'de, T, Idx, const N: usize, B, F, A> DeserializePolicy<'de, GridOf<T, Idx, N, B, F, SerdeGrid, A>> for SerdeGrid
where
    Idx: Integer + Deserialize<'de>,
    T: Deserialize<'de>,
    B: GridBijection<Idx, N> + 'static,
    A: Allocator + Clone + Default,
{
    fn deserialize<De>(deserializer: De) -> Result<GridOf<T, Idx, N, B, F, SerdeGrid, A>, De::Error>
    where
        De: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Grid<T, Idx, const N: usize>
        where
            Idx: Integer,
        {
            // TODO : Can use the `size` value in json/ron to pre allocate the right among of values in the vector
            // The size is will be deserialized first before the values,
            // then we can give a hint to serde about the size of the vector to alloc when deserializing
            size: Vector<Idx, N>,
            values: Vec<T>,
        }

        let Grid { size, values } = Grid::deserialize(deserializer)?;
        let mut storage = Vec::with_capacity_in(values.len(), A::default());
        storage.extend(values);
        let canonical = GridOf::<T, Idx, N, BijectionVectorToUsize, F, SerdeGrid, A>::try_from_vec(size, storage).map_err(serde::de::Error::custom)?;
        Ok(canonical.with_bijection::<B>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_is_unchanged() {
        let grid = Grid2::from_fn(vec2i(2, 2), |p| p.x + 10 * p.y);
        assert_eq!(format!("{:?}", grid), "\n10 11 \n 0  1 \nsize: (2, 2)\n");
        // The memory layout doesn't change the printing.
        assert_eq!(format!("{:?}", grid.clone().with_bijection::<RowMajorYDown>()), format!("{:?}", grid));
    }

    #[test]
    fn every_fmt_trait_is_redirected() {
        let grid = Grid2::<u8>::from_fn(vec2i(2, 1), |p| 250 + p.x as u8);
        assert_eq!(format!("{:x}", grid), "\nfa fb \nsize: (2, 1)\n");
        assert_eq!(format!("{}", grid), "\n250 251 \nsize: (2, 1)\n");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_ignores_the_bijection() {
        use hexga_encoding::markup::*;

        let grid = Grid2::from_fn(vec2i(3, 2), |p| p.x + 10 * p.y);
        let flipped = grid.clone().with_bijection::<RowMajorYDown>();

        let json = grid.to_json().unwrap();
        assert_eq!(flipped.to_json().unwrap(), json);

        // Same format as before: `{ size, values }`, the values in the order of `BijectionVectorToUsize`.
        #[derive(Serialize)]
        struct Grid<'a> {
            size: Vec2i,
            values: &'a [int],
        }
        assert_eq!(json, Grid { size: grid.size(), values: grid.values() }.to_json().unwrap());

        let back: GridOf<int, int, 2, RowMajorYDown> = GridOf::from_json(&json).unwrap();
        assert_eq!(back, flipped);
        let back: Grid2<int> = Grid2::from_json(&json).unwrap();
        assert_eq!(back, grid);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn save_and_load_use_serde_by_default() {
        let grid = Grid2::from_fn(vec2i(3, 2), |p| p.x + 10 * p.y);
        let (bytes, _) = grid.save_to_bytes_with_extension(Some("ron")).unwrap();
        let back = Grid2::<int>::load_from_bytes_with_extension(&bytes, Some("ron")).unwrap();
        assert_eq!(back, grid);
    }
}
