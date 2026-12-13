use super::*;

// by mewily

/// `t^n`
pub fn pow_in<C: Float>(t: C, n: C) -> C {
    t.pow(n)
}

/// `1-(1-t)^n`
pub fn pow_out<C: Float>(t: C, n: C) -> C {
    C::ONE - (C::ONE - t).pow(n)
}

/// Smooth in and out: `if t < 0.5 { 2^(n-1)*t^n } else { 1-(((-2*t+2)^n)/2) }`
pub fn smooth<C: Float>(t: C, n: C) -> C {
    if t < C::HALF {
        C::TWO.pow(n - C::ONE) * t.pow(n)
    } else {
        C::ONE - (C::TWO - C::TWO * t).pow(n) / C::TWO
    }
}

/// [`round`] with `n` steps.
pub fn retro<C: Float>(t: C, n: C) -> C {
    round(t, n)
}

/// `n` steps.
pub fn round<C: Float>(t: C, n: C) -> C {
    (t * n).trunc() / n
}
