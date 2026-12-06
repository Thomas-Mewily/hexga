use super::*;

/// <https://easings.net/#easeInQuart>
pub fn quart_in<C: Float>(t: C) -> C {
    t * t * t * t
}

/// <https://easings.net/#easeOutQuart>
pub fn quart_out<C: Float>(t: C) -> C {
    let u = C::ONE - t;
    C::ONE - u * u * u * u
}

/// <https://easings.net/#easeInOutQuart>
pub fn quart_in_out<C: Float>(t: C) -> C {
    if t < C::HALF {
        C::EIGHT * t * t * t * t
    } else {
        let u = C::TWO - C::TWO * t;
        C::ONE - u * u * u * u / C::TWO
    }
}
