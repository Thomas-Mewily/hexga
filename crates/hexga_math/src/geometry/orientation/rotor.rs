use super::*;
#[cfg(feature = "serde")]
use serde::{de::SeqAccess, ser::SerializeTuple};

/// A two-dimensional rotor with a scalar and one bivector coefficient.
pub type Rotor2<T = float> = Rotor<T, 2>;

/// A three-dimensional rotor with a scalar and three bivector coefficients.
pub type Rotor3<T = float> = Rotor<T, 3>;

/// The XY plane coefficient, stored in the vector's X component.
pub type BiVector2<T = float> = Vector<T, 1>;

/// The ZY, XZ, and XY plane coefficients, stored in X, Y, and Z respectively.
///
/// ZY is the reverse orientation of YZ, so `zy = -yz`.
pub type BiVector3<T = float> = Vector<T, 3>;

/// Selects the fixed coefficient layout for a rotor of dimension `N`.
#[derive(Clone, Copy, Debug)]
pub struct RotorDimension<const N: usize>;

/// The fixed rotor layout for a supported dimension.
///
/// Dimension-generic functions that use a rotor need the bound
/// `RotorDimension<N>: RotorLayout<T>`.
pub trait RotorLayout<T: Float>: IdentityValue<Self::Coefficients> {
    type Coefficients: AsRef<[T]> + AsMut<[T]> + IntoIterator<Item = T> + Copy + Debug + PartialEq + Zero;
}

macro_rules! rotor_layouts {
    ($($dimension:literal => $count:literal),+ $(,)?) => {
        $(
            impl<T: Float> RotorLayout<T> for RotorDimension<$dimension> {
                type Coefficients = [T; $count];
            }

            impl<T: Float> From<[T; $count]> for Rotor<T, $dimension> {
                fn from(coefficients: [T; $count]) -> Self {
                    Self::from_array(coefficients)
                }
            }

            impl<T: Float> From<Rotor<T, $dimension>> for [T; $count] {
                fn from(rotor: Rotor<T, $dimension>) -> Self {
                    rotor.to_array()
                }
            }

            impl<T: Float> AsRef<[T; $count]> for Rotor<T, $dimension> {
                fn as_ref(&self) -> &[T; $count] {
                    self.array()
                }
            }

            impl<T: Float> IdentityValue<[T; $count]> for RotorDimension<$dimension> {
                const IDENTITY: [T; $count] = {
                    let mut coefficients = <[T; $count]>::ZERO;
                    coefficients[0] = T::ONE;
                    coefficients
                };
            }
        )+
    };
}

rotor_layouts!(
    0 => 1,
    1 => 1,
    2 => 2,
    3 => 4,
    4 => 8,
    5 => 16,
    6 => 32,
    7 => 64,
    8 => 128,
);

/// A Euclidean rotor stored in a fixed-size array of even-grade coefficients.
///
/// Supports dimensions 0 through 8. Rotation is trivial below two dimensions.
/// The array has one scalar in those dimensions and `2^(N - 1)` scalars
/// otherwise. Construction, composition, and inversion use no heap allocation.
///
///
/// ```
/// use hexga_math::prelude::*;
///
/// let xy = Rotor::from_plane_angle(Vec4::X, Vec4::Y, 90.degree()).unwrap();
/// let yz = Rotor::from_plane_angle(Vec4::Y, Vec4::Z, 90.degree()).unwrap();
/// let rotation = yz * xy;
/// let start = Vec4::X + Vec4::W;
/// let end = rotation.rotate_vector(start);
/// assert!((end - (Vec4::Z + Vec4::W)).length() < 1e-6);
/// assert!((rotation.inverse().rotate_vector(end) - start).length() < 1e-6);
/// assert!(Rotor::from_plane_angle(Vec4::X, Vec4::X * 2., 90.degree()).is_none());
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotor<T: Float, const N: usize>
where
    RotorDimension<N>: RotorLayout<T>,
{
    coef: <RotorDimension<N> as RotorLayout<T>>::Coefficients,
}

/// As the tuple of its coefficients, however many there are (`serde` stops at arrays of 32).
#[cfg(feature = "serde")]
impl<T: Float + Serialize, const N: usize> Serialize for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let coefficients = self.coefficients();
        let mut tuple = serializer.serialize_tuple(coefficients.len())?;
        for coefficient in coefficients {
            tuple.serialize_element(coefficient)?;
        }
        tuple.end()
    }
}
/// The coefficients are not checked: they are the ones of a unit rotor.
#[cfg(feature = "serde")]
impl<'de, T: Float + Deserialize<'de>, const N: usize> Deserialize<'de> for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_tuple(Self::IDENTITY.coefficients().len(), RotorVisitor(PhantomData))
    }
}

#[cfg(feature = "serde")]
struct RotorVisitor<T, const N: usize>(PhantomData<T>);

#[cfg(feature = "serde")]
impl<'de, T: Float + Deserialize<'de>, const N: usize> Visitor<'de> for RotorVisitor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    type Value = Rotor<T, N>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "the {} coefficients of a rotor", Rotor::<T, N>::IDENTITY.coefficients().len())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut rotor = Rotor::<T, N>::IDENTITY;
        for (index, coefficient) in rotor.coef.as_mut().iter_mut().enumerate() {
            *coefficient = seq.next_element()?.ok_or_else(|| serde::de::Error::invalid_length(index, &self))?;
        }
        Ok(rotor)
    }
}

impl<T: Float, const N: usize> Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    pub const IDENTITY: Self = <Self as IdentityValue>::IDENTITY;

    /// Constructs a rotor from the scalar followed by the even basis-blade coefficients.
    ///
    /// The caller supplies coefficients of a unit rotor. A unit-length
    /// coefficient array alone does not ensure this in higher dimensions.
    pub const fn from_array(coef: <RotorDimension<N> as RotorLayout<T>>::Coefficients) -> Self {
        Self { coef }
    }

    /// Returns the coefficients in the same order as [`Self::from_array`].
    pub const fn to_array(self) -> <RotorDimension<N> as RotorLayout<T>>::Coefficients {
        self.coef
    }

    pub const fn array(&self) -> &<RotorDimension<N> as RotorLayout<T>>::Coefficients {
        &self.coef
    }

    pub fn scalar(&self) -> T {
        self.coefficients()[0]
    }

    /// The scalar followed by coefficients in increasing even basis-blade mask order.
    pub fn coefficients(&self) -> &[T] {
        self.coef.as_ref()
    }

    /// A positive angle rotates the first plane direction toward the second.
    /// Returns `None` for dependent directions or non-finite inputs.
    pub fn from_plane_angle(u: Vector<T, N>, v: Vector<T, N>, angle: AngleOf<T>) -> Option<Self>
    where
        T: IsFinite,
    {
        let half_angle = angle.radian() / T::TWO;
        if N < 2 || !half_angle.is_finite() {
            return None;
        }

        let first = try_unit_vector(u)?;
        let second = scale_vector(v)?;
        let pivot = (0..N).max_by(|&a, &b| u[a].abs().partial_cmp(&u[b].abs()).unwrap_or(Ordering::Equal))?;
        // Eliminate the largest component first so parallel inputs produce a zero residual.
        let scaled_u = u / u[pivot];
        let residual = second - scaled_u * second[pivot];
        let second = try_unit_vector(residual - first * first.dot(residual))?;
        let (sin_half, cos_half) = half_angle.sin_cos();

        let mut coefficients = <RotorDimension<N> as RotorLayout<T>>::Coefficients::ZERO;
        let values = coefficients.as_mut();
        values[0] = cos_half;
        for i in 0..N {
            for j in i + 1..N {
                let blade = (1 << i) | (1 << j);
                let wedge = first[i] * second[j] - first[j] * second[i];
                values[blade >> 1] = -sin_half * wedge;
            }
        }
        Some(Self::from_array(coefficients))
    }

    pub fn rotate_vector(&self, vector: Vector<T, N>) -> Vector<T, N> {
        // Compute R v. Its coefficients describe odd blades.
        let mut odd = <RotorDimension<N> as RotorLayout<T>>::Coefficients::ZERO;
        let odd = odd.as_mut();
        for (i, &coefficient) in self.coefficients().iter().enumerate() {
            let blade = even_blade(i);
            for axis in 0..N {
                let basis = 1 << axis;
                odd[(blade ^ basis) >> 1] += blade_product(blade, basis, coefficient * vector[axis]);
            }
        }

        // Extract the vector part of (R v) reverse(R).
        let reversed = self.inverse();
        Vector::from_fn(|axis| {
            let basis = 1 << axis;
            let mut coefficient = T::ZERO;
            for (i, &value) in reversed.coefficients().iter().enumerate() {
                let right = even_blade(i);
                let left = basis ^ right;
                coefficient += blade_product(left, right, odd[left >> 1] * value);
            }
            coefficient
        })
    }

    pub fn inverse(&self) -> Self {
        let mut coefficients = self.coef;
        for (index, coefficient) in coefficients.as_mut().iter_mut().enumerate() {
            let blade = even_blade(index);
            *coefficient = blade_product(blade, blade, *coefficient);
        }
        Self::from_array(coefficients)
    }
}

impl<T: Float> Rotor<T, 2> {
    /// Constructs a rotor from its scalar and XY coefficients. The coefficients must have unit norm.
    pub const fn new(scalar: T, bivector: BiVector2<T>) -> Self {
        let [xy] = bivector.to_array();
        Self::from_array([scalar, xy])
    }

    /// A positive angle rotates the X axis toward the Y axis.
    pub fn from_angle(angle: AngleOf<T>) -> Self {
        let (sin, cos) = (angle.radian() / T::TWO).sin_cos();
        Self::new(cos, BiVector2::new(-sin))
    }

    pub const fn bivector(&self) -> BiVector2<T> {
        BiVector2::new(self.coef[1])
    }
}

impl<T: Float> Rotor<T, 3> {
    /// Constructs a rotor from a scalar and a `(zy, xz, xy)` bivector. The coefficients must have unit norm.
    pub fn new(scalar: T, bivector: BiVector3<T>) -> Self {
        let [zy, xz, xy] = bivector.to_array();
        Self::from_array([scalar, xy, xz, -zy])
    }

    pub fn from_axis_angle(axis: Vector<T, 3>, angle: AngleOf<T>) -> Option<Self>
    where
        T: IsFinite,
    {
        let q = Quaternion::from_axis_angle(axis, angle)?;
        Some(Self::from_array([q.w, -q.z, q.y, -q.x]))
    }

    pub fn bivector(&self) -> BiVector3<T> {
        let [_, xy, xz, yz] = self.coef;
        BiVector3::new(-yz, xz, xy)
    }
}

impl<T: Float> From<(T, T)> for Rotor<T, 2> {
    fn from((s, xy): (T, T)) -> Self {
        Self::from_array([s, xy])
    }
}

impl<T: Float> From<Rotor<T, 2>> for (T, T) {
    fn from(rotor: Rotor<T, 2>) -> Self {
        let [s, xy] = rotor.to_array();
        (s, xy)
    }
}

/// The tuple is in `(scalar, xy, xz, yz)` coefficient order.
impl<T: Float> From<(T, T, T, T)> for Rotor<T, 3> {
    fn from((s, xy, xz, yz): (T, T, T, T)) -> Self {
        Self::from_array([s, xy, xz, yz])
    }
}

impl<T: Float> From<Rotor<T, 3>> for (T, T, T, T) {
    fn from(rotor: Rotor<T, 3>) -> Self {
        let [s, xy, xz, yz] = rotor.to_array();
        (s, xy, xz, yz)
    }
}

impl<T: Float, const N: usize> AsRef<[T]> for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn as_ref(&self) -> &[T] {
        self.coefficients()
    }
}

impl<T: Float, const N: usize, I> Index<I> for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
    [T]: Index<I>,
{
    type Output = <[T] as Index<I>>::Output;

    #[inline]
    fn index(&self, index: I) -> &Self::Output {
        &self.coefficients()[index]
    }
}

impl<T: Float, const N: usize> IntoIterator for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    type Item = T;
    type IntoIter = <<RotorDimension<N> as RotorLayout<T>>::Coefficients as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.to_array().into_iter()
    }
}

impl<'a, T: Float, const N: usize> IntoIterator for &'a Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.coefficients().iter()
    }
}

impl<T: Float + IsFinite> super::traits::LerpNormized<T> for Rotor<T, 2> {
    fn lerp_normalized(self, dest: Self, coef: T) -> Option<Self> {
        let unit = super::interpolation::nlerp_coefficients(Vector::from_array(self.coef), Vector::from_array(dest.coef), coef)?;
        Some(Self::from_array(unit.to_array()))
    }
}

impl<T: Float + IsFinite> super::traits::LerpNormized<T> for Rotor<T, 3> {
    fn lerp_normalized(self, dest: Self, coef: T) -> Option<Self> {
        let unit = super::interpolation::nlerp_coefficients(Vector::from_array(self.coef), Vector::from_array(dest.coef), coef)?;
        Some(Self::from_array(unit.to_array()))
    }
}

impl<T: Float, const N: usize> Default for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<T: Float, const N: usize> Mul for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    type Output = Self;

    /// Composes two rotors, applying `rhs` first.
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let mut coefficients = <RotorDimension<N> as RotorLayout<T>>::Coefficients::ZERO;
        let values = coefficients.as_mut();
        for (i, &a) in self.coefficients().iter().enumerate() {
            if a == T::ZERO {
                continue;
            }
            let left = even_blade(i);
            for (j, &b) in rhs.coefficients().iter().enumerate() {
                if b == T::ZERO {
                    continue;
                }
                let right = even_blade(j);
                values[(left ^ right) >> 1] += blade_product(left, right, a * b);
            }
        }
        Self::from_array(coefficients)
    }
}

impl<T: Float, const N: usize> One for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    const ONE: Self = Self::from_array(RotorDimension::<N>::IDENTITY);
}

impl<T: Float, const N: usize> Neg for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    type Output = Self;

    /// Negates every coefficient, preserving the represented rotation.
    #[inline]
    fn neg(mut self) -> Self {
        for value in self.coef.as_mut() {
            *value = -*value;
        }
        self
    }
}

impl<T: Float, const N: usize> MulAssign for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl<T: Float, const N: usize> std::iter::Product for Rotor<T, N>
where
    RotorDimension<N>: RotorLayout<T>,
{
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ONE, Mul::mul)
    }
}

/// A blade mask records which basis vectors occur in the blade. Even blade
/// masks have one valid choice of low bit, so the remaining bits index them.
const fn even_blade(index: usize) -> usize {
    (index << 1) | (index.count_ones() as usize & 1)
}

/// Multiplies two basis blades in Euclidean signature. The XOR gives the
/// resulting blade. Each swap needed to order the basis vectors flips its sign.
fn blade_product<T: Float>(left: usize, right: usize, coefficient: T) -> T {
    let mut remaining = left;
    let mut swaps = 0;
    while remaining != 0 {
        let low_bit = 1 << remaining.trailing_zeros();
        swaps += (right & (low_bit - 1)).count_ones();
        remaining ^= low_bit;
    }
    if swaps % 2 == 0 { coefficient } else { -coefficient }
}

fn scale_vector<T: Float + IsFinite, const N: usize>(value: Vector<T, N>) -> Option<Vector<T, N>> {
    let mut largest = T::ZERO;
    for component in value.into_iter() {
        if !component.is_finite() {
            return None;
        }
        largest = largest.max_partial(component.abs());
    }
    if largest == T::ZERO {
        return None;
    }
    Some(value / largest)
}

pub(super) fn try_unit_vector<T: Float + IsFinite, const N: usize>(value: Vector<T, N>) -> Option<Vector<T, N>> {
    let scaled = scale_vector(value)?;
    Some(scaled / scaled.length())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotor_coefficient_round_trips() {
        const XY: Rotor2<f64> = Rotor2::from_array([0., -1.]);
        assert_eq!(XY.to_array(), [0., -1.]);
        assert_eq!(Rotor2::from(<(f64, f64)>::from(XY)), XY);
        assert_eq!(XY.into_iter().collect::<Vec<_>>(), [0., -1.]);

        let xyz = Rotor3::from_axis_angle(Vec3::Y, 90.degree()).unwrap();
        assert_eq!(Rotor3::from(xyz.to_array()), xyz);
        assert_eq!(Rotor3::from(<(float, float, float, float)>::from(xyz)), xyz);

        let high = Rotor::<f64, 5>::IDENTITY;
        assert_eq!(Rotor::<f64, 5>::from(<[f64; 16]>::from(high)), high);
        let turn = [xyz, xyz.inverse()].into_iter().product::<Rotor3>();
        assert!((turn.rotate_vector(Vec3::X) - Vec3::X).length() < 1e-6);
    }

    #[test]
    fn layout_contains_exactly_the_coefficients_for_its_dimension() {
        assert_eq!(size_of::<Rotor<f64, 0>>(), size_of::<f64>());
        assert_eq!(size_of::<Rotor<f64, 2>>(), 2 * size_of::<f64>());
        assert_eq!(size_of::<Rotor<f64, 3>>(), 4 * size_of::<f64>());
        assert_eq!(size_of::<Rotor<f64, 4>>(), 8 * size_of::<f64>());
        assert_eq!(size_of::<Rotor<f64, 5>>(), 16 * size_of::<f64>());
        assert_eq!(size_of::<Rotor<f64, 8>>(), 128 * size_of::<f64>());
    }

    #[test]
    fn bivector_access_matches_the_compact_aliases() {
        let turn = 90.degree();
        let xy = Rotor2::from_angle(turn);
        assert_eq!(Rotor2::new(xy.scalar(), xy.bivector()), xy);
        assert!((xy.rotate_vector(Vec2::X) - Vec2::Y).length() < 1e-6);

        let zy = Rotor3::from_plane_angle(Vec3::Z, Vec3::Y, turn).unwrap();
        let xz = Rotor3::from_plane_angle(Vec3::X, Vec3::Z, turn).unwrap();
        let xy = Rotor3::from_plane_angle(Vec3::X, Vec3::Y, turn).unwrap();
        for (rotor, axis, from, to) in [
            (zy, Vec3::X, Vec3::Z, Vec3::Y),
            (xz, Vec3::Y, Vec3::X, Vec3::Z),
            (xy, Vec3::Z, Vec3::X, Vec3::Y),
        ] {
            assert!((rotor.bivector() + axis * rotor.scalar()).length() < 1e-6);
            assert!((rotor.rotate_vector(from) - to).length() < 1e-6);
            assert_eq!(Rotor3::new(rotor.scalar(), rotor.bivector()), rotor);
        }
    }

    #[test]
    fn disjoint_planes_compose_to_grade_four() {
        let xy = Rotor::from_plane_angle(Vec4::X, Vec4::Y, 90.degree()).unwrap();
        let zw = Rotor::from_plane_angle(Vec4::Z, Vec4::W, 90.degree()).unwrap();
        let rotor = zw * xy;
        assert!((rotor.coefficients()[7].abs() - 0.5).abs() < 1e-6);
        let point = Vec4::X + Vec4::Z;
        let rotated = rotor.rotate_vector(point);
        assert!((rotated - (Vec4::Y + Vec4::W)).length() < 1e-6);
        assert!((rotor.inverse().rotate_vector(rotated) - point).length() < 1e-6);
    }

    #[test]
    fn dimension_generic_composition() {
        fn round_trip<const N: usize>()
        where
            RotorDimension<N>: RotorLayout<float>,
        {
            let x = Vector::from_fn(|axis| if axis == 0 { 1. } else { 0. });
            let middle = Vector::from_fn(|axis| if axis == 1 { 1. } else { 0. });
            let last = Vector::from_fn(|axis| if axis == N - 1 { 1. } else { 0. });
            let xm = Rotor::from_plane_angle(x, middle, 90.degree()).unwrap();
            let ml = Rotor::from_plane_angle(middle, last, 90.degree()).unwrap();
            let rotor = ml * xm;
            assert!((rotor.rotate_vector(x) - last).length() < 1e-6);
            assert!((rotor.inverse().rotate_vector(last) - x).length() < 1e-6);
        }
        round_trip::<5>();
        round_trip::<8>();
    }
}
