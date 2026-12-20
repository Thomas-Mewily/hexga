use super::*;

/// A Hamilton quaternion with imaginary components `x`, `y`, `z` and real component `w`.
///
/// ```
/// use hexga_math::prelude::*;
///
/// let turn = Quaternion::from_axis_angle(Vec3::Z, 90.degree()).unwrap();
/// let twice = turn * turn;
/// assert!((turn.rotate_vector(Vec3::X).unwrap() - Vec3::Y).length() < 1e-6);
/// assert!((twice.rotate_vector(Vec3::X).unwrap() + Vec3::X).length() < 1e-6);
/// assert!(Quaternion::from_axis_angle(Vec3::ZERO, 90.degree()).is_none());
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Quaternion<T = float> {
    pub x: T,
    pub y: T,
    pub z: T,
    pub w: T,
}

impl<T> Quaternion<T> {
    pub const fn new(x: T, y: T, z: T, w: T) -> Self {
        Self { x, y, z, w }
    }
}

impl<T> Quaternion<T> {
    /// Constructs a quaternion from coefficients in `[x, y, z, w]` order.
    pub const fn from_array([x, y, z, w]: [T; 4]) -> Self
    where
        T: Copy,
    {
        Self::new(x, y, z, w)
    }

    /// Returns the coefficients in `[x, y, z, w]` order.
    pub const fn to_array(self) -> [T; 4]
    where
        T: Copy,
    {
        [self.x, self.y, self.z, self.w]
    }

    pub const fn array(&self) -> &[T; 4] {
        // SAFETY: repr(C) lays out four consecutive fields of the same type as an array.
        unsafe { &*core::ptr::from_ref(self).cast::<[T; 4]>() }
    }

    pub const fn array_mut(&mut self) -> &mut [T; 4] {
        // SAFETY: the array has the same layout and field validity as the quaternion.
        unsafe { &mut *core::ptr::from_mut(self).cast::<[T; 4]>() }
    }
}

impl<T> From<[T; 4]> for Quaternion<T> {
    fn from([x, y, z, w]: [T; 4]) -> Self {
        Self::new(x, y, z, w)
    }
}

impl<T> From<Quaternion<T>> for [T; 4] {
    fn from(q: Quaternion<T>) -> Self {
        [q.x, q.y, q.z, q.w]
    }
}

impl<T> From<(T, T, T, T)> for Quaternion<T> {
    fn from((x, y, z, w): (T, T, T, T)) -> Self {
        Self::new(x, y, z, w)
    }
}

impl<T> From<Quaternion<T>> for (T, T, T, T) {
    fn from(q: Quaternion<T>) -> Self {
        (q.x, q.y, q.z, q.w)
    }
}

impl<T> From<Vector<T, 4>> for Quaternion<T> {
    fn from(vector: Vector<T, 4>) -> Self {
        <[T; 4]>::from(vector).into()
    }
}

impl<T> From<Quaternion<T>> for Vector<T, 4> {
    fn from(q: Quaternion<T>) -> Self {
        Self::from_array(q.into())
    }
}

impl<T> AsRef<[T; 4]> for Quaternion<T> {
    fn as_ref(&self) -> &[T; 4] {
        self.array()
    }
}

impl<T> AsMut<[T; 4]> for Quaternion<T> {
    fn as_mut(&mut self) -> &mut [T; 4] {
        self.array_mut()
    }
}

impl<T, I> Index<I> for Quaternion<T>
where
    [T; 4]: Index<I>,
{
    type Output = <[T; 4] as Index<I>>::Output;

    #[inline]
    fn index(&self, index: I) -> &Self::Output {
        &self.array()[index]
    }
}

impl<T, I> IndexMut<I> for Quaternion<T>
where
    [T; 4]: IndexMut<I>,
{
    #[inline]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut self.array_mut()[index]
    }
}

impl<T> crate::array::Array<T, 4> for Quaternion<T> {
    fn array(&self) -> &[T; 4] {
        self.array()
    }

    fn array_mut(&mut self) -> &mut [T; 4] {
        self.array_mut()
    }
}

impl<T> crate::array::ArrayWithType<T, 4> for Quaternion<T> {
    type WithType<R> = Quaternion<R>;
}

impl<T> IntoIterator for Quaternion<T> {
    type Item = T;
    type IntoIter = core::array::IntoIter<T, 4>;

    fn into_iter(self) -> Self::IntoIter {
        <[T; 4]>::from(self).into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Quaternion<T> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.array().iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Quaternion<T> {
    type Item = &'a mut T;
    type IntoIter = core::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.array_mut().iter_mut()
    }
}

impl<T> Map for Quaternion<T> {
    type Item = T;

    fn map<F: FnMut(T) -> T>(self, f: F) -> Self {
        self.map_into(f)
    }
}

impl<T> MapInto for Quaternion<T> {
    type Item = T;
    type WithType<R> = Quaternion<R>;

    fn map_into<F: FnMut(T) -> R, R>(self, f: F) -> Quaternion<R> {
        <[T; 4]>::from(self).map(f).into()
    }
}

impl<T> MapZip for Quaternion<T> {
    fn map_zip<F: FnMut([T; M]) -> T, const M: usize>(values: [Self; M], f: F) -> Self {
        Self::map_zip_into(values, f)
    }
}

impl<T> MapZipInto for Quaternion<T> {
    fn map_zip_into<F: FnMut([T; M]) -> R, R, const M: usize>(values: [Self; M], f: F) -> Quaternion<R> {
        <[T; 4]>::map_zip_into(values.map(<[T; 4]>::from), f).into()
    }
}

// A quaternion is too small to be worth many threads: the regular maps.
impl<T> ParMap for Quaternion<T> {}
impl<T> ParMapInto for Quaternion<T> {}
impl<T> ParMapZip for Quaternion<T> {}
impl<T> ParMapZipInto for Quaternion<T> {}

impl<T: Copy> Quaternion<T> {
    pub const fn from_scalar_vector(w: T, vector: Vector<T, 3>) -> Self {
        let [x, y, z] = vector.to_array();
        Self::new(x, y, z, w)
    }

    pub const fn vector(self) -> Vector<T, 3> {
        Vector3::new(self.x, self.y, self.z)
    }
}

impl<T: Float> Quaternion<T> {
    pub const IDENTITY: Self = <Self as IdentityValue>::IDENTITY;

    /// Builds a right-handed rotation. Returns `None` for a zero or non-finite axis or a non-finite angle.
    pub fn from_axis_angle(axis: Vector<T, 3>, angle: AngleOf<T>) -> Option<Self>
    where
        T: IsFinite,
    {
        let axis = super::rotor::try_unit_vector(axis)?;
        let half_angle = angle.radian() / T::TWO;
        if !half_angle.is_finite() {
            return None;
        }
        let (sin, cos) = half_angle.sin_cos();
        Some(Self::from_scalar_vector(cos, axis * sin))
    }

    pub fn conjugate(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, self.w)
    }

    pub fn norm_squared(self) -> T {
        self.w * self.w + self.vector().length_squared()
    }

    pub fn try_normalized(self) -> Option<Self>
    where
        T: IsFinite,
    {
        let unit = super::rotor::try_unit_vector(Vector::from(self))?;
        Some(unit.into())
    }

    /// Rotates a vector using the normalized quaternion.
    /// Returns `None` if the quaternion is zero or non-finite.
    pub fn rotate_vector(self, value: Vector<T, 3>) -> Option<Vector<T, 3>>
    where
        T: IsFinite,
    {
        Some(self.try_normalized()?.rotate_unit_vector(value))
    }

    fn rotate_unit_vector(self, value: Vector<T, 3>) -> Vector<T, 3> {
        let axis = self.vector();
        let twice_cross = axis.cross(value) * T::TWO;
        value + twice_cross * self.w + axis.cross(twice_cross)
    }
}

impl<T: Float + IsFinite> super::traits::LerpNormized<T> for Quaternion<T> {
    fn lerp_normalized(self, dest: Self, coef: T) -> Option<Self> {
        let unit = super::interpolation::nlerp_coefficients(Vector::from(self), Vector::from(dest), coef)?;
        Some(unit.into())
    }
}

impl<T: Float> Default for Quaternion<T> {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl<T: Float> Mul for Quaternion<T> {
    type Output = Self;

    /// Hamilton product. For rotations, `self * rhs` applies `rhs` first.
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let a = self.vector();
        let b = rhs.vector();
        Self::from_scalar_vector(self.w * rhs.w - a.dot(b), b * self.w + a * rhs.w + a.cross(b))
    }
}

impl<T: Zero> Zero for Quaternion<T> {
    const ZERO: Self = Self::new(T::ZERO, T::ZERO, T::ZERO, T::ZERO);
}

impl<T: Float> One for Quaternion<T> {
    const ONE: Self = Self::new(T::ZERO, T::ZERO, T::ZERO, T::ONE);
}

impl<T: Add<Output = T>> Add for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        self.map_with(rhs, |a, b| a + b)
    }
}

impl<T: Sub<Output = T>> Sub for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        self.map_with(rhs, |a, b| a - b)
    }
}

impl<T: Neg> Neg for Quaternion<T> {
    type Output = Quaternion<T::Output>;

    #[inline]
    fn neg(self) -> Self::Output {
        self.map_into(Neg::neg)
    }
}

impl<T: Float> Mul<T> for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self {
        self.map(|value| value * rhs)
    }
}

impl<T: Float> Div<T> for Quaternion<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self {
        self.map(|value| value / rhs)
    }
}

impl<T: Float> MulAssign for Quaternion<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl<T: Zero + Add<Output = T>> std::iter::Sum for Quaternion<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

impl<T: Float> std::iter::Product for Quaternion<T> {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ONE, Mul::mul)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_component_round_trips() {
        const Q: Quaternion<i32> = Quaternion::from_array([1, 2, 3, 4]);
        const COEFFICIENTS: [i32; 4] = Q.to_array();

        assert_eq!(Q.array(), &COEFFICIENTS);
        assert_eq!(<(i32, i32, i32, i32)>::from(Q), (1, 2, 3, 4));
        assert_eq!(Quaternion::from(Vector4::from(Q)), Q);

        let mut strings = Q.map_into(|value| value.to_string());
        strings[3].push('!');
        assert_eq!(strings.w, "4!");
        assert_eq!(<[String; 4]>::from(strings), ["1", "2", "3", "4!"].map(String::from));
    }
}
