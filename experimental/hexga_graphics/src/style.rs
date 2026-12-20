//! The style of the next shapes: the current color and the current line thickness.
//!
//! They are not parameters of a draw call (see [`DrawParam`]): a shape reads them when it is drawn, and changing them never
//! splits a draw call. Each one is also a stack: see [`ColorStackExtension`], [`LineThicknessStackExtension`].

use super::*;
use std::borrow::BorrowMut;
use std::marker::PhantomData;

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

    /// Draws with the color inside `f`, then restores the previous one.
    fn with_color<O>(&mut self, color: Color, f: impl FnOnce(&mut Self) -> O) -> O
    where
        Self: GetDrawColor,
    {
        let previous = self.color();
        self.set_color(color);
        let output = f(self);
        self.set_color(previous);
        output
    }
}

/// The thickness of the next lines drawn without their own thickness (ex: a `Segment2`).
pub trait GetLineThickness<F: Float = float> {
    fn thickness(&self) -> F;
}
pub trait SetLineThickness<F: Float = float> {
    /// Replaces the current thickness (the last one of the stack), [`LineThickness::initial`] at the beginning of a frame.
    fn set_thickness(&mut self, thickness: F) -> &mut Self;

    /// Draws with the thickness inside `f`, then restores the previous one.
    fn with_thickness<O>(&mut self, thickness: F, f: impl FnOnce(&mut Self) -> O) -> O
    where
        Self: GetLineThickness<F>,
    {
        let previous = self.thickness();
        self.set_thickness(thickness);
        let output = f(self);
        self.set_thickness(previous);
        output
    }
}

/// Reads and changes the style of the next shapes.
pub trait DrawStyle<F: Float = float>: GetDrawColor + SetDrawColor + GetLineThickness<F> + SetLineThickness<F> + GetFont + SetFont {}
impl<T, F: Float> DrawStyle<F> for T where T: GetDrawColor + SetDrawColor + GetLineThickness<F> + SetLineThickness<F> + GetFont + SetFont {}

pub trait ColorStackPush: Push<Color> {
    fn push_color(&mut self, color: Color) -> Self::Output {
        Push::push(self, color)
    }
}
impl<T> ColorStackPush for T where T: Push<Color> {}

pub trait ColorStackDup: Dup<Color> {
    fn dup_color(&mut self) -> bool {
        self.dup()
    }
}
impl<T> ColorStackDup for T where T: Dup<Color> {}

pub trait ColorStackPop: Pop<Color> {
    fn pop_color(&mut self) -> Option<Color> {
        Pop::pop(self)
    }
}
impl<T> ColorStackPop for T where T: Pop<Color> {}

/// The scoped version of [`ColorStackPush::push_color`]: the color is popped when the guard is dropped.
///
/// ```ignore
/// {
///     let _red = Draw.scope_color(Color::RED);
///     Draw.circle(vec2(0., 0.), 0.5); // red
/// } // popped here
/// ```
/// With a function instead of a guard: [`SetDrawColor::with_color`].
pub trait ColorStackScope: Push<Color> + Pop<Color> + Sized {
    #[must_use = "the color is popped when the guard is dropped"]
    fn scope_color(&mut self, color: Color) -> StackScope<&mut Self, Self, Color> {
        self.scope_push(color)
    }
}
impl<T> ColorStackScope for T where T: Push<Color> + Pop<Color> {}

pub trait ColorStackExtension: ColorStackPush + ColorStackDup + ColorStackPop + ColorStackScope {}
impl<T> ColorStackExtension for T where T: ColorStackPush + ColorStackDup + ColorStackPop + ColorStackScope {}

/// A value pushed on a stack of a drawer, popped when dropped. It derefs to the drawer, to draw with it.
///
/// `H` is how the drawer is held: `&mut D`, or the drawer itself for a singleton like `Draw`.
pub struct StackScope<H, D, T>
where
    H: BorrowMut<D>,
    D: Pop<T>,
{
    drawer: H,
    phantom: PhantomData<(fn() -> D, fn() -> T)>,
}
impl<H, D, T> StackScope<H, D, T>
where
    H: BorrowMut<D>,
    D: Pop<T> + Push<T>,
{
    /// Pushes `value` on the stack of `drawer`, until the guard is dropped.
    pub fn new(mut drawer: H, value: T) -> Self {
        Push::<T>::push(drawer.borrow_mut(), value);
        Self { drawer, phantom: PhantomData }
    }
}
impl<H, D, T> Drop for StackScope<H, D, T>
where
    H: BorrowMut<D>,
    D: Pop<T>,
{
    fn drop(&mut self) {
        Pop::<T>::pop(self.drawer.borrow_mut());
    }
}
impl<H, D, T> std::ops::Deref for StackScope<H, D, T>
where
    H: BorrowMut<D>,
    D: Pop<T>,
{
    type Target = D;
    fn deref(&self) -> &D {
        self.drawer.borrow()
    }
}
impl<H, D, T> std::ops::DerefMut for StackScope<H, D, T>
where
    H: BorrowMut<D>,
    D: Pop<T>,
{
    fn deref_mut(&mut self) -> &mut D {
        self.drawer.borrow_mut()
    }
}

/// Pushes a value of any stack (a color, a matrix, a [`LineThickness`], a sampler...) until the guard is dropped.
pub trait StackScopeExt: Sized {
    #[must_use = "the value is popped when the guard is dropped"]
    fn scope_push<T>(&mut self, value: T) -> StackScope<&mut Self, Self, T>
    where
        Self: Push<T> + Pop<T>,
    {
        StackScope::new(self, value)
    }
}
impl<D> StackScopeExt for D {}

pub trait LineThicknessStackPush<F: Float = float>: Push<LineThickness<F>> {
    fn push_thickness(&mut self, thickness: F) -> Self::Output {
        Push::push(self, LineThickness(thickness))
    }
}
impl<T, F: Float> LineThicknessStackPush<F> for T where T: Push<LineThickness<F>> {}

pub trait LineThicknessStackDup<F: Float = float>: Dup<LineThickness<F>> {
    fn dup_thickness(&mut self) -> bool {
        self.dup()
    }
}
impl<T, F: Float> LineThicknessStackDup<F> for T where T: Dup<LineThickness<F>> {}

pub trait LineThicknessStackPop<F: Float = float>: Pop<LineThickness<F>> {
    fn pop_thickness(&mut self) -> Option<F> {
        Pop::pop(self).map(|LineThickness(thickness)| thickness)
    }
}
impl<T, F: Float> LineThicknessStackPop<F> for T where T: Pop<LineThickness<F>> {}

/// The scoped version of [`LineThicknessStackPush::push_thickness`]: popped when the guard is dropped.
pub trait LineThicknessStackScope<F: Float = float>: Push<LineThickness<F>> + Pop<LineThickness<F>> + Sized {
    #[must_use = "the thickness is popped when the guard is dropped"]
    fn scope_thickness(&mut self, thickness: F) -> StackScope<&mut Self, Self, LineThickness<F>> {
        self.scope_push(LineThickness(thickness))
    }
}
impl<T, F: Float> LineThicknessStackScope<F> for T where T: Push<LineThickness<F>> + Pop<LineThickness<F>> {}

pub trait LineThicknessStackExtension<F: Float = float>: LineThicknessStackPush<F> + LineThicknessStackDup<F> + LineThicknessStackPop<F> {}
impl<T, F: Float> LineThicknessStackExtension<F> for T where T: LineThicknessStackPush<F> + LineThicknessStackDup<F> + LineThicknessStackPop<F> {}

/// The stack of [`SetOptionalSampler::set_sampler`]: `None` uses the sampler of each texture.
pub trait SamplerStackPush: Push<Option<Sampler>> {
    fn push_sampler(&mut self, sampler: impl Into<Option<Sampler>>) -> Self::Output {
        Push::push(self, sampler.into())
    }
}
impl<T> SamplerStackPush for T where T: Push<Option<Sampler>> {}

pub trait SamplerStackDup: Dup<Option<Sampler>> {
    fn dup_sampler(&mut self) -> bool {
        self.dup()
    }
}
impl<T> SamplerStackDup for T where T: Dup<Option<Sampler>> {}

pub trait SamplerStackPop: Pop<Option<Sampler>> {
    /// The removed sampler, `None` when the stack has only its first one.
    fn pop_sampler(&mut self) -> Option<Option<Sampler>> {
        Pop::pop(self)
    }
}
impl<T> SamplerStackPop for T where T: Pop<Option<Sampler>> {}

pub trait SamplerStackExtension: SamplerStackPush + SamplerStackDup + SamplerStackPop {}
impl<T> SamplerStackExtension for T where T: SamplerStackPush + SamplerStackDup + SamplerStackPop {}

pub mod prelude {
    pub use super::{LineThickness, StackScope};
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{
        ColorStackDup, ColorStackExtension, ColorStackPop, ColorStackPush, ColorStackScope, LineThicknessStackScope, StackScopeExt, DrawStyle, GetDrawColor, GetLineThickness, LineThicknessStackDup,
        LineThicknessStackExtension, LineThicknessStackPop, LineThicknessStackPush, SamplerStackDup, SamplerStackExtension, SamplerStackPop,
        SamplerStackPush, SetDrawColor, SetLineThickness,
    };
}
