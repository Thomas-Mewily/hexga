use super::*;

/// <https://easings.net/#easeInBack>
pub fn back_in<C: Float>(t: C) -> C {
    C::EASING_BACK_C3 * t * t * t - C::EASING_BACK_C1 * t * t
}

/// <https://easings.net/#easeOutBack>
pub fn back_out<C: Float>(t: C) -> C {
    let u = t - C::ONE;
    C::ONE + C::EASING_BACK_C3 * u * u * u + C::EASING_BACK_C1 * u * u
}

/// <https://easings.net/#easeInOutBack>
pub fn back_in_out<C: Float>(t: C) -> C {
    let c2 = C::EASING_BACK_C2;
    if t < C::HALF {
        let u = C::TWO * t;
        (u * u * ((c2 + C::ONE) * u - c2)) / C::TWO
    } else {
        let u = C::TWO * t - C::TWO;
        (u * u * ((c2 + C::ONE) * u + c2) + C::TWO) / C::TWO
    }
}
