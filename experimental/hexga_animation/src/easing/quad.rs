use super::*;

/// <https://easings.net/#easeInQuad>
pub fn quad_in<C: Float>(t: C) -> C {
    t * t
}

/// <https://easings.net/#easeOutQuad>
pub fn quad_out<C: Float>(t: C) -> C {
    let u = C::ONE - t;
    C::ONE - u * u
}

/// <https://easings.net/#easeInOutQuad>
pub fn quad_in_out<C: Float>(t: C) -> C {
    if t < C::HALF {
        C::TWO * t * t
    } else {
        let u = C::TWO - C::TWO * t;
        C::ONE - u * u / C::TWO
    }
}
