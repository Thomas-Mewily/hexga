use super::*;

/// <https://easings.net/#easeInExpo>
pub fn expo_in<C: Float>(t: C) -> C {
    if t <= C::ZERO { C::ZERO } else { C::TWO.pow(C::TEN * t - C::TEN) }
}

/// <https://easings.net/#easeOutExpo>
pub fn expo_out<C: Float>(t: C) -> C {
    if C::ONE <= t { C::ONE } else { C::ONE - C::TWO.pow(-C::TEN * t) }
}

/// <https://easings.net/#easeInOutExpo>
pub fn expo_in_out<C: Float>(t: C) -> C {
    if t <= C::ZERO {
        C::ZERO
    } else if C::ONE <= t {
        C::ONE
    } else if t < C::HALF {
        C::TWO.pow(C::TWENTY * t - C::TEN) / C::TWO
    } else {
        (C::TWO - C::TWO.pow(-C::TWENTY * t + C::TEN)) / C::TWO
    }
}
