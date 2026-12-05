use super::*;

/*
pub trait InsertV2<K, V = ()> 
{
    type Error;
    type Output;

    fn try_insert(&mut self, key: K, value: V) -> Result<(Self::Output, Option<V>), (Self::Error, V)>;

    /// Insert the (key, value), and retur
    /// n the old value
    fn insert(&mut self, key: K, value: V) -> Option<V> { 
        match  self.try_insert(key, value)
        {
            Ok((_id, old)) => old,
            Err((_err, rejected)) => Some(rejected),
        }
    }
    // -> Option<V> + Self::Extra; // ex; passing an GenID ??
}
*/

/// Insert for associative container like [`HashMap`], [`HashSet`], [`BTreeMap`], [`BTreeSet`].
/// 
/// (Not designed to return an internal ID because the Key is the only ID)
pub trait Insert<K, V = ()> {
    /// Insert the (key, value), and return the old value
    fn insert(&mut self, key: K, value: V) -> Option<V>;
    // -> Option<V> + Self::Extra; // ex; passing an GenID ??
}

/// The value at a key, inserted first when the key is missing.
///
/// Implemented for every collection with [`GetMut`] and [`Insert`].
pub trait GetOrInsert<K>: GetMut<K> {
    /// The value at `key`, inserted with `f` first when the key is missing.
    ///
    /// Panics when the inserted value can't be found back (the collection rejected it).
    fn get_or_insert_with<'a, F>(&'a mut self, key: K, f: F) -> Self::RefMut<'a>
    where
        F: FnOnce() -> Self::Output,
        Self::Output: Sized,
        Self::OutputMut: 'a;

    /// The value at `key`, inserted first when the key is missing.
    ///
    /// Panics when the inserted value can't be found back (the collection rejected it).
    #[inline(always)]
    #[track_caller]
    fn get_or_insert<'a>(&'a mut self, key: K, value: Self::Output) -> Self::RefMut<'a>
    where
        Self::Output: Sized,
        Self::OutputMut: 'a,
    {
        self.get_or_insert_with(key, || value)
    }

    /// The value at `key`, inserted with [`Default::default`] first when the key is missing.
    ///
    /// Panics when the inserted value can't be found back (the collection rejected it).
    #[inline(always)]
    #[track_caller]
    fn get_or_insert_default<'a>(&'a mut self, key: K) -> Self::RefMut<'a>
    where
        Self::Output: Sized + Default,
        Self::OutputMut: 'a,
    {
        self.get_or_insert_with(key, Default::default)
    }
}
impl<K, C> GetOrInsert<K> for C
where
    C: GetMut<K> + Insert<K, <C as CollectionIndex<K>>::Output> + ?Sized,
    C::Output: Sized,
    K: Clone,
{
    #[track_caller]
    fn get_or_insert_with<'a, F>(&'a mut self, key: K, f: F) -> Self::RefMut<'a>
    where
        F: FnOnce() -> Self::Output,
        Self::Output: Sized,
        Self::OutputMut: 'a,
    {
        if self.get(key.clone()).is_none() {
            self.insert(key.clone(), f());
        }
        self.get_mut(key).expect("the value was just inserted")
    }
}

#[cfg(feature = "std")]
impl<K, V, S> Insert<K, V> for HashMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher,
{
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert(key, value)
    }
}
#[cfg(feature = "std")]
impl<K, S> Insert<K, ()> for HashSet<K, S>
where
    K: Eq + Hash,
    S: BuildHasher,
{
    fn insert(&mut self, key: K, _value: ()) -> Option<()> {
        (!self.insert(key)).then_some(())
    }
}

impl<K, V> Insert<K, V> for BTreeMap<K, V>
where
    K: Ord,
{
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert(key, value)
    }
}
impl<K> Insert<K, ()> for BTreeSet<K>
where
    K: Ord,
{
    fn insert(&mut self, key: K, _value: ()) -> Option<()> {
        (!self.insert(key)).then_some(())
    }
}
