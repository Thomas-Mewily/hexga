use crate::prelude::*;

/// Sign-preserving powers of sine and cosine. Exponents should be nonnegative.
pub trait PowTrig<Exponent = Self>: Sized {
    fn pow_sin(self, exponent: Exponent) -> Self;
    fn pow_cos(self, exponent: Exponent) -> Self;
}

macro_rules! impl_scalar {
    ($($float:ty),* $(,)?) => {
        $(
            impl PowTrig for $float {
                fn pow_sin(self, exponent: Self) -> Self {
                    let value = self.sin();
                    if value == 0. { 0. } else { value.signum() * value.abs().powf(exponent.max(0.)) }
                }

                fn pow_cos(self, exponent: Self) -> Self {
                    let value = self.cos();
                    if value == 0. { 0. } else { value.signum() * value.abs().powf(exponent.max(0.)) }
                }
            }
        )*
    };
}
impl_scalar!(f32, f64);

impl<T: Float + Copy + PowTrig<T>, const N: usize> PowTrig<T> for Vector<T, N> {
    fn pow_sin(self, exponent: T) -> Self {
        self.map(|value| value.pow_sin(exponent))
    }

    fn pow_cos(self, exponent: T) -> Self {
        self.map(|value| value.pow_cos(exponent))
    }
}

impl<T: Float + Copy + PowTrig<T>, const N: usize> PowTrig<Vector<T, N>> for Vector<T, N> {
    fn pow_sin(self, exponent: Vector<T, N>) -> Self {
        self.map_with(exponent, |value, power| value.pow_sin(power))
    }

    fn pow_cos(self, exponent: Vector<T, N>) -> Self {
        self.map_with(exponent, |value, power| value.pow_cos(power))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_sign_for_scalars_and_vectors() {
        let x = -std::f32::consts::FRAC_PI_2;
        assert!((x.pow_sin(2.0) + 1.0).abs() < 0.00001);
        let values = vec2(0.0f32, x).pow_sin(2.0);
        assert_eq!(values.x, 0.0);
        assert!((values.y + 1.0).abs() < 0.00001);
        let values = vec2(0.0f32, std::f32::consts::PI).pow_cos(vec2(1.0, 2.0));
        assert!((values.x - 1.0).abs() < 0.00001);
        assert!((values.y + 1.0).abs() < 0.00001);
    }
}
