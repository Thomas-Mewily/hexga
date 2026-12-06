use super::*;

/// <https://easings.net/#easeInCirc>
pub fn circ_in<C: Float>(t: C) -> C {
    C::ONE - (C::ONE - t * t).sqrt()
}

/// <https://easings.net/#easeOutCirc>
pub fn circ_out<C: Float>(t: C) -> C {
    let u = t - C::ONE;
    (C::ONE - u * u).sqrt()
}

/// <https://easings.net/#easeInOutCirc>
pub fn circ_in_out<C: Float>(t: C) -> C {
    if t < C::HALF {
        let u = C::TWO * t;
        (C::ONE - (C::ONE - u * u).sqrt()) / C::TWO
    } else {
        let u = C::TWO - C::TWO * t;
        ((C::ONE - u * u).sqrt() + C::ONE) / C::TWO
    }
}
