//! [`SpatialIntFloat`]: a spatial with integer coordinates and one with float coordinates, seen as one.
use super::*;

/// A spatial with integer coordinates (tiles...) and one with float coordinates (entities...), each one with its own
/// acceleration. They are independent: use them on their own with [`Self::int`] and [`Self::float`].
///
/// When both have the same type of value, it is also a spatial made of both ([`ISpatial`]), with float coordinates: a view
/// gives the entries of both, whose key says where they are ([`SpatialIntFloatKey`]). The rectangle of an integer entity is
/// given as a float one, and rounded to the nearest integers when it is moved by one.
///
/// Policies (refusing an overlap...) are given by a world: [`SpatialIntFloatWorld`].
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// let mut level = SpatialIntFloat::<&str, &str, 2>::default();
/// let wall = level.int.insert(rect2i(2, 0, 1, 1), "wall");
/// let player = level.float.insert(rect2(1.5, 0.2, 0.8, 0.8), "player");
///
/// let mut view = level.view();
/// view.crop(rect2(2., 0., 1., 1.));
/// let found: Vec<_> = view.iter().map(|entry| (entry.key(), *entry.value())).collect();
/// assert_eq!(found, [(SpatialIntFloatKey::Int(wall), "wall"), (SpatialIntFloatKey::Float(player), "player")]);
/// ```
pub struct SpatialIntFloat<Tile, Entity, const N: usize, I = int, F = float, IA = SpatialAccelerationDefault, FA = SpatialAccelerationDefault>
where
    I: Integer,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    pub int: SpatialOf<Tile, I, N, IA>,
    pub float: SpatialOf<Entity, F, N, FA>,
}

/// A [`SpatialIntFloat`] changed through a [`SpatialPolicy`]: the hitbox of an insertion says which spatial it goes in
/// ([`SpatialIntFloatHitbox`]). [`SpatialPolicyNoOverlap`] also refuses the overlaps between an integer and a float entity.
pub type SpatialIntFloatWorld<
    Tile,
    Entity,
    const N: usize,
    Policy = SpatialPolicyDefault,
    I = int,
    F = float,
    IA = SpatialAccelerationDefault,
    FA = SpatialAccelerationDefault,
> = SpatialWorld<SpatialIntFloat<Tile, Entity, N, I, F, IA, FA>, Policy>;

/// The key of an entry of a [`SpatialIntFloat`]: in the integer spatial or in the float one. The integer ones first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum SpatialIntFloatKey<KI, KF> {
    Int(KI),
    Float(KF),
}
impl<KI, KF> SpatialKey for SpatialIntFloatKey<KI, KF>
where
    KI: SpatialKey,
    KF: SpatialKey,
{
    fn key_cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => a.key_cmp(b),
            (Self::Float(a), Self::Float(b)) => a.key_cmp(b),
            (Self::Int(_), Self::Float(_)) => Ordering::Less,
            (Self::Float(_), Self::Int(_)) => Ordering::Greater,
        }
    }
}

/// Where to put an entity of a [`SpatialIntFloatWorld`]: in the integer spatial or in the float one.
#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum SpatialIntFloatHitbox<I, F, const N: usize> {
    Int(RectOf<I, N>),
    Float(RectOf<F, N>),
}
impl<I, F, const N: usize> SpatialIntFloatHitbox<I, F, N>
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    pub fn to_float(self) -> RectOf<F, N> {
        match self {
            Self::Int(rect) => rect_to_float(rect),
            Self::Float(rect) => rect,
        }
    }
    /// To the nearest integers.
    pub fn to_int(self) -> RectOf<I, N> {
        match self {
            Self::Int(rect) => rect,
            Self::Float(rect) => rect_to_int(rect),
        }
    }
}

impl<Tile, Entity, const N: usize, I, F, IA, FA> SpatialIntFloat<Tile, Entity, N, I, F, IA, FA>
where
    I: Integer,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    pub fn new(int: SpatialOf<Tile, I, N, IA>, float: SpatialOf<Entity, F, N, FA>) -> Self {
        Self { int, float }
    }
}
impl<Tile, Entity, const N: usize, I, F, IA, FA> Default for SpatialIntFloat<Tile, Entity, N, I, F, IA, FA>
where
    I: Integer,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    fn default() -> Self {
        Self::new(SpatialOf::new(), SpatialOf::new())
    }
}
impl<Tile, Entity, const N: usize, I, F, IA, FA> Clone for SpatialIntFloat<Tile, Entity, N, I, F, IA, FA>
where
    I: Integer,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
    SpatialOf<Tile, I, N, IA>: Clone,
    SpatialOf<Entity, F, N, FA>: Clone,
{
    fn clone(&self) -> Self {
        Self::new(self.int.clone(), self.float.clone())
    }
}
impl<Tile, Entity, const N: usize, I, F, IA, FA> fmt::Debug for SpatialIntFloat<Tile, Entity, N, I, F, IA, FA>
where
    I: Integer,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
    SpatialOf<Tile, I, N, IA>: fmt::Debug,
    SpatialOf<Entity, F, N, FA>: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpatialIntFloat").field("int", &self.int).field("float", &self.float).finish()
    }
}
/// The entities of both.
impl<Tile, Entity, const N: usize, I, F, IA, FA> Length for SpatialIntFloat<Tile, Entity, N, I, F, IA, FA>
where
    I: Integer,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    fn len(&self) -> usize {
        Length::len(&self.int) + Length::len(&self.float)
    }
}

/// The corners are converted, so that two touching rectangles still touch.
fn rect_to_float<I, F, const N: usize>(rect: RectOf<I, N>) -> RectOf<F, N>
where
    I: Integer + CastInto<F>,
    F: Float,
{
    let start: Vector<F, N> = Vector::from_array(std::array::from_fn(|axis| rect.pos[axis].cast_into()));
    let end: Vector<F, N> = Vector::from_array(std::array::from_fn(|axis| (rect.pos[axis] + rect.size[axis]).cast_into()));
    RectOf::new(start, end - start)
}
/// The position and the size rounded to the nearest integers: moving a rectangle doesn't change its size.
fn rect_to_int<I, F, const N: usize>(rect: RectOf<F, N>) -> RectOf<I, N>
where
    I: Integer + CastFrom<F>,
    F: Float,
{
    RectOf::new(
        Vector::from_array(std::array::from_fn(|axis| I::cast_from(rect.pos[axis].round()))),
        Vector::from_array(std::array::from_fn(|axis| I::cast_from(rect.size[axis].round()))),
    )
}
/// The smallest integer rectangle containing the float one, `None` when it is too large for the integers.
fn rect_around<I, F, const N: usize>(rect: RectOf<F, N>) -> Option<RectOf<I, N>>
where
    I: Integer + CastFrom<F>,
    F: Float,
{
    let start: Vector<I, N> = Vector::from_array(std::array::from_fn(|axis| I::cast_from(rect.pos[axis].floor())));
    let end: Vector<I, N> = Vector::from_array(std::array::from_fn(|axis| I::cast_from((rect.pos[axis] + rect.size[axis]).ceil())));
    let too_large = (0..N).any(|axis| start[axis] < I::ZERO && end[axis] > I::MAX + start[axis]);
    (!too_large).then(|| RectOf::new(start, end - start))
}

/// What a view looks at: the view of the integer spatial is larger, its entries have to be checked.
#[derive(Clone, Copy, Debug)]
struct FloatArea<F, const N: usize> {
    /// `None` for the whole space.
    rect: Option<RectOf<F, N>>,
    /// Cropped outside: the rectangle is empty, but a point would still touch some entries.
    nothing: bool,
}
impl<F, const N: usize> FloatArea<F, N>
where
    F: Float,
{
    const ALL: Self = Self { rect: None, nothing: false };

    fn crop(&mut self, subrect: RectOf<F, N>) {
        self.nothing |= self.rect.is_some_and(|rect| !overlaps(&rect, &subrect));
        crop_area(&mut self.rect, subrect);
    }
    fn sees(&self, rect: &RectOf<F, N>) -> bool {
        !self.nothing && self.rect.as_ref().is_none_or(|area| overlaps(area, rect))
    }
}

/// A view of both spatials of a [`SpatialIntFloat`], with float coordinates: cropping it crops them both.
///
/// `VwI` and `VwF` are the views of the spatials: this one is read only, by mut or moving like them.
#[derive(Clone, Debug)]
pub struct SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, const N: usize> {
    int: VwI,
    float: VwF,
    area: FloatArea<F, N>,
    entry: PhantomData<fn() -> (KI, KF, V, I)>,
}

impl<VwI, VwF, KI, KF, V, I, F, const N: usize> SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    fn new(int: VwI, float: VwF, area: FloatArea<F, N>) -> Self {
        Self { int, float, area, entry: PhantomData }
    }
    fn area(&self) -> RectOf<F, N> {
        self.area.rect.unwrap_or_else(whole_space)
    }
    fn crop_to(&mut self, subrect: RectOf<F, N>)
    where
        VwI: Crop<I, N>,
        VwF: Crop<F, N>,
    {
        self.area.crop(subrect);
        if let Some(subrect) = rect_around(subrect) {
            self.int.crop(subrect);
        }
        self.float.crop(subrect);
    }
    fn look_at(&mut self, rect: RectOf<F, N>)
    where
        VwI: Crop<I, N>,
        VwF: Crop<F, N>,
    {
        self.area = FloatArea { rect: Some(rect), nothing: false };
        self.int.set_rect(rect_around(rect).unwrap_or_else(whole_space));
        self.float.set_rect(rect);
    }
}

/// The entry of an integer entity, with a float rectangle.
fn entry_to_float<'a, KI, KF, R, I, F, const N: usize>(entry: SpatialEntryOf<'a, KI, R, RectOf<I, N>, I, N>) -> SpatialEntryOf<'a, SpatialIntFloatKey<KI, KF>, R, RectOf<F, N>, F, N>
where
    I: Integer + CastInto<F>,
    F: Float,
    KI: SpatialKey,
{
    let rect = rect_to_float(entry.bounding_box());
    SpatialEntryOf::with_owned_hitbox(SpatialIntFloatKey::Int(entry.key()), entry.into_value(), rect, rect)
}

impl<VwI, VwF, KI, KF, V, I, F, const N: usize> SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    VwI: ISpatialView<KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialView<KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    fn entry(&self, key: SpatialIntFloatKey<KI, KF>) -> Option<SpatialEntryRef<'_, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>> {
        match key {
            SpatialIntFloatKey::Int(key) => {
                let entry = entry_to_float(VwI::to_entry(self.int.get(key)?));
                self.area.sees(&entry.bounding_box()).then_some(entry)
            }
            SpatialIntFloatKey::Float(key) => Some(VwF::to_entry(self.float.get(key)?).map_key(SpatialIntFloatKey::Float)),
        }
    }
    fn hitbox_of(&self, key: SpatialIntFloatKey<KI, KF>) -> Option<RectOf<F, N>> {
        self.entry(key).map(|entry| *entry.hitbox())
    }
    /// The keys of the entries that can touch the area, at least.
    fn query(&self, area: Option<RectOf<F, N>>) -> Vec<SpatialIntFloatKey<KI, KF>> {
        let (mut int, mut float) = (self.int.view(), self.float.view());
        if let Some(area) = area {
            if let Some(area) = rect_around(area) {
                int.crop(area);
            }
            float.crop(area);
        }
        let ints = int.iter_non_determinist().map(|entry| SpatialIntFloatKey::Int(entry.key()));
        ints.chain(float.iter_non_determinist().map(|entry| SpatialIntFloatKey::Float(entry.key()))).collect()
    }
    /// The number of entries, or more.
    fn len_hint(&self) -> usize {
        let int = self.int.iter_non_determinist().size_hint().1.unwrap_or(usize::MAX);
        int.saturating_add(self.float.iter_non_determinist().size_hint().1.unwrap_or(usize::MAX))
    }
}
impl<VwI, VwF, KI, KF, V, I, F, const N: usize> SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    VwI: ISpatialViewMut<KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialViewMut<KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    fn entry_mut(&mut self, key: SpatialIntFloatKey<KI, KF>) -> Option<SpatialEntryMut<'_, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>> {
        match key {
            SpatialIntFloatKey::Int(key) => {
                let entry = entry_to_float(VwI::to_entry_mut(self.int.get_mut(key)?));
                self.area.sees(&entry.bounding_box()).then_some(entry)
            }
            SpatialIntFloatKey::Float(key) => Some(VwF::to_entry_mut(self.float.get_mut(key)?).map_key(SpatialIntFloatKey::Float)),
        }
    }
    fn many_entries_mut<'b>(
        &'b mut self,
        keys: &[SpatialIntFloatKey<KI, KF>],
        mut found: impl FnMut(usize, SpatialEntryMut<'b, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>),
    ) -> bool {
        let (mut ints, mut floats) = (Vec::new(), Vec::new());
        for (index, key) in keys.iter().enumerate() {
            match *key {
                SpatialIntFloatKey::Int(key) => ints.push((index, key)),
                SpatialIntFloatKey::Float(key) => floats.push((index, key)),
            }
        }
        let area = self.area;
        let mut all_seen = true;
        let ints_found = get_many_entries_mut(&mut self.int, &ints, |index, entry| {
            let entry = entry_to_float(entry);
            all_seen &= area.sees(&entry.bounding_box());
            found(index, entry);
        });
        ints_found && all_seen && get_many_entries_mut(&mut self.float, &floats, |index, entry| found(index, entry.map_key(SpatialIntFloatKey::Float)))
    }
}

impl_composite_view!(
    [VwI, VwF, KI, KF, V, I, F, const N: usize] SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F,
    where [
        VwI: ISpatialView<KI, V, RectOf<I, N>, I, N>,
        VwF: ISpatialView<KF, V, RectOf<F, N>, F, N>,
        KI: SpatialKey,
        KF: SpatialKey,
        I: Integer + CastInto<F> + CastFrom<F>,
        F: Float
    ]
);
impl_composite_view_mut!(
    [VwI, VwF, KI, KF, V, I, F, const N: usize] SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F,
    where [
        VwI: ISpatialViewMut<KI, V, RectOf<I, N>, I, N>,
        VwF: ISpatialViewMut<KF, V, RectOf<F, N>, F, N>,
        KI: SpatialKey,
        KF: SpatialKey,
        I: Integer + CastInto<F> + CastFrom<F>,
        F: Float
    ]
);
impl_composite_view_move!(
    [SI, SF, VwI, VwF, KI, KF, V, I, F, const N: usize] SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>, SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F,
    where [
        SI: SpatialMove<KI, I, N>,
        SF: SpatialMove<KF, F, N>,
        VwI: ISpatialViewMove<SI, KI, V, RectOf<I, N>, I, N>,
        VwF: ISpatialViewMove<SF, KF, V, RectOf<F, N>, F, N>,
        KI: SpatialKey,
        KF: SpatialKey,
        I: Integer + CastInto<F> + CastFrom<F>,
        F: Float
    ]
);

/// The entries of both spatials of a [`SpatialIntFloatView`]: the integer ones first.
pub struct SpatialIntFloatIter<EI, EF, KI, KF, I, F, const N: usize> {
    int: EI,
    float: EF,
    area: FloatArea<F, N>,
    entry: PhantomData<fn() -> (KI, KF, I)>,
}
impl<'b, EI, EF, KI, KF, R, I, F, const N: usize> Iterator for SpatialIntFloatIter<EI, EF, KI, KF, I, F, N>
where
    EI: Iterator<Item = SpatialEntryOf<'b, KI, R, RectOf<I, N>, I, N>>,
    EF: Iterator<Item = SpatialEntryOf<'b, KF, R, RectOf<F, N>, F, N>>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + 'b,
    F: Float + 'b,
{
    type Item = SpatialEntryOf<'b, SpatialIntFloatKey<KI, KF>, R, RectOf<F, N>, F, N>;

    fn next(&mut self) -> Option<Self::Item> {
        for entry in self.int.by_ref() {
            let entry = entry_to_float(entry);
            if self.area.sees(&entry.bounding_box()) {
                return Some(entry);
            }
        }
        self.float.next().map(|entry| entry.map_key(SpatialIntFloatKey::Float))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let (int, float) = (self.int.size_hint(), self.float.size_hint());
        (float.0, int.1.zip(float.1).and_then(|(int, float)| int.checked_add(float)))
    }
}

/// The entries of both.
impl<'b, VwI, VwF, KI, KF, V, I, F, const N: usize> IntoIterator for &'b SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    VwI: ISpatialView<KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialView<KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F>,
    F: Float,
{
    type Item = SpatialEntryRef<'b, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>;
    type IntoIter = SpatialIntFloatIter<VwI::IterNonDeterminist<'b>, VwF::IterNonDeterminist<'b>, KI, KF, I, F, N>;
    fn into_iter(self) -> Self::IntoIter {
        SpatialIntFloatIter { int: self.int.iter_non_determinist(), float: self.float.iter_non_determinist(), area: self.area, entry: PhantomData }
    }
}
/// The entries of both: their value can change.
impl<'b, VwI, VwF, KI, KF, V, I, F, const N: usize> IntoIterator for &'b mut SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    VwI: ISpatialViewMut<KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialViewMut<KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F>,
    F: Float,
{
    type Item = SpatialEntryMut<'b, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>;
    type IntoIter = SpatialIntFloatIter<VwI::IterMutNonDeterminist<'b>, VwF::IterMutNonDeterminist<'b>, KI, KF, I, F, N>;
    fn into_iter(self) -> Self::IntoIter {
        SpatialIntFloatIter { int: self.int.iter_mut_non_determinist(), float: self.float.iter_mut_non_determinist(), area: self.area, entry: PhantomData }
    }
}
/// The entries of both, for the lifetime of the structure: by ref or by mut, like the views of the spatials.
impl<'a, VwI, VwF, KI, KF, V, R, I, F, const N: usize> IntoIterator for SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    VwI: IntoIterator<Item = SpatialEntryOf<'a, KI, R, RectOf<I, N>, I, N>>,
    VwF: IntoIterator<Item = SpatialEntryOf<'a, KF, R, RectOf<F, N>, F, N>>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + 'a,
    F: Float + 'a,
{
    type Item = SpatialEntryOf<'a, SpatialIntFloatKey<KI, KF>, R, RectOf<F, N>, F, N>;
    type IntoIter = SpatialIntFloatIter<VwI::IntoIter, VwF::IntoIter, KI, KF, I, F, N>;
    fn into_iter(self) -> Self::IntoIter {
        SpatialIntFloatIter { int: self.int.into_iter(), float: self.float.into_iter(), area: self.area, entry: PhantomData }
    }
}

/// How an entry of a [`SpatialIntFloat`] is moved: like the one of its spatial (by `SI` or `SF`), rounded for an integer one.
pub struct SpatialIntFloatMove<SI, SF, I>(PhantomData<fn() -> (SI, SF, I)>);
/// Moves an entry in the spatial it is in.
pub enum SpatialIntFloatMover<'a, MI, MF, I, const N: usize> {
    Int {
        /// The rectangle of the entity: the entry only has a float one.
        rect: &'a mut RectOf<I, N>,
        mover: MI,
    },
    Float(MF),
}
impl<SI, SF, KI, KF, I, F, const N: usize> SpatialMove<SpatialIntFloatKey<KI, KF>, F, N> for SpatialIntFloatMove<SI, SF, I>
where
    SI: SpatialMove<KI, I, N>,
    SF: SpatialMove<KF, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastFrom<F>,
    F: Float,
{
    type Mover<'a>
        = SpatialIntFloatMover<'a, SI::Mover<'a>, SF::Mover<'a>, I, N>
    where
        Self: 'a;
}
impl<'a, MI, MF, KI, KF, I, F, const N: usize> SpatialMover<SpatialIntFloatKey<KI, KF>, F, N> for SpatialIntFloatMover<'a, MI, MF, I, N>
where
    MI: SpatialMover<KI, I, N>,
    MF: SpatialMover<KF, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastFrom<F>,
    F: Float,
{
    fn move_entry(&mut self, key: SpatialIntFloatKey<KI, KF>, old: RectOf<F, N>, new: RectOf<F, N>) {
        match (self, key) {
            (Self::Int { rect, mover }, SpatialIntFloatKey::Int(key)) => {
                let old = std::mem::replace(*rect, rect_to_int(new));
                if old != **rect {
                    mover.move_entry(key, old, **rect);
                }
            }
            (Self::Float(mover), SpatialIntFloatKey::Float(key)) => mover.move_entry(key, old, new),
            _ => unreachable!("the key and the mover come from the same spatial"),
        }
    }
}
/// The entry of an integer entity, moved with a float rectangle.
fn int_entry_move<'a, SI, SF, KI, KF, V, I, F, const N: usize>(
    entry: SpatialEntryMove<'a, SI, KI, V, RectOf<I, N>, I, N>,
) -> SpatialEntryMove<'a, SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>
where
    SI: SpatialMove<KI, I, N>,
    SF: SpatialMove<KF, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    entry.convert(SpatialIntFloatKey::Int, |hitbox, _, mover| {
        let HitboxMut::Borrowed(rect) = hitbox else {
            unreachable!("a spatial gives the rectangle it stores")
        };
        let float = rect_to_float(*rect);
        (HitboxMut::Owned(float), float, SpatialIntFloatMover::Int { rect, mover })
    })
}
fn float_entry_move<'a, SI, SF, KI, KF, V, I, F, const N: usize>(
    entry: SpatialEntryMove<'a, SF, KF, V, RectOf<F, N>, F, N>,
) -> SpatialEntryMove<'a, SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>
where
    SI: SpatialMove<KI, I, N>,
    SF: SpatialMove<KF, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    entry.convert(SpatialIntFloatKey::Float, |hitbox, indexed_box, mover| (hitbox, indexed_box, SpatialIntFloatMover::Float(mover)))
}

impl<SI, SF, VwI, VwF, KI, KF, V, I, F, const N: usize> ISpatialIterMove<SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>
    for SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    SI: SpatialMove<KI, I, N>,
    SF: SpatialMove<KF, F, N>,
    VwI: ISpatialViewMove<SI, KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialViewMove<SF, KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    fn for_each_move_non_determinist<Func>(&mut self, mut f: Func)
    where
        Func: FnMut(SpatialEntryMove<'_, SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>),
    {
        // The keys are taken before any move.
        let keys: Vec<_> = self.iter_non_determinist().map(|entry| entry.key()).collect();
        for key in keys {
            if let Some(entry) = self.get_entry_move(key) {
                f(entry);
            }
        }
    }
    fn for_each_move<Func>(&mut self, mut f: Func)
    where
        Func: FnMut(SpatialEntryMove<'_, SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>),
    {
        // The keys are taken before any move.
        let keys: Vec<_> = self.iter().map(|entry| entry.key()).collect();
        for key in keys {
            if let Some(entry) = self.get_entry_move(key) {
                f(entry);
            }
        }
    }
}
impl<SI, SF, VwI, VwF, KI, KF, V, I, F, const N: usize> ISpatialViewMove<SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>
    for SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    SI: SpatialMove<KI, I, N>,
    SF: SpatialMove<KF, F, N>,
    VwI: ISpatialViewMove<SI, KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialViewMove<SF, KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    fn get_entry_move(
        &mut self,
        key: SpatialIntFloatKey<KI, KF>,
    ) -> Option<SpatialEntryMove<'_, SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>> {
        match key {
            SpatialIntFloatKey::Int(key) => {
                let entry = self.int.get_entry_move(key)?;
                self.area.sees(&rect_to_float(entry.bounding_box())).then(|| int_entry_move(entry))
            }
            SpatialIntFloatKey::Float(key) => self.float.get_entry_move(key).map(float_entry_move),
        }
    }
}

/// Reborrows the views of the spatials.
impl<VwI, VwF, KI, KF, V, I, F, const N: usize> ISpatialGetView<SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N> for SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    VwI: ISpatialGetView<KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialGetView<KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    type View<'a>
        = SpatialIntFloatView<VwI::View<'a>, VwF::View<'a>, KI, KF, V, I, F, N>
    where
        Self: 'a,
        V: 'a,
        RectOf<F, N>: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        SpatialIntFloatView::new(self.int.view(), self.float.view(), self.area)
    }
}
impl<VwI, VwF, KI, KF, V, I, F, const N: usize> ISpatialGetViewMut<SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N> for SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    VwI: ISpatialGetViewMut<KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialGetViewMut<KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    type ViewMut<'a>
        = SpatialIntFloatView<VwI::ViewMut<'a>, VwF::ViewMut<'a>, KI, KF, V, I, F, N>
    where
        Self: 'a,
        V: 'a,
        RectOf<F, N>: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        SpatialIntFloatView::new(self.int.view_mut(), self.float.view_mut(), self.area)
    }
}
impl<SI, SF, VwI, VwF, KI, KF, V, I, F, const N: usize> ISpatialGetViewMove<SpatialIntFloatMove<SI, SF, I>, SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>
    for SpatialIntFloatView<VwI, VwF, KI, KF, V, I, F, N>
where
    SI: SpatialMove<KI, I, N>,
    SF: SpatialMove<KF, F, N>,
    VwI: ISpatialGetViewMove<SI, KI, V, RectOf<I, N>, I, N>,
    VwF: ISpatialGetViewMove<SF, KF, V, RectOf<F, N>, F, N>,
    KI: SpatialKey,
    KF: SpatialKey,
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
{
    type ViewMove<'a>
        = SpatialIntFloatView<VwI::ViewMove<'a>, VwF::ViewMove<'a>, KI, KF, V, I, F, N>
    where
        Self: 'a,
        SpatialIntFloatMove<SI, SF, I>: 'a,
        V: 'a,
        RectOf<F, N>: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialIntFloatView::new(self.int.view_move(), self.float.view_move(), self.area)
    }
}

type Id<V, T, const N: usize> = SpatialID<V, T, N>;
type Key<V, I, F, const N: usize> = SpatialIntFloatKey<Id<V, I, N>, Id<V, F, N>>;
type Moved<V, T, const N: usize, A> = <SpatialOf<V, T, N, A> as ISpatial<Id<V, T, N>, V, RectOf<T, N>, T, N>>::Acceleration;

impl<V, const N: usize, I, F, IA, FA> ISpatialGetView<Key<V, I, F, N>, V, RectOf<F, N>, F, N> for SpatialIntFloat<V, V, N, I, F, IA, FA>
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    type View<'a>
        = SpatialIntFloatView<
        <SpatialOf<V, I, N, IA> as ISpatialGetView<Id<V, I, N>, V, RectOf<I, N>, I, N>>::View<'a>,
        <SpatialOf<V, F, N, FA> as ISpatialGetView<Id<V, F, N>, V, RectOf<F, N>, F, N>>::View<'a>,
        Id<V, I, N>,
        Id<V, F, N>,
        V,
        I,
        F,
        N,
    >
    where
        Self: 'a,
        V: 'a,
        RectOf<F, N>: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        SpatialIntFloatView::new(self.int.view(), self.float.view(), FloatArea::ALL)
    }
}
impl<V, const N: usize, I, F, IA, FA> ISpatialGetViewMut<Key<V, I, F, N>, V, RectOf<F, N>, F, N> for SpatialIntFloat<V, V, N, I, F, IA, FA>
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    type ViewMut<'a>
        = SpatialIntFloatView<
        <SpatialOf<V, I, N, IA> as ISpatialGetViewMut<Id<V, I, N>, V, RectOf<I, N>, I, N>>::ViewMut<'a>,
        <SpatialOf<V, F, N, FA> as ISpatialGetViewMut<Id<V, F, N>, V, RectOf<F, N>, F, N>>::ViewMut<'a>,
        Id<V, I, N>,
        Id<V, F, N>,
        V,
        I,
        F,
        N,
    >
    where
        Self: 'a,
        V: 'a,
        RectOf<F, N>: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        SpatialIntFloatView::new(self.int.view_mut(), self.float.view_mut(), FloatArea::ALL)
    }
}
impl<V, const N: usize, I, F, IA, FA>
    ISpatialGetViewMove<SpatialIntFloatMove<Moved<V, I, N, IA>, Moved<V, F, N, FA>, I>, Key<V, I, F, N>, V, RectOf<F, N>, F, N>
    for SpatialIntFloat<V, V, N, I, F, IA, FA>
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    type ViewMove<'a>
        = SpatialIntFloatView<
        <SpatialOf<V, I, N, IA> as ISpatialGetViewMove<Moved<V, I, N, IA>, Id<V, I, N>, V, RectOf<I, N>, I, N>>::ViewMove<'a>,
        <SpatialOf<V, F, N, FA> as ISpatialGetViewMove<Moved<V, F, N, FA>, Id<V, F, N>, V, RectOf<F, N>, F, N>>::ViewMove<'a>,
        Id<V, I, N>,
        Id<V, F, N>,
        V,
        I,
        F,
        N,
    >
    where
        Self: 'a,
        SpatialIntFloatMove<Moved<V, I, N, IA>, Moved<V, F, N, FA>, I>: 'a,
        V: 'a,
        RectOf<F, N>: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialIntFloatView::new(self.int.view_move(), self.float.view_move(), FloatArea::ALL)
    }
}

/// The entries of both moved out: the integer ones first.
pub struct SpatialIntFloatIntoIter<EI, EF, KI, KF, I, F, const N: usize> {
    int: EI,
    float: EF,
    entry: PhantomData<fn() -> (KI, KF, I, F)>,
}
impl<EI, EF, KI, KF, V, I, F, const N: usize> Iterator for SpatialIntFloatIntoIter<EI, EF, KI, KF, I, F, N>
where
    EI: Iterator<Item = SpatialEntry<KI, V, RectOf<I, N>, I, N>>,
    EF: Iterator<Item = SpatialEntry<KF, V, RectOf<F, N>, F, N>>,
    I: Integer + CastInto<F>,
    F: Float,
{
    type Item = SpatialEntry<SpatialIntFloatKey<KI, KF>, V, RectOf<F, N>, F, N>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.int.next() {
            Some(entry) => {
                let rect = rect_to_float(entry.hitbox);
                Some(SpatialEntry::new_with_bounding_box(SpatialIntFloatKey::Int(entry.key), entry.value, rect, rect))
            }
            None => self.float.next().map(|entry| entry.map_key(SpatialIntFloatKey::Float)),
        }
    }
}
impl<V, const N: usize, I, F, IA, FA> IntoIterator for SpatialIntFloat<V, V, N, I, F, IA, FA>
where
    I: Integer + CastInto<F>,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    type Item = SpatialEntry<Key<V, I, F, N>, V, RectOf<F, N>, F, N>;
    type IntoIter =
        SpatialIntFloatIntoIter<<SpatialOf<V, I, N, IA> as IntoIterator>::IntoIter, <SpatialOf<V, F, N, FA> as IntoIterator>::IntoIter, Id<V, I, N>, Id<V, F, N>, I, F, N>;
    fn into_iter(self) -> Self::IntoIter {
        SpatialIntFloatIntoIter { int: self.int.into_iter(), float: self.float.into_iter(), entry: PhantomData }
    }
}
/// The entries are sorted when it is made.
impl<V, const N: usize, I, F, IA, FA> ISpatialIntoIterNearest<Key<V, I, F, N>, V, RectOf<F, N>, F, N> for SpatialIntFloat<V, V, N, I, F, IA, FA>
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    type IntoIterNearest<Q, W>
        = std::vec::IntoIter<SpatialEntry<Key<V, I, F, N>, V, RectOf<F, N>, F, N>>
    where
        RectOf<F, N>: Distance<Q, Output = F>,
        W: BorrowMut<SpatialNearestSearch<Key<V, I, F, N>, F, N>>;
    fn into_iter_nearest_in<Q, W>(self, buffer: W, search: SpatialNearest<Key<V, I, F, N>, Q, F, N>) -> Self::IntoIterNearest<Q, W>
    where
        RectOf<F, N>: Distance<Q, Output = F>,
        W: BorrowMut<SpatialNearestSearch<Key<V, I, F, N>, F, N>>,
    {
        let keys = self.view().iter_nearest_id_in(buffer, search).collect();
        into_nearest(keys, self.into_iter())
    }
}
impl<V, const N: usize, I, F, IA, FA> ISpatial<Key<V, I, F, N>, V, RectOf<F, N>, F, N> for SpatialIntFloat<V, V, N, I, F, IA, FA>
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    type Acceleration = SpatialIntFloatMove<Moved<V, I, N, IA>, Moved<V, F, N, FA>, I>;
}

/// In the spatial of the hitbox when inserting. An entity stays in its spatial when it moves: the hitbox is converted.
impl<V, const N: usize, I, F, IA, FA> SpatialPolicy<SpatialIntFloat<V, V, N, I, F, IA, FA>> for SpatialPolicyDefault
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    type Key = Key<V, I, F, N>;
    type Value = V;
    type Hitbox = SpatialIntFloatHitbox<I, F, N>;
    type Error = SpatialPolicyError;

    fn insert(&mut self, spatial: &mut SpatialIntFloat<V, V, N, I, F, IA, FA>, hitbox: Self::Hitbox, value: V) -> Result<Self::Key, (Self::Error, V)> {
        Ok(match hitbox {
            SpatialIntFloatHitbox::Int(rect) => SpatialIntFloatKey::Int(spatial.int.insert(rect, value)),
            SpatialIntFloatHitbox::Float(rect) => SpatialIntFloatKey::Float(spatial.float.insert(rect, value)),
        })
    }
    fn move_to(&mut self, spatial: &mut SpatialIntFloat<V, V, N, I, F, IA, FA>, key: Self::Key, hitbox: Self::Hitbox) -> Result<(), Self::Error> {
        let moved = match key {
            SpatialIntFloatKey::Int(key) => spatial.int.set_rect(key, hitbox.to_int()),
            SpatialIntFloatKey::Float(key) => spatial.float.set_rect(key, hitbox.to_float()),
        };
        moved.then_some(()).ok_or(SpatialPolicyError::NotFound)
    }
    fn remove(&mut self, spatial: &mut SpatialIntFloat<V, V, N, I, F, IA, FA>, key: Self::Key) -> Result<V, Self::Error> {
        match key {
            SpatialIntFloatKey::Int(key) => spatial.int.remove(key).map(SpatialEntity::into_value),
            SpatialIntFloatKey::Float(key) => spatial.float.remove(key).map(SpatialEntity::into_value),
        }
        .ok_or(SpatialPolicyError::NotFound)
    }
}

/// Also between an integer and a float entity.
impl<V, const N: usize, I, F, IA, FA> SpatialPolicy<SpatialIntFloat<V, V, N, I, F, IA, FA>> for SpatialPolicyNoOverlap
where
    I: Integer + CastInto<F> + CastFrom<F>,
    F: Float,
    IA: SpatialAcceleration,
    FA: SpatialAcceleration,
{
    type Key = Key<V, I, F, N>;
    type Value = V;
    type Hitbox = SpatialIntFloatHitbox<I, F, N>;
    type Error = SpatialPolicyNoOverlapError<Key<V, I, F, N>>;

    fn insert(&mut self, spatial: &mut SpatialIntFloat<V, V, N, I, F, IA, FA>, hitbox: Self::Hitbox, value: V) -> Result<Self::Key, (Self::Error, V)> {
        if let Some(other) = first_overlapping(spatial, hitbox.to_float(), None) {
            return Err((SpatialPolicyNoOverlapError::Overlap(other), value));
        }
        SpatialPolicyDefault.insert(spatial, hitbox, value).map_err(|(_, value)| (SpatialPolicyNoOverlapError::NotFound, value))
    }
    fn move_to(&mut self, spatial: &mut SpatialIntFloat<V, V, N, I, F, IA, FA>, key: Self::Key, hitbox: Self::Hitbox) -> Result<(), Self::Error> {
        if spatial.view().get(key).is_none() {
            return Err(SpatialPolicyNoOverlapError::NotFound);
        }
        // Where it really goes.
        let hitbox = match key {
            SpatialIntFloatKey::Int(_) => SpatialIntFloatHitbox::Int(hitbox.to_int()),
            SpatialIntFloatKey::Float(_) => SpatialIntFloatHitbox::Float(hitbox.to_float()),
        };
        if let Some(other) = first_overlapping(spatial, hitbox.to_float(), Some(key)) {
            return Err(SpatialPolicyNoOverlapError::Overlap(other));
        }
        SpatialPolicyDefault.move_to(spatial, key, hitbox).map_err(|_| SpatialPolicyNoOverlapError::NotFound)
    }
    fn remove(&mut self, spatial: &mut SpatialIntFloat<V, V, N, I, F, IA, FA>, key: Self::Key) -> Result<V, Self::Error> {
        SpatialPolicyDefault.remove(spatial, key).map_err(|_| SpatialPolicyNoOverlapError::NotFound)
    }
}
