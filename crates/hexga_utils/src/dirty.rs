use super::*;
use hexga_time::prelude::*;
use hexga_encoding::prelude::*;
use std::hash::{DefaultHasher, Hasher};

pub mod prelude {
    pub use super::traits::*;
    pub use super::Dirty;
}

pub mod traits {
    pub use super::{DirtyGeneration, DirtyHashCache, DirtyFlags, IsDirty, SetDirty, TimeLastUndirty};
}

trait_marker!(pub trait DirtyFlags : IsDirty + SetDirty);

pub trait IsDirty {
    fn is_dirty(&self) -> bool;
    fn is_not_dirty(&self) -> bool {
        !self.is_dirty()
    }
}
pub trait SetDirty 
{
    fn set_dirty(&mut self, used: bool) -> &mut Self;

    fn mark_dirty(&mut self) -> &mut Self {
        self.set_dirty(true)
    }
    fn undirty(&mut self) -> &mut Self {
        self.set_dirty(false)
    }

    /// Call a function if the value is dirty, and undirty it after the function call.
    fn undirty_lazy<F, R>(&mut self, f: F) -> Option<R>
    where
        F: FnOnce(&mut Self::Target) -> R,
        Self: IsDirty + DerefMut,
    {
        if self.is_not_dirty() {
            return None;
        }

        let r = f(self.deref_mut());
        self.undirty();
        Some(r)
    }
}

/// A value that is automatically marked as dirty when mutated (using [`DerefMut`]).
///
/// The policy `P` own the dirty flag, and can track more things when the flag is set (see the `DirtyPolicy*` types).
/// The policy is never serialized.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dirty<T, P = DirtyPolicyNone> {
    value: T,
    policy: P,
}

/// A [`Dirty`] value that remember when it was changed for the last time (see [`TimeLastChange`]).
pub type DirtyTime<T> = Dirty<T, DirtyPolicyTimeChange>;
/// A [`Dirty`] value that remember when it was undirtied (ex: saved) for the last time (see [`TimeLastUndirty`]).
pub type DirtyTimeUndirty<T> = Dirty<T, DirtyPolicyTimeUndirty>;
/// A [`Dirty`] value that cache the hash of its value when it was changed for the last time (see [`DirtyHashCache::dirty_hash`]).
///
/// `H` is the type of the hash (see [`DirtyHashCache::dirty_hash`]).
pub type DirtyHash<T, H = DirtyHashValue> = Dirty<T, DirtyPolicyHash<H>>;

impl<T: Load, P: SetDirty + Default> LoadFrom for Dirty<T, P>
where
    for<'de> Self: CfgDeserialize<'de>,
{
    type Source = T;
}

impl<T: Save, P> SaveInto for Dirty<T, P>
where
    Self: CfgSerialize,
{
    type Output = T;

    fn as_save(&self) -> &Self::Output {
        &self.value
    }
}

/// Only the value is serialized.
#[cfg(feature = "serde")]
impl<T: Serialize, P> Serialize for Dirty<T, P> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.value.serialize(serializer)
    }
}

/// The deserialized value is dirty.
#[cfg(feature = "serde")]
impl<'de, T: Deserialize<'de>, P> Deserialize<'de> for Dirty<T, P>
where
    P: SetDirty + Default,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = T::deserialize(deserializer)?;
        Ok(Self::new_dirty(value))
    }
}

impl<T, P> PartialEq for Dirty<T, P>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}
impl<T, P> Eq for Dirty<T, P> where T: Eq {}
impl<T, P> PartialOrd for Dirty<T, P>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.value.partial_cmp(&other.value)
    }
}
impl<T, P> Ord for Dirty<T, P>
where
    T: Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}
impl<T, P> Hash for Dirty<T, P>
where
    T: Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}
impl<T, P> From<T> for Dirty<T, P>
where
    P: SetDirty + Default,
{
    fn from(value: T) -> Self {
        Self::new_dirty(value)
    }
}

impl<T, P> Dirty<T, P>
where
    P: SetDirty + Default,
{
    pub fn new(value: T, dirty: bool) -> Self {
        let mut policy = P::default();
        policy.set_dirty(dirty);
        Self { value, policy }
    }
    pub fn new_dirty(value: T) -> Self {
        Self::new(value, true)
    }
    pub fn new_undirty(value: T) -> Self {
        Self::new(value, false)
    }
}
impl<T, P> Dirty<T, P> {
    pub fn policy(&self) -> &P {
        &self.policy
    }

    pub fn into_value(self) -> T {
        self.value
    }
    pub fn into_value_and_used(self) -> (T, bool)
    where
        P: IsDirty,
    {
        let dirty = self.policy.is_dirty();
        (self.value, dirty)
    }
}
/// [`DirtyPolicyHash`] must be the outermost policy (it can wrap any other policy).
impl<T, H, P> DirtyHashCache for Dirty<T, DirtyPolicyHash<H, P>>
where
    T: Hash,
    H: From<u64> + Clone,
{
    type Hash = H;

    /// The hash of the value, computed with the [`DefaultHasher`].
    ///
    /// Cached, and computed again only if the dirty flag was set (dirty or undirty) since the last call.
    fn dirty_hash(&mut self) -> Self::Hash {
        let value = &self.value;
        self.policy
            .hash
            .get_or_insert_with(|| {
                let mut hasher = DefaultHasher::new();
                value.hash(&mut hasher);
                hasher.finish().into()
            })
            .clone()
    }

    fn dirty_hash_cached(&self) -> Option<Self::Hash> {
        self.policy.hash.clone()
    }
}

impl<T, P> Deref for Dirty<T, P> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
impl<T, P> DerefMut for Dirty<T, P>
where
    P: SetDirty,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.policy.mark_dirty();
        &mut self.value
    }
}
impl<T, P> IsDirty for Dirty<T, P>
where
    P: IsDirty,
{
    fn is_dirty(&self) -> bool {
        self.policy.is_dirty()
    }
}
impl<T, P> SetDirty for Dirty<T, P>
where
    P: SetDirty,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.policy.set_dirty(used);
        self
    }
}
impl<T, P> TimeLastChange for Dirty<T, P>
where
    P: TimeLastChange,
{
    fn last_change(&self) -> Time {
        self.policy.last_change()
    }
}
impl<T, P> TimeLastUndirty for Dirty<T, P>
where
    P: TimeLastUndirty,
{
    fn last_time_undirty(&self) -> Time {
        self.policy.last_time_undirty()
    }
}
impl<T, P> DirtyGeneration for Dirty<T, P>
where
    P: DirtyGeneration,
{
    fn dirty_generation(&self) -> DirtyGen {
        self.policy.dirty_generation()
    }
}

/// A value that knows when it was undirtied (ex: saved) for the last time.
pub trait TimeLastUndirty {
    /// When the value was initialized or undirtied for the last time (see [`TimeNow::since_launch`]).
    fn last_time_undirty(&self) -> Time;

    /// The duration since the value was initialized or undirtied for the last time.
    fn duration_since_undirty(&self) -> Duration {
        self.last_time_undirty().elapsed_since_launch()
    }
}

pub type DirtyGen = u64;

/// The default type of the hash of a [`DirtyHash`] value (see [`DirtyPolicyHash`]).
pub type DirtyHashValue = u64;

/// Counter of changes.
pub trait DirtyGeneration {
    /// Incremented (wrapping) each time the value is changed (marked dirty).
    fn dirty_generation(&self) -> DirtyGen;
}

/// A cached hash of a value (see [`DirtyPolicyHash`]).
pub trait DirtyHashCache {
    type Hash;
    /// The hash of the value, computed again if needed.
    fn dirty_hash(&mut self) -> Self::Hash;
    /// The cached hash of the value. `None`: the hash need to be computed again (see [`Self::dirty_hash`]).
    fn dirty_hash_cached(&self) -> Option<Self::Hash>;
}

/// The default dirty policy: only a dirty flag.
///
/// The other policies wrap another policy (this one by default), so they can be composed
/// while having only one dirty flag: ex `DirtyPolicyGeneration<DirtyPolicyTimeChange>`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct DirtyPolicyNone {
    dirty: bool,
}
impl IsDirty for DirtyPolicyNone {
    fn is_dirty(&self) -> bool {
        self.dirty
    }
}
impl SetDirty for DirtyPolicyNone {
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.dirty = used;
        self
    }
}
/// The dirty flag.
impl Deref for DirtyPolicyNone {
    type Target = bool;
    fn deref(&self) -> &Self::Target {
        &self.dirty
    }
}
impl DerefMut for DirtyPolicyNone {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dirty
    }
}

/// Remember when the value was changed (marked dirty) for the last time.
#[derive(Clone, Copy, Debug)]
pub struct DirtyPolicyTimeChange<P = DirtyPolicyNone> {
    inner: P,
    time: Time,
}
impl<P> Default for DirtyPolicyTimeChange<P>
where
    P: Default,
{
    fn default() -> Self {
        Self {
            inner: P::default(),
            time: Time::since_launch(),
        }
    }
}
impl<P> SetDirty for DirtyPolicyTimeChange<P>
where
    P: SetDirty,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        if used {
            self.time = Time::since_launch();
        }
        self.inner.set_dirty(used);
        self
    }
}
impl<P> TimeLastChange for DirtyPolicyTimeChange<P> {
    fn last_change(&self) -> Time {
        self.time
    }
}

/// Remember when the value was undirtied (ex: saved) for the last time.
#[derive(Clone, Copy, Debug)]
pub struct DirtyPolicyTimeUndirty<P = DirtyPolicyNone> {
    inner: P,
    time: Time,
}
impl<P> Default for DirtyPolicyTimeUndirty<P>
where
    P: Default,
{
    fn default() -> Self {
        Self {
            inner: P::default(),
            time: Time::since_launch(),
        }
    }
}
impl<P> SetDirty for DirtyPolicyTimeUndirty<P>
where
    P: SetDirty,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        if !used {
            self.time = Time::since_launch();
        }
        self.inner.set_dirty(used);
        self
    }
}
impl<P> TimeLastUndirty for DirtyPolicyTimeUndirty<P> {
    fn last_time_undirty(&self) -> Time {
        self.time
    }
}

/// Invalidate the hash of the value each time the dirty flag is set (dirty or undirty).
/// The hash is computed again lazily (see [`DirtyHashCache::dirty_hash`]),
/// because the value is only mutated after being marked dirty.
///
/// `H` is the type of the hash (see [`DirtyHashCache::dirty_hash`]).
///
/// Must be the outermost policy to get [`DirtyHashCache`] on the [`Dirty`] value
/// (ex: `DirtyPolicyHash<H, DirtyPolicyGeneration>`, not `DirtyPolicyGeneration<DirtyPolicyHash>`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DirtyPolicyHash<H = DirtyHashValue, P = DirtyPolicyNone> {
    inner: P,
    hash: Option<H>,
}
// Not derived: the hash type don't need to impl Default
impl<H, P> Default for DirtyPolicyHash<H, P>
where
    P: Default,
{
    fn default() -> Self {
        Self {
            inner: P::default(),
            hash: None,
        }
    }
}
impl<H, P> SetDirty for DirtyPolicyHash<H, P>
where
    P: SetDirty,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.hash = None;
        self.inner.set_dirty(used);
        self
    }
}
/// Increment a generation (wrapping) each time the value is changed (marked dirty).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct DirtyPolicyGeneration<P = DirtyPolicyNone> {
    inner: P,
    generation: DirtyGen,
}
impl<P> SetDirty for DirtyPolicyGeneration<P>
where
    P: SetDirty,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        if used {
            self.generation = self.generation.wrapping_add(1);
        }
        self.inner.set_dirty(used);
        self
    }
}
impl<P> DirtyGeneration for DirtyPolicyGeneration<P> {
    fn dirty_generation(&self) -> DirtyGen {
        self.generation
    }
}

/// Forward the traits of the inner policy, so the policies can be composed, and deref to it.
///
/// The inner policy (in the `inner` field) must be the generic parameter `P`.
macro_rules! forward_dirty_policy {
    // Deref to the inner policy
    (@ Deref, [$($params:ident),*] $policy:ty) => {
        impl<$($params),*> Deref for $policy {
            type Target = P;
            fn deref(&self) -> &Self::Target {
                &self.inner
            }
        }
        impl<$($params),*> DerefMut for $policy {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.inner
            }
        }
    };
    (@ IsDirty, [$($params:ident),*] $policy:ty) => {
        impl<$($params),*> IsDirty for $policy
        where
            P: IsDirty,
        {
            fn is_dirty(&self) -> bool {
                self.inner.is_dirty()
            }
        }
    };
    (@ TimeLastChange, [$($params:ident),*] $policy:ty) => {
        impl<$($params),*> TimeLastChange for $policy
        where
            P: TimeLastChange,
        {
            fn last_change(&self) -> Time {
                self.inner.last_change()
            }
        }
    };
    (@ TimeLastUndirty, [$($params:ident),*] $policy:ty) => {
        impl<$($params),*> TimeLastUndirty for $policy
        where
            P: TimeLastUndirty,
        {
            fn last_time_undirty(&self) -> Time {
                self.inner.last_time_undirty()
            }
        }
    };
    (@ DirtyGeneration, [$($params:ident),*] $policy:ty) => {
        impl<$($params),*> DirtyGeneration for $policy
        where
            P: DirtyGeneration,
        {
            fn dirty_generation(&self) -> DirtyGen {
                self.inner.dirty_generation()
            }
        }
    };
    // `$params` is the bracketed list of generic parameters, kept as a single token tree
    // so it can be repeated for each forwarded trait.
    ($params:tt $policy:ty: $($forward:ident),*) => {
        forward_dirty_policy!(@ Deref, $params $policy);
        forward_dirty_policy!(@ IsDirty, $params $policy);
        $(forward_dirty_policy!(@ $forward, $params $policy);)*
    };
}
forward_dirty_policy!([P] DirtyPolicyTimeChange<P>: TimeLastUndirty, DirtyGeneration);
forward_dirty_policy!([P] DirtyPolicyTimeUndirty<P>: TimeLastChange, DirtyGeneration);
forward_dirty_policy!([H, P] DirtyPolicyHash<H, P>: TimeLastChange, TimeLastUndirty, DirtyGeneration);
forward_dirty_policy!([P] DirtyPolicyGeneration<P>: TimeLastChange, TimeLastUndirty);

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_encoding::{LoadExtension, SaveExtension};

    #[test]
    fn load_and_save_as_value() {
        let value = Dirty::<String>::new_undirty("hello".to_owned());
        let (bytes, _) = value.save_to_bytes_with_extension(Some("txt")).unwrap();
        assert_eq!(bytes, b"hello");

        let loaded = Dirty::<String>::load_from_bytes_with_extension(&bytes, Some("txt")).unwrap();
        assert_eq!(loaded.into_value_and_used(), ("hello".to_owned(), true));

        let timed = DirtyTime::<String>::load_from_bytes_with_extension(&bytes, Some("txt")).unwrap();
        assert!(timed.is_dirty());
        assert_eq!(timed.into_value(), "hello");

        #[cfg(feature = "serde")]
        {
            let (json, _) = value.save_to_bytes_with_extension(Some("json")).unwrap();
            assert_eq!(json, b"\"hello\"");
            let loaded = Dirty::<String>::load_from_bytes_with_extension(&json, Some("json")).unwrap();
            assert_eq!(loaded.into_value_and_used(), ("hello".to_owned(), true));
        }
    }

    #[test]
    fn load_and_save_with_fs() {
        let path = std::env::temp_dir().join(format!("hexga_dirty_{}.txt", std::process::id()));
        let value = Dirty::<String>::new_undirty("hello".to_owned());
        value.save_to_fs_at(&path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"hello");

        let loaded = Dirty::<String>::load_from_fs_at(&path).unwrap();
        assert_eq!(loaded.into_value_and_used(), ("hello".to_owned(), true));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn policies() {
        let mut value = Dirty::<i32>::new(1, false);
        assert!(value.is_not_dirty());
        *value += 1;
        assert!(value.is_dirty());

        let mut generation = Dirty::<i32, DirtyPolicyGeneration>::new(1, false);
        *generation += 1;
        *generation += 1;
        assert_eq!(generation.dirty_generation(), 2);

        let mut hash = DirtyHash::<i32>::new(1, false);
        assert_eq!(hash.dirty_hash_cached(), None);
        let one = hash.dirty_hash();
        assert_eq!(hash.dirty_hash_cached(), Some(one));
        *hash = 2;
        assert_eq!(hash.dirty_hash_cached(), None, "invalidated when changed");
        assert_ne!(hash.dirty_hash(), one);
        *hash = 1;
        assert_eq!(hash.dirty_hash(), one);

        // Custom hash type
        #[derive(Clone, PartialEq, Debug)]
        struct MyHash(u64);
        impl From<u64> for MyHash {
            fn from(hash: u64) -> Self {
                MyHash(hash)
            }
        }
        let mut text = DirtyHash::<String, MyHash>::new("ab".to_owned(), false);
        let ab = text.dirty_hash();
        text.push('c');
        assert_ne!(text.dirty_hash(), ab);

        let mut undirty = DirtyTimeUndirty::<i32>::new_dirty(1);
        let before = undirty.last_time_undirty();
        undirty.undirty();
        assert!(undirty.last_time_undirty() >= before);
    }

    #[test]
    fn compose_policies() {
        // One dirty flag, three policies
        let mut value = Dirty::<i32, DirtyPolicyGeneration<DirtyPolicyTimeChange<DirtyPolicyTimeUndirty>>>::new(1, false);
        let undirty = value.last_time_undirty();

        *value += 1;
        assert!(value.is_dirty());
        assert_eq!(value.dirty_generation(), 1);
        assert!(value.last_change() >= undirty);

        value.undirty();
        assert!(value.is_not_dirty());
        assert!(value.last_time_undirty() >= undirty);
        assert_eq!(value.dirty_generation(), 1);

        // Each policy deref to its inner policy, down to the dirty flag
        let inner: &DirtyPolicyTimeChange<DirtyPolicyTimeUndirty> = value.policy();
        assert!(inner.last_change() >= undirty);
        let flag: &bool = value.policy();
        assert_eq!(*flag, value.is_dirty());

        // The hash policy must be the outermost one
        let mut hashed = Dirty::<i32, DirtyPolicyHash<DirtyHashValue, DirtyPolicyGeneration>>::new(1, false);
        let one = hashed.dirty_hash();
        *hashed += 1;
        assert_eq!(hashed.dirty_generation(), 1);
        assert_eq!(hashed.dirty_hash_cached(), None);
        assert_ne!(hashed.dirty_hash(), one);
    }
}
