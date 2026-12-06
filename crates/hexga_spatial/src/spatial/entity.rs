//! The entities of the spatials: [`SpatialEntityRect`] and [`SpatialEntity`].
use super::*;

// TODO: review it


/// An entity of a [`SpatialEntitiesOf`]: a rectangle and a value.
///
/// Implemented by [`SpatialEntityRect`] (for [`SpatialRectOf`]) and [`SpatialEntity`] (for [`SpatialOf`]).
pub trait ISpatialEntity<P, const N: usize>: Sized {
    type Value;
    /// The entity keeps a margin around its rectangle in the index ([`ISpatialEntity::margin`]).
    const HAS_MARGIN: bool;

    fn new(rect: Rectangle<P, N>, value: Self::Value) -> Self;
    fn rect(&self) -> Rectangle<P, N>;
    /// The rectangle, by reference: the hitbox of the entity in its spatial.
    fn hitbox(&self) -> &Rectangle<P, N>;
    /// For an entity in a spatial, use [`SpatialEntitiesOf::set_rect`]: it also updates the index.
    fn set_rect(&mut self, rect: Rectangle<P, N>);
    fn value(&self) -> &Self::Value;
    fn value_mut(&mut self) -> &mut Self::Value;
    /// The rectangle and the value, both mutable. For an entity in a spatial, a changed rectangle must be updated in the index.
    fn rect_and_value_mut(&mut self) -> (&mut Rectangle<P, N>, &mut Self::Value) {
        let (rect, value, _) = self.parts_mut();
        (rect, value)
    }
    fn into_value(self) -> Self::Value;
    /// The margin kept around the rectangle in the index, when [`ISpatialEntity::HAS_MARGIN`].
    fn margin(&self) -> P;

    /// The rectangle of the entity in the index of its spatial.
    ///
    /// Without margin, its rectangle. With a margin ([`ISpatialEntity::HAS_MARGIN`]), the rectangle kept by the entity
    /// for its spatial (see [`ISpatialEntity::parts_mut`]): its rectangle grown by its margin, when it was last moved in
    /// the index.
    fn indexed_rect(&self) -> Rectangle<P, N>;
    /// The rectangle, the value, and the rectangle in the index ([`ISpatialEntity::indexed_rect`]), all mutable.
    ///
    /// The rectangle in the index is `None` without margin (it is the rectangle), and only changed by the spatial.
    fn parts_mut(&mut self) -> (&mut Rectangle<P, N>, &mut Self::Value, Option<&mut Rectangle<P, N>>);
}

/// An entity of a [`SpatialRectOf`]: a rectangle and a value.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SpatialEntityRect<T, P, const N: usize> {
    pub rect: Rectangle<P, N>,
    pub value: T,
}

impl<T, P, const N: usize> SpatialEntityRect<T, P, N> {
    pub const fn new(rect: Rectangle<P, N>, value: T) -> Self {
        Self { rect, value }
    }
}

impl<T, P, const N: usize> ISpatialEntity<P, N> for SpatialEntityRect<T, P, N>
where
    P: Number,
{
    type Value = T;
    const HAS_MARGIN: bool = false;

    fn new(rect: Rectangle<P, N>, value: T) -> Self {
        Self { rect, value }
    }
    fn rect(&self) -> Rectangle<P, N> {
        self.rect
    }
    fn hitbox(&self) -> &Rectangle<P, N> {
        &self.rect
    }
    fn set_rect(&mut self, rect: Rectangle<P, N>) {
        self.rect = rect;
    }
    fn value(&self) -> &T {
        &self.value
    }
    fn value_mut(&mut self) -> &mut T {
        &mut self.value
    }
    fn into_value(self) -> T {
        self.value
    }
    fn margin(&self) -> P {
        P::ZERO
    }
    fn indexed_rect(&self) -> Rectangle<P, N> {
        self.rect
    }
    fn parts_mut(&mut self) -> (&mut Rectangle<P, N>, &mut T, Option<&mut Rectangle<P, N>>) {
        (&mut self.rect, &mut self.value, None)
    }
}

/// An entity of a [`SpatialOf`]: a rectangle, a value and a speed.
///
/// `speed` is about the distance the entity moves per second, `0` when it doesn't move (the default).
/// The index keeps a margin of `speed` around its rectangle: moving inside it doesn't move the entity in the index.
///
/// It also keeps its rectangle in the index of its spatial ([`ISpatialEntity::indexed_rect`]): not compared, printed
/// nor serialized.
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(bound(deserialize = "T: Deserialize<'de>, P: Deserialize<'de> + Number"))
)]
#[derive(Clone, Copy)]
pub struct SpatialEntity<T, P, const N: usize> {
    pub rect: Rectangle<P, N>,
    pub value: T,
    #[cfg_attr(feature = "serde", serde(default = "Zero::zero"))]
    pub speed: P,
    /// Set by the spatial: `rect` grown by `speed`, when the entity was last moved in the index.
    #[cfg_attr(feature = "serde", serde(skip))]
    indexed: Rectangle<P, N>,
}

impl<T, P, const N: usize> SpatialEntity<T, P, N>
where
    P: Number,
{
    /// An entity that doesn't move: its speed is `0`.
    pub fn new(rect: Rectangle<P, N>, value: T) -> Self {
        Self { rect, value, speed: P::ZERO, indexed: rect }
    }
    /// With a speed: about the distance it moves per second.
    pub fn with_speed(self, speed: P) -> Self {
        Self { speed, ..self }
    }
}

impl<T, P, const N: usize> ISpatialEntity<P, N> for SpatialEntity<T, P, N>
where
    P: Number,
{
    type Value = T;
    const HAS_MARGIN: bool = true;

    fn new(rect: Rectangle<P, N>, value: T) -> Self {
        Self::new(rect, value)
    }
    fn rect(&self) -> Rectangle<P, N> {
        self.rect
    }
    fn hitbox(&self) -> &Rectangle<P, N> {
        &self.rect
    }
    fn set_rect(&mut self, rect: Rectangle<P, N>) {
        self.rect = rect;
    }
    fn value(&self) -> &T {
        &self.value
    }
    fn value_mut(&mut self) -> &mut T {
        &mut self.value
    }
    fn into_value(self) -> T {
        self.value
    }
    fn margin(&self) -> P {
        self.speed
    }
    fn indexed_rect(&self) -> Rectangle<P, N> {
        self.indexed
    }
    fn parts_mut(&mut self) -> (&mut Rectangle<P, N>, &mut T, Option<&mut Rectangle<P, N>>) {
        (&mut self.rect, &mut self.value, Some(&mut self.indexed))
    }
}

/// Compares the rectangle, the value and the speed: not the rectangle in the index.
impl<T, P, const N: usize> PartialEq for SpatialEntity<T, P, N>
where
    T: PartialEq,
    P: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.rect == other.rect && self.value == other.value && self.speed == other.speed
    }
}

impl<T, P, const N: usize> fmt::Debug for SpatialEntity<T, P, N>
where
    T: fmt::Debug,
    P: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpatialEntity")
            .field("rect", &self.rect)
            .field("value", &self.value)
            .field("speed", &self.speed)
            .finish()
    }
}
