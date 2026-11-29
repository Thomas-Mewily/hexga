use super::*;

/// <https://easings.net/#easeInCubic>
pub fn cubic_in<C: Float>(t: C) -> C {
    t * t * t
}

/// <https://easings.net/#easeOutCubic>
pub fn cubic_out<C: Float>(t: C) -> C {
    let u = C::ONE - t;
    C::ONE - u * u * u
}

/// <https://easings.net/#easeInOutCubic>
pub fn cubic_in_out<C: Float>(t: C) -> C {
    if t < C::HALF {
        C::FOUR * t * t * t
    } else {
        let u = C::TWO - C::TWO * t;
        C::ONE - u * u * u / C::TWO
    }
}
