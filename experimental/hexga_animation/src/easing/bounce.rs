use super::*;

/// <https://easings.net/#easeInBounce>
pub fn bounce_in<C: Float>(t: C) -> C {
    C::ONE - bounce_out(C::ONE - t)
}

/// <https://easings.net/#easeOutBounce>
pub fn bounce_out<C: Float>(t: C) -> C {
    let n1 = C::EASING_BOUNCE_N1;
    let d1 = C::EASING_BOUNCE_D1;
    if t < C::ONE / d1 {
        n1 * t * t
    } else if t < C::TWO / d1 {
        let u = t - C::EASING_BOUNCE_OFFSET_1 / d1;
        n1 * u * u + C::EASING_BOUNCE_ADD_1
    } else if t < C::EASING_BOUNCE_LIMIT_3 / d1 {
        let u = t - C::EASING_BOUNCE_OFFSET_2 / d1;
        n1 * u * u + C::EASING_BOUNCE_ADD_2
    } else {
        let u = t - C::EASING_BOUNCE_OFFSET_3 / d1;
        n1 * u * u + C::EASING_BOUNCE_ADD_3
    }
}

/// <https://easings.net/#easeInOutBounce>
pub fn bounce_in_out<C: Float>(t: C) -> C {
    if t < C::HALF {
        (C::ONE - bounce_out(C::ONE - C::TWO * t)) / C::TWO
    } else {
        (C::ONE + bounce_out(C::TWO * t - C::ONE)) / C::TWO
    }
}
