use super::*;

/// Same semantics as the [`as`](https://practice.course.rs/type-conversions/as.html)
/// keyword: `4f32 as u64`, and the [From] trait, but generic friendly.
///
/// One should always prefer implementing [`CastFrom`] over [`CastInto`] because implementing [`CastFrom`] automatically provides one with an implementation of [`CastInto`] thanks to the blanket implementation in the hexga_math library.
///
/// Like the [`as`](https://practice.course.rs/type-conversions/as.html) keyword, the result might lose some precision.
///
/// ```rust
/// use hexga_number::prelude::*;
///
/// assert_eq!(i32::cast_from(12.3f32), 12);
///
/// let casted : i32 = 12.3f32.cast_into();
/// assert_eq!(casted, 12i32);
/// ```
///
/// Also work with composite type
/// ```ignore
/// use hexga_number::prelude::*;
///
/// let x = [1, 2i32];
/// let y : [f32; 2] = x.cast_into(),
/// assert_eq!(y, [1f32, 2f32]);
///
///
/// let a = vec2i(1, 2);
/// let b : Vec2 = a.cast_into(),
/// assert_eq!(b, vec2(1., 2.));
/// ```
pub trait CastFrom<T> {
    fn cast_from(value: T) -> Self;
}
impl<C1, C2> CastFrom<C2> for C1
where
    C1: MapInto,
    C2: MapInto<WithType<C1::Item> = Self>,
    C1::Item: CastFrom<C2::Item>,
{
    #[inline]
    fn cast_from(value: C2) -> Self {
        value.map_into(C1::Item::cast_from)
    }
}

/// Same semantics as the [`as`](https://practice.course.rs/type-conversions/as.html)
/// keyword: `4f32 as u64`, and the [From] trait, but generic friendly.
///
/// One should always prefer implementing [`CastFrom`] over [`CastInto`] because implementing [`CastFrom`] automatically provides one with an implementation of [`CastInto`] thanks to the blanket implementation in the hexga_math library.
///
/// Like the [`as`](https://practice.course.rs/type-conversions/as.html) keyword, the result might lose some precision.
///
/// ```rust
/// use hexga_number::prelude::*;
///
/// assert_eq!(i32::cast_from(12.3f32), 12);
///
/// let casted : i32 = 12.3f32.cast_into();
/// assert_eq!(casted, 12i32);
/// ```
///
/// Also work with composite type
/// ```ignore
/// use hexga_number::prelude::*;
///
/// let x = [1, 2i32];
/// let y : [f32; 2] = x.cast_into(),
/// assert_eq!(y, [1f32, 2f32]);
///
///
/// let a = vec2i(1, 2);
/// let b : Vec2 = a.cast_into(),
/// assert_eq!(b, vec2(1., 2.));
/// ```
pub trait CastInto<T>: Sized {
    fn cast_into(self) -> T;
}
impl<S, T> CastInto<T> for S
where
    T: CastFrom<S>,
{
    #[inline]
    fn cast_into(self) -> T {
        T::cast_from(self)
    }
}

// Double recursive macro :)
macro_rules! impl_cast_into {
    ($src: ty, $dest: ty) => {
        impl CastFrom<$src> for $dest {
            #[inline]
            fn cast_from(value: $src) -> $dest {
                value as $dest
            }
        }
    };

    ($cast_into: ty) => {
        map_on_number!(impl_cast_into, $cast_into);
    };
}
map_on_number!(impl_cast_into);

map_on_integer!(
    ($itself: ty) =>
    {
        impl CastFrom<bool> for $itself
        {
            #[inline]
            fn cast_from(value: bool) -> $itself  { if value { 1 } else { 0 } }
        }

        impl CastFrom<$itself> for bool
        {
            #[inline]
            fn cast_from(value: $itself) -> bool { value != (0) }
        }
    };
);
map_on_float!(
    ($itself: ty) =>
    {
        impl CastFrom<bool> for $itself
        {
            #[inline]
            fn cast_from(value: bool) -> $itself  { if value { 1. } else { 0. } }
        }

        impl CastFrom<$itself> for bool
        {
            #[inline]
            fn cast_from(value: $itself) -> bool { value as $itself >= 0.5 }
        }
    };
);
impl CastFrom<bool> for bool {
    #[inline]
    fn cast_from(value: bool) -> Self {
        value
    }
}

macro_rules! impl_borrowed_cast_from {
    ($source:ty) => {
        impl<T: CastFrom<$source>> CastFrom<&$source> for T {
            #[inline]
            fn cast_from(value: &$source) -> Self {
                T::cast_from(*value)
            }
        }
    };
}
map_on_number!(impl_borrowed_cast_from);
impl_borrowed_cast_from!(bool);

trait_marker!(
    /// fX
    pub trait CastIntoFloat: CastInto<f32> + ToF32<Output = f32> + CastInto<f64> + ToF64<Output = f64>
);

trait_marker!(
    /// fX
    pub trait CastFromFloat: CastFrom<f32> + CastFrom<f64>
);

trait_marker!(
    /// fX
    pub trait CastFloat: CastIntoFloat + CastFromFloat
);

trait_marker!(
/// uX
pub trait CastIntoIntegerUnsigned:
    CastInto<u8 > + ToU8<Output = u8> +
    CastInto<u16> + ToU16<Output = u16> +
    CastInto<u32> + ToU32<Output = u32> +
    CastInto<u64> + ToU64<Output = u64> +
    CastInto<usize> + ToUSize<Output = usize> +
);

trait_marker!(
/// uX
pub trait CastFromIntegerUnsigned:
    CastFrom<u8 > +
    CastFrom<u16> +
    CastFrom<u32> +
    CastFrom<u64> +
    CastFrom<usize>
);

trait_marker!(
/// uX
pub trait CastIntegerUnsigned: CastFromIntegerUnsigned + CastFromIntegerUnsigned
);

trait_marker!(
/// iX
pub trait CastIntoIntegerSigned:
    CastInto<i8 > + ToI8<Output = i8> +
    CastInto<i16> + ToI16<Output = i16> +
    CastInto<i32> + ToI32<Output = i32> +
    CastInto<i64> + ToI64<Output = i64> +
    CastInto<isize> + ToISize<Output = isize>
);

trait_marker!(
/// iX
pub trait CastFromIntegerSigned:
    CastFrom<i8 > +
    CastFrom<i16> +
    CastFrom<i32> +
    CastFrom<i64> +
    CastFrom<isize>
);

trait_marker!(
/// iX
pub trait CastIntegerSigned: CastFromIntegerSigned + CastFromIntegerUnsigned
);

trait_marker!(
/// iX uX
pub trait CastIntoInteger: CastIntoIntegerSigned + CastIntoIntegerUnsigned
);

trait_marker!(
/// iX uX
pub trait CastFromInteger: CastFromIntegerSigned + CastFromIntegerUnsigned
);

trait_marker!(
/// iX uX
pub trait CastInteger: CastIntoInteger + CastFromInteger
);

trait_marker!(
/// bool
pub trait CastIntoBool: CastInto<bool> + ToBool<Output = bool>
);

trait_marker!(
/// bool
pub trait CastFromBool: CastFrom<bool>
);

trait_marker!(
/// bool
pub trait CastBool: CastIntoBool + CastFromBool
);

trait_marker!(
/// iX uX fX
pub trait CastIntoNumber: CastIntoInteger + CastIntoFloat
);

trait_marker!(
/// iX uX fX
pub trait CastFromNumber: CastFromInteger + CastFromFloat
);

trait_marker!(
/// iX uX fX
pub trait CastNumber: CastInteger + CastFloat
);

trait_marker!(
/// iX uX fX bool
pub trait CastIntoPrimitive: CastIntoNumber + CastIntoBool
);

trait_marker!(
/// iX uX fX bool
pub trait CastFromPrimitive: CastFromNumber + CastFromBool
);

trait_marker!(
/// iX uX fX bool
pub trait CastPrimitive: CastIntoPrimitive + CastFromPrimitive
);
