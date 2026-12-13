use super::*;

/// <https://easings.net/#easeInSine>
pub fn sine_in<C: Float>(t: C) -> C {
    C::ONE - (t * C::HALF_PI).cos()
}

/// <https://easings.net/#easeOutSine>
pub fn sine_out<C: Float>(t: C) -> C {
    (t * C::HALF_PI).sin()
}

/// <https://easings.net/#easeInOutSine>
pub fn sine_in_out<C: Float>(t: C) -> C {
    -((C::PI * t).cos() - C::ONE) / C::TWO
}
