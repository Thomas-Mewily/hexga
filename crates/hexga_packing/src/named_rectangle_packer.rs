use hexga_generational::gen_map::GenHashMap;
use hexga_generational::gen_id::GenID;
use hexga_math::prelude::*;
use std::borrow::Borrow;
use std::hash::Hash;
use std::ops::{Deref, Index};

/// Named rectangles within one enclosing rectangle. Each value may carry data alongside its rectangle.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NamedRectanglePacker<S: Clone + Eq + Hash, V: GetRectangle<T, N> + SetRectangle<T, N> = Rect2i, T: Number = int, const N: usize = 2> {
    pub rectangle: RectOf<T, N>,
    pub regions: GenHashMap<S, V>,
}

impl<S, V, T: Number, const N: usize> Default for NamedRectanglePacker<S, V, T, N>
where
    S: Clone + Eq + Hash + Deref<Target = str> + Borrow<str>,
    V: GetRectangle<T, N> + SetRectangle<T, N>,
{
    fn default() -> Self {
        Self::new(RectOf::new(Vector::splat(T::ZERO), Vector::splat(T::ZERO)))
    }
}

impl<S, V, T: Number, const N: usize> NamedRectanglePacker<S, V, T, N>
where
    S: Clone + Eq + Hash + Deref<Target = str> + Borrow<str>,
    V: GetRectangle<T, N> + SetRectangle<T, N>,
{
    pub fn new(rectangle: RectOf<T, N>) -> Self {
        Self { rectangle, regions: GenHashMap::new() }
    }

    pub fn get(&self, name: &str) -> Option<&V> {
        self.regions.get(name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut V> {
        self.regions.get_mut(name)
    }

    /// Stores a value whose rectangle is already positioned inside the enclosing rectangle.
    pub fn insert(&mut self, name: S, value: V) -> Option<V> {
        assert!(self.rectangle.is_rect_inside(value.rect()), "region lies outside the packer");
        self.regions.insert(name, value).1
    }

    pub fn iter(&self) -> impl Iterator<Item = (&S, &V)> {
        self.regions.iter().map(|(_, name, value)| (name, value))
    }
}

impl<S, V, T: Number, const N: usize> Index<&str> for NamedRectanglePacker<S, V, T, N>
where
    S: Clone + Eq + Hash + Deref<Target = str> + Borrow<str>,
    V: GetRectangle<T, N> + SetRectangle<T, N>,
{
    type Output = V;

    fn index(&self, name: &str) -> &Self::Output {
        self.get(name).expect("unknown region name")
    }
}

impl<S, V, T: Number> NamedRectanglePacker<S, V, T, 2>
where
    S: Clone + Eq + Hash + Deref<Target = str> + Borrow<str>,
    V: GetRectangle<T, 2> + SetRectangle<T, 2>,
{
    /// Places a value in the first free position found at an existing rectangle edge.
    pub fn allocate(&mut self, name: S, mut value: V) -> Result<GenID<V>, V> {
        if self.regions.get(name.deref()).is_some() {
            return Err(value);
        }
        let size = value.size();
        if size.x <= T::ZERO || size.y <= T::ZERO {
            return Err(value);
        }
        let x_positions = std::iter::once(self.rectangle.pos.x)
            .chain(self.regions.values().map(|region| region.pos().x + region.size().x))
            .collect::<Vec<_>>();
        let y_positions = std::iter::once(self.rectangle.pos.y)
            .chain(self.regions.values().map(|region| region.pos().y + region.size().y))
            .collect::<Vec<_>>();
        for y in y_positions {
            for &x in &x_positions {
                let rect = RectOf::new(Vector([x, y]), size);
                if !self.rectangle.is_rect_inside(rect) {
                    continue;
                }
                if self.regions.values().any(|other| other.rect().intersect(rect).is_some()) {
                    continue;
                }
                if !value.set_rect(rect) {
                    continue;
                }
                return Ok(self.regions.insert(name, value).0);
            }
        }
        Err(value)
    }
}
