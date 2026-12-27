//! The containers of drawables: the collections, the pointers, the tuples...
use super::*;

/// Draws every value, in order.
impl<D, T> Drawable<D> for [T]
where
    T: Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        for value in self.iter() {
            value.draw_in(drawer);
        }
    }
}

/// Draws every value, in order.
impl<D, T, const N: usize> Drawable<D> for [T; N]
where
    T: Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.as_slice().draw_in(drawer);
    }
}
/// Draws every value, in order.
impl<D, T> Drawable<D> for Vec<T>
where
    T: Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.as_slice().draw_in(drawer);
    }
}
/// Draws every value, in order.
impl<D, T> Drawable<D> for std::collections::VecDeque<T>
where
    T: Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let (front, back) = self.as_slices();
        front.draw_in(drawer);
        back.draw_in(drawer);
    }
}
/// Draws every value, in order.
impl<D, T> Drawable<D> for std::collections::LinkedList<T>
where
    T: Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        for value in self.iter() {
            value.draw_in(drawer);
        }
    }
}
/// Draws every value, in their order (from the smallest).
///
/// There is no impl for the hash sets and maps: their order changes from a run to another, and so would what is drawn on top.
impl<D, T> Drawable<D> for std::collections::BTreeSet<T>
where
    T: Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        for value in self.iter() {
            value.draw_in(drawer);
        }
    }
}

/// Implements [`Drawable`] for a pointer to a drawable value (`&[T]`, `&mut [T]`, `Box<dyn ...>`...): draws the value, and gives what it gives.
macro_rules! impl_drawable_deref {
    ($($(#[$meta:meta])* [$($generics:tt)*] $ty:ty;)*) => {
        $(
            $(#[$meta])*
            impl<D, $($generics)*> Drawable<D> for $ty
            {
                type Output = T::Output;
                #[inline(always)]
                fn draw_in(&self, drawer: &mut D) -> T::Output {
                    T::draw_in(self, drawer)
                }
            }
        )*
    };
}
impl_drawable_deref!(
    [T: Drawable<D> + ?Sized] &T;
    [T: Drawable<D> + ?Sized] &mut T;
    [T: Drawable<D> + ?Sized] Box<T>;
    [T: Drawable<D> + ?Sized] std::rc::Rc<T>;
    [T: Drawable<D> + ?Sized] std::sync::Arc<T>;
    [T: Drawable<D> + ToOwned + ?Sized] std::borrow::Cow<'_, T>;
);

macro_rules! impl_drawable_tuple {
    ($($name:ident)*) => {
        /// Draws every value, in order.
        impl<D, $($name: Drawable<D>),*> Drawable<D> for ($($name,)*) {
            type Output = ();
            #[allow(non_snake_case)]
            fn draw_in(&self, drawer: &mut D) {
                let ($($name,)*) = self;
                $($name.draw_in(drawer);)*
            }
        }
    };
}
/// Draws nothing.
impl<D> Drawable<D> for () {
    type Output = ();
    fn draw_in(&self, _drawer: &mut D) {}
}
impl_drawable_tuple!(T0);
impl_drawable_tuple!(T0 T1);
impl_drawable_tuple!(T0 T1 T2);
impl_drawable_tuple!(T0 T1 T2 T3);
impl_drawable_tuple!(T0 T1 T2 T3 T4);
impl_drawable_tuple!(T0 T1 T2 T3 T4 T5);
impl_drawable_tuple!(T0 T1 T2 T3 T4 T5 T6);
impl_drawable_tuple!(T0 T1 T2 T3 T4 T5 T6 T7);

impl<D, T> Drawable<D> for Option<T>
where
    T: Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        if let Some(value) = self {
            value.draw_in(drawer);
        }
    }
}

/// Draws the `Ok` value, and nothing for an `Err`.
impl<D, T, E> Drawable<D> for Result<T, E>
where
    T: Drawable<D>,
    E: std::error::Error
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        if let Ok(value) = self {
            value.draw_in(drawer);
        }
    }
}
