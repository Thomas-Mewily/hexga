use super::*;

/// <https://easings.net/#easeInQuint>
pub fn quint_in<C: Float>(t: C) -> C {
    t * t * t * t * t
}

/// <https://easings.net/#easeOutQuint>
pub fn quint_out<C: Float>(t: C) -> C {
    let u = C::ONE - t;
    C::ONE - u * u * u * u * u
}

/// <https://easings.net/#easeInOutQuint>
pub fn quint_in_out<C: Float>(t: C) -> C {
    if t < C::HALF {
        C::SIXTEEN * t * t * t * t * t
    } else {
        let u = C::TWO - C::TWO * t;
        C::ONE - u * u * u * u * u / C::TWO
    }
}
