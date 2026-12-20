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
/// Implemented for every color, [`ColorMix`], [`BlendMode`], [`LineThickness`], [`Font`], [`Sampler`], `Mat4`, [`Viewport`], [`Scissor`], the shader ([`ShaderState`], [`Shader`]
/// and the built-in effects: [`ShaderEffect`], [`Vignette`], [`Bloom`]... see [`IShaderEffect`]), and tuples of them.
pub trait DrawState {
    /// What the stack contains: every color is converted to [`Color`].
    type Value;

    /// Replaces the current value, and returns the old one: give it to [`Self::restore_in`] to restore it.
    fn replace_in<R: Drawer>(&self, drawer: &mut R) -> Self::Value;
    /// Like [`Self::replace_in`], but a [`ColorMix`] is added to the current one: for a [`DrawWith`].
    #[inline]
    fn mix_in<R: Drawer>(&self, drawer: &mut R) -> Self::Value {
        self.replace_in(drawer)
    }
    /// Replaces the current value with one returned by [`Self::replace_in`].
    fn restore_in<R: Drawer>(value: Self::Value, drawer: &mut R);
    /// Makes it the current value, until [`Self::pop_in`].
    fn push_in<R: Drawer>(&self, drawer: &mut R);
    /// Removes the current value, and restores the previous one. `None` when there is no previous value: nothing changes.
    fn pop_in<R: Drawer>(drawer: &mut R) -> Option<Self::Value>;
    /// Pushes the current value again: to change it, then restore it with [`Self::pop_in`].
    fn dup_in<R: Drawer>(drawer: &mut R);
}

/// The methods of [`DrawState`] for a value in the stack `$value`.
macro_rules! draw_state_stack {
    ($value:ty, |$this:ident| $to_value:expr, |$get_drawer:ident| $get:expr, |$drawer:ident, $new:ident| $set:expr) => {
        type Value = $value;
        fn replace_in<R: Drawer>(&self, drawer: &mut R) -> $value {
            let old: $value = {
                let $get_drawer = &*drawer;
                $get
            };
            let $this = self;
            Self::restore_in($to_value, drawer);
            old
        }
        fn restore_in<R: Drawer>($new: $value, $drawer: &mut R) {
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
    draw_state_stack!(Color, |this| IColor::to_rgba_of::<float>(*this), |drawer| drawer.color(), |drawer, color| drawer.set_color(color));
}
impl<T> DrawState for HslaOf<T>
where
    Self: IColor + Copy,
    float: CastRangeFrom<<Self as IColor>::Component>,
{
    draw_state_stack!(Color, |this| IColor::to_rgba_of::<float>(*this), |drawer| drawer.color(), |drawer, color| drawer.set_color(color));
}
impl DrawState for ColorMix {
    draw_state_stack!(ColorMix, |this| *this, |drawer| drawer.color_mix(), |drawer, mix| drawer.set_color_mix(mix));
    #[inline]
    fn mix_in<R: Drawer>(&self, drawer: &mut R) -> ColorMix {
        let old = drawer.color_mix();
        drawer.set_color_mix(old.mix(*self));
        old
    }
}
impl DrawState for BlendMode {
    draw_state_stack!(BlendMode, |this| *this, |drawer| drawer.blend_mode(), |drawer, mode| drawer.set_blend_mode(mode));
}
impl DrawState for LineThickness {
    draw_state_stack!(LineThickness, |this| *this, |drawer| LineThickness(drawer.thickness()), |drawer, thickness| drawer.set_thickness(thickness.0));
}
impl DrawState for Font {
    draw_state_stack!(Font, |this| this.clone_handle(), |drawer| drawer.font(), |drawer, font| drawer.set_font(font));
}
/// The state of the value.
impl<T: DrawState + ?Sized> DrawState for &T {
    type Value = T::Value;
    #[inline]
    fn replace_in<R: Drawer>(&self, drawer: &mut R) -> Self::Value {
        T::replace_in(self, drawer)
    }
    #[inline]
    fn mix_in<R: Drawer>(&self, drawer: &mut R) -> Self::Value {
        T::mix_in(self, drawer)
    }
    #[inline]
    fn restore_in<R: Drawer>(value: Self::Value, drawer: &mut R) {
        T::restore_in(value, drawer);
    }
    #[inline]
    fn push_in<R: Drawer>(&self, drawer: &mut R) {
        T::push_in(self, drawer);
    }
    #[inline]
    fn pop_in<R: Drawer>(drawer: &mut R) -> Option<Self::Value> {
        T::pop_in(drawer)
    }
    #[inline]
    fn dup_in<R: Drawer>(drawer: &mut R) {
        T::dup_in(drawer);
    }
}
impl DrawState for Sampler {
    draw_state_stack!(Option<Sampler>, |this| Some(*this), |drawer| drawer.sampler(), |drawer, sampler| drawer.set_sampler(sampler));
}
/// `None` uses the sampler of each texture.
impl DrawState for Option<Sampler> {
    draw_state_stack!(Option<Sampler>, |this| *this, |drawer| drawer.sampler(), |drawer, sampler| drawer.set_sampler(sampler));
}
impl DrawState for Mat4 {
    draw_state_stack!(Mat4, |this| *this, |drawer| drawer.matrix(), |drawer, matrix| drawer.set_matrix(matrix));
}
impl DrawState for Viewport {
    draw_state_stack!(Viewport, |this| *this, |drawer| drawer.viewport(), |drawer, viewport| drawer.set_viewport(viewport));
}
impl DrawState for Scissor {
    draw_state_stack!(Scissor, |this| *this, |drawer| drawer.scissor(), |drawer, scissor| drawer.set_scissor(scissor));
}
impl DrawState for ShaderState {
    draw_state_stack!(ShaderState, |this| this.clone(), |drawer| ShaderState { shader: drawer.shader(), params: drawer.shader_params() }, |drawer, state| drawer.set_shader(state.shader).set_shader_params(state.params));
}
/// With all its parameters at zero.
impl DrawState for Shader {
    draw_state_stack!(ShaderState, |this| ShaderState::from(this.clone()), |drawer| ShaderState { shader: drawer.shader(), params: drawer.shader_params() }, |drawer, state| drawer.set_shader(state.shader).set_shader_params(state.params));
}
macro_rules! impl_effect_state {
    ($($effect:ident),*) => {
        $(
            /// No shader when it changes nothing (its default value).
            impl<T: Float + CastInto<GpuFloat>> DrawState for $effect<T> {
                draw_state_stack!(ShaderState, |this| this.shader_state(), |drawer| ShaderState { shader: drawer.shader(), params: drawer.shader_params() }, |drawer, state| drawer.set_shader(state.shader).set_shader_params(state.params));
            }
            /// Drawing an effect makes it the one of the next draws: it replaces the last shader of the stack.
            impl<T: Float + CastInto<GpuFloat>> Drawable for $effect<T> {
                #[inline]
                fn draw_in<R: Drawer>(&self, drawer: &mut R) {
                    self.replace_in(drawer);
                }
            }
        )*
    };
}
impl_effect_state!(
    ShaderEffect, ColorShift, Fisheye, Pixelate, Blur, Bloom, ChromaticAberration, ColorGrade, Dither, EdgeDetect, FilmGrain, FrostedGlass, Glow,
    GradientMap, Halftone, Hologram, Holographic, LightRays, Posterize, Shockwave, Toon, Vignette, Voronoi, Wireframe, Wobble
);

/// `$rev`: the same, in reverse order, to restore the values in the reverse order they were replaced in (two states can
/// change the same stack, ex: a [`Shader`] and an effect).
macro_rules! impl_tuple_state {
    ($($name:ident $index:tt),* ; $($rev_name:ident $rev:tt),*) => {
        /// Every state of the tuple.
        impl<$($name: DrawState),*> DrawState for ($($name,)*) {
            type Value = ($($name::Value,)*);
            #[inline]
            fn replace_in<Renderer: Drawer>(&self, drawer: &mut Renderer) -> Self::Value {
                ($(self.$index.replace_in(drawer),)*)
            }
            #[inline]
            fn mix_in<Renderer: Drawer>(&self, drawer: &mut Renderer) -> Self::Value {
                ($(self.$index.mix_in(drawer),)*)
            }
            #[inline]
            fn restore_in<Renderer: Drawer>(value: Self::Value, drawer: &mut Renderer) {
                $($rev_name::restore_in(value.$rev, drawer);)*
            }
            #[inline]
            fn push_in<Renderer: Drawer>(&self, drawer: &mut Renderer) {
                $(self.$index.push_in(drawer);)*
            }
            /// `None` when one of the stacks had no previous value: the other ones are still popped.
            #[inline]
            fn pop_in<Renderer: Drawer>(drawer: &mut Renderer) -> Option<Self::Value> {
                let values = ($($name::pop_in(drawer),)*);
                Some(($(values.$index?,)*))
            }
            #[inline]
            fn dup_in<Renderer: Drawer>(drawer: &mut Renderer) {
                $($name::dup_in(drawer);)*
            }
        }
    };
}
impl_tuple_state!(A 0; A 0);
impl_tuple_state!(A 0, B 1; B 1, A 0);
impl_tuple_state!(A 0, B 1, C 2; C 2, B 1, A 0);
impl_tuple_state!(A 0, B 1, C 2, D 3; D 3, C 2, B 1, A 0);

/// Drawing a color makes it the one of the next shapes: it replaces the last color of the stack.
impl<T> Drawable for Rgba<T>
where
    Self: DrawState,
{
    #[inline]
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.replace_in(drawer);
    }
}
/// Drawing a color makes it the one of the next shapes: it replaces the last color of the stack.
impl<T> Drawable for HslaOf<T>
where
    Self: DrawState,
{
    #[inline]
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.replace_in(drawer);
    }
}
/// Drawing a blend mode makes it the one of the next draws: it replaces the last one of the stack.
impl Drawable for BlendMode {
    #[inline]
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.replace_in(drawer);
    }
}
/// Drawing a mix makes it the one of the next shapes: it replaces the last one of the stack.
impl Drawable for ColorMix {
    #[inline]
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.replace_in(drawer);
    }
}
/// Drawing a thickness makes it the one of the next lines: it replaces the last one of the stack.
impl Drawable for LineThickness {
    #[inline]
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.replace_in(drawer);
    }
}
/// Drawing a sampler makes it the one of the next textures: it replaces the last one of the stack.
///
/// To use the sampler of each texture again: `DrawSet(None::<Sampler>)`.
impl Drawable for Sampler {
    #[inline]
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.replace_in(drawer);
    }
}

/// Replaces the current state, ex: `DrawSet(Color::RED)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawSet<T>(pub T);
impl<T: DrawState> Drawable for DrawSet<T> {
    #[inline]
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        self.0.replace_in(drawer);
    }
}

/// Makes it the current state until the next [`DrawPop`] of the same type, ex: `DrawPush(Color::RED)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawPush<T>(pub T);
impl<T: DrawState> Drawable for DrawPush<T> {
    #[inline]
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
            #[inline]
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
    #[inline]
    pub const fn new(state: T, value: D) -> Self {
        Self { state, value }
    }
}
impl<T: DrawState, D: Drawable> Drawable for DrawWith<T, D> {
    #[inline]
    fn draw_in<R: Drawer>(&self, drawer: &mut R) {
        let old = self.state.mix_in(drawer);
        self.value.draw_in(drawer);
        T::restore_in(old, drawer);
    }
}

/// Draws any [`Drawable`] with a state: `rect.with(Color::RED)` is `DrawWith::new(Color::RED, rect)`.
pub trait DrawWithExt: Drawable + Sized {
    /// Drawn with `state` (a color, a thickness, a shader... see [`DrawState`]), then the previous state is restored.
    #[inline(always)]
    fn with<T: DrawState>(self, state: T) -> DrawWith<T, Self> {
        DrawWith::new(state, self)
    }
    /// Drawn with `color` (of any type), then the previous color is restored: `circle.with_color(Color::RED).draw()`.
    ///
    /// The same as [`Self::with`] for a color.
    #[inline(always)]
    fn with_color<C>(self, color: C) -> DrawWith<Color, Self>
    where
        C: IColor,
        float: CastRangeFrom<C::Component>,
    {
        self.with(color.to_rgba_of::<float>())
    }
    /// Faded: from `0` (invisible) to `1` (unchanged). Added to the current [`ColorMix`], like the next ones.
    ///
    /// With a color too, in any order: `rect.with_color(Color::RED).with_opacity(0.5).draw()`.
    #[inline(always)]
    fn with_opacity(self, opacity: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::opacity(opacity))
    }
    /// Its color multiplied by `tint`, see [`ColorMix::tint`].
    #[inline(always)]
    fn with_tint(self, tint: Color) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::tint(tint))
    }
    /// The hue of its color shifted, see [`ColorMix::hue`].
    #[inline(always)]
    fn with_hue(self, hue: Angle) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::hue(hue))
    }
    /// From `0` (gray) to `1` (unchanged), and more: more vivid, see [`ColorMix::saturation`].
    #[inline(always)]
    fn with_saturation(self, saturation: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::saturation(saturation))
    }
    /// From `0` (middle gray) to `1` (unchanged), and more: stronger, see [`ColorMix::contrast`].
    #[inline(always)]
    fn with_contrast(self, contrast: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::contrast(contrast))
    }
    /// From `-1` (black) to `0` (unchanged) to `1` (white), see [`ColorMix::brightness`].
    #[inline(always)]
    fn with_brightness(self, brightness: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::brightness(brightness))
    }
    /// More white, from `0` (unchanged) to `1` (white), see [`ColorMix::white`].
    #[inline(always)]
    fn with_white(self, white: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::white(white))
    }
    /// More black, from `0` (unchanged) to `1` (black), see [`ColorMix::black`].
    #[inline(always)]
    fn with_black(self, black: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::black(black))
    }
}
impl<D: Drawable> DrawWithExt for D {}
