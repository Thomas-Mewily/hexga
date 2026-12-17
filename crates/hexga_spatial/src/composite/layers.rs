//! [`SpatialLayersOf`]: many spatial structures of the same type, seen as one.
use super::*;

/// The key of an entry of a [`SpatialLayersOf`]: the layer it is in, and its key there. Ordered by layer first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SpatialLayerKey<L, K> {
    pub layer: L,
    pub key: K,
}
impl<L, K> SpatialLayerKey<L, K> {
    pub const fn new(layer: L, key: K) -> Self {
        Self { layer, key }
    }
}
impl<L, K> SpatialKey for SpatialLayerKey<L, K>
where
    L: SpatialKey,
    K: SpatialKey,
{
    fn key_cmp(&self, other: &Self) -> Ordering {
        self.layer.key_cmp(&other.layer).then_with(|| self.key.key_cmp(&other.key))
    }
}

/// Many spatial structures of the same type (the layers), in a container, seen as one: it has the same interface
/// ([`ISpatial`]), and the key of an entry is the layer and its key there ([`SpatialLayerKey`]).
///
/// The container is any [`SpatialContainer`]: a [`GenVec`] ([`SpatialLayers`]), a [`Vec`], an array, a [`HashMap`]... The
/// layers are any structure with views: spatials, grids, infinite grids (their cells can't move), or other layers.
///
/// The layers are independent: they all use the same coordinates, and nothing prevents two entries of different layers from
/// overlapping.
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// let mut layers = SpatialLayers::<Spatial2<&str>>::default();
/// let ground = layers.push(Spatial2::new());
/// let sky = layers.push(Spatial2::new());
/// layers[ground].insert(rect2(0., 0., 10., 1.), "grass");
/// let bird = layers[sky].insert(rect2(2., 0.5, 1., 1.), "bird");
///
/// // One query for every layer.
/// let mut view = layers.view();
/// view.crop(rect2(2., 0., 1., 1.));
/// let found: Vec<_> = view.iter().map(|entry| (entry.key().layer, *entry.value())).collect();
/// assert_eq!(found, [(ground, "grass"), (sky, "bird")]);
///
/// layers.view_move().move_to(SpatialLayerKey::new(sky, bird), rect2(50., 0., 1., 1.));
/// assert_eq!(layers[sky].rect(bird), Some(rect2(50., 0., 1., 1.)));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SpatialLayersOf<C> {
    pub layers: C,
}

/// Layers with an id, which can be added and removed: see [`SpatialLayersOf`].
pub type SpatialLayers<S> = SpatialLayersOf<GenVec<S>>;

impl<C> SpatialLayersOf<C> {
    pub const fn new(layers: C) -> Self {
        Self { layers }
    }
}
impl<C> From<C> for SpatialLayersOf<C> {
    fn from(layers: C) -> Self {
        Self::new(layers)
    }
}
/// The container of the layers.
impl<C> Deref for SpatialLayersOf<C> {
    type Target = C;
    fn deref(&self) -> &C {
        &self.layers
    }
}
impl<C> DerefMut for SpatialLayersOf<C> {
    fn deref_mut(&mut self) -> &mut C {
        &mut self.layers
    }
}

/// The view of a layer.
#[derive(Clone, Copy, Debug)]
struct Layer<L, Vw, T, const N: usize> {
    key: L,
    view: Vw,
    /// The coordinates of the space are the ones of the view plus it: zero, except for the views relative to their start
    /// (the cropped ones of a grid).
    offset: Vector<T, N>,
}
impl<L, Vw, T, const N: usize> Layer<L, Vw, T, N>
where
    T: Number,
{
    fn crop(&mut self, subrect: RectOf<T, N>)
    where
        Vw: Crop<T, N>,
    {
        let local = shift_down(subrect, self.offset);
        let start = Vector::from_array(std::array::from_fn(|axis| Max::max(self.view.pos()[axis], local.pos[axis])));
        self.view.crop(local);
        self.follow(local.pos, start);
    }
    fn look_at(&mut self, rect: RectOf<T, N>)
    where
        Vw: Crop<T, N>,
    {
        let local = shift_down(rect, self.offset);
        if self.view.set_rect(local) {
            self.follow(local.pos, local.pos);
        } else {
            // The structure ends before: what it has.
            let start = Vector::from_array(std::array::from_fn(|axis| Max::max(self.view.pos()[axis], local.pos[axis])));
            self.view.crop(local);
            self.follow(local.pos, start);
        }
    }
    /// The view now starts at `start` (or `asked`): in its coordinates from before. Follows it when its coordinates changed.
    fn follow(&mut self, asked: Vector<T, N>, start: Vector<T, N>)
    where
        Vw: GetPosition<T, N>,
    {
        let pos = self.view.pos();
        if pos != asked && pos != start {
            self.offset = self.offset + (start - pos);
        }
    }
}

/// `rect` moved by `-offset`, its ends clamped to the values of `T`.
fn shift_down<T, const N: usize>(rect: RectOf<T, N>, offset: Vector<T, N>) -> RectOf<T, N>
where
    T: Number,
{
    if offset == Vector::ZERO {
        return rect;
    }
    let shift = |value: T, by: T| {
        if by > T::ZERO && value < T::MIN + by {
            T::MIN
        } else if by < T::ZERO && value > T::MAX + by {
            T::MAX
        } else {
            value - by
        }
    };
    let start: Vector<T, N> = Vector::from_array(std::array::from_fn(|axis| shift(rect.pos[axis], offset[axis])));
    let end: Vector<T, N> = Vector::from_array(std::array::from_fn(|axis| shift(rect.pos[axis] + rect.size[axis], offset[axis])));
    RectOf::new(start, end - start)
}

/// `rect` with one more unit on each side, `None` when it is too large for `T`.
fn padded<T, const N: usize>(rect: RectOf<T, N>) -> Option<RectOf<T, N>>
where
    T: Number,
{
    let (min, max) = (rect.pos, rect.pos + rect.size);
    let start: Vector<T, N> = Vector::from_array(std::array::from_fn(|axis| if min[axis] < T::MIN + T::ONE { T::MIN } else { min[axis] - T::ONE }));
    let end: Vector<T, N> = Vector::from_array(std::array::from_fn(|axis| if max[axis] > T::MAX - T::ONE { T::MAX } else { max[axis] + T::ONE }));
    let too_large = (0..N).any(|axis| start[axis] < T::ZERO && end[axis] > T::MAX + start[axis]);
    (!too_large).then(|| RectOf::new(start, end - start))
}

/// A view of every layer of a [`SpatialLayersOf`]: cropping it crops them all.
///
/// `Vw` is the view of a layer: this one is read only, by mut or moving like it.
#[derive(Clone, Debug)]
pub struct SpatialLayersView<L, Vw, K, V, H, T, const N: usize> {
    /// Sorted by key.
    layers: Vec<Layer<L, Vw, T, N>>,
    area: Option<RectOf<T, N>>,
    entry: PhantomData<fn() -> (K, V, H)>,
}

impl<L, Vw, K, V, H, T, const N: usize> SpatialLayersView<L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    T: Number,
{
    fn new(views: impl Iterator<Item = (L, Vw)>) -> Self {
        let mut layers: Vec<_> = views.map(|(key, view)| Layer { key, view, offset: Vector::ZERO }).collect();
        layers.sort_unstable_by(|a, b| a.key.key_cmp(&b.key));
        Self { layers, area: None, entry: PhantomData }
    }
    /// The views of the layers, sorted by key.
    pub fn layers(&self) -> impl Iterator<Item = (L, &Vw)> {
        self.layers.iter().map(|layer| (layer.key, &layer.view))
    }
    /// The view of a layer.
    pub fn layer(&self, key: L) -> Option<&Vw> {
        self.layers.get(self.layer_index(key)?).map(|layer| &layer.view)
    }
    /// The view of a layer.
    pub fn layer_mut(&mut self, key: L) -> Option<&mut Vw> {
        let index = self.layer_index(key)?;
        self.layers.get_mut(index).map(|layer| &mut layer.view)
    }
    fn layer_index(&self, key: L) -> Option<usize> {
        self.layers.binary_search_by(|layer| layer.key.key_cmp(&key)).ok()
    }

    fn area(&self) -> RectOf<T, N> {
        self.area.unwrap_or_else(whole_space)
    }
    fn crop_to(&mut self, subrect: RectOf<T, N>)
    where
        Vw: Crop<T, N>,
    {
        crop_area(&mut self.area, subrect);
        for layer in &mut self.layers {
            layer.crop(subrect);
        }
    }
    fn look_at(&mut self, rect: RectOf<T, N>)
    where
        Vw: Crop<T, N>,
    {
        self.area = Some(rect);
        for layer in &mut self.layers {
            layer.look_at(rect);
        }
    }
}

impl<L, Vw, K, V, H, T, const N: usize> SpatialLayersView<L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: ISpatialView<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    fn entry(&self, key: SpatialLayerKey<L, K>) -> Option<SpatialEntryRef<'_, SpatialLayerKey<L, K>, V, H, T, N>> {
        let entry = self.layer(key.layer)?.get(key.key)?;
        Some(Vw::to_entry(entry).map_key(|_| key))
    }
    fn hitbox_of(&self, key: SpatialLayerKey<L, K>) -> Option<H> {
        self.layer(key.layer)?.get_hitbox(key.key)
    }
    /// The keys of the entries that can touch the area, at least.
    fn query(&self, area: Option<RectOf<T, N>>) -> Vec<SpatialLayerKey<L, K>> {
        // A view of a grid doesn't have the cells that only touch it: one more around.
        let area = area.and_then(padded);
        let mut keys = Vec::new();
        for layer in &self.layers {
            let mut view = layer.view.view();
            if let Some(area) = area {
                view.crop(shift_down(area, layer.offset));
            }
            keys.extend(view.iter_non_determinist().map(|entry| SpatialLayerKey::new(layer.key, entry.key())));
        }
        keys
    }
    /// The number of entries, or more.
    fn len_hint(&self) -> usize {
        self.layers
            .iter()
            .map(|layer| layer.view.iter_non_determinist().size_hint().1.unwrap_or(usize::MAX))
            .fold(0, usize::saturating_add)
    }
}
impl<L, Vw, K, V, H, T, const N: usize> SpatialLayersView<L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: ISpatialViewMut<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    fn entry_mut(&mut self, key: SpatialLayerKey<L, K>) -> Option<SpatialEntryMut<'_, SpatialLayerKey<L, K>, V, H, T, N>> {
        let entry = self.layer_mut(key.layer)?.get_mut(key.key)?;
        Some(Vw::to_entry_mut(entry).map_key(|_| key))
    }
    fn many_entries_mut<'b>(&'b mut self, keys: &[SpatialLayerKey<L, K>], mut found: impl FnMut(usize, SpatialEntryMut<'b, SpatialLayerKey<L, K>, V, H, T, N>)) -> bool {
        let mut left = keys.len();
        for layer in &mut self.layers {
            let here: Vec<(usize, K)> = keys.iter().enumerate().filter(|(_, key)| key.layer == layer.key).map(|(index, key)| (index, key.key)).collect();
            left -= here.len();
            let key = layer.key;
            if !get_many_entries_mut(&mut layer.view, &here, |index, entry| found(index, entry.map_key(|inner| SpatialLayerKey::new(key, inner)))) {
                return false;
            }
        }
        left == 0
    }
}

impl_composite_view!(
    [L, Vw, K, V, H, T, const N: usize] SpatialLayersView<L, Vw, K, V, H, T, N>, SpatialLayerKey<L, K>, V, H, T,
    where [L: SpatialKey, Vw: ISpatialView<K, V, H, T, N>, K: SpatialKey, H: SpatialHitbox<T, N>, T: Number]
);
impl_composite_view_mut!(
    [L, Vw, K, V, H, T, const N: usize] SpatialLayersView<L, Vw, K, V, H, T, N>, SpatialLayerKey<L, K>, V, H, T,
    where [L: SpatialKey, Vw: ISpatialViewMut<K, V, H, T, N>, K: SpatialKey, H: SpatialHitbox<T, N>, T: Number]
);
impl_composite_view_move!(
    [S, L, Vw, K, V, H, T, const N: usize] SpatialLayersView<L, Vw, K, V, H, T, N>, SpatialLayersMove<S>, SpatialLayerKey<L, K>, V, H, T,
    where [S: SpatialMove<K, T, N>, L: SpatialKey, Vw: ISpatialViewMove<S, K, V, H, T, N>, K: SpatialKey, H: SpatialHitbox<T, N>, T: Number]
);

/// The entries of the layers of a [`SpatialLayersView`], one layer after the other.
pub struct SpatialLayersIter<L, Views, It> {
    views: Views,
    current: Option<(L, It)>,
}
impl<L, Views, It> SpatialLayersIter<L, Views, It> {
    fn new(views: Views) -> Self {
        Self { views, current: None }
    }
}
impl<'b, L, Views, It, K, R, H: 'b, T, const N: usize> Iterator for SpatialLayersIter<L, Views, It>
where
    L: SpatialKey,
    Views: Iterator<Item = (L, It)>,
    It: Iterator<Item = SpatialEntryOf<'b, K, R, H, T, N>>,
    T: Number,
{
    type Item = SpatialEntryOf<'b, SpatialLayerKey<L, K>, R, H, T, N>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some((layer, entries)) = &mut self.current
                && let Some(entry) = entries.next()
            {
                let layer = *layer;
                return Some(entry.map_key(|key| SpatialLayerKey::new(layer, key)));
            }
            self.current = Some(self.views.next()?);
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.current.as_ref().map_or(0, |(_, entries)| entries.size_hint().0), None)
    }
}

/// The iterators on the layers by ref.
pub struct SpatialLayersRefs<'b, L, Vw, K, V, H, T, const N: usize> {
    layers: std::slice::Iter<'b, Layer<L, Vw, T, N>>,
    entry: PhantomData<fn() -> (K, V, H)>,
}
impl<'b, L, Vw, K, V, H, T, const N: usize> Iterator for SpatialLayersRefs<'b, L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: ISpatialView<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
    V: 'b,
    H: 'b,
{
    type Item = (L, Vw::IterNonDeterminist<'b>);
    fn next(&mut self) -> Option<Self::Item> {
        self.layers.next().map(|layer| (layer.key, layer.view.iter_non_determinist()))
    }
}
/// The iterators on the layers by mut.
pub struct SpatialLayersMuts<'b, L, Vw, K, V, H, T, const N: usize> {
    layers: std::slice::IterMut<'b, Layer<L, Vw, T, N>>,
    entry: PhantomData<fn() -> (K, V, H)>,
}
impl<'b, L, Vw, K, V, H, T, const N: usize> Iterator for SpatialLayersMuts<'b, L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: ISpatialViewMut<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
    V: 'b,
    H: 'b,
{
    type Item = (L, Vw::IterMutNonDeterminist<'b>);
    fn next(&mut self) -> Option<Self::Item> {
        self.layers.next().map(|layer| (layer.key, layer.view.iter_mut_non_determinist()))
    }
}
/// The iterators on the layers by value.
pub struct SpatialLayersViews<L, Vw, T, const N: usize> {
    layers: std::vec::IntoIter<Layer<L, Vw, T, N>>,
}
impl<L, Vw, T, const N: usize> Iterator for SpatialLayersViews<L, Vw, T, N>
where
    Vw: IntoIterator,
{
    type Item = (L, Vw::IntoIter);
    fn next(&mut self) -> Option<Self::Item> {
        self.layers.next().map(|layer| (layer.key, layer.view.into_iter()))
    }
}

/// The entries of every layer.
impl<'b, L, Vw, K, V, H, T, const N: usize> IntoIterator for &'b SpatialLayersView<L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: ISpatialView<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type Item = SpatialEntryRef<'b, SpatialLayerKey<L, K>, V, H, T, N>;
    type IntoIter = SpatialLayersIter<L, SpatialLayersRefs<'b, L, Vw, K, V, H, T, N>, Vw::IterNonDeterminist<'b>>;
    fn into_iter(self) -> Self::IntoIter {
        SpatialLayersIter::new(SpatialLayersRefs { layers: self.layers.iter(), entry: PhantomData })
    }
}
/// The entries of every layer: their value can change.
impl<'b, L, Vw, K, V, H, T, const N: usize> IntoIterator for &'b mut SpatialLayersView<L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: ISpatialViewMut<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type Item = SpatialEntryMut<'b, SpatialLayerKey<L, K>, V, H, T, N>;
    type IntoIter = SpatialLayersIter<L, SpatialLayersMuts<'b, L, Vw, K, V, H, T, N>, Vw::IterMutNonDeterminist<'b>>;
    fn into_iter(self) -> Self::IntoIter {
        SpatialLayersIter::new(SpatialLayersMuts { layers: self.layers.iter_mut(), entry: PhantomData })
    }
}
/// The entries of every layer, for the lifetime of the structure: by ref or by mut, like the view of a layer.
impl<'a, L, Vw, K, V, H, T, R, const N: usize> IntoIterator for SpatialLayersView<L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: IntoIterator<Item = SpatialEntryOf<'a, K, R, H, T, N>>,
    H: 'a,
    T: Number,
{
    type Item = SpatialEntryOf<'a, SpatialLayerKey<L, K>, R, H, T, N>;
    type IntoIter = SpatialLayersIter<L, SpatialLayersViews<L, Vw, T, N>, Vw::IntoIter>;
    fn into_iter(self) -> Self::IntoIter {
        SpatialLayersIter::new(SpatialLayersViews { layers: self.layers.into_iter() })
    }
}

/// How an entry of a [`SpatialLayersOf`] is moved: like the one of its layer, by `S`.
pub struct SpatialLayersMove<S>(PhantomData<fn() -> S>);
/// Moves an entry in the index of its layer.
pub struct SpatialLayersMover<M>(M);
impl<S, L, K, T, const N: usize> SpatialMove<SpatialLayerKey<L, K>, T, N> for SpatialLayersMove<S>
where
    S: SpatialMove<K, T, N>,
    L: SpatialKey,
    K: SpatialKey,
    T: Number,
{
    type Mover<'a>
        = SpatialLayersMover<S::Mover<'a>>
    where
        Self: 'a;
}
impl<M, L, K, T, const N: usize> SpatialMover<SpatialLayerKey<L, K>, T, N> for SpatialLayersMover<M>
where
    M: SpatialMover<K, T, N>,
    L: SpatialKey,
    K: SpatialKey,
    T: Number,
{
    fn move_entry(&mut self, key: SpatialLayerKey<L, K>, old: RectOf<T, N>, new: RectOf<T, N>) {
        self.0.move_entry(key.key, old, new);
    }
}
fn layer_entry_move<'a, S, L, K, V, H, T, const N: usize>(
    layer: L,
    entry: SpatialEntryMove<'a, S, K, V, H, T, N>,
) -> SpatialEntryMove<'a, SpatialLayersMove<S>, SpatialLayerKey<L, K>, V, H, T, N>
where
    S: SpatialMove<K, T, N>,
    L: SpatialKey,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    entry.convert(|key| SpatialLayerKey::new(layer, key), |hitbox, indexed_box, mover| (hitbox, indexed_box, SpatialLayersMover(mover)))
}

impl<S, L, Vw, K, V, H, T, const N: usize> ISpatialIterMove<SpatialLayersMove<S>, SpatialLayerKey<L, K>, V, H, T, N> for SpatialLayersView<L, Vw, K, V, H, T, N>
where
    S: SpatialMove<K, T, N>,
    L: SpatialKey,
    Vw: ISpatialViewMove<S, K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    fn for_each_move_non_determinist<F>(&mut self, mut f: F)
    where
        F: FnMut(SpatialEntryMove<'_, SpatialLayersMove<S>, SpatialLayerKey<L, K>, V, H, T, N>),
    {
        for layer in &mut self.layers {
            let key = layer.key;
            layer.view.for_each_move_non_determinist(|entry| f(layer_entry_move(key, entry)));
        }
    }
    fn for_each_move<F>(&mut self, mut f: F)
    where
        F: FnMut(SpatialEntryMove<'_, SpatialLayersMove<S>, SpatialLayerKey<L, K>, V, H, T, N>),
    {
        // The layers are sorted.
        for layer in &mut self.layers {
            let key = layer.key;
            layer.view.for_each_move(|entry| f(layer_entry_move(key, entry)));
        }
    }
}
impl<S, L, Vw, K, V, H, T, const N: usize> ISpatialViewMove<SpatialLayersMove<S>, SpatialLayerKey<L, K>, V, H, T, N> for SpatialLayersView<L, Vw, K, V, H, T, N>
where
    S: SpatialMove<K, T, N>,
    L: SpatialKey,
    Vw: ISpatialViewMove<S, K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    fn get_entry_move(&mut self, key: SpatialLayerKey<L, K>) -> Option<SpatialEntryMove<'_, SpatialLayersMove<S>, SpatialLayerKey<L, K>, V, H, T, N>> {
        let entry = self.layer_mut(key.layer)?.get_entry_move(key.key)?;
        Some(layer_entry_move(key.layer, entry))
    }
}

/// Reborrows the views of the layers.
impl<L, Vw, K, V, H, T, const N: usize> ISpatialGetView<SpatialLayerKey<L, K>, V, H, T, N> for SpatialLayersView<L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: ISpatialGetView<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type View<'a>
        = SpatialLayersView<L, Vw::View<'a>, K, V, H, T, N>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        SpatialLayersView {
            layers: self.layers.iter().map(|layer| Layer { key: layer.key, view: layer.view.view(), offset: layer.offset }).collect(),
            area: self.area,
            entry: PhantomData,
        }
    }
}
impl<L, Vw, K, V, H, T, const N: usize> ISpatialGetViewMut<SpatialLayerKey<L, K>, V, H, T, N> for SpatialLayersView<L, Vw, K, V, H, T, N>
where
    L: SpatialKey,
    Vw: ISpatialGetViewMut<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMut<'a>
        = SpatialLayersView<L, Vw::ViewMut<'a>, K, V, H, T, N>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        SpatialLayersView {
            layers: self.layers.iter_mut().map(|layer| Layer { key: layer.key, view: layer.view.view_mut(), offset: layer.offset }).collect(),
            area: self.area,
            entry: PhantomData,
        }
    }
}
impl<S, L, Vw, K, V, H, T, const N: usize> ISpatialGetViewMove<SpatialLayersMove<S>, SpatialLayerKey<L, K>, V, H, T, N> for SpatialLayersView<L, Vw, K, V, H, T, N>
where
    S: SpatialMove<K, T, N>,
    L: SpatialKey,
    Vw: ISpatialGetViewMove<S, K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMove<'a>
        = SpatialLayersView<L, Vw::ViewMove<'a>, K, V, H, T, N>
    where
        Self: 'a,
        SpatialLayersMove<S>: 'a,
        V: 'a,
        H: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialLayersView {
            layers: self.layers.iter_mut().map(|layer| Layer { key: layer.key, view: layer.view.view_move(), offset: layer.offset }).collect(),
            area: self.area,
            entry: PhantomData,
        }
    }
}

impl<C, K, V, H, T, const N: usize> ISpatialGetView<SpatialLayerKey<C::Key, K>, V, H, T, N> for SpatialLayersOf<C>
where
    C: SpatialContainer,
    C::Layer: ISpatialGetView<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type View<'a>
        = SpatialLayersView<C::Key, <C::Layer as ISpatialGetView<K, V, H, T, N>>::View<'a>, K, V, H, T, N>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        SpatialLayersView::new(self.layers.iter_layers().map(|(key, layer)| (key, layer.view())))
    }
}
impl<C, K, V, H, T, const N: usize> ISpatialGetViewMut<SpatialLayerKey<C::Key, K>, V, H, T, N> for SpatialLayersOf<C>
where
    C: SpatialContainerMut,
    C::Layer: ISpatialGetViewMut<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMut<'a>
        = SpatialLayersView<C::Key, <C::Layer as ISpatialGetViewMut<K, V, H, T, N>>::ViewMut<'a>, K, V, H, T, N>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        SpatialLayersView::new(self.layers.iter_layers_mut().map(|(key, layer)| (key, layer.view_mut())))
    }
}
impl<S, C, K, V, H, T, const N: usize> ISpatialGetViewMove<SpatialLayersMove<S>, SpatialLayerKey<C::Key, K>, V, H, T, N> for SpatialLayersOf<C>
where
    S: SpatialMove<K, T, N>,
    C: SpatialContainerMut,
    C::Layer: ISpatialGetViewMove<S, K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMove<'a>
        = SpatialLayersView<C::Key, <C::Layer as ISpatialGetViewMove<S, K, V, H, T, N>>::ViewMove<'a>, K, V, H, T, N>
    where
        Self: 'a,
        SpatialLayersMove<S>: 'a,
        V: 'a,
        H: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialLayersView::new(self.layers.iter_layers_mut().map(|(key, layer)| (key, layer.view_move())))
    }
}

/// The entries of every layer moved out, one layer after the other.
pub struct SpatialLayersIntoIter<C>
where
    C: SpatialIntoLayers,
    C::Layer: IntoIterator,
{
    layers: C::IntoLayers,
    current: Option<(C::Key, <C::Layer as IntoIterator>::IntoIter)>,
}
impl<C, K, V, H, T, const N: usize> Iterator for SpatialLayersIntoIter<C>
where
    C: SpatialIntoLayers,
    C::Layer: IntoIterator<Item = SpatialEntry<K, V, H, T, N>>,
{
    type Item = SpatialEntry<SpatialLayerKey<C::Key, K>, V, H, T, N>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some((layer, entries)) = &mut self.current
                && let Some(entry) = entries.next()
            {
                let layer = *layer;
                return Some(entry.map_key(|key| SpatialLayerKey::new(layer, key)));
            }
            let (layer, entries) = self.layers.next()?;
            self.current = Some((layer, entries.into_iter()));
        }
    }
}
impl<C, K, V, H, T, const N: usize> IntoIterator for SpatialLayersOf<C>
where
    C: SpatialIntoLayers,
    C::Layer: IntoIterator<Item = SpatialEntry<K, V, H, T, N>>,
{
    type Item = SpatialEntry<SpatialLayerKey<C::Key, K>, V, H, T, N>;
    type IntoIter = SpatialLayersIntoIter<C>;
    fn into_iter(self) -> Self::IntoIter {
        SpatialLayersIntoIter { layers: self.layers.into_iter_layers(), current: None }
    }
}
/// The entries are sorted when it is made.
impl<C, K, V, H, T, const N: usize> ISpatialIntoIterNearest<SpatialLayerKey<C::Key, K>, V, H, T, N> for SpatialLayersOf<C>
where
    C: SpatialIntoLayers,
    C::Layer: ISpatialGetView<K, V, H, T, N> + IntoIterator<Item = SpatialEntry<K, V, H, T, N>>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IntoIterNearest<Q, W>
        = std::vec::IntoIter<SpatialEntry<SpatialLayerKey<C::Key, K>, V, H, T, N>>
    where
        H: Distance<Q, Output = T>,
        W: BorrowMut<SpatialNearestSearch<SpatialLayerKey<C::Key, K>, T, N>>;
    fn into_iter_nearest_in<Q, W>(self, buffer: W, search: SpatialNearest<SpatialLayerKey<C::Key, K>, Q, T, N>) -> Self::IntoIterNearest<Q, W>
    where
        H: Distance<Q, Output = T>,
        W: BorrowMut<SpatialNearestSearch<SpatialLayerKey<C::Key, K>, T, N>>,
    {
        let keys = self.view().iter_nearest_id_in(buffer, search).collect();
        into_nearest(keys, self.into_iter())
    }
}
impl<C, K, V, H, T, const N: usize> ISpatial<SpatialLayerKey<C::Key, K>, V, H, T, N> for SpatialLayersOf<C>
where
    C: SpatialContainerMut + SpatialIntoLayers,
    C::Layer: ISpatial<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type Acceleration = SpatialLayersMove<<C::Layer as ISpatial<K, V, H, T, N>>::Acceleration>;
}
