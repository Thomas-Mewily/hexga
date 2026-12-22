use super::*;

/// The opacity of a color, whatever its model ([`Rgba`], [`HslaOf`]).
///
/// ```
/// use hexga_image::prelude::*;
///
/// assert_eq!(Color::RED.faded(0.5).a, 0.5);
/// assert_eq!(Hsla::RED.faded(0.25).faded(2.).a, 0.5);
/// ```
pub trait ColorFade: Sized {
    type Alpha;

    /// The same color, more transparent: its alpha multiplied by `coef` (`1`: unchanged, `0`: invisible).
    fn faded(self, coef: Self::Alpha) -> Self;
}

impl<T: Float> ColorFade for Rgba<T> {
    type Alpha = T;
    fn faded(self, coef: T) -> Self {
        let a = self.a * coef;
        self.with_a(a)
    }
}

impl<T: Float> ColorFade for HslaOf<T> {
    type Alpha = T;
    fn faded(self, coef: T) -> Self {
        let a = self.a * coef;
        self.with_a(a)
    }
}
