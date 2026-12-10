//! How a grid is formatted (`F`), serialized, saved and loaded (`S`).
//!
//! [`GridOf`] redirects the std fmt traits, serde, [`Save`], [`Load`] and [`MediaType`] to its `F` and `S` markers.
//! A marker only implements what it supports: a grid has a trait only when its marker supports it.
//!
//! This redirection is needed because of the orphan rule: another crate (like `hexga_image`) can't implement
//! `Debug` or `Save` for `GridOf`, but it can implement these policies for its own markers.
//! [`SaveAs`] and [`LoadAs`] come from `hexga_encoding`.
use hexga_compress::CompressNone;
#[cfg(feature = "serde")]
use hexga_compress::{CompressDeserialize, CompressSerialize, Decompressed};
use hexga_encoding::{LoadAs, SaveAs};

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
/// `R` is usually a reference: `SerializeAs<&'a G>`.
pub trait SerializeAs<R> {
    type View;
    fn view(value: R) -> Self::View;
}

/// How a `G` is deserialized.
#[cfg(feature = "serde")]
pub trait DeserializeAs<'de, G> {
    fn deserialize<De>(deserializer: De) -> Result<G, De::Error>
    where
        De: Deserializer<'de>;
}

map_on_std_fmt!(
    ($trait_name :ident) =>
    {
        impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> fmt::$trait_name for GridOf<T, Idx, N, B, E, F, S, A>
        where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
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
impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> Serialize for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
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
impl<'de, T, Idx, const N: usize, B, F, S, A: Allocator, E> Deserialize<'de> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: DeserializeAs<'de, Self>,
{
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        S::deserialize(deserializer)
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> MediaType for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    S: SaveAs<Self>,
{
    fn media_type() -> &'static str {
        S::media_type()
    }
}

impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> Save for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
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

impl<T, Idx, const N: usize, B, F, S, A: Allocator, E> Load for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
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


/// The default formatting of a grid: the values laid out in rows, for every std fmt trait the values implement.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[doc(hidden)]
pub struct FmtGrid;

impl<'a, T, Idx, const N: usize, B, S, A, E> FmtPolicy<&'a GridOf<T, Idx, N, B, E, FmtGrid, S, A>> for FmtGrid
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    A: Allocator + Clone,
{
    type View = GridView<'a, GridOf<T, Idx, N, B, E, FmtGrid, S, A>, T, Idx, N>;
    fn view(grid: &'a GridOf<T, Idx, N, B, E, FmtGrid, S, A>) -> Self::View {
        GridView::new(grid)
    }
}

/// The default encoding of a grid.
///
/// Serialized as `{ size, values }`, with the values in the order of [`BijectionVectorToUsize`] whatever the grid bijection is:
/// the bijection is an implementation detail, it doesn't change the serialized grid.
///
/// `C` is how the values are compressed (see `hexga_compress`). [`CompressNone`] by default: the values as a sequence.
/// With an indexed compression (like `CompressIndexedHash`), `values` is a palette of the unique values and an index per value,
/// much smaller when the values repeat (the tiles of a map...):
///
/// ```ignore
/// let compressed = grid.with_serde::<SerdeGrid<CompressIndexedHash>>();
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[doc(hidden)]
pub struct SerdeGrid<C = CompressNone>(PhantomData<C>);

impl<G, C> SaveAs<G> for SerdeGrid<C> {}
impl<G, C> LoadAs<G> for SerdeGrid<C> {}

/// The view serialized by `SerdeGrid`.
#[doc(hidden)]
pub struct GridSerializeView<'a, G>(pub &'a G);

impl<'a, T, Idx, const N: usize, B, F, A, C, E> SerializeAs<&'a GridOf<T, Idx, N, B, E, F, SerdeGrid<C>, A>> for SerdeGrid<C>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer,
    A: Allocator,
{
    type View = GridSerializeView<'a, GridOf<T, Idx, N, B, E, F, SerdeGrid<C>, A>>;
    fn view(grid: &'a GridOf<T, Idx, N, B, E, F, SerdeGrid<C>, A>) -> Self::View {
        GridSerializeView(grid)
    }
}

#[cfg(feature = "serde")]
impl<'a, T, Idx, const N: usize, B, F, A, C, E> Serialize for GridSerializeView<'a, GridOf<T, Idx, N, B, E, F, SerdeGrid<C>, A>>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer + Serialize,
    B: GridBijection<Idx, N>,
    A: Allocator + Clone,
    C: CompressSerialize<T>,
{
    fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
    where
        Ser: Serializer,
    {
        /// The values in the order of [`BijectionVectorToUsize`], compressed with `C`.
        struct CanonicalValues<'a, G>(&'a G);

        impl<'a, T, Idx, const N: usize, B, F, A, C, E> Serialize for CanonicalValues<'a, GridOf<T, Idx, N, B, E, F, SerdeGrid<C>, A>>
        where
            E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
            Idx: Integer,
            B: GridBijection<Idx, N>,
            A: Allocator + Clone,
            C: CompressSerialize<T>,
        {
            fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
            where
                Ser: Serializer,
            {
                let grid = self.0;
                let size = grid.size();
                C::serialize_iter(
                    (0..grid.len()).map(|index| unsafe {
                        let pos = <BijectionVectorToUsize as BijectionFn<Vector<Idx, N>>>::to_source_unchecked(&size, index);
                        grid.get_unchecked(pos)
                    }),
                    serializer,
                )
            }
        }

        let mut grid = serializer.serialize_struct("Grid", 2)?;
        grid.serialize_field("size", &self.0.size())?;
        grid.serialize_field("values", &CanonicalValues(self.0))?;
        grid.end()
    }
}

#[cfg(feature = "serde")]
impl<'de, T, Idx, const N: usize, B, F, A, C, E> DeserializeAs<'de, GridOf<T, Idx, N, B, E, F, SerdeGrid<C>, A>> for SerdeGrid<C>
where
    E: EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> + Default,
    Idx: Integer + Deserialize<'de>,
    B: GridBijection<Idx, N> + 'static,
    A: Allocator + Clone + Default,
    C: CompressDeserialize<'de, T>,
{
    fn deserialize<De>(deserializer: De) -> Result<GridOf<T, Idx, N, B, E, F, SerdeGrid<C>, A>, De::Error>
    where
        De: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(bound(deserialize = "Idx: Integer + Deserialize<'de>, C: CompressDeserialize<'de, T>"))]
        struct Grid<T, Idx, const N: usize, C>
        where
            Idx: Integer,
        {
            // TODO : Can use the `size` value in json/ron to pre allocate the right among of values in the vector
            // The size is will be deserialized first before the values,
            // then we can give a hint to serde about the size of the vector to alloc when deserializing
            size: Vector<Idx, N>,
            values: Decompressed<T, C>,
        }

        let Grid { size, values } = Grid::<T, Idx, N, C>::deserialize(deserializer)?;
        let values = values.into_values();
        let mut storage = Vec::with_capacity_in(values.len(), A::default());
        storage.extend(values);
        let canonical = GridOf::<T, Idx, N, BijectionVectorToUsize, E, F, SerdeGrid<C>, A>::try_from_vec(size, storage).map_err(serde::de::Error::custom)?;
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
    fn serde_grid_can_compress_the_values() {
        use hexga_compress::CompressIndexedHash;
        use hexga_encoding::markup::*;

        type Compressed = GridOf<int, int, 2, BijectionVectorToUsize, (), FmtGrid, SerdeGrid<CompressIndexedHash>>;

        // The values in the order of `BijectionVectorToUsize`: 1 on the diagonal.
        let grid = Grid2::from_fn(vec2i(3, 2), |p| if p.x == p.y { 1 } else { 0 });
        let compressed: Compressed = grid.clone().with_serde();

        let json = compressed.to_json().unwrap();
        assert_eq!(
            json.split_whitespace().collect::<String>(),
            r#"{"size":[3,2],"values":{"values":[1,0],"indices":[0,1,1,1,0,1]}}"#
        );
        assert_eq!(Compressed::from_json(&json).unwrap(), compressed);

        // The bijection still doesn't change the format.
        let flipped = compressed.clone().with_bijection::<RowMajorYDown>();
        assert_eq!(flipped.to_json().unwrap(), json);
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
