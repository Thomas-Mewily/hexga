//! The entities of the spatials: [`SpatialEntityRect`] and [`SpatialEntity`].
use super::*;

// TODO: review it


/// The coordinate type of a spatial: a float or an integer.
pub trait SpatialScalar: Primitive + CastIntoInteger + CastIntoFloat + IsFinite {}
impl<P> SpatialScalar for P where P: Primitive + CastIntoInteger + CastIntoFloat + IsFinite {}

/// An entity of a [`SpatialEntitiesOf`]: a rectangle and a value.
///
/// Implemented by [`SpatialEntityRect`] (for [`SpatialRectOf`]) and [`SpatialEntity`] (for [`SpatialOf`]).
pub trait ISpatialEntity<P, const N: usize>: Sized {
    type Value;
    /// The entity keeps a margin around its rectangle in the index ([`ISpatialEntity::margin`]).
    const HAS_MARGIN: bool;

    fn new(rect: Rectangle<P, N>, value: Self::Value) -> Self;
    fn rect(&self) -> Rectangle<P, N>;
    /// For an entity in a spatial, use [`SpatialEntitiesOf::set_rect`]: it also updates the index.
    fn set_rect(&mut self, rect: Rectangle<P, N>);
    fn value(&self) -> &Self::Value;
    fn value_mut(&mut self) -> &mut Self::Value;
    /// The rectangle and the value, both mutable. For an entity in a spatial, a changed rectangle must be updated in the index.
    fn rect_and_value_mut(&mut self) -> (&mut Rectangle<P, N>, &mut Self::Value);
    fn into_value(self) -> Self::Value;
    /// The margin kept around the rectangle in the index, when [`ISpatialEntity::HAS_MARGIN`].
    fn margin(&self) -> P;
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
    P: SpatialScalar,
{
    type Value = T;
    const HAS_MARGIN: bool = false;

    fn new(rect: Rectangle<P, N>, value: T) -> Self {
        Self { rect, value }
    }
    fn rect(&self) -> Rectangle<P, N> {
        self.rect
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
    fn rect_and_value_mut(&mut self) -> (&mut Rectangle<P, N>, &mut T) {
        (&mut self.rect, &mut self.value)
    }
    fn into_value(self) -> T {
        self.value
    }
    fn margin(&self) -> P {
        P::ZERO
    }
}

/// An entity of a [`SpatialOf`]: a rectangle, a value and a speed.
///
/// `speed` is about the distance the entity moves per second, `0` when it doesn't move (the default).
/// The index keeps a margin of `speed` around its rectangle: moving inside it doesn't move the entity in the index.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SpatialEntity<T, P, const N: usize> {
    pub rect: Rectangle<P, N>,
    pub value: T,
    #[cfg_attr(feature = "serde", serde(default))]
    pub speed: P,
}

impl<T, P, const N: usize> SpatialEntity<T, P, N>
where
    P: SpatialScalar,
{
    /// An entity that doesn't move: its speed is `0`.
    pub fn new(rect: Rectangle<P, N>, value: T) -> Self {
        Self { rect, value, speed: P::ZERO }
    }
    /// With a speed: about the distance it moves per second.
    pub fn with_speed(self, speed: P) -> Self {
        Self { speed, ..self }
    }
}

impl<T, P, const N: usize> ISpatialEntity<P, N> for SpatialEntity<T, P, N>
where
    P: SpatialScalar,
{
    type Value = T;
    const HAS_MARGIN: bool = true;

    fn new(rect: Rectangle<P, N>, value: T) -> Self {
        Self::new(rect, value)
    }
    fn rect(&self) -> Rectangle<P, N> {
        self.rect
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
    fn rect_and_value_mut(&mut self) -> (&mut Rectangle<P, N>, &mut T) {
        (&mut self.rect, &mut self.value)
    }
    fn into_value(self) -> T {
        self.value
    }
    fn margin(&self) -> P {
        self.speed
    }
}
