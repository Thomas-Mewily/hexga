//! The entity of a spatial: [`SpatialEntity`].
use super::*;

/// An entity of a [`SpatialOf`]: a rectangle and a value.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SpatialEntity<T, P, const N: usize> {
    pub rect: Rectangle<P, N>,
    pub value: T,
}

impl<T, P, const N: usize> SpatialEntity<T, P, N> {
    pub const fn new(rect: Rectangle<P, N>, value: T) -> Self {
        Self { rect, value }
    }

    pub fn rect(&self) -> Rectangle<P, N>
    where
        P: Copy,
    {
        self.rect
    }
    /// The rectangle, by reference: the hitbox of the entity in its spatial.
    pub fn hitbox(&self) -> &Rectangle<P, N> {
        &self.rect
    }
    /// For an entity in a spatial, use [`SpatialEntitiesOf::set_rect`]: it also updates the index.
    pub fn set_rect(&mut self, rect: Rectangle<P, N>) {
        self.rect = rect;
    }
    pub fn value(&self) -> &T {
        &self.value
    }
    pub fn value_mut(&mut self) -> &mut T {
        &mut self.value
    }
    /// The rectangle and the value, both mutable. For an entity in a spatial, a changed rectangle must be updated in the index.
    pub fn rect_and_value_mut(&mut self) -> (&mut Rectangle<P, N>, &mut T) {
        (&mut self.rect, &mut self.value)
    }
    pub fn into_value(self) -> T {
        self.value
    }
}
