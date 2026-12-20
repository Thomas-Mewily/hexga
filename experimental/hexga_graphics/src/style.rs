//! The style of the next shapes: the current color and the current line thickness.
//!
//! They are not parameters of a draw call (see [`DrawParam`]): a shape reads them when it is drawn, and changing them never
//! splits a draw call. Each one is also a stack: see [`ColorStackExtension`], [`LineThicknessStackExtension`].

use super::*;

/// What is done to the color of every shape when it is drawn: an opacity, a tint, a shift of the hue, more white or more black.
///
/// It applies to the current color, and to the shapes with a color of their own: they don't need to know about it. The current
/// color itself doesn't change: [`GetDrawColor::color`] is the wished one, and [`GetDrawColor::mixed_color`] the drawn one.
///
/// It is on a stack, and a pushed mix is added to the current one (see [`Self::mix`]): an opacity of `0.5` inside another one
/// of `0.5` is `0.25`. [`SetColorMix::set_color_mix`] replaces it instead.
///
/// ```ignore
/// {
///     let _fade = Draw.scope_opacity(0.5);
///     draw_the_ui(); // half transparent, whatever its colors are
/// }
/// // For one shape
/// rect.with_color(Color::RED).with_white(0.3).draw();
/// // Several at once
/// let _hurt = Draw.scope_color_mix(ColorMix::tint(Color::RED).with_black(0.2));
/// ```
///
/// The order is always the same, whatever the one they were pushed in: the tint, the hue, the white, then the black.
///
/// It changes the color of the vertices when a shape is drawn, so it never splits a draw call. A texture is multiplied by this color
/// after: it can be faded, tinted and darkened, but its own hue can't be shifted, nor can it become whiter (use a shader for that,
/// like [`ColorGrade`]). The raw geometry (`geometry_indexed`, a mesh) keeps the color of its vertices.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ColorMix<F: Float = float> {
    /// Multiplies each component. Its alpha is the opacity. White changes nothing.
    pub tint: Rgba<F>,
    /// Added to the hue. A gray, a white or a black has no hue: it doesn't change.
    pub hue: AngleOf<F>,
    /// How much it goes to white: from `0` (unchanged) to `1` (white). The alpha doesn't change.
    pub white: F,
    /// How much it goes to black: from `0` (unchanged) to `1` (black). The alpha doesn't change.
    pub black: F,
}
/// [`Self::IDENTITY`]
impl<F: Float> Default for ColorMix<F> {
    fn default() -> Self {
        Self::IDENTITY
    }
}
impl<F: Float> ColorMix<F> {
    /// Changes nothing: the one at the beginning of a frame.
    pub const IDENTITY: Self = Self { tint: Rgba::WHITE, hue: AngleOf::ZERO, white: F::ZERO, black: F::ZERO };

    /// From `0` (invisible) to `1` (unchanged).
    pub fn opacity(opacity: F) -> Self {
        Self::IDENTITY.with_opacity(opacity)
    }
    /// Multiplied by `tint`, alpha included.
    pub fn tint(tint: Rgba<F>) -> Self {
        Self::IDENTITY.with_tint(tint)
    }
    /// The hue shifted by `hue`: `120.degree()` changes red to green.
    pub fn hue(hue: AngleOf<F>) -> Self {
        Self::IDENTITY.with_hue(hue)
    }
    /// More white: from `0` (unchanged) to `1` (white).
    pub fn white(white: F) -> Self {
        Self::IDENTITY.with_white(white)
    }
    /// More black: from `0` (unchanged) to `1` (black).
    pub fn black(black: F) -> Self {
        Self::IDENTITY.with_black(black)
    }

    /// Replaces the alpha of the tint.
    pub fn with_opacity(self, opacity: F) -> Self {
        Self { tint: Rgba { a: opacity, ..self.tint }, ..self }
    }
    /// Replaces the tint, and so the opacity.
    pub fn with_tint(self, tint: Rgba<F>) -> Self {
        Self { tint, ..self }
    }
    pub fn with_hue(self, hue: AngleOf<F>) -> Self {
        Self { hue, ..self }
    }
    pub fn with_white(self, white: F) -> Self {
        Self { white, ..self }
    }
    pub fn with_black(self, black: F) -> Self {
        Self { black, ..self }
    }

    /// Both mixes in one: the tints are multiplied, the hues added, and the white (and the black) covers what the other one left.
    ///
    /// The order doesn't matter: `a.mix(b)` is `b.mix(a)`.
    #[inline]
    pub fn mix(self, other: Self) -> Self {
        let cover = |a: F, b: F| F::ONE - (F::ONE - a) * (F::ONE - b);
        Self {
            tint: multiply(self.tint, other.tint),
            hue: self.hue + other.hue,
            white: cover(self.white, other.white),
            black: cover(self.black, other.black),
        }
    }

    /// The color drawn for `color`.
    #[inline]
    pub fn apply(self, color: Rgba<F>) -> Rgba<F>
    where
        F: CastRangeFrom<F>,
    {
        let mut color = multiply(color, self.tint);
        if self.hue != AngleOf::ZERO {
            color = shift_hue(color, self.hue);
        }
        if self.white != F::ZERO || self.black != F::ZERO {
            let component = |value: F| (value + (F::ONE - value) * self.white) * (F::ONE - self.black);
            color = Rgba::rgba(component(color.r), component(color.g), component(color.b), color.a);
        }
        color
    }
}

#[inline]
fn multiply<F: Float>(a: Rgba<F>, b: Rgba<F>) -> Rgba<F> {
    Rgba::rgba(a.r * b.r, a.g * b.g, a.b * b.b, a.a * b.a)
}
fn shift_hue<F: Float + CastRangeFrom<F>>(color: Rgba<F>, shift: AngleOf<F>) -> Rgba<F> {
    let mut hsla = color.to_hsla_of::<F>();
    let hue = hsla.h + shift.turn();
    hsla.h = hue - hue.floor();
    hsla.to_rgba_of()
}

/// What is done to the color of the next shapes, see [`ColorMix`].
pub trait GetColorMix {
    fn color_mix(&self) -> ColorMix;
}
pub trait SetColorMix {
    /// Replaces the current mix (the last one of the stack), [`ColorMix::IDENTITY`] at the beginning of a frame.
    fn set_color_mix(&mut self, mix: ColorMix) -> &mut Self;
}

/// The thickness of the next lines, in the unit of the current matrix.
///
/// A type on its own, to have its own stack: `Draw.push_thickness(0.1)`, `DrawPush(LineThickness(0.1))`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LineThickness<F = float>(pub F);

impl<F: Float> LineThickness<F> {
    /// The thickness at the beginning of a frame.
    pub fn initial() -> Self {
        Self(F::cast_from(0.01))
    }
}
/// [`Self::initial`]
impl<F: Float> Default for LineThickness<F> {
    fn default() -> Self {
        Self::initial()
    }
}
impl<F> From<F> for LineThickness<F> {
    fn from(thickness: F) -> Self {
        Self(thickness)
    }
}

/// The color of the next shapes drawn without their own color (ex: a `Segment2`, a `Rect2`).
///
/// A vertex keeps its own color: it isn't used by `geometry_indexed`.
pub trait GetDrawColor: GetColorMix {
    /// The wished color, as it was pushed or set: without the [`ColorMix`].
    fn color(&self) -> Color;
    /// The color the next shapes are really drawn in: [`Self::color`] with the current [`ColorMix`].
    #[inline]
    fn mixed_color(&self) -> Color {
        self.color_mix().apply(self.color())
    }
}
pub trait SetDrawColor {
    /// Replaces the current color (the last one of the stack), [`Color::WHITE`] at the beginning of a frame.
    fn set_color(&mut self, color: Color) -> &mut Self;
}

/// The thickness of the next lines drawn without their own thickness (ex: a `Segment2`).
pub trait GetLineThickness<F: Float = float> {
    fn thickness(&self) -> F;
}
pub trait SetLineThickness<F: Float = float> {
    /// Replaces the current thickness (the last one of the stack), [`LineThickness::initial`] at the beginning of a frame.
    fn set_thickness(&mut self, thickness: F) -> &mut Self;
}

/// Reads and changes the style of the next shapes.
pub trait DrawStyle<F: Float = float>: GetDrawColor + SetDrawColor + GetColorMix + SetColorMix + GetLineThickness<F> + SetLineThickness<F> + GetFont + SetFont {}
impl<T, F: Float> DrawStyle<F> for T where T: GetDrawColor + SetDrawColor + GetColorMix + SetColorMix + GetLineThickness<F> + SetLineThickness<F> + GetFont + SetFont {}

stack_extension! {
    /// The stack of the color of the next shapes. To fade or tint everything drawn, whatever its color: see [`ColorMix`].
    /// 
    /// ```ignore
    /// {
    ///     let _red = Draw.scope_color(Color::RED);
    ///     Draw.circle(vec2(0., 0.), 0.5); // red
    /// } // popped here
    /// 
    /// Draw.with_color(Color::RED, |pen| pen.circle(vec2(0., 0.), 0.5));
    /// ```
    pub stack(Color) {
        ColorStackPush::push_color(color: Color => color);
        ColorStackDup::dup_color;
        ColorStackPop::pop_color -> Color;
        ColorStackScope::{scope_color, scope_color_fn, with_color};
        ColorStackExtension;
    }
}

stack_extension! {
    /// The stack of what is done to the colors when they are drawn: see [`ColorMix`], and [`ColorMixScopeExt`] for the short names.
    ///
    /// A pushed mix is added to the current one.
    pub stack(ColorMix) {
        ColorMixStackPush::push_color_mix(mix: ColorMix => mix);
        ColorMixStackDup::dup_color_mix;
        ColorMixStackPop::pop_color_mix -> ColorMix;
        ColorMixStackScope::{scope_color_mix, scope_color_mix_fn};
        ColorMixStackExtension;
    }
}

/// A trait with two methods for each adjustment of a [`ColorMix`]: a guard, and a function.
macro_rules! color_mix_scopes {
    ($($(#[$meta:meta])* $name:ident: $ty:ty => $scope:ident, $scope_fn:ident;)*) => {
        /// The scopes of one adjustment of the [`ColorMix`]: `let _fade = Draw.scope_opacity(0.5);`.
        ///
        /// Added to the current mix, until the guard is dropped (or the function returns).
        pub trait ColorMixScopeExt: ColorMixStackScope {
            $(
                $(#[$meta])*
                #[must_use = "the mix is popped when the guard is dropped"]
                #[track_caller]
                fn $scope(&mut self, $name: $ty) -> <Self as hexga::log::ScopeWith<ColorMix>>::Scope<'_> {
                    self.scope_color_mix(ColorMix::$name($name))
                }
                $(#[$meta])*
                #[track_caller]
                fn $scope_fn<R>(&mut self, $name: $ty, f: impl FnOnce(&mut Self) -> R) -> R {
                    self.scope_color_mix_fn(ColorMix::$name($name), f)
                }
            )*
        }
        impl<T: ColorMixStackScope> ColorMixScopeExt for T {}
    };
}
color_mix_scopes! {
    /// Fades everything drawn, see [`ColorMix::opacity`].
    opacity: float => scope_opacity, scope_opacity_fn;
    /// Multiplies every color drawn, see [`ColorMix::tint`].
    tint: Color => scope_tint, scope_tint_fn;
    /// Shifts the hue of every color drawn, see [`ColorMix::hue`].
    hue: Angle => scope_hue, scope_hue_fn;
    /// Every color drawn goes to white, see [`ColorMix::white`].
    white: float => scope_white, scope_white_fn;
    /// Every color drawn goes to black, see [`ColorMix::black`].
    black: float => scope_black, scope_black_fn;
}

stack_extension! {
    /// The stack of the thickness of the next lines.
    pub stack<F: Float = float>(LineThickness<F>) {
        LineThicknessStackPush::push_thickness(thickness: F => LineThickness(thickness));
        LineThicknessStackDup::dup_thickness;
        LineThicknessStackPop::pop_thickness -> F => |LineThickness(thickness)| thickness;
        LineThicknessStackScope::{scope_thickness, scope_thickness_fn, with_thickness};
        LineThicknessStackExtension;
    }
}

stack_extension! {
    /// The stack of [`SetOptionalSampler::set_sampler`]: `None` uses the sampler of each texture.
    pub stack(Option<Sampler>) {
        SamplerStackPush::push_sampler(sampler: impl Into<Option<Sampler>> => sampler.into());
        SamplerStackDup::dup_sampler;
        SamplerStackPop::pop_sampler -> Option<Sampler>;
        SamplerStackScope::{scope_sampler, scope_sampler_fn, with_sampler};
        SamplerStackExtension;
    }
}

pub mod prelude {
    pub use super::{ColorMix, LineThickness};
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{
        ColorMixStackDup, ColorMixStackExtension, ColorMixStackPop, ColorMixStackPush, ColorMixStackScope, ColorMixScopeExt, GetColorMix, SetColorMix,
        ColorStackDup, ColorStackExtension, ColorStackPop, ColorStackPush, ColorStackScope, LineThicknessStackScope, DrawStyle, GetDrawColor, GetLineThickness, LineThicknessStackDup,
        LineThicknessStackExtension, LineThicknessStackPop, LineThicknessStackPush, SamplerStackDup, SamplerStackExtension, SamplerStackPop,
        SamplerStackPush, SamplerStackScope, SetDrawColor, SetLineThickness,
    };
}
