//! [`TransformPoint`]: what moves points, and [`TransformKind`]: either a [`Transform`] or a matrix.
use super::*;
use crate::geometry::orientation::rotor::{RotorDimension, RotorLayout};
use std::fmt::Debug;

/// Something that moves the points and the directions of `N` dimensions: a [`Transform`], a matrix (of size `N + 1`, for
/// 1, 2 and 3 dimensions), or one of the two ([`TransformKind`]).
pub trait TransformPoint<T = float, const N: usize = 3> {
    /// A position: scaled, rotated and translated.
    fn transform_point(&self, point: Vector<T, N>) -> Vector<T, N>;
    /// A direction or a delta: not translated.
    fn transform_vector(&self, vector: Vector<T, N>) -> Vector<T, N>;
}

/// The dimensions a [`TransformKind`] exists for (1, 2 and 3), with the type of their matrices, of size `N + 1` (which
/// can't be written as such yet).
///
/// Implemented for [`RotorDimension`]: code generic over the dimension needs the bound
/// `RotorDimension<N>: TransformLayout<T, N>`.
pub trait TransformLayout<T: Float, const N: usize>: RotorLayout<T> {
    type Matrix: Copy + PartialEq + Debug + TransformPoint<T, N>;
}

/// Either a transformation made of parts (a [`Transform`]: easy to read and to change), or a matrix (any
/// transformation, like a shear or a projection), of `N` dimensions with the precision `T`.
///
/// It is a [`TransformPoint`], and gives its matrix ([`GetMatrix`]).
///
/// ```
/// use hexga_math::prelude::*;
///
/// let transform = Transform::<float, 2>::IDENTITY.with_pos(vec2(1., 2.));
/// let parts = TransformKind::from(transform);
/// // A `Mat3`
/// let matrix = TransformKind::<float, 2>::from(parts.matrix());
/// assert_eq!(parts.transform_point(vec2(1., 1.)), vec2(2., 3.));
/// assert_eq!(matrix.transform_point(vec2(1., 1.)), vec2(2., 3.));
/// assert_eq!(matrix.transform_vector(vec2(1., 1.)), vec2(1., 1.));
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TransformKind<T: Float = float, const N: usize = 3>
where
    RotorDimension<N>: TransformLayout<T, N>,
{
    Transform(Transform<T, N>),
    Matrix(<RotorDimension<N> as TransformLayout<T, N>>::Matrix),
}

/// How a [`TransformKind`] is serialized: generic over the types of the variants, so their bounds are derived.
#[cfg(feature = "serde")]
#[derive(Serialize, Deserialize)]
#[serde(rename = "TransformKind", rename_all = "snake_case")]
enum SerdeKind<Tr, M> {
    Transform(Tr),
    Matrix(M),
}

#[cfg(feature = "serde")]
impl<T: Float, const N: usize> Serialize for TransformKind<T, N>
where
    RotorDimension<N>: TransformLayout<T, N>,
    Transform<T, N>: Serialize,
    <RotorDimension<N> as TransformLayout<T, N>>::Matrix: Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Transform(transform) => SerdeKind::Transform(transform),
            Self::Matrix(matrix) => SerdeKind::Matrix(matrix),
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: Float, const N: usize> Deserialize<'de> for TransformKind<T, N>
where
    RotorDimension<N>: TransformLayout<T, N>,
    Transform<T, N>: Deserialize<'de>,
    <RotorDimension<N> as TransformLayout<T, N>>::Matrix: Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match SerdeKind::deserialize(deserializer)? {
            SerdeKind::Transform(transform) => Self::Transform(transform),
            SerdeKind::Matrix(matrix) => Self::Matrix(matrix),
        })
    }
}

impl<T: Float, const N: usize> From<Transform<T, N>> for TransformKind<T, N>
where
    RotorDimension<N>: TransformLayout<T, N>,
{
    fn from(transform: Transform<T, N>) -> Self {
        Self::Transform(transform)
    }
}

/// The identity [`Transform`].
impl<T: Float, const N: usize> Default for TransformKind<T, N>
where
    RotorDimension<N>: TransformLayout<T, N>,
{
    fn default() -> Self {
        Self::IDENTITY
    }
}
/// The identity [`Transform`].
impl<T: Float, const N: usize> IdentityValue for TransformKind<T, N>
where
    RotorDimension<N>: TransformLayout<T, N>,
{
    const IDENTITY: Self = Self::Transform(<Transform<T, N> as IdentityValue>::IDENTITY);
}

impl<T: Float, const N: usize> TransformPoint<T, N> for TransformKind<T, N>
where
    RotorDimension<N>: TransformLayout<T, N>,
{
    fn transform_point(&self, point: Vector<T, N>) -> Vector<T, N> {
        match self {
            Self::Transform(transform) => transform.transform_point(point),
            Self::Matrix(matrix) => matrix.transform_point(point),
        }
    }
    fn transform_vector(&self, vector: Vector<T, N>) -> Vector<T, N> {
        match self {
            Self::Transform(transform) => transform.transform_vector(vector),
            Self::Matrix(matrix) => matrix.transform_vector(vector),
        }
    }
}

/// The matrices of the transforms: of size `N + 1`, the translation in the last column.
macro_rules! matrix_transforms {
    ($($dimension:literal => $size:literal),+ $(,)?) => {
        $(
            impl<T: Float> TransformLayout<T, $dimension> for RotorDimension<$dimension> {
                type Matrix = MatrixSquare<T, $size>;
            }

            /// Any number, ex: integers for a grid.
            impl<T: NumericIdentity> TransformPoint<T, $dimension> for MatrixSquare<T, $size> {
                fn transform_point(&self, point: Vector<T, $dimension>) -> Vector<T, $dimension> {
                    (*self).transform_position(point)
                }
                fn transform_vector(&self, vector: Vector<T, $dimension>) -> Vector<T, $dimension> {
                    (*self).transform_relative(vector)
                }
            }

            impl<T: Float> GetMatrix<T, $size, $size> for Transform<T, $dimension> {
                fn matrix(&self) -> MatrixSquare<T, $size> {
                    // Where each axis goes.
                    let axes: [Vector<T, $dimension>; $dimension] = std::array::from_fn(|axis| {
                        self.transform_vector(Vector::from_fn(|i| if i == axis { T::ONE } else { T::ZERO }))
                    });
                    MatrixSquare::from_col_fn(|column, row| match (column == $dimension, row == $dimension) {
                        (false, false) => axes[column][row],
                        (true, false) => self.pos[row],
                        (false, true) => T::ZERO,
                        (true, true) => T::ONE,
                    })
                }
            }

            impl<T: Float> From<MatrixSquare<T, $size>> for TransformKind<T, $dimension> {
                fn from(matrix: MatrixSquare<T, $size>) -> Self {
                    Self::Matrix(matrix)
                }
            }

            impl<T: Float> GetMatrix<T, $size, $size> for TransformKind<T, $dimension> {
                fn matrix(&self) -> MatrixSquare<T, $size> {
                    match self {
                        Self::Transform(transform) => transform.matrix(),
                        Self::Matrix(matrix) => *matrix,
                    }
                }
            }
        )+
    };
}
matrix_transforms!(1 => 2, 2 => 3, 3 => 4);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::orientation::rotor::Rotor;

    fn transform() -> Transform {
        let rotation = Rotor::from_axis_angle(vec3(1., 2., 3.), 70.degree()).unwrap();
        Transform::new(vec3(4., 5., 6.), rotation, vec3(2., 3., 0.5))
    }

    #[test]
    fn a_transform_and_its_matrix_move_the_points_the_same_way() {
        let transform = transform();
        let parts: TransformKind = transform.into();
        let matrix: TransformKind = TransformKind::from(parts.matrix());
        assert!(matches!(matrix, TransformKind::Matrix(_)));
        for value in [vec3(1., 0., 0.), vec3(-2., 7., 3.)] {
            assert!((matrix.transform_point(value) - transform.transform_point(value)).length() < 1e-4);
            assert!((matrix.transform_vector(value) - parts.transform_vector(value)).length() < 1e-4);
        }
    }

    #[test]
    fn the_default_is_the_identity() {
        let identity = TransformKind::<float, 3>::IDENTITY;
        assert_eq!(identity, TransformKind::default());
        assert_eq!(identity.transform_point(vec3(1., 2., 3.)), vec3(1., 2., 3.));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trip() {
        let parts: TransformKind = transform().into();
        let matrix: TransformKind = TransformKind::from(parts.matrix());
        for (kind, name) in [(parts, "transform("), (matrix, "matrix(")] {
            let text = ron::to_string(&kind).unwrap();
            assert!(str::starts_with(&text, name), "{text}");
            assert_eq!(ron::from_str::<TransformKind>(&text).unwrap(), kind);
        }
    }

    /// 128 coefficients, more than the arrays `serde` handles.
    #[cfg(feature = "serde")]
    #[test]
    fn serde_of_a_big_rotor() {
        let rotor = Rotor::<f32, 8>::IDENTITY;
        let text = ron::to_string(&rotor).unwrap();
        assert_eq!(ron::from_str::<Rotor<f32, 8>>(&text).unwrap(), rotor);
        assert!(ron::from_str::<Rotor<f32, 3>>("(1.0, 0.0)").is_err());
    }
}
