use super::*;

/// <https://easings.net/#easeInElastic>
pub fn elastic_in<C: Float>(t: C) -> C {
    if t <= C::ZERO {
        C::ZERO
    } else if C::ONE <= t {
        C::ONE
    } else {
        -C::TWO.pow(C::TEN * t - C::TEN) * ((t * C::TEN - C::EASING_ELASTIC_IN_OFFSET) * C::EASING_ELASTIC_C4).sin()
    }
}

/// <https://easings.net/#easeOutElastic>
pub fn elastic_out<C: Float>(t: C) -> C {
    if t <= C::ZERO {
        C::ZERO
    } else if C::ONE <= t {
        C::ONE
    } else {
        C::TWO.pow(-C::TEN * t) * ((t * C::TEN - C::EASING_ELASTIC_OUT_OFFSET) * C::EASING_ELASTIC_C4).sin() + C::ONE
    }
}

/// <https://easings.net/#easeInOutElastic>
pub fn elastic_in_out<C: Float>(t: C) -> C {
    if t <= C::ZERO {
        C::ZERO
    } else if C::ONE <= t {
        C::ONE
    } else {
        let wave = ((C::TWENTY * t - C::EASING_ELASTIC_IN_OUT_OFFSET) * C::EASING_ELASTIC_C5).sin();
        if t < C::HALF {
            -(C::TWO.pow(C::TWENTY * t - C::TEN) * wave) / C::TWO
        } else {
            (C::TWO.pow(-C::TWENTY * t + C::TEN) * wave) / C::TWO + C::ONE
        }
    }
}
