//! The style of the next shapes: the current color and the current line thickness.
//!
//! They are not parameters of a draw call (see [`DrawParam`]): a shape reads them when it is drawn, and changing them never
//! splits a draw call. Each one is also a stack: see [`ColorStackExtension`], [`LineThicknessStackExtension`].

use super::*;

/// How a pushed color is mixed with the current one, to become the new current color: the policy of the color stack.
///
/// Used by `push_color`, `scope_color`, `scope_color_fn`, and by a shape drawn with a color (`rect.with(Color::RED)`).
/// [`SetDrawColor::set_color`] and `dup_color` never mix.
///
/// It has its own stack: changing the policy only changes the colors pushed after it, and popping a color always restores
/// the previous one.
///
/// ```ignore
/// // Everything drawn inside is half transparent, even the shapes that push their own color.
/// let _mix = Draw.scope_color_mix(ColorMix::Multiply);
/// let _fade = Draw.scope_color(Color::rgba(1., 1., 1., 0.5));
/// draw_the_ui();
/// ```
/// A vertex keeps its own color, and so does a shape with a color of its own (ex: `DashedLine`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ColorMix {
    /// The pushed color, whatever the current one is.
    #[default]
    Replace,
    /// Each component multiplied, alpha included: a tint, or a fade. White changes nothing.
    Multiply,
    /// Red, green and blue added, not clamped. The alphas are multiplied, so a fade is kept.
    ///
    /// The first color of the stack is white: start from [`Color::BLACK`], which changes nothing.
    Add,
}
impl ColorMix {
    /// The color that becomes the current one when `pushed` is pushed on `current`.
    #[inline]
    pub fn mix(self, current: Color, pushed: Color) -> Color {
        match self {
            Self::Replace => pushed,
            Self::Multiply => Color::rgba(current.r * pushed.r, current.g * pushed.g, current.b * pushed.b, current.a * pushed.a),
            Self::Add => Color::rgba(current.r + pushed.r, current.g + pushed.g, current.b + pushed.b, current.a * pushed.a),
        }
    }
}

/// How the next pushed colors are mixed with the current one.
pub trait GetColorMix {
    fn color_mix(&self) -> ColorMix;
}
pub trait SetColorMix {
    /// Replaces the current policy (the last one of the stack), [`ColorMix::Replace`] at the beginning of a frame.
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
pub trait GetDrawColor {
    fn color(&self) -> Color;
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
    /// The stack of the color of the next shapes. A pushed color can be mixed with the current one: see [`ColorMix`].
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
    /// The stack of the policy of the color stack: see [`ColorMix`].
    pub stack(ColorMix) {
        ColorMixStackPush::push_color_mix(mix: ColorMix => mix);
        ColorMixStackDup::dup_color_mix;
        ColorMixStackPop::pop_color_mix -> ColorMix;
        ColorMixStackScope::{scope_color_mix, scope_color_mix_fn};
        ColorMixStackExtension;
    }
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
        ColorMixStackDup, ColorMixStackExtension, ColorMixStackPop, ColorMixStackPush, ColorMixStackScope, GetColorMix, SetColorMix,
        ColorStackDup, ColorStackExtension, ColorStackPop, ColorStackPush, ColorStackScope, LineThicknessStackScope, DrawStyle, GetDrawColor, GetLineThickness, LineThicknessStackDup,
        LineThicknessStackExtension, LineThicknessStackPop, LineThicknessStackPush, SamplerStackDup, SamplerStackExtension, SamplerStackPop,
        SamplerStackPush, SamplerStackScope, SetDrawColor, SetLineThickness,
    };
}
