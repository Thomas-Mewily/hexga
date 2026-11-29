//! Easing functions.
//!
//! They take the progress `t` of a transition, between `0.0` (the beginning) and `1.0` (the end),
//! and return the eased progress, used to interpolate between the initial and the final state.
//! The result can leave `0..=1` for a while (back, elastic...).
//!
//! Visit [easings.net](https://easings.net/) to see the visualisations of the easing functions.
//! Most functions come from [simple-easing](https://crates.io/crates/simple-easing), made generic over the coef.
//!
//! All the easing functions can be stored as fn pointers:
//!
//! ```
//! use hexga_math::easing::*;
//! let easing: fn(f32) -> f32 = cubic_in;
//! assert_eq!(easing(1.0), 1.0);
//! ```
use super::*;

pub mod prelude {
    //pub use super::{EasingStruct, Easing};
    pub use super::Easing;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{Ease, Eval};
}

mod back;
mod bounce;
mod circ;
mod cubic;
mod custom;
mod elastic;
mod expo;
mod quad;
mod quart;
mod quint;
mod sine;

pub use back::*;
pub use bounce::*;
pub use circ::*;
pub use cubic::*;
pub use custom::*;
pub use elastic::*;
pub use expo::*;
pub use quad::*;
pub use quart::*;
pub use quint::*;
pub use sine::*;

pub fn linear<C: Float>(t: C) -> C {
    t
}

/// A linear easing that goes from `1.0` to `0.0`.
pub fn reverse<C: Float>(t: C) -> C {
    C::ONE - t
}

/// A linear easing that goes from `0.0` to `1.0` and back to `0.0`. That might be used in
/// combination with other easing functions.
///
/// ```
/// use hexga_math::easing::*;
/// let ascending: f32 = cubic_in(roundtrip(0.25));
/// let descending: f32 = cubic_in(roundtrip(0.75));
/// assert!((ascending - descending).abs() < 0.001);
/// ```
pub fn roundtrip<C: Float>(t: C) -> C {
    if t < C::HALF { t * C::TWO } else { (C::ONE - t) * C::TWO }
}

/// Evaluates something at the coef `t`, like an [`Easing`].
pub trait Eval<C>: Sized {
    type Output;

    /// `t` is clamped to `0..=1`.
    fn eval(self, t: C) -> Self::Output
    where
        C: ClampUnit,
    {
        self.eval_unclamped(t.clamp_unit())
    }

    /// `t` is not clamped.
    fn eval_unclamped(self, t: C) -> Self::Output;
}

/// Lerp with an easing, like [`Easing`].
pub trait Ease<C, D = Self>: Lerp<C, D>
where
    C: Float,
{
    /// `coef` is clamped to `0..=1` before the easing. The eased coef is not, to keep the overshoot of back, elastic...
    fn ease<E>(self, dest: D, coef: C, easing: E) -> Self::Output
    where
        E: Eval<C, Output = C>,
    {
        self.lerp_unclamped(dest, easing.eval(coef))
    }

    /// Nothing is clamped.
    fn ease_unclamped<E>(self, dest: D, coef: C, easing: E) -> Self::Output
    where
        E: Eval<C, Output = C>,
    {
        self.lerp_unclamped(dest, easing.eval_unclamped(coef))
    }
}
impl<T, C, D> Ease<C, D> for T
where
    T: Lerp<C, D>,
    C: Float,
{
}

/// Thanks to <https://easings.net> for the common easing functions, and the nice visualisations.
#[derive(PartialEq, Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum Easing<C = float> {
    #[default]
    Linear,
    Reverse,
    Roundtrip,

    /// `x^n`
    PowIn(C),

    /// Generalized <https://easings.net/#easeOutCubic> for every power
    ///
    /// `1-(1-x)^n`
    PowOut(C),

    /// Smooth in and out
    ///
    /// Generalized <https://easings.net/#easeInOutCubic> for every power
    ///
    /// `if x < 0.5 { 2^(n-1)*x^n } else { 1-(((-2*x+2)^n)/2) }`
    Smooth(C),

    /// `n` steps
    Round(C),

    /// <https://easings.net/#easeInBack>
    BackIn,
    /// <https://easings.net/#easeOutBack>
    BackOut,
    /// <https://easings.net/#easeInOutBack>
    BackInOut,

    /// <https://easings.net/#easeInBounce>
    BounceIn,
    /// <https://easings.net/#easeOutBounce>
    BounceOut,
    /// <https://easings.net/#easeInOutBounce>
    BounceInOut,

    /// <https://easings.net/#easeInCirc>
    CircIn,
    /// <https://easings.net/#easeOutCirc>
    CircOut,
    /// <https://easings.net/#easeInOutCirc>
    CircInOut,

    /// <https://easings.net/#easeInCubic>
    CubicIn,
    /// <https://easings.net/#easeOutCubic>
    CubicOut,
    /// <https://easings.net/#easeInOutCubic>
    CubicInOut,

    /// <https://easings.net/#easeInElastic>
    ElasticIn,
    /// <https://easings.net/#easeOutElastic>
    ElasticOut,
    /// <https://easings.net/#easeInOutElastic>
    ElasticInOut,

    /// <https://easings.net/#easeInExpo>
    ExpoIn,
    /// <https://easings.net/#easeOutExpo>
    ExpoOut,
    /// <https://easings.net/#easeInOutExpo>
    ExpoInOut,

    /// <https://easings.net/#easeInQuad>
    QuadIn,
    /// <https://easings.net/#easeOutQuad>
    QuadOut,
    /// <https://easings.net/#easeInOutQuad>
    QuadInOut,

    /// <https://easings.net/#easeInQuart>
    QuartIn,
    /// <https://easings.net/#easeOutQuart>
    QuartOut,
    /// <https://easings.net/#easeInOutQuart>
    QuartInOut,

    /// <https://easings.net/#easeInQuint>
    QuintIn,
    /// <https://easings.net/#easeOutQuint>
    QuintOut,
    /// <https://easings.net/#easeInOutQuint>
    QuintInOut,

    /// <https://easings.net/#easeInSine>
    SineIn,
    /// <https://easings.net/#easeOutSine>
    SineOut,
    /// <https://easings.net/#easeInOutSine>
    SineInOut,
}

impl<C> Eval<C> for Easing<C>
where
    C: Float,
{
    type Output = C;

    fn eval_unclamped(self, t: C) -> C {
        match self {
            Easing::Linear => linear(t),
            Easing::Reverse => reverse(t),
            Easing::Roundtrip => roundtrip(t),
            Easing::PowIn(n) => pow_in(t, n),
            Easing::PowOut(n) => pow_out(t, n),
            Easing::Smooth(n) => smooth(t, n),
            Easing::Round(n) => round(t, n),

            Easing::BackIn => back_in(t),
            Easing::BackOut => back_out(t),
            Easing::BackInOut => back_in_out(t),

            Easing::BounceIn => bounce_in(t),
            Easing::BounceOut => bounce_out(t),
            Easing::BounceInOut => bounce_in_out(t),

            Easing::CircIn => circ_in(t),
            Easing::CircOut => circ_out(t),
            Easing::CircInOut => circ_in_out(t),

            Easing::CubicIn => cubic_in(t),
            Easing::CubicOut => cubic_out(t),
            Easing::CubicInOut => cubic_in_out(t),

            Easing::ElasticIn => elastic_in(t),
            Easing::ElasticOut => elastic_out(t),
            Easing::ElasticInOut => elastic_in_out(t),

            Easing::ExpoIn => expo_in(t),
            Easing::ExpoOut => expo_out(t),
            Easing::ExpoInOut => expo_in_out(t),

            Easing::QuadIn => quad_in(t),
            Easing::QuadOut => quad_out(t),
            Easing::QuadInOut => quad_in_out(t),

            Easing::QuartIn => quart_in(t),
            Easing::QuartOut => quart_out(t),
            Easing::QuartInOut => quart_in_out(t),

            Easing::QuintIn => quint_in(t),
            Easing::QuintOut => quint_out(t),
            Easing::QuintInOut => quint_in_out(t),

            Easing::SineIn => sine_in(t),
            Easing::SineOut => sine_out(t),
            Easing::SineInOut => sine_in_out(t),
        }
    }
}


/*
/// An easing, built with const constructors.
#[derive(PartialEq, Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct EasingStruct<C = float> {
    kind: Easing<C>,
}

impl<C> From<Easing<C>> for EasingStruct<C> {
    fn from(kind: Easing<C>) -> Self {
        Self { kind }
    }
}

impl<C> EasingStruct<C>
where
    C: Float,
{
    pub const fn new(kind: Easing<C>) -> Self {
        Self { kind }
    }

    pub const fn kind(&self) -> Easing<C> {
        self.kind
    }

    /// `t` is clamped to `0..=1`.
    pub fn apply(self, t: C) -> C {
        self.kind.apply(t)
    }
    /// `t` is not clamped.
    pub fn apply_unclamped(self, t: C) -> C {
        self.kind.apply_unclamped(t)
    }

    pub const fn linear() -> Self {
        Self::new(Easing::Linear)
    }
    pub const fn reverse() -> Self {
        Self::new(Easing::Reverse)
    }
    pub const fn roundtrip() -> Self {
        Self::new(Easing::Roundtrip)
    }

    pub const fn robot() -> Self {
        Self::new(Easing::ElasticInOut)
    }

    pub const fn retro(n: C) -> Self {
        Self::new(Easing::Round(n))
    }
    pub const fn smooth(n: C) -> Self {
        Self::new(Easing::Smooth(n))
    }

    /// <https://easings.net/#easeInQuad>
    ///
    /// `pow_in(2.)`
    pub const fn pow_quad_in() -> Self {
        Self::pow_in(C::TWO)
    }
    /// <https://easings.net/#easeInCubic>
    ///
    /// `pow_in(3.)`
    pub const fn pow_cubic_in() -> Self {
        Self::pow_in(C::THREE)
    }
    /// <https://easings.net/#easeInQuart>
    ///
    /// `pow_in(4.)`
    pub const fn pow_quart_in() -> Self {
        Self::pow_in(C::FOUR)
    }
    pub const fn pow_in(n: C) -> Self {
        Self::new(Easing::PowIn(n))
    }

    /// <https://easings.net/#easeOutQuad>
    ///
    /// `pow_out(2.)`
    pub const fn pow_quad_out() -> Self {
        Self::pow_out(C::TWO)
    }
    /// <https://easings.net/#easeOutCubic>
    ///
    /// `pow_out(3.)`
    pub const fn pow_cubic_out() -> Self {
        Self::pow_out(C::THREE)
    }
    /// <https://easings.net/#easeOutQuart>
    ///
    /// `pow_out(4.)`
    pub const fn pow_quart_out() -> Self {
        Self::pow_out(C::FOUR)
    }
    pub const fn pow_out(n: C) -> Self {
        Self::new(Easing::PowOut(n))
    }

    /// <https://easings.net/#easeInBack>
    pub const fn back_in() -> Self {
        Self::new(Easing::BackIn)
    }
    /// <https://easings.net/#easeOutBack>
    pub const fn back_out() -> Self {
        Self::new(Easing::BackOut)
    }
    /// <https://easings.net/#easeInOutBack>
    pub const fn back_in_out() -> Self {
        Self::new(Easing::BackInOut)
    }

    /// <https://easings.net/#easeInBounce>
    pub const fn bounce_in() -> Self {
        Self::new(Easing::BounceIn)
    }
    /// <https://easings.net/#easeOutBounce>
    pub const fn bounce_out() -> Self {
        Self::new(Easing::BounceOut)
    }
    /// <https://easings.net/#easeInOutBounce>
    pub const fn bounce_in_out() -> Self {
        Self::new(Easing::BounceInOut)
    }

    /// <https://easings.net/#easeInCirc>
    pub const fn circ_in() -> Self {
        Self::new(Easing::CircIn)
    }
    /// <https://easings.net/#easeOutCirc>
    pub const fn circ_out() -> Self {
        Self::new(Easing::CircOut)
    }
    /// <https://easings.net/#easeInOutCirc>
    pub const fn circ_in_out() -> Self {
        Self::new(Easing::CircInOut)
    }

    /// <https://easings.net/#easeInCubic>
    pub const fn cubic_in() -> Self {
        Self::new(Easing::CubicIn)
    }
    /// <https://easings.net/#easeOutCubic>
    pub const fn cubic_out() -> Self {
        Self::new(Easing::CubicOut)
    }
    /// <https://easings.net/#easeInOutCubic>
    pub const fn cubic_in_out() -> Self {
        Self::new(Easing::CubicInOut)
    }

    /// <https://easings.net/#easeInElastic>
    pub const fn elastic_in() -> Self {
        Self::new(Easing::ElasticIn)
    }
    /// <https://easings.net/#easeOutElastic>
    pub const fn elastic_out() -> Self {
        Self::new(Easing::ElasticOut)
    }
    /// <https://easings.net/#easeInOutElastic>
    pub const fn elastic_in_out() -> Self {
        Self::new(Easing::ElasticInOut)
    }

    /// <https://easings.net/#easeInExpo>
    pub const fn expo_in() -> Self {
        Self::new(Easing::ExpoIn)
    }
    /// <https://easings.net/#easeOutExpo>
    pub const fn expo_out() -> Self {
        Self::new(Easing::ExpoOut)
    }
    /// <https://easings.net/#easeInOutExpo>
    pub const fn expo_in_out() -> Self {
        Self::new(Easing::ExpoInOut)
    }

    /// <https://easings.net/#easeInQuad>
    pub const fn quad_in() -> Self {
        Self::new(Easing::QuadIn)
    }
    /// <https://easings.net/#easeOutQuad>
    pub const fn quad_out() -> Self {
        Self::new(Easing::QuadOut)
    }
    /// <https://easings.net/#easeInOutQuad>
    pub const fn quad_in_out() -> Self {
        Self::new(Easing::QuadInOut)
    }

    /// <https://easings.net/#easeInQuart>
    pub const fn quart_in() -> Self {
        Self::new(Easing::QuartIn)
    }
    /// <https://easings.net/#easeOutQuart>
    pub const fn quart_out() -> Self {
        Self::new(Easing::QuartOut)
    }
    /// <https://easings.net/#easeInOutQuart>
    pub const fn quart_in_out() -> Self {
        Self::new(Easing::QuartInOut)
    }

    /// <https://easings.net/#easeInQuint>
    pub const fn quint_in() -> Self {
        Self::new(Easing::QuintIn)
    }
    /// <https://easings.net/#easeOutQuint>
    pub const fn quint_out() -> Self {
        Self::new(Easing::QuintOut)
    }
    /// <https://easings.net/#easeInOutQuint>
    pub const fn quint_in_out() -> Self {
        Self::new(Easing::QuintInOut)
    }

    /// <https://easings.net/#easeInSine>
    pub const fn sine_in() -> Self {
        Self::new(Easing::SineIn)
    }
    /// <https://easings.net/#easeOutSine>
    pub const fn sine_out() -> Self {
        Self::new(Easing::SineOut)
    }
    /// <https://easings.net/#easeInOutSine>
    pub const fn sine_in_out() -> Self {
        Self::new(Easing::SineInOut)
    }
}
*/

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Easing<f64>> {
        use Easing::*;
        vec![
            Linear, PowIn(2.5), PowOut(2.5), Smooth(3.), Round(4.),
            BackIn, BackOut, BackInOut, BounceIn, BounceOut, BounceInOut,
            CircIn, CircOut, CircInOut, CubicIn, CubicOut, CubicInOut,
            ElasticIn, ElasticOut, ElasticInOut, ExpoIn, ExpoOut, ExpoInOut,
            QuadIn, QuadOut, QuadInOut, QuartIn, QuartOut, QuartInOut,
            QuintIn, QuintOut, QuintInOut, SineIn, SineOut, SineInOut,
        ]
    }

    #[test]
    fn start_at_zero_and_end_at_one() {
        for easing in all() {
            assert!(easing.eval(0.).abs() < 1e-6, "{easing:?} at 0 = {}", easing.eval(0.));
            assert!((easing.eval(1.) - 1.).abs() < 1e-6, "{easing:?} at 1 = {}", easing.eval(1.));
        }
    }

    #[test]
    fn f32_and_f64_agree() {
        assert!((cubic_in_out(0.3f32) as f64 - cubic_in_out(0.3f64)).abs() < 1e-6);
        assert!((elastic_out(0.3f32) as f64 - elastic_out(0.3f64)).abs() < 1e-5);
    }

    #[test]
    fn reverse_and_roundtrip() {
        assert_eq!(Easing::<f32>::Reverse.eval(0.), 1.);
        assert_eq!(Easing::<f32>::Roundtrip.eval(0.5), 1.);
    }
}
