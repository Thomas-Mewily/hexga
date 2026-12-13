use super::*;
use crate::geometry::orientation::rotor::{Rotor, RotorDimension, RotorLayout};

/// An N-dimensional transform with per-axis scale, rotation, and translation.
///
/// Points are scaled along the local axes, rotated, and then translated.
/// Vectors go through the same scaling and rotation without translation.
///
/// ```
/// use hexga_math::prelude::*;
///
/// let rotation = Rotor::from_plane_angle(Vec4::X, Vec4::Y, 90.degree()).unwrap();
/// let transform = Transform::new(Vec4::W, rotation, vec4(2., 3., 1., 1.));
/// let point = transform.transform_point(Vec4::X);
/// assert!((point - (Vec4::Y * 2. + Vec4::W)).length() < 1e-6);
/// assert!((transform.transform_vector(Vec4::X) - Vec4::Y * 2.).length() < 1e-6);
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Transform<T: Float = float, const N: usize = 3>
where
    RotorDimension<N>: RotorLayout<T>,
{
    pub pos: Vector<T, N>,
    pub rotation: Rotor<T, N>,
    pub scale: Vector<T, N>,
}

impl<T: Float, const N: usize> Transform<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    pub const fn new(pos: Vector<T, N>, rotation: Rotor<T, N>, scale: Vector<T, N>) -> Self {
        Self { pos, rotation, scale }
    }

    pub const IDENTITY: Self = <Self as IdentityValue>::IDENTITY;

}

impl<T: Float, const N: usize> TransformPoint<T, N> for Transform<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn transform_point(&self, point: Vector<T, N>) -> Vector<T, N> {
        self.transform_vector(point) + self.pos
    }
    fn transform_vector(&self, vector: Vector<T, N>) -> Vector<T, N> {
        self.rotation.rotate_vector(vector * self.scale)
    }
}

impl<T: Float, const N: usize> IdentityValue for Transform<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    const IDENTITY: Self = Self::new(Vector::ZERO, Rotor::IDENTITY, Vector::ONE);
}

impl<T: Float, const N: usize> Default for Transform<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<T: Float, const N: usize> GetPosition<T, N> for Transform<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn pos(&self) -> Vector<T, N> {
        self.pos
    }
}

impl<T: Float, const N: usize> SetPosition<T, N> for Transform<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        self.pos = pos;
        true
    }
}

impl<T: Float, const N: usize> GetScale<T, N> for Transform<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn scale(&self) -> Vector<T, N> {
        self.scale
    }
}

impl<T: Float, const N: usize> SetScale<T, N> for Transform<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn set_scale(&mut self, scale: Vector<T, N>) -> &mut Self {
        self.scale = scale;
        self
    }
}
