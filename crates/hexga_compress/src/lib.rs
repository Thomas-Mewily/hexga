#![doc = include_str!("../README.md")]

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::marker::PhantomData;
use std::ops::Deref;

#[cfg(feature = "serde")]
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor},
    ser::SerializeStruct,
};

macro_rules! compress_marker {
    ($(#[$attr:meta])* $name:ident) => {
        $(#[$attr])*
        #[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        pub struct $name;
    };
}

compress_marker!(
    /// No compression: the values as a sequence, `[v0, v1, ...]`.
    CompressNone
);
compress_marker!(
    /// Indexed with a palette (see [`Indexed`]). Finds the unique values with a linear search:
    /// only needs `PartialEq`, but `O(values * unique values)`.
    CompressIndexedEq
);
compress_marker!(
    /// Indexed with a palette (see [`Indexed`]). Finds the unique values with a hash map: `Eq + Hash`.
    CompressIndexedHash
);
compress_marker!(
    /// Indexed with a palette (see [`Indexed`]). Finds the unique values with a binary search: `Ord`.
    CompressIndexedOrd
);
compress_marker!(
    /// Indexed with a palette (see [`Indexed`]). Finds the unique values with a binary search: `PartialOrd`, so it also works for floats.
    ///
    /// A value that can't be compared with itself (`NaN`) is never merged: it gets its own palette entry each time.
    /// Values that compare equal are merged, like `0.0` and `-0.0`.
    CompressIndexedPartialOrd
);

/// Values as a palette of the unique ones (in the order of their first appearance)
/// and, for each value, its index in the palette.
///
/// The palette `P` can be any slice container (`Deref<Target = [T]>`): a `Vec<&T>` borrowing the values
/// when made by [`CompressIndex::index`] ([`Indexed::cloned`] to own them), a `Vec<T>`, a `Box<[T]>`...
///
/// Serialized as `{ palette, indices }` whatever the palette is, the indices with the smallest unsigned integer that fits the palette.
/// Deserializing checks that every index is in the palette.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct Indexed<P> {
    pub values: P,
    pub indices: Vec<usize>,
}

impl<P, T> Indexed<P>
where
    P: Deref<Target = [T]>,
{
    /// The values back, in their original order.
    ///
    /// Panics on an index outside of the palette (only possible when the fields were changed by hand).
    pub fn values<'s>(&'s self) -> impl ExactSizeIterator<Item = &'s T> + 's
    where
        T: 's,
    {
        let palette: &[T] = &self.values;
        self.indices.iter().map(move |&i| &palette[i])
    }
}

impl<'a, T> Indexed<Vec<&'a T>> {
    /// Clones the values of the palette, to own them.
    pub fn cloned(self) -> Indexed<Vec<T>>
    where
        T: Clone,
    {
        Indexed {
            values: self.values.into_iter().cloned().collect(),
            indices: self.indices,
        }
    }
}

impl<T> Indexed<Vec<T>> {
    fn add_new(&mut self, value: T) -> usize {
        self.values.push(value);
        self.values.len() - 1
    }
}

/// Finds the unique values of a slice: the strategy of an indexed compression.
///
/// The palette borrows the values: nothing is cloned.
pub trait CompressIndex<T> {
    fn index<'a, I>(values: I) -> Indexed<Vec<&'a T>>
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>;
}

impl<T> CompressIndex<T> for CompressIndexedEq
where
    T: PartialEq,
{
    fn index<'a, I>(values: I) -> Indexed<Vec<&'a T>>
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>,
    {
        let mut indexed = Indexed::<Vec<&'a T>>::default();
        for value in values {
            let index = match indexed.values.iter().position(|p| *p == value) {
                Some(index) => index,
                None => indexed.add_new(value),
            };
            indexed.indices.push(index);
        }
        indexed
    }
}

impl<T> CompressIndex<T> for CompressIndexedHash
where
    T: Eq + Hash,
{
    fn index<'a, I>(values: I) -> Indexed<Vec<&'a T>>
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>,
    {
        let mut indexed = Indexed::<Vec<&'a T>>::default();
        let mut known = HashMap::<&'a T, usize>::new();
        for value in values {
            let index = *known.entry(value).or_insert_with(|| indexed.add_new(value));
            indexed.indices.push(index);
        }
        indexed
    }
}

/// The index of `value` in the palette, using `sorted` (the palette indices sorted by value) for a binary search.
/// `None` when the comparison can't be trusted.
fn index_sorted<'a, T>(indexed: &mut Indexed<Vec<&'a T>>, sorted: &mut Vec<usize>, value: &'a T, cmp: impl Fn(&T, &T) -> Option<Ordering>) -> usize {
    // Can't be ordered among the others (NaN): never merged.
    if cmp(value, value) != Some(Ordering::Equal) {
        return indexed.add_new(value);
    }
    // An incomparable pair only costs a duplicated palette entry, the indices stay right.
    match sorted.binary_search_by(|&p| cmp(indexed.values[p], value).unwrap_or(Ordering::Less)) {
        Ok(position) => sorted[position],
        Err(position) => {
            let index = indexed.add_new(value);
            sorted.insert(position, index);
            index
        }
    }
}

impl<T> CompressIndex<T> for CompressIndexedOrd
where
    T: Ord,
{
    fn index<'a, I>(values: I) -> Indexed<Vec<&'a T>>
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>,
    {
        let mut indexed = Indexed::<Vec<&'a T>>::default();
        let mut sorted = Vec::new();
        for value in values {
            let index = index_sorted(&mut indexed, &mut sorted, value, |a, b| Some(a.cmp(b)));
            indexed.indices.push(index);
        }
        indexed
    }
}

impl<T> CompressIndex<T> for CompressIndexedPartialOrd
where
    T: PartialOrd,
{
    fn index<'a, I>(values: I) -> Indexed<Vec<&'a T>>
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>,
    {
        let mut indexed = Indexed::<Vec<&'a T>>::default();
        let mut sorted = Vec::new();
        for value in values {
            let index = index_sorted(&mut indexed, &mut sorted, value, |a, b| a.partial_cmp(b));
            indexed.indices.push(index);
        }
        indexed
    }
}

/// How a slice is serialized with a compression marker (see [`CompressNone`], [`CompressIndexedHash`]...).
#[cfg(feature = "serde")]
pub trait CompressSerialize<T> {
    /// The values come from an iterator, so a container can give them in any order (not only a slice).
    fn serialize_iter<'a, I, S>(values: I, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>,
        I::IntoIter: ExactSizeIterator,
        S: Serializer;

    fn serialize<S>(values: &[T], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Self::serialize_iter(values, serializer)
    }
}

/// How a slice serialized with [`CompressSerialize`] is deserialized.
#[cfg(feature = "serde")]
pub trait CompressDeserialize<'de, T> {
    fn deserialize<D>(deserializer: D) -> Result<Vec<T>, D::Error>
    where
        D: Deserializer<'de>;
}

#[cfg(feature = "serde")]
impl<T> CompressSerialize<T> for CompressNone
where
    T: Serialize,
{
    fn serialize_iter<'a, I, S>(values: I, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>,
        I::IntoIter: ExactSizeIterator,
        S: Serializer,
    {
        serializer.collect_seq(values)
    }
}

#[cfg(feature = "serde")]
impl<'de, T> CompressDeserialize<'de, T> for CompressNone
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Vec<T>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Vec::<T>::deserialize(deserializer)
    }
}

/// Every indexed compression shares the same format: `{ palette, indices }`.
#[cfg(feature = "serde")]
macro_rules! impl_compress_indexed {
    ($($name:ident),*) => {
        $(
            impl<T> CompressSerialize<T> for $name
            where
                T: Serialize,
                $name: CompressIndex<T>,
            {
                fn serialize_iter<'a, I, S>(values: I, serializer: S) -> Result<S::Ok, S::Error>
                where
                    T: 'a,
                    I: IntoIterator<Item = &'a T>,
                    I::IntoIter: ExactSizeIterator,
                    S: Serializer,
                {
                    <$name as CompressIndex<T>>::index(values).serialize(serializer)
                }
            }

            impl<'de, T> CompressDeserialize<'de, T> for $name
            where
                T: Deserialize<'de> + Clone,
            {
                fn deserialize<D>(deserializer: D) -> Result<Vec<T>, D::Error>
                where
                    D: Deserializer<'de>,
                {
                    Ok(Indexed::<Vec<T>>::deserialize(deserializer)?.values().cloned().collect())
                }
            }
        )*
    };
}
#[cfg(feature = "serde")]
impl_compress_indexed!(CompressIndexedEq, CompressIndexedHash, CompressIndexedOrd, CompressIndexedPartialOrd);

/// The unsigned integer of the indices: the smallest one that fits the palette.
///
/// It only depends on the palette length, so a format without type information (like bincode) can read the indices back.
#[cfg(feature = "serde")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum IndexWidth {
    U8,
    U16,
    U32,
    U64,
}

#[cfg(feature = "serde")]
impl IndexWidth {
    fn of(palette_len: usize) -> Self {
        match palette_len as u64 {
            0..=0x100 => Self::U8,
            0..=0x1_0000 => Self::U16,
            0..=0x1_0000_0000 => Self::U32,
            _ => Self::U64,
        }
    }
}

/// The serialized names of [`Indexed`] and its fields.
#[cfg(feature = "serde")]
const INDEXED_NAME: &str = "Indexed";
#[cfg(feature = "serde")]
const VALUES_FIELD: &str = "values";
#[cfg(feature = "serde")]
const INDICES_FIELD: &str = "indices";
#[cfg(feature = "serde")]
const INDEXED_FIELDS: &[&str] = &[VALUES_FIELD, INDICES_FIELD];

#[cfg(feature = "serde")]
impl<P, T> Serialize for Indexed<P>
where
    P: Deref<Target = [T]>,
    T: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        struct Indices<'a>(&'a [usize], IndexWidth);
        impl Serialize for Indices<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                let indices = self.0.iter().copied();
                match self.1 {
                    IndexWidth::U8 => serializer.collect_seq(indices.map(|i| i as u8)),
                    IndexWidth::U16 => serializer.collect_seq(indices.map(|i| i as u16)),
                    IndexWidth::U32 => serializer.collect_seq(indices.map(|i| i as u32)),
                    IndexWidth::U64 => serializer.collect_seq(indices.map(|i| i as u64)),
                }
            }
        }

        let palette: &[T] = &self.values;
        let mut state = serializer.serialize_struct(INDEXED_NAME, 2)?;
        state.serialize_field(VALUES_FIELD, palette)?;
        state.serialize_field(INDICES_FIELD, &Indices(&self.indices, IndexWidth::of(palette.len())))?;
        state.end()
    }
}

/// Reads indices of the given width.
#[cfg(feature = "serde")]
struct IndicesSeed(IndexWidth);

#[cfg(feature = "serde")]
impl<'de> DeserializeSeed<'de> for IndicesSeed {
    type Value = Vec<usize>;
    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_seq(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> Visitor<'de> for IndicesSeed {
    type Value = Vec<usize>;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a sequence of indices")
    }
    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        fn read<'de, A, I>(seq: &mut A, indices: &mut Vec<usize>) -> Result<(), A::Error>
        where
            A: SeqAccess<'de>,
            I: Deserialize<'de> + TryInto<usize>,
        {
            while let Some(index) = seq.next_element::<I>()? {
                indices.push(index.try_into().map_err(|_| de::Error::custom("index too big for this platform"))?);
            }
            Ok(())
        }
        // Don't trust the size hint for a big allocation.
        let mut indices = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(4096));
        match self.0 {
            IndexWidth::U8 => read::<A, u8>(&mut seq, &mut indices)?,
            IndexWidth::U16 => read::<A, u16>(&mut seq, &mut indices)?,
            IndexWidth::U32 => read::<A, u32>(&mut seq, &mut indices)?,
            IndexWidth::U64 => read::<A, u64>(&mut seq, &mut indices)?,
        }
        Ok(indices)
    }
}

/// The indexed values, or an error for the first index outside of the palette.
#[cfg(feature = "serde")]
fn checked<P, T, E>(palette: P, indices: Vec<usize>) -> Result<Indexed<P>, E>
where
    P: Deref<Target = [T]>,
    E: de::Error,
{
    match indices.iter().find(|&&i| i >= palette.len()) {
        Some(i) => Err(E::custom(format_args!("index {i} outside of the palette of {} values", palette.len()))),
        None => Ok(Indexed { values: palette, indices }),
    }
}

#[cfg(feature = "serde")]
impl<'de, P, T> Deserialize<'de> for Indexed<P>
where
    P: Deserialize<'de> + Deref<Target = [T]>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        enum Field {
            Values,
            Indices,
        }

        impl<'de> Deserialize<'de> for Field {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                struct FieldVisitor;

                impl<'de> Visitor<'de> for FieldVisitor {
                    type Value = Field;

                    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                        write!(f, "`{VALUES_FIELD}` or `{INDICES_FIELD}`")
                    }

                    fn visit_str<E>(self, field: &str) -> Result<Field, E>
                    where
                        E: de::Error,
                    {
                        match field {
                            VALUES_FIELD => Ok(Field::Values),
                            INDICES_FIELD => Ok(Field::Indices),
                            _ => Err(de::Error::unknown_field(field, INDEXED_FIELDS)),
                        }
                    }
                }

                deserializer.deserialize_identifier(FieldVisitor)
            }
        }

        struct IndexedVisitor<P>(PhantomData<P>);

        impl<'de, P, T> Visitor<'de> for IndexedVisitor<P>
        where
            P: Deserialize<'de> + Deref<Target = [T]>,
        {
            type Value = Indexed<P>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "indexed values `{{ {VALUES_FIELD}, {INDICES_FIELD} }}`")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let palette: P = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let indices = seq
                    .next_element_seed(IndicesSeed(IndexWidth::of(palette.len())))?
                    .ok_or_else(|| de::Error::invalid_length(1, &self))?;
                checked(palette, indices)
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut palette: Option<P> = None;
                let mut indices = None;
                while let Some(field) = map.next_key()? {
                    match field {
                        Field::Values => {
                            if palette.is_some() {
                                return Err(de::Error::duplicate_field(VALUES_FIELD));
                            }
                            palette = Some(map.next_value()?);
                        }
                        Field::Indices => {
                            if indices.is_some() {
                                return Err(de::Error::duplicate_field(INDICES_FIELD));
                            }
                            // A map comes from a self-describing format: any integer width can be read as `u64`.
                            let width = palette.as_ref().map_or(IndexWidth::U64, |p| IndexWidth::of(p.len()));
                            indices = Some(map.next_value_seed(IndicesSeed(width))?);
                        }
                    }
                }
                let palette = palette.ok_or_else(|| de::Error::missing_field(VALUES_FIELD))?;
                let indices = indices.ok_or_else(|| de::Error::missing_field(INDICES_FIELD))?;
                checked(palette, indices)
            }
        }

        deserializer.deserialize_struct(INDEXED_NAME, INDEXED_FIELDS, IndexedVisitor(PhantomData))
    }
}

/// Serializes a slice with the compression `C`.
///
/// ```ignore
/// serde_json::to_string(&Compressed::<_, CompressIndexedHash>::new(&tiles))
/// ```
pub struct Compressed<'a, T, C = CompressNone> {
    pub values: &'a [T],
    marker: PhantomData<C>,
}

impl<'a, T, C> Compressed<'a, T, C> {
    pub const fn new(values: &'a [T]) -> Self {
        Self { values, marker: PhantomData }
    }
}
impl<'a, T, C> Clone for Compressed<'a, T, C> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, T, C> Copy for Compressed<'a, T, C> {}
impl<'a, T, C> fmt::Debug for Compressed<'a, T, C>
where
    T: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Compressed").field(&self.values).finish()
    }
}

#[cfg(feature = "serde")]
impl<'a, T, C> Serialize for Compressed<'a, T, C>
where
    C: CompressSerialize<T>,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        C::serialize(self.values, serializer)
    }
}

/// Values deserialized with the compression `C` (see [`Compressed`]).
pub struct Decompressed<T, C = CompressNone> {
    pub values: Vec<T>,
    marker: PhantomData<C>,
}

impl<T, C> Decompressed<T, C> {
    pub const fn new(values: Vec<T>) -> Self {
        Self { values, marker: PhantomData }
    }
    pub fn into_values(self) -> Vec<T> {
        self.values
    }
}
impl<T, C> From<Decompressed<T, C>> for Vec<T> {
    fn from(decompressed: Decompressed<T, C>) -> Self {
        decompressed.values
    }
}
impl<T, C> Deref for Decompressed<T, C> {
    type Target = [T];
    fn deref(&self) -> &Self::Target {
        &self.values
    }
}
impl<T, C> Clone for Decompressed<T, C>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self::new(self.values.clone())
    }
}
impl<T, C> PartialEq for Decompressed<T, C>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values
    }
}
impl<T, C> fmt::Debug for Decompressed<T, C>
where
    T: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Decompressed").field(&self.values).finish()
    }
}

#[cfg(feature = "serde")]
impl<'de, T, C> Deserialize<'de> for Decompressed<T, C>
where
    C: CompressDeserialize<'de, T>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        C::deserialize(deserializer).map(Self::new)
    }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use super::*;

    fn json<C: CompressSerialize<T>, T>(values: &[T]) -> String {
        serde_json::to_string(&Compressed::<T, C>::new(values)).unwrap()
    }
    fn from_json<C, T>(json: &str) -> Vec<T>
    where
        C: for<'de> CompressDeserialize<'de, T>,
    {
        serde_json::from_str::<Decompressed<T, C>>(json).unwrap().into_values()
    }

    #[test]
    fn none_is_a_plain_sequence() {
        let values = [3, 1, 3];
        assert_eq!(json::<CompressNone, _>(&values), "[3,1,3]");
        assert_eq!(from_json::<CompressNone, i32>("[3,1,3]"), values);
    }

    #[test]
    fn every_indexed_strategy_gives_the_same_palette() {
        let values = [5, 2, 5, 5, 9, 2];
        let expected = r#"{"values":[5,2,9],"indices":[0,1,0,0,2,1]}"#;
        assert_eq!(json::<CompressIndexedEq, _>(&values), expected);
        assert_eq!(json::<CompressIndexedHash, _>(&values), expected);
        assert_eq!(json::<CompressIndexedOrd, _>(&values), expected);
        assert_eq!(json::<CompressIndexedPartialOrd, _>(&values), expected);
        assert_eq!(from_json::<CompressIndexedHash, i32>(expected), values);
    }

    #[test]
    fn empty() {
        let empty: [u8; 0] = [];
        let json = json::<CompressIndexedOrd, _>(&empty);
        assert_eq!(json, r#"{"values":[],"indices":[]}"#);
        assert!(from_json::<CompressIndexedOrd, u8>(&json).is_empty());
    }

    #[test]
    fn nan_is_never_merged() {
        let values = [1.5f32, f32::NAN, 1.5, f32::NAN];
        let indexed = CompressIndexedPartialOrd::index(&values);
        assert_eq!(indexed.indices, [0, 1, 0, 2]);
        let back: Vec<f32> = indexed.cloned().values().copied().collect();
        assert_eq!(back[0], 1.5);
        assert!(back[1].is_nan() && back[3].is_nan());
    }

    #[test]
    fn the_palette_can_be_borrowed_or_owned() {
        let values = ['a', 'b', 'a'];
        let borrowed: Indexed<Vec<&char>> = CompressIndexedOrd::index(&values);
        let owned: Indexed<Vec<char>> = borrowed.clone().cloned();
        assert_eq!(owned, Indexed { values: vec!['a', 'b'], indices: vec![0, 1, 0] });
        assert!(owned.values().eq(&values));

        // Same format whatever the palette is.
        let json = serde_json::to_string(&borrowed).unwrap();
        assert_eq!(json, serde_json::to_string(&owned).unwrap());
        let boxed: Indexed<Box<[char]>> = serde_json::from_str(&json).unwrap();
        assert!(boxed.values().eq(&values));
        assert!(serde_json::from_str::<Indexed<Vec<char>>>(r#"{"values":[],"indices":[0]}"#).is_err());
    }

    #[test]
    fn the_index_width_fits_the_palette() {
        // 300 unique values: the indices need u16.
        let values: Vec<u32> = (0..600).map(|i| i % 300).collect();
        let indexed_u16 = bincode::serialize(&Compressed::<_, CompressIndexedHash>::new(&values)).unwrap();
        let back: Decompressed<u32, CompressIndexedHash> = bincode::deserialize(&indexed_u16).unwrap();
        assert_eq!(back.values, values);
        // Palette (8 bytes of length + 300 * 4) + indices (8 bytes of length + 600 * 2).
        assert_eq!(indexed_u16.len(), 8 + 300 * 4 + 8 + 600 * 2);
    }

    /// Round trips `unique` distinct `u32` values (each repeated twice) through `to_tmp_bin` / `from_tmp_bin_bytes`,
    /// and checks the indices are written with `index_bytes` bytes each.
    fn tmp_bin_round_trip(unique: u32, index_bytes: usize) {
        use hexga_encoding::markup::{FromTmpBin, ToTmpBin};

        let values: Vec<u32> = (0..unique * 2).map(|i| i % unique).collect();
        let bin = Compressed::<_, CompressIndexedHash>::new(&values).to_tmp_bin().unwrap();
        // Palette (8 bytes of length + 4 per value) + indices (8 bytes of length + `index_bytes` per index).
        assert_eq!(bin.len(), 8 + unique as usize * 4 + 8 + values.len() * index_bytes, "{unique} unique values");

        let back = Decompressed::<u32, CompressIndexedHash>::from_tmp_bin_bytes(&bin).unwrap();
        assert_eq!(back.values, values, "{unique} unique values");

        // Also as the raw `Indexed`.
        let indexed: Indexed<Vec<u32>> = Indexed::from_tmp_bin_bytes(&bin).unwrap();
        assert_eq!(indexed.values.len(), unique as usize);
        assert_eq!(indexed.to_tmp_bin().unwrap(), bin);
    }

    #[test]
    fn tmp_bin_empty() {
        tmp_bin_round_trip(0, 1);
    }

    #[test]
    fn tmp_bin_u8_indices() {
        tmp_bin_round_trip(1, 1);
        tmp_bin_round_trip(0x100, 1); // Last palette size for `u8`: indices 0..=255.
    }

    #[test]
    fn tmp_bin_u16_indices() {
        tmp_bin_round_trip(0x100 + 1, 2);
        tmp_bin_round_trip(0x1_0000, 2); // Last palette size for `u16`.
    }

    #[test]
    fn tmp_bin_u32_indices() {
        tmp_bin_round_trip(0x1_0000 + 1, 4);
    }
    // `u64` indices need more than 2^32 unique values: too big to test.

    #[test]
    fn tmp_bin_wrong_width_is_an_error() {
        use hexga_encoding::markup::{FromTmpBin, ToTmpBin};

        // A palette of 300 values expects u16 indices: u8 ones are too short.
        let palette: Vec<u32> = (0..300).collect();
        let bin = (&palette, vec![0u8, 1, 255]).to_tmp_bin().unwrap();
        assert!(Indexed::<Vec<u32>>::from_tmp_bin_bytes(&bin).is_err());
        // Written as u16: fine.
        let bin = (&palette, vec![0u16, 1, 299]).to_tmp_bin().unwrap();
        let indexed = Indexed::<Vec<u32>>::from_tmp_bin_bytes(&bin).unwrap();
        assert_eq!(indexed.indices, [0, 1, 299]);
    }

    #[test]
    fn indexed_is_smaller_when_the_values_repeat() {
        let tiles: Vec<u64> = (0..1000).map(|i| if i % 7 == 0 { 42 } else { 0 }).collect();
        let none = bincode::serialize(&Compressed::<_, CompressNone>::new(&tiles)).unwrap();
        let indexed = bincode::serialize(&Compressed::<_, CompressIndexedOrd>::new(&tiles)).unwrap();
        assert!(indexed.len() * 6 < none.len(), "{} vs {}", indexed.len(), none.len());
        let back: Decompressed<u64, CompressIndexedOrd> = bincode::deserialize(&indexed).unwrap();
        assert_eq!(back.values, tiles);
    }

    #[test]
    fn ron_round_trip() {
        let values = vec![String::from("grass"), String::from("water"), String::from("grass")];
        let ron = ron::to_string(&Compressed::<_, CompressIndexedEq>::new(&values)).unwrap();
        let back: Decompressed<String, CompressIndexedEq> = ron::from_str(&ron).unwrap();
        assert_eq!(back.values, values);
    }

    #[test]
    fn indices_can_come_before_the_palette() {
        assert_eq!(from_json::<CompressIndexedHash, char>(r#"{"indices":[1,0,1],"values":["a","b"]}"#), ['b', 'a', 'b']);
    }

    #[test]
    fn an_index_outside_of_the_palette_is_an_error() {
        let result = serde_json::from_str::<Decompressed<u8, CompressIndexedHash>>(r#"{"values":[7],"indices":[0,1]}"#);
        assert!(result.unwrap_err().to_string().contains("outside of the palette"));
    }
}
