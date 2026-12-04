use super::*;

/// Normalized linear interpolation between orientations.
///
/// The coefficient is clamped to `[0, 1]`. The result follows the shortest
/// rotation arc at a generally varying angular speed. Returns `None` if an
/// endpoint is zero or non-finite, or if the coefficient is non-finite.
pub trait LerpNormized<C>: Sized {
    fn lerp_normalized(self, dest: Self, coef: C) -> Option<Self>;
}

pub(super) fn nlerp_coefficients<T: Float + IsFinite, const N: usize>(
    from: Vector<T, N>,
    to: Vector<T, N>,
    coef: T,
) -> Option<Vector<T, N>> {
    if !coef.is_finite() {
        return None;
    }
    let from = super::rotor::try_unit_vector(from)?;
    let mut to = super::rotor::try_unit_vector(to)?;
    if from.dot(to) < T::ZERO {
        to = -to;
    }
    let coef = coef.clamp_unit();
    super::rotor::try_unit_vector(from * (T::ONE - coef) + to * coef)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_blends_across_signs_and_normalizes() {
        let start = Quaternion::<float>::IDENTITY;
        let end = Quaternion::from_axis_angle(Vec3::Z, 90.degree()).unwrap();
        let opposite = Quaternion::new(-end.x, -end.y, -end.z, -end.w);
        let half = start.lerp_normalized(opposite, 0.5).unwrap();
        let expected = Quaternion::from_axis_angle(Vec3::Z, 45.degree()).unwrap();
        assert!((half.norm_squared() - 1.).abs() < 1e-6);
        assert!((half.rotate_vector(Vec3::X).unwrap() - expected.rotate_vector(Vec3::X).unwrap()).length() < 1e-6);
        assert_eq!(end.lerp_normalized(opposite, 0.5), end.try_normalized());
        assert!(start.lerp_normalized(Quaternion::new(0., 0., 0., 0.), 0.5).is_none());
        assert!(start.lerp_normalized(end, float::NAN).is_none());
    }

    #[test]
    fn compact_rotors_blend_orientations() {
        let turn = 90.degree();
        let half2 = Rotor2::IDENTITY.lerp_normalized(Rotor2::from_angle(turn), 0.5).unwrap();
        let half3 = Rotor3::IDENTITY
            .lerp_normalized(Rotor3::from_axis_angle(Vec3::Z, turn).unwrap(), 0.5)
            .unwrap();
        let diagonal = (Vec2::X + Vec2::Y).normalized();
        assert!((half2.rotate_vector(Vec2::X) - diagonal).length() < 1e-6);
        assert!((half3.rotate_vector(Vec3::X) - Vector3::new(diagonal.x, diagonal.y, 0.)).length() < 1e-6);
    }
}
