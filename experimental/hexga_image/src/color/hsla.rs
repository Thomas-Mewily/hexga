use super::*;

pub type Hsla = HslaFloat;
pub type HslaFloat = HslaOf<float>;
pub type HslaF32 = HslaOf<f32>;
pub type HslaF64 = HslaOf<f64>;

#[math_vec]
#[repr(C)]
pub struct HslaOf<T> {
    /// Hue. Color coefficient. Ex:  `0` = red, `0.25` = green, `0.5` = blue, `0.75` = magenta
    pub h: T,
    /// Saturation. Grayscale : `0`, `1`: pure color.
    pub s: T,
    /// Light. Black & White level. `0` = black, `0.5` = pure color, `1` = white
    pub l: T,
    /// Alpha
    pub a: T,
}

impl<T> HslaOf<T> {
    #[inline(always)]
    pub const fn new(hue: T, saturation: T, lightness: T, alpha: T) -> Self {
        Self {
            h: hue,
            s: saturation,
            l: lightness,
            a: alpha,
        }
    }
    #[inline]
    pub const fn new_hue(hue: T) -> Self
    where
        T: Float,
    {
        Self::hsl(hue, T::ONE, T::HALF)
    }
    #[inline]
    pub const fn gray(coef: T) -> Self
    where
        T: Float,
    {
        Self::hsl(T::ZERO, T::ZERO, coef)
    }

    /// H : Color coefficient. Ex:  `0` = red, `0.25` = green, `0.5` = blue, `0.75` = magenta
    ///
    /// S : Grayscale : `0`, `1`: pure color.
    ///
    /// L : Black & White level. `0` = black, `0.5` = pure color, `1` = white
    #[inline]
    pub const fn hsla(hue: T, saturation: T, lightness: T, alpha: T) -> Self {
        Self::new(hue, saturation, lightness, alpha)
    }

    /// Alpha is at max
    ///
    /// H : Color coefficient. Ex:  `0` = red, `0.25` = green, `0.5` = blue, `0.75` = magenta
    ///
    /// S : Grayscale : `0`, `1`: pure color.
    ///
    /// L : Black & White level. `0` = black, `0.5` = pure color, `1` = white
    #[inline]
    pub const fn hsl(hue: T, saturation: T, lightness: T) -> Self
    where
        T: Float,
    {
        Self::hsla(hue, saturation, lightness, T::ONE)
    }

    #[inline]
    pub const fn splat_hsla(hsla: T) -> Self
    where
        T: Copy,
    {
        Self::new(hsla, hsla, hsla, hsla)
    }
    /// Alpha is at max
    #[inline]
    pub const fn splat_hsl(hsl: T) -> Self
    where
        T: Copy + RangeDefault,
    {
        Self::splat_hsl_with_a(hsl, T::RANGE_MAX)
    }
    #[inline]
    pub const fn splat_hsl_with_a(hsl: T, a: T) -> Self
    where
        T: Copy,
    {
        Self::new(hsl, hsl, hsl, a)
    }

    #[inline]
    pub fn hsla_ref(&self) -> &[T; 4] {
        self.as_array()
    }
    #[inline]
    pub fn hsla_mut(&mut self) -> &mut [T; 4] {
        self.as_array_mut()
    }

    #[inline]
    pub fn hsl_ref(&self) -> &[T; 3] {
        // SAFETY: ColorHSLAOf<T> always has at least 3 fields, and they are laid out contiguously.
        unsafe { &*(self.as_array().as_ptr() as *const [T; 3]) }
    }
    #[inline]
    pub fn hsl_mut(&mut self) -> &mut [T; 3] {
        // SAFETY: ColorHSLAOf<T> always has at least 3 fields, and they are laid out contiguously.
        unsafe { &mut *(self.as_array_mut().as_mut_ptr() as *mut [T; 3]) }
    }

    /// Hue
    pub const H_INDEX: usize = 0;
    /// Hue
    #[inline]
    pub fn h(&self) -> T
    where
        T: Copy,
    {
        self.h
    }
    /// Hue
    #[inline]
    pub fn with_h(mut self, h: T) -> Self
    where
        T: Copy,
    {
        self.set_h(h);
        self
    }
    /// Hue
    #[inline]
    pub fn set_h(&mut self, h: T) -> &mut Self {
        self.h = h;
        self
    }
    /// Hue
    #[inline]
    pub fn replace_h(mut self, h: T) -> T {
        self.replace_or_panic(Self::H_INDEX, h)
    }

    /// Saturation
    pub const S_INDEX: usize = 1;
    /// Saturation
    #[inline]
    pub fn s(&self) -> T
    where
        T: Copy,
    {
        self.s
    }
    /// Saturation
    #[inline]
    pub fn with_s(mut self, s: T) -> Self
    where
        T: Copy,
    {
        self.set_s(s);
        self
    }
    /// Saturation
    #[inline]
    pub fn set_s(&mut self, s: T) -> &mut Self {
        self.s = s;
        self
    }
    /// Saturation
    #[inline]
    pub fn replace_s(mut self, s: T) -> T {
        self.replace_or_panic(Self::S_INDEX, s)
    }

    /// Light
    pub const L_INDEX: usize = 2;
    /// Light
    #[inline]
    pub fn l(&self) -> T
    where
        T: Copy,
    {
        self.l
    }
    /// Light
    #[inline]
    pub fn with_l(mut self, l: T) -> Self
    where
        T: Copy,
    {
        self.set_l(l);
        self
    }
    /// Light
    #[inline]
    pub fn set_l(&mut self, l: T) -> &mut Self {
        self.l = l;
        self
    }
    /// Light
    #[inline]
    pub fn replace_l(mut self, l: T) -> T {
        self.replace_or_panic(Self::L_INDEX, l)
    }

    /// Alpha
    pub const A_INDEX: usize = 3;
    /// Alpha
    #[inline]
    pub fn a(&self) -> T
    where
        T: Copy,
    {
        self.a
    }
    /// Alpha
    #[inline]
    pub fn with_a(mut self, a: T) -> Self
    where
        T: Copy,
    {
        self.set_a(a);
        self
    }
    /// Alpha
    #[inline]
    pub fn set_a(&mut self, a: T) -> &mut Self {
        self.a = a;
        self
    }
    /// Alpha
    #[inline]
    pub fn replace_a(mut self, a: T) -> T {
        self.replace_or_panic(Self::A_INDEX, a)
    }
}

impl<T> From<(T, T, T, T)> for HslaOf<T> {
    fn from(value: (T, T, T, T)) -> Self {
        HslaOf::hsla(value.0, value.1, value.2, value.3)
    }
}
impl<T> From<HslaOf<T>> for (T, T, T, T) {
    fn from(value: HslaOf<T>) -> Self {
        (value.h, value.s, value.l, value.a)
    }
}

impl<T> From<(T, T, T)> for HslaOf<T>
where
    T: Float,
{
    fn from(value: (T, T, T)) -> Self {
        HslaOf::hsl(value.0, value.1, value.2)
    }
}
impl<T> From<HslaOf<T>> for (T, T, T) {
    fn from(value: HslaOf<T>) -> Self {
        (value.h, value.s, value.l)
    }
}

impl<T> From<[T; 3]> for HslaOf<T>
where
    T: Float,
{
    fn from(value: [T; 3]) -> Self {
        let [r, g, b] = value;
        HslaOf::hsl(r, g, b)
    }
}
impl<T> From<HslaOf<T>> for [T; 3] {
    fn from(value: HslaOf<T>) -> Self {
        [value.h, value.s, value.l]
    }
}

impl<T> From<Vector4<T>> for HslaOf<T> {
    fn from(value: Vector4<T>) -> Self {
        let [h, s, l, a] = value.to_array();
        HslaOf::hsla(h, s, l, a)
    }
}
impl<T> From<HslaOf<T>> for Vector4<T> {
    fn from(value: HslaOf<T>) -> Self {
        let [x, y, z, w] = value.into();
        vector4(x, y, z, w)
    }
}

impl<T> From<Vector3<T>> for HslaOf<T>
where
    T: Float,
{
    fn from(value: Vector3<T>) -> Self {
        let [h, s, l] = value.to_array();
        HslaOf::hsl(h, s, l)
    }
}
impl<T> From<HslaOf<T>> for Vector3<T> {
    fn from(value: HslaOf<T>) -> Self {
        let [x, y, z, _] = value.into();
        vector3(x, y, z)
    }
}

impl<C: Float> Default for HslaOf<C> {
    fn default() -> Self {
        Self::hsla(zero(), zero(), one(), one())
    }
}

impl<T> HslaOf<T>
where
    T: Float,
{
    /// The hue wraps around: `1.25` and `-0.75` are the same as `0.25`.
    #[inline]
    pub fn to_rgba_of<R>(self) -> Rgba<R>
    where
        R: Primitive,
        R: CastRangeFrom<T>,
    {
        // Thank to MacroQuad, the following code was copied and edited from the MacroQuad crate

        let (r, g, b) = if self.s == T::ZERO {
            (self.l, self.l, self.l)
        } else {
            #[inline]
            fn hue_to_rgb<T>(p: T, q: T, mut t: T) -> T
            where
                T: Float,
            {
                if t < T::ZERO {
                    t += T::ONE
                }
                if t > T::ONE {
                    t -= T::ONE
                }
                if t < T::ONE / T::SIX {
                    return p + (q - p) * T::SIX * t;
                }
                if t < T::ONE / T::TWO {
                    return q;
                }
                if t < T::TWO / T::THREE {
                    return p + (q - p) * (T::TWO / T::THREE - t) * T::SIX;
                }
                p
            }

            // `hue_to_rgb` only handles one turn too many.
            let hue = self.h - self.h.floor();
            let q = if self.l < T::HALF {
                self.l * (T::ONE + self.s)
            } else {
                self.l + self.s - self.l * self.s
            };
            let p = T::TWO * self.l - q;
            (
                hue_to_rgb(p, q, hue + T::ONE / T::THREE),
                hue_to_rgb(p, q, hue),
                hue_to_rgb(p, q, hue - T::ONE / T::THREE),
            )
        };
        Rgba::from_array([r, g, b, self.a].cast_range_into())
    }

    #[inline]
    pub fn to_hsla_of<R>(self) -> HslaOf<R>
    where
        R: Float + CastRangeFrom<T>,
    {
        self.cast_range_into()
    }
}

impl<T> IColor for HslaOf<T>
where
    T: Float,
{
    type Component = T;

    const TRANSPARENT: Self = Self::hsla(T::ZERO, T::ZERO, T::ZERO, T::ZERO);

    const BLACK: Self = Self::hsl(T::ZERO, T::ZERO, T::ZERO);
    const GRAY: Self = Self::hsl(T::ZERO, T::ZERO, T::HALF);
    const WHITE: Self = Self::hsl(T::ZERO, T::ZERO, T::ONE);

    const RED: Self = Self::hsl(T::ZERO, T::ONE, T::HALF);
    const GREEN: Self = Self::hsl(T::COLOR_120_DIV_360, T::ONE, T::HALF);
    const BLUE: Self = Self::hsl(T::COLOR_240_DIV_360, T::ONE, T::HALF);

    const CYAN: Self = Self::hsl(T::COLOR_180_DIV_360, T::ONE, T::HALF);
    const MAGENTA: Self = Self::hsl(T::COLOR_300_DIV_360, T::ONE, T::HALF);
    const YELLOW: Self = Self::hsl(T::COLOR_60_DIV_360, T::ONE, T::HALF);

    const SPRING: Self = Self::hsl(T::COLOR_150_DIV_360, T::ONE, T::HALF);
    const AZURE: Self = Self::hsl(T::COLOR_210_DIV_360, T::ONE, T::HALF);
    const VIOLET: Self = Self::hsl(T::COLOR_270_DIV_360, T::ONE, T::HALF);
    const ROSE: Self = Self::hsl(T::COLOR_330_DIV_360, T::ONE, T::HALF);
    const ORANGE: Self = Self::hsl(T::COLOR_30_DIV_360, T::ONE, T::HALF);
    const LIME: Self = Self::hsl(T::COLOR_90_DIV_360, T::ONE, T::HALF);
    const CANARY: Self = Self::hsl(T::COLOR_60_DIV_360, T::ONE, T::COLOR_270_DIV_360);
    const PINK: Self = Self::hsl(T::COLOR_300_DIV_360, T::ONE, T::COLOR_270_DIV_360);
    const GLACE: Self = Self::hsl(T::COLOR_180_DIV_360, T::ONE, T::COLOR_270_DIV_360);

    #[inline]
    fn to_rgba_of<R>(self) -> Rgba<R>
    where
        R: Primitive + CastRangeFrom<Self::Component>,
    {
        self.to_rgba_of()
    }

    #[inline]
    fn to_hsla_of<R>(self) -> HslaOf<R>
    where
        R: Float + CastRangeFrom<Self::Component>,
    {
        self.to_hsla_of()
    }

    #[inline]
    fn from_rgba_u8(rgba: RgbaU8) -> Self {
        rgba.to_hsla_of()
    }
    #[inline]
    fn from_rgba_u16(rgba: RgbaU16) -> Self {
        rgba.to_hsla_of()
    }
    #[inline]
    fn from_rgba_f32(rgba: Rgba<f32>) -> Self {
        rgba.to_hsla_of()
    }
    #[inline]
    fn from_rgba_f64(rgba: Rgba<f64>) -> Self {
        rgba.to_hsla_of()
    }
    #[inline]
    fn from_rgba_float(rgba: RgbaFloat) -> Self {
        rgba.to_hsla_of()
    }
}

/*
impl<T> ToColorComposite for ColorHslaOf<T> where T: Float
{
    type RgbaF32 = ColorRgbaOf<f32>;
    fn to_rgba_f32(&self) -> Self::RgbaF32 { self.to_rgba_of() }

    type RgbaF64 = ColorRgbaOf<f64>;
    fn to_rgba_f64(&self) -> Self::RgbaF64 { self.to_rgba_of() }

    type RgbaU8 = ColorRgbaU8;
    fn to_rgba_u8(&self) -> Self::RgbaU8 { self.to_rgba_of() }

    type RgbaU16 = ColorRgbaU16;
    fn to_rgba_u16(&self) -> Self::RgbaU16 { self.to_rgba_of() }

    type RgbaBool = ColorRgbaMask;
    fn to_rgba_bool(&self) -> Self::RgbaBool { self.to_rgba_of() }

    type HslaF32 = ColorHslaF32;
    fn to_hsla_f32(&self) -> Self::HslaF32 { self.to_hsla_of() }

    type HslaF64 = ColorHslaF64;
    fn to_hsla_f64(&self) -> Self::HslaF64 { self.to_hsla_of() }

    const COLOR_INSIDE : ColorKind = match std::mem::size_of::<T>()
    {
        4 => ColorKind::HslaF32,
        8 => ColorKind::HslaF64,
        _ => ColorKind::Unknow,
    };
}
*/

/// H : Color coefficient. Ex:  `0` = red, `0.25` = green, `0.5` = blue, `0.75` = magenta
///
/// S : Grayscale : `0`, `1`: pure color.
///
/// L : Black & White level. `0` = black, `0.5` = pure color, `1` = white
pub const fn hsla<T>(hue: T, saturation: T, lightness: T, alpha: T) -> HslaOf<T> {
    HslaOf::hsla(hue, saturation, lightness, alpha)
}

/// Alpha is at max
///
/// H : Color coefficient. Ex:  `0` = red, `0.25` = green, `0.5` = blue, `0.75` = magenta
///
/// S : Grayscale : `0`, `1`: pure color.
///
/// L : Black & White level. `0` = black, `0.5` = pure color, `1` = white
pub const fn hsl<T>(hue: T, saturation: T, lightness: T) -> HslaOf<T>
where
    T: Float,
{
    HslaOf::hsl(hue, saturation, lightness)
}
