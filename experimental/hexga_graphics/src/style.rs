//! The style of the next shapes: the current color and the current line thickness.
//!
//! They are not parameters of a draw call (see [`DrawParam`]): a shape reads them when it is drawn, and changing them never
//! splits a draw call. Each one is also a stack: see [`ColorStackExtension`], [`LineThicknessStackExtension`].

use super::*;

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
pub trait DrawStyle<F: Float = float>: GetDrawColor + SetDrawColor + GetLineThickness<F> + SetLineThickness<F> + GetFont + SetFont {}
impl<T, F: Float> DrawStyle<F> for T where T: GetDrawColor + SetDrawColor + GetLineThickness<F> + SetLineThickness<F> + GetFont + SetFont {}

stack_extension! {
    /// The stack of the color of the next shapes.
    /// 
    /// ```ignore
    /// {
    ///     let _red = Draw.scope_color(Color::RED);
    ///     Draw.circle(vec2(0., 0.), 0.5); // red
    /// } // popped here
    /// 
    /// Draw.scope_color_fn(Color::RED, |pen| pen.circle(vec2(0., 0.), 0.5));
    /// ```
    pub stack(Color) {
        ColorStackPush::push_color(color: Color => color);
        ColorStackDup::dup_color;
        ColorStackPop::pop_color -> Color;
        ColorStackScope::{scope_color, scope_color_fn};
        ColorStackExtension;
    }
}

stack_extension! {
    /// The stack of the thickness of the next lines.
    pub stack<F: Float = float>(LineThickness<F>) {
        LineThicknessStackPush::push_thickness(thickness: F => LineThickness(thickness));
        LineThicknessStackDup::dup_thickness;
        LineThicknessStackPop::pop_thickness -> F => |LineThickness(thickness)| thickness;
        LineThicknessStackScope::{scope_thickness, scope_thickness_fn};
        LineThicknessStackExtension;
    }
}

stack_extension! {
    /// The stack of [`SetOptionalSampler::set_sampler`]: `None` uses the sampler of each texture.
    pub stack(Option<Sampler>) {
        SamplerStackPush::push_sampler(sampler: impl Into<Option<Sampler>> => sampler.into());
        SamplerStackDup::dup_sampler;
        SamplerStackPop::pop_sampler -> Option<Sampler>;
        SamplerStackScope::{scope_sampler, scope_sampler_fn};
        SamplerStackExtension;
    }
}

pub mod prelude {
    pub use super::LineThickness;
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{
        ColorStackDup, ColorStackExtension, ColorStackPop, ColorStackPush, ColorStackScope, LineThicknessStackScope, DrawStyle, GetDrawColor, GetLineThickness, LineThicknessStackDup,
        LineThicknessStackExtension, LineThicknessStackPop, LineThicknessStackPush, SamplerStackDup, SamplerStackExtension, SamplerStackPop,
        SamplerStackPush, SamplerStackScope, SetDrawColor, SetLineThickness,
    };
}
