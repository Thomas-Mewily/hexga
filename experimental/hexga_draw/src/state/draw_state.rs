//! Drawables that change the state of the renderer instead of drawing something: the color, the thickness, the sampler, the matrix...
//!
//! They let a list of drawables describe a whole scene:
//!
//! ```ignore
//! Draw.shape((
//!     DrawPush((Color::RED, LineThickness(0.1))),
//!     Segment2::new(vec2(0., 0.), vec2(1., 1.)),
//!     DrawPop::<(Color, LineThickness)>::new(),
//!     // The same, in one value.
//!     DrawWith::new((Color::RED, LineThickness(0.1)), Segment2::new(vec2(0., 1.), vec2(1., 0.))),
//! ));
//! ```

use super::*;
use std::marker::PhantomData;

/// Something that has a current value in the drawer `D`, with a stack: see [`DrawPush`], [`DrawPop`], [`DrawDup`], [`DrawSet`] and [`DrawWith`].
///
/// Implemented for every [`StackState`] (a color, a [`ColorMix`], a [`LineThickness`], a `Mat4`...), and tuples of states.
pub trait DrawState<D> {
    /// What the stack contains: every color is converted to [`Color`].
    type Value;

    /// Replaces the current value, and returns the old one: give it to [`Self::restore_in`] to restore it.
    fn replace_in(&self, drawer: &mut D) -> Self::Value;
    /// Like [`Self::replace_in`], but a [`ColorMix`] is added to the current one: for a [`DrawWith`].
    #[inline]
    fn mix_in(&self, drawer: &mut D) -> Self::Value {
        self.replace_in(drawer)
    }
    /// Replaces the current value with one returned by [`Self::replace_in`].
    fn restore_in(value: Self::Value, drawer: &mut D);
    /// Makes it the current value, until [`Self::pop_in`].
    fn push_in(&self, drawer: &mut D);
    /// Removes the current value, and restores the previous one. `None` when there is no previous value: nothing changes.
    fn pop_in(drawer: &mut D) -> Option<Self::Value>;
    /// Pushes the current value again: to change it, then restore it with [`Self::pop_in`].
    fn dup_in(drawer: &mut D);
}

/// A value of one of the stacks of a drawer ([`DrawStack`]): what to implement to have a [`DrawState`].
pub trait StackState {
    /// What the stack contains.
    type Value;
    /// The value to put in the stack.
    fn stack_value(&self) -> Self::Value;
    /// The value for a [`DrawWith`]: from the current one for a [`ColorMix`], which is added to it.
    #[inline]
    fn mixed_with(&self, _current: &Self::Value) -> Self::Value {
        self.stack_value()
    }
}
impl<D, T> DrawState<D> for T
where
    T: StackState,
    D: DrawStack<T::Value>,
{
    type Value = T::Value;
    #[inline]
    fn replace_in(&self, drawer: &mut D) -> Self::Value {
        drawer.update_current(|_| self.stack_value())
    }
    #[inline]
    fn mix_in(&self, drawer: &mut D) -> Self::Value {
        drawer.update_current(|current| self.mixed_with(current))
    }
    #[inline]
    fn restore_in(value: Self::Value, drawer: &mut D) {
        drawer.update_current(|_| value);
    }
    #[inline]
    fn push_in(&self, drawer: &mut D) {
        Push::<T::Value>::push(drawer, self.stack_value());
    }
    #[inline]
    fn pop_in(drawer: &mut D) -> Option<Self::Value> {
        Pop::<T::Value>::pop(drawer)
    }
    #[inline]
    fn dup_in(drawer: &mut D) {
        Dup::<T::Value>::dup(drawer);
    }
}

impl<T: StackState + ?Sized> StackState for &T {
    type Value = T::Value;
    #[inline]
    fn stack_value(&self) -> Self::Value {
        T::stack_value(self)
    }
    #[inline]
    fn mixed_with(&self, current: &Self::Value) -> Self::Value {
        T::mixed_with(self, current)
    }
}
impl<T> StackState for Rgba<T>
where
    Self: IColor + Copy,
    float: CastRangeFrom<<Self as IColor>::Component>,
{
    type Value = Color;
    #[inline]
    fn stack_value(&self) -> Color {
        IColor::to_rgba_of::<float>(*self)
    }
}
impl<T> StackState for HslaOf<T>
where
    Self: IColor + Copy,
    float: CastRangeFrom<<Self as IColor>::Component>,
{
    type Value = Color;
    #[inline]
    fn stack_value(&self) -> Color {
        IColor::to_rgba_of::<float>(*self)
    }
}
impl StackState for ColorMix {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        *self
    }
    #[inline]
    fn mixed_with(&self, current: &Self) -> Self {
        current.mix(*self)
    }
}
impl StackState for LineThickness {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        *self
    }
}
impl StackState for Mat4 {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        *self
    }
}
impl StackState for Viewport {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        *self
    }
}
impl StackState for Scissor {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        *self
    }
}
/// A state that can be missing, ex: `None` uses the sampler of each texture.
impl<T: Clone> StackState for Option<T> {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        self.clone()
    }
}

/// `$rev`: the same, in reverse order, to restore the values in the reverse order they were replaced in (two states can
/// change the same stack, ex: a [`Shader`] and an effect).
macro_rules! impl_tuple_state {
    ($($name:ident $index:tt),* ; $($rev_name:ident $rev:tt),*) => {
        /// Every state of the tuple.
        impl<Dr, $($name: DrawState<Dr>),*> DrawState<Dr> for ($($name,)*) {
            type Value = ($($name::Value,)*);
            #[inline]
            fn replace_in(&self, drawer: &mut Dr) -> Self::Value {
                ($(self.$index.replace_in(drawer),)*)
            }
            #[inline]
            fn mix_in(&self, drawer: &mut Dr) -> Self::Value {
                ($(self.$index.mix_in(drawer),)*)
            }
            #[inline]
            fn restore_in(value: Self::Value, drawer: &mut Dr) {
                $($rev_name::restore_in(value.$rev, drawer);)*
            }
            #[inline]
            fn push_in(&self, drawer: &mut Dr) {
                $(self.$index.push_in(drawer);)*
            }
            /// `None` when one of the stacks had no previous value: the other ones are still popped.
            #[inline]
            fn pop_in(drawer: &mut Dr) -> Option<Self::Value> {
                let values = ($($name::pop_in(drawer),)*);
                Some(($(values.$index?,)*))
            }
            #[inline]
            fn dup_in(drawer: &mut Dr) {
                $($name::dup_in(drawer);)*
            }
        }
    };
}
/// No state: changes nothing.
impl<D> DrawState<D> for () {
    type Value = ();
    #[inline]
    fn replace_in(&self, _drawer: &mut D) {}
    #[inline]
    fn restore_in(_value: (), _drawer: &mut D) {}
    #[inline]
    fn push_in(&self, _drawer: &mut D) {}
    #[inline]
    fn pop_in(_drawer: &mut D) -> Option<()> {
        Some(())
    }
    #[inline]
    fn dup_in(_drawer: &mut D) {}
}
impl_tuple_state!(A 0; A 0);
impl_tuple_state!(A 0, B 1; B 1, A 0);
impl_tuple_state!(A 0, B 1, C 2; C 2, B 1, A 0);
impl_tuple_state!(A 0, B 1, C 2, D 3; D 3, C 2, B 1, A 0);

/// Drawing a color makes it the one of the next shapes: it replaces the last color of the stack.
impl<D, T> Drawable<D> for Rgba<T>
where
    Self: DrawState<D>,
{
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        self.replace_in(drawer);
    }
}
/// Drawing a color makes it the one of the next shapes: it replaces the last color of the stack.
impl<D, T> Drawable<D> for HslaOf<T>
where
    Self: DrawState<D>,
{
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        self.replace_in(drawer);
    }
}
/// Drawing a mix makes it the one of the next shapes: it replaces the last one of the stack.
impl<D: DrawStack<ColorMix>> Drawable<D> for ColorMix {
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        self.replace_in(drawer);
    }
}
/// Drawing a thickness makes it the one of the next lines: it replaces the last one of the stack.
impl<D: DrawStack<LineThickness>> Drawable<D> for LineThickness {
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        self.replace_in(drawer);
    }
}
/// Replaces the current state, ex: `DrawSet(Color::RED)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawSet<T>(pub T);
impl<D, T: DrawState<D>> Drawable<D> for DrawSet<T> {
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        self.0.replace_in(drawer);
    }
}

/// Makes it the current state until the next [`DrawPop`] of the same type, ex: `DrawPush(Color::RED)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawPush<T>(pub T);
impl<D, T: DrawState<D>> Drawable<D> for DrawPush<T> {
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        self.0.push_in(drawer);
    }
}

macro_rules! impl_draw_marker {
    ($(#[$doc:meta])* $name:ident, $method:ident) => {
        $(#[$doc])*
        pub struct $name<T>(PhantomData<fn() -> T>);
        impl<T> $name<T> {
            pub const fn new() -> Self {
                Self(PhantomData)
            }
        }
        impl<T> Default for $name<T> {
            fn default() -> Self {
                Self::new()
            }
        }
        impl<T> Clone for $name<T> {
            fn clone(&self) -> Self {
                *self
            }
        }
        impl<T> Copy for $name<T> {}
        impl<T> std::fmt::Debug for $name<T> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}<{}>", stringify!($name), std::any::type_name::<T>())
            }
        }
        impl<D, T: DrawState<D>> Drawable<D> for $name<T> {
            type Output = ();
            #[inline]
            fn draw_in(&self, drawer: &mut D) {
                T::$method(drawer);
            }
        }
    };
}
impl_draw_marker!(
    /// Restores the state before the last [`DrawPush`] (or [`DrawDup`]) of this type, ex: `DrawPop::<Color>::new()`.
    DrawPop, pop_in
);
impl_draw_marker!(
    /// Pushes the current state again, to change it then restore it with a [`DrawPop`], ex: `DrawDup::<Color>::new()`.
    DrawDup, dup_in
);

/// Draws a value with a state, then restores the previous one, ex: `DrawWith::new(Color::RED, segment)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawWith<T, V> {
    pub state: T,
    pub value: V,
}
impl<T, V> DrawWith<T, V> {
    #[inline]
    pub const fn new(state: T, value: V) -> Self {
        Self { state, value }
    }
}
impl<D, T: DrawState<D>, V: Drawable<D>> Drawable<D> for DrawWith<T, V> {
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        let old = self.state.mix_in(drawer);
        self.value.draw_in(drawer);
        T::restore_in(old, drawer);
    }
}
