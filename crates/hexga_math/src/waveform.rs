use crate::prelude::*;

/// A periodic wave in radians. `shape` morphs continuously: 0 sine, 1 triangle, 2 sawtooth, 3 square.
/// `exponent` narrows peaks above 1 and flattens them below 1. `absolute` blends towards the unsigned wave.
/// All samples are in -1..=1 (0..=1 when fully absolute). Negative exponents are treated as zero.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Waveform<T = float> {
    pub shape: T,
    pub exponent: T,
    pub absolute: T,
    pub phase: T,
}
impl<T: Float> Default for Waveform<T> {
    fn default() -> Self {
        Self { shape: T::ZERO, exponent: T::ONE, absolute: T::ZERO, phase: T::ZERO }
    }
}

/// A rising sawtooth, period tau, centered on zero at angle zero. Works for negative angles too.
pub fn sawtooth<T: Float>(angle: T) -> T {
    let t = angle / T::cast_from(std::f64::consts::TAU) + T::HALF;
    (t - t.floor()) * T::TWO - T::ONE
}
/// A triangle with the same zero crossings and peaks as sine.
pub fn triangle_wave<T: Float>(angle: T) -> T {
    T::ONE - T::TWO * sawtooth(angle - T::cast_from(std::f64::consts::FRAC_PI_2)).abs()
}
/// A square wave, zero at sine's exact zero crossings.
pub fn square_wave<T: Float>(angle: T) -> T {
    let value = angle.sin();
    if value > T::ZERO { T::ONE } else if value < T::ZERO { -T::ONE } else { T::ZERO }
}
pub fn abs_pow_sin<T: Float>(angle: T, exponent: T) -> T {
    angle.sin().abs().pow(exponent.max(T::ZERO))
}
pub fn abs_pow_cos<T: Float>(angle: T, exponent: T) -> T {
    angle.cos().abs().pow(exponent.max(T::ZERO))
}
impl<T: Float> Waveform<T> {
    pub fn sample(self, angle: T) -> T {
        let angle = angle + self.phase;
        let shape = self.shape.clamp(T::ZERO, T::cast_from(3.));
        let (a, b, t) = if shape < T::ONE {
            (angle.sin(), triangle_wave(angle), shape)
        } else if shape < T::TWO {
            (triangle_wave(angle), sawtooth(angle), shape - T::ONE)
        } else {
            (sawtooth(angle), square_wave(angle), shape - T::TWO)
        };
        let value = a + (b - a) * t;
        let magnitude = value.abs().pow(self.exponent.max(T::ZERO));
        let signed = if value > T::ZERO { magnitude } else if value < T::ZERO { -magnitude } else { T::ZERO };
        signed + (magnitude - signed) * self.absolute.clamp(T::ZERO, T::ONE)
    }
}
impl<T: Float> Lerp<T> for Waveform<T> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, t: T) -> Self {
        Self {
            shape: self.shape + (dest.shape - self.shape) * t,
            exponent: self.exponent + (dest.exponent - self.exponent) * t,
            absolute: self.absolute + (dest.absolute - self.absolute) * t,
            phase: self.phase + (dest.phase - self.phase) * t,
        }
    }
}

/// A distance-based influence. Coordinates and radii share units; use aspect-correct coordinates for circular UV effects.
/// `shape_mix`: 0 Euclidean distance, 1 max-axis distance (a square/cube).
/// Inside `dead_zone` the distance is zero; at `radius` it is one.
/// Positive falloff fades out, negative falloff grows outward (hollow), zero is uniform.
/// Nonpositive intensity disables the field. Radius is clamped above the dead zone.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScalarField<T = float, const N: usize = 2> {
    pub center: Vector<T, N>,
    pub dead_zone: T,
    pub radius: T,
    pub falloff: T,
    pub shape_mix: T,
    pub intensity: T,
}
impl<T: Float, const N: usize> Default for ScalarField<T, N> {
    fn default() -> Self {
        Self { center: Vector::splat(T::HALF), dead_zone: T::ZERO, radius: T::ONE, falloff: T::ZERO, shape_mix: T::ZERO, intensity: T::ONE }
    }
}
impl<T: Float, const N: usize> ScalarField<T, N> {
    pub fn sample(self, point: Vector<T, N>) -> T {
        let mut squared = T::ZERO;
        let mut axis = T::ZERO;
        for i in 0..N {
            let d = (point[i] - self.center[i]).abs();
            squared += d * d;
            axis = axis.max(d);
        }
        let radial = squared.sqrt();
        let distance = radial + (axis - radial) * self.shape_mix.clamp(T::ZERO, T::ONE);
        let dead = self.dead_zone.max(T::ZERO);
        let t = ((distance - dead) / (self.radius - dead).max(T::cast_from(0.00001))).clamp(T::ZERO, T::ONE);
        let weight = if self.falloff > T::ZERO {
            (T::ONE - t).pow(self.falloff)
        } else if self.falloff < T::ZERO {
            t.pow(-self.falloff)
        } else {
            T::ONE
        };
        weight * self.intensity.max(T::ZERO)
    }
}
impl<T: Float, const N: usize> Lerp<T> for ScalarField<T, N> {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, t: T) -> Self {
        Self {
            center: self.center + (dest.center - self.center) * t,
            dead_zone: self.dead_zone + (dest.dead_zone - self.dead_zone) * t,
            radius: self.radius + (dest.radius - self.radius) * t,
            falloff: self.falloff + (dest.falloff - self.falloff) * t,
            shape_mix: self.shape_mix + (dest.shape_mix - self.shape_mix) * t,
            intensity: self.intensity + (dest.intensity - self.intensity) * t,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waves_are_bounded_periodic_and_morphable() {
        for shape in [0., 0.4, 1., 1.7, 2., 2.8, 3.] {
            for exponent in [0., 0.5, 1., 4.] {
                let wave = Waveform::<f64> { shape, exponent, ..Default::default() };
                for i in -99..100 {
                    let x = i as f64 * 0.17 + 0.003;
                    let value = wave.sample(x);
                    assert!((-1.000001..=1.000001).contains(&value));
                    assert!((value - wave.sample(x + std::f64::consts::TAU)).abs() < 1e-10);
                }
            }
        }
        assert_eq!(Waveform::<f32>::default().sample(0.), 0.);
        assert!((triangle_wave(std::f64::consts::FRAC_PI_2) - 1.).abs() < 1e-10);
        assert_eq!(Waveform::<f32>::default().lerp(Waveform { shape: 3., ..Default::default() }, 0.5).shape, 1.5);
    }
    #[test]
    fn fields_support_disabled_hollow_and_square_shapes() {
        let field = ScalarField::<f32> { center: Vec2::ZERO, radius: 1., falloff: 1., ..Default::default() };
        assert_eq!(field.sample(vec2(0., 0.)), 1.);
        assert_eq!(field.sample(vec2(2., 0.)), 0.);
        assert_eq!(ScalarField { falloff: -1., ..field }.sample(vec2(0., 0.)), 0.);
        assert_eq!(ScalarField { falloff: -1., ..field }.sample(vec2(2., 0.)), 1.);
        assert_eq!(ScalarField { intensity: -1., ..field }.sample(vec2(0., 0.)), 0.);
        assert_eq!(ScalarField { shape_mix: 1., ..field }.sample(vec2(0.5, 0.5)), 0.5);
        assert!(ScalarField { radius: 0., ..field }.sample(vec2(0., 0.)).is_finite());
    }
}
