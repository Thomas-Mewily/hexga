//! Drawables that change the state of the renderer instead of drawing something: the color, the thickness, the sampler, the matrix...
//!
//! They let a list of drawables describe a whole scene:
//!
//! ```ignore
//! (
//!     DrawPush((Color::RED, LineThickness(0.1))),
//!     Segment2::new(vec2(0., 0.), vec2(1., 1.)),
//!     DrawPop::<(Color, LineThickness)>::new(),
//!     // The same, in one value.
//!     DrawWith::new((Color::RED, LineThickness(0.1)), Segment2::new(vec2(0., 1.), vec2(1., 0.))),
//! ).draw();
//! ```

use super::*;
use std::marker::PhantomData;

/// Something that has a current value in the renderer, with a stack: see [`DrawPush`], [`DrawPop`], [`DrawDup`], [`DrawSet`] and [`DrawWith`].
///
/// Implemented for every color, [`LineThickness`], [`Font`], [`Sampler`], `Mat4`, [`Viewport`], [`Scissor`], the shader ([`ShaderState`], [`Shader`]
/// and the built-in effects: [`ShaderEffect`], [`Vignette`], [`Bloom`]... see [`IShaderEffect`]), and tuples of them.
pub trait DrawState {
    /// What the stack contains: every color is converted to [`Color`].
    type Value;

    /// Replaces the current value.
    fn set_in<R: Drawer>(&self, drawer: &mut R);
    /// Makes it the current value, until [`Self::pop_in`].
    fn push_in<R: Drawer>(&self, drawer: &mut R);
    /// Removes the current value, and restores the previous one. `None` when there is no previous value: nothing changes.
    fn pop_in<R: Drawer>(drawer: &mut R) -> Option<Self::Value>;
    /// Pushes the current value again: to change it, then restore it with [`Self::pop_in`].
    fn dup_in<R: Drawer>(drawer: &mut R);
}

/// The methods of [`DrawState`] for a value in the stack `$value`.
macro_rules! draw_state_stack {
    ($value:ty, |$this:ident| $to_value:expr, |$drawer:ident, $new:ident| $set:expr) => {
        type Value = $value;
        fn set_in<R: Drawer>(&self, $drawer: &mut R) {
            let $this = self;
            let $new: $value = $to_value;
            $set;
        }
        fn push_in<R: Drawer>(&self, drawer: &mut R) {
            let $this = self;
            let value: $value = $to_value;
            Push::<$value>::push(drawer, value);
        }
        fn pop_in<R: Drawer>(drawer: &mut R) -> Option<$value> {
            Pop::<$value>::pop(drawer)
        }
        fn dup_in<R: Drawer>(drawer: &mut R) {
            Dup::<$value>::dup(drawer);
        }
    };
}

impl<T> DrawState for Rgba<T>
where
    Self: IColor + Copy,
    float: CastRangeFrom<<Self as IColor>::Component>,
{
    draw_state_stack!(Color, |this| IColor::to_rgba_of::<float>(*this), |drawer, color| drawer.set_color(color));
}
impl<T> DrawState for HslaOf<T>
where
    Self: IColor + Copy,
    float: CastRangeFrom<<Self as IColor>::Component>,
{
    draw_state_stack!(Color, |this| IColor::to_rgba_of::<float>(*this), |drawer, color| drawer.set_color(color));
}
impl DrawState for LineThickness {
    draw_state_stack!(LineThickness, |this| *this, |drawer, thickness| drawer.set_thickness(thickness.0));
}
impl DrawState for Font {
    draw_state_stack!(Font, |this| this.clone_handle(), |drawer, font| drawer.set_font(font));
}
impl DrawState for Sampler {
    draw_state_stack!(Option<Sampler>, |this| Some(*this), |drawer, sampler| drawer.set_sampler(sampler));
}
/// `None` uses the sampler of each texture.
impl DrawState for Option<Sampler> {
    draw_state_stack!(Option<Sampler>, |this| *this, |drawer, sampler| drawer.set_sampler(sampler));
}
impl DrawState for Mat4 {
    draw_state_stack!(Mat4, |this| *this, |drawer, matrix| drawer.set_matrix(matrix));
}
impl DrawState for Viewport {
    draw_state_stack!(Viewport, |this| *this, |drawer, viewport| drawer.set_viewport(viewport));
}
impl DrawState for Scissor {
    draw_state_stack!(Scissor, |this| *this, |drawer, scissor| drawer.set_scissor(scissor));
}
impl DrawState for ShaderState {
    draw_state_stack!(ShaderState, |this| this.clone(), |drawer, state| drawer.set_shader(state.shader).set_shader_params(state.params));
}
/// With all its parameters at zero.
impl DrawState for Shader {
    draw_state_stack!(ShaderState, |this| ShaderState::from(this.clone()), |drawer, state| drawer.set_shader(state.shader).set_shader_params(state.params));
}
macro_rules! impl_effect_state {
    ($($effect:ident),*) => {
        $(
            /// No shader when it changes nothing (its default value).
            impl<T: Float + CastInto<GpuFloat>> DrawState for $effect<T> {
                draw_state_stack!(ShaderState, |this| this.shader_state(), |drawer, state| drawer.set_shader(state.shader).set_shader_params(state.params));
            }
            /// Drawing an effect makes it the one of the next draws: it replaces the last shader of the stack.
            impl<T: Float + CastInto<GpuFloat>> Drawable for $effect<T> {
                fn draw_in<R: Drawer>(&self, drawer: &mut R) {
                    self.set_in(drawer);
                }
            }
        )*
    };
}
impl_effect_state!(
    ShaderEffect, ColorShift, Fisheye, Pixelate, Blur, Bloom, ChromaticAberration, ColorGrade, Dither, EdgeDetect, FilmGrain, FrostedGlass, Glow,
    GradientMap, Halftone, Hologram, Holographic, LightRays, Posterize, Shockwave, Toon, Vignette, Voronoi, Wireframe, Wobble
);

macro_rules! impl_tuple_state {
    ($($name:ident $index:tt),*) => {
        /// Every state of the tuple.
        impl<$($name: DrawState),*> DrawState for ($($name,)*) {
            type Value = ($($name::Value,)*);
            fn set_in<Renderer: Drawer>(&self, drawer: &mut Renderer) {
                $(self.$index.set_in(drawer);)*
            }
            fn push_in<Renderer: Drawer>(&self, drawer: &mut Renderer) {
                $(self.$index.push_in(drawer);)*
            }
            /// `None` when one of the stacks had no previous value: the other ones are still popped.
            fn pop_in<Renderer: Drawer>(drawer: &mut Renderer) -> Option<Self::Value> {
                let values = ($($name::pop_in(drawer),)*);
                Some(($(values.$index?,)*))
            }
            fn dup_in<Renderer: Drawer>(drawer: &mut Renderer) {
                $($name::dup_in(drawer);)*
            }
        }
    };
}
impl_tuple_state!(A 0);
impl_tuple_state!(A 0, B 1);
impl_tuple_state!(A 0, B 1, C 2);
impl_tuple_state!(A 0, B 1, C 2, D 3);

/// Drawing a color makes it the one of the next shapes: it replaces the last color of the stack.
impl<T> Drawable for Rgba<T>
where
    Self: DrawState,
{
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.set_in(drawer);
    }
}
/// Drawing a color makes it the one of the next shapes: it replaces the last color of the stack.
impl<T> Drawable for HslaOf<T>
where
    Self: DrawState,
{
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.set_in(drawer);
    }
}
/// Drawing a thickness makes it the one of the next lines: it replaces the last one of the stack.
impl Drawable for LineThickness {
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.set_in(drawer);
    }
}
/// Drawing a sampler makes it the one of the next textures: it replaces the last one of the stack.
///
/// To use the sampler of each texture again: `DrawSet(None::<Sampler>)`.
impl Drawable for Sampler {
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.set_in(drawer);
    }
}

/// Replaces the current state, ex: `DrawSet(Color::RED)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawSet<T>(pub T);
impl<T: DrawState> Drawable for DrawSet<T> {
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.0.set_in(drawer);
    }
}

/// Makes it the current state until the next [`DrawPop`] of the same type, ex: `DrawPush(Color::RED)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawPush<T>(pub T);
impl<T: DrawState> Drawable for DrawPush<T> {
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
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
        impl<T: DrawState> Drawable for $name<T> {
            fn draw_in<R: Drawer>(&self, drawer: &mut R) {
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
pub struct DrawWith<T, D> {
    pub state: T,
    pub value: D,
}
impl<T, D> DrawWith<T, D> {
    pub const fn new(state: T, value: D) -> Self {
        Self { state, value }
    }
}
impl<T: DrawState, D: Drawable> Drawable for DrawWith<T, D> {
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.state.push_in(drawer);
        self.value.draw_in(drawer);
        T::pop_in(drawer);
    }
}
