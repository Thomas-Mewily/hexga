use std::any::Any;
use std::borrow::Cow;
use std::mem;
use std::slice;

use super::*;

/// Converts colors and color collections while borrowing the source.
pub trait ToColor<P>: Sized
where
    P: Primitive,
{
    type ToRgba<R>: ToColor<R>
    where
        R: Primitive;
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<P>;

    type ToHsla<R>: ToColor<R>
    where
        R: Float;
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<P>;

    fn to_hsla(&self) -> Self::ToHsla<float>
    where
        float: CastRangeFrom<P>,
    {
        self.to_hsla_of()
    }
    fn to_hsla_f32(&self) -> Self::ToHsla<f32>
    where
        f32: CastRangeFrom<P>,
    {
        self.to_hsla_of()
    }
    fn to_hsla_f64(&self) -> Self::ToHsla<f64>
    where
        f64: CastRangeFrom<P>,
    {
        self.to_hsla_of()
    }

    fn to_rgba(&self) -> Self::ToRgba<float>
    where
        float: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_rgba_f32(&self) -> Self::ToRgba<f32>
    where
        f32: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_rgba_f64(&self) -> Self::ToRgba<f64>
    where
        f64: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_rgba_u8(&self) -> Self::ToRgba<u8>
    where
        u8: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_rgba_u16(&self) -> Self::ToRgba<u16>
    where
        u16: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }

    fn to_color(&self) -> Self::ToRgba<float>
    where
        float: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_color_float(&self) -> Self::ToRgba<float>
    where
        float: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_color_f32(&self) -> Self::ToRgba<f32>
    where
        f32: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_color_f64(&self) -> Self::ToRgba<f64>
    where
        f64: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_color_u8(&self) -> Self::ToRgba<u8>
    where
        u8: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
    fn to_color_u16(&self) -> Self::ToRgba<u16>
    where
        u16: CastRangeFrom<P>,
    {
        self.to_rgba_of()
    }
}

// Hack, waiting for specialization to impl ToColor for Rgba (impl Map) and Hsla (impl Map) and for every type T that also impl Map.
impl<P> ToColor<P> for Rgba<P>
where
    P: Primitive,
{
    type ToRgba<R>
        = Rgba<R>
    where
        R: Primitive;
    #[inline]
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<P>,
    {
        Rgba::to_rgba_of(*self)
    }

    type ToHsla<R>
        = HslaOf<R>
    where
        R: Float;
    #[inline]
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<P>,
    {
        Rgba::to_hsla_of(*self)
    }
}
impl<T> ToColor<T> for HslaOf<T>
where
    T: Float,
{
    type ToRgba<R>
        = Rgba<R>
    where
        R: Primitive;
    #[inline]
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<T>,
    {
        HslaOf::to_rgba_of(*self)
    }

    type ToHsla<R>
        = HslaOf<R>
    where
        R: Float;
    #[inline]
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<T>,
    {
        HslaOf::to_hsla_of(*self)
    }
}

impl<T, const N: usize, P> ToColor<P> for [T; N]
where
    P: Primitive,
    T: ToColor<P>,
{
    type ToRgba<R>
        = [T::ToRgba<R>; N]
    where
        R: Primitive;
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<P>,
    {
        core::array::from_fn(|index| self[index].to_rgba_of())
    }

    type ToHsla<R>
        = [T::ToHsla<R>; N]
    where
        R: Float;
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<P>,
    {
        core::array::from_fn(|index| self[index].to_hsla_of())
    }
}
impl<T, P, A: std::alloc::Allocator + Clone> ToColor<P> for Vec<T, A>
where
    P: Primitive,
    T: ToColor<P>,
{
    type ToRgba<R>
        = Vec<T::ToRgba<R>, A>
    where
        R: Primitive;
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<P>,
    {
        let mut converted = Vec::with_capacity_in(self.len(), self.allocator().clone());
        converted.extend(self.iter().map(ToColor::to_rgba_of));
        converted
    }

    type ToHsla<R>
        = Vec<T::ToHsla<R>, A>
    where
        R: Float;
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<P>,
    {
        let mut converted = Vec::with_capacity_in(self.len(), self.allocator().clone());
        converted.extend(self.iter().map(ToColor::to_hsla_of));
        converted
    }
}
impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ToColor<P> for GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, Rect<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    T: ToColor<P>,
    P: Primitive,
{
    type ToRgba<R>
        = GridOf<T::ToRgba<R>, Idx, N, B, E, F, S, A>
    where
        R: Primitive;
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<P>,
    {
        self.view().map_into(ToColor::to_rgba_of)
    }

    type ToHsla<R>
        = GridOf<T::ToHsla<R>, Idx, N, B, E, F, S, A>
    where
        R: Float;
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<P>,
    {
        self.view().map_into(ToColor::to_hsla_of)
    }
}
impl<P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ToColor<P> for &GridOf<T, Idx, N, B, E, F, S, A>
where
    E: EditPolicy<Vector<Idx, N>, Rect<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    T: ToColor<P> + Copy,
    P: Primitive,
{
    type ToRgba<R>
        = GridOf<T::ToRgba<R>, Idx, N, B, E, F, S, A>
    where
        R: Primitive;
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<P>,
    {
        ToColor::to_rgba_of(*self)
    }

    type ToHsla<R>
        = GridOf<T::ToHsla<R>, Idx, N, B, E, F, S, A>
    where
        R: Float;
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<P>,
    {
        ToColor::to_hsla_of(*self)
    }
}
impl<'a, P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ToColor<P> for GridView<'a, GridOf<T, Idx, N, B, E, F, S, A>, T, Idx, N>
where
    E: EditPolicy<Vector<Idx, N>, Rect<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    T: ToColor<P>,
    P: Primitive,
{
    type ToRgba<R>
        = GridOf<T::ToRgba<R>, Idx, N, B, E, F, S, A>
    where
        R: Primitive;
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<P>,
    {
        MapInto::map_into(*self, ToColor::to_rgba_of)
    }

    type ToHsla<R>
        = GridOf<T::ToHsla<R>, Idx, N, B, E, F, S, A>
    where
        R: Float;
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<P>,
    {
        MapInto::map_into(*self, ToColor::to_hsla_of)
    }
}
impl<'a, P, T, Idx, const N: usize, B, F, S, A: Allocator + Clone, E> ToColor<P> for GridViewMut<'a, GridOf<T, Idx, N, B, E, F, S, A>, T, Idx, N>
where
    E: EditPolicy<Vector<Idx, N>, Rect<Idx, N>> + Default,
    Idx: Integer,
    B: GridBijection<Idx, N>,
    T: ToColor<P>,
    P: Primitive,
{
    type ToRgba<R>
        = GridOf<T::ToRgba<R>, Idx, N, B, E, F, S, A>
    where
        R: Primitive;
    fn to_rgba_of<R>(&self) -> Self::ToRgba<R>
    where
        R: Primitive + CastRangeFrom<P>,
    {
        MapInto::map_into(self, ToColor::to_rgba_of)
    }

    type ToHsla<R>
        = GridOf<T::ToHsla<R>, Idx, N, B, E, F, S, A>
    where
        R: Float;
    fn to_hsla_of<R>(&self) -> Self::ToHsla<R>
    where
        R: Float + CastRangeFrom<P>,
    {
        MapInto::map_into(self, ToColor::to_hsla_of)
    }
}

/*
impl<C,T> ToColor<T> for C where C:Map, C::Item: ToColor<T>, T: Primitive
{
    type ToRgba<R> = C::WithType<<C::Item as ToColor<T>>::ToRgba<R>> where R: Primitive;
    fn to_rgba_of<R>(self) -> Self::ToRgba<R> where R: Primitive + CastRangeFrom<T>
    {
        /*
        if let Some(rgba) = (&self as &dyn Any).downcast_ref::<&RgbaOf<T>>()
        {
            let rgba = **rgba;
            let casted : RgbaOf::<R> = rgba.cast_range_into();
            return unsafe { std::mem::transmute(casted) };// as Self::ToRgba<R>;
        }
        */
        self.map(ToColor::to_rgba_of)
    }

    type ToHsla<R> = C::WithType<<C::Item as ToColor<T>>::ToHsla<R>> where R: Float;
    fn to_hsla_of<R>(self) -> Self::ToHsla<R> where R: Float + CastRangeFrom<T> {
        self.map(ToColor::to_hsla_of)
    }
}
*/

/*
impl<T> ToColor<T> for RgbaOf<T> where T: Primitive
{
    type ToRgba<R> = RgbaOf<R> where R: Primitive ;

    #[inline]
    fn to_rgba_of<R>(self) -> Self::ToRgba<R> where R: Primitive + CastRangeFrom<T> { self.cast_range_into() }

    type ToHsla<R> = HslaOf<R> where R: Float;
    #[inline]
    fn to_hsla_of<R>(self) -> Self::ToHsla<R> where R: Float + CastRangeFrom<T> {
        // Thank to MacroQuad, the following code was copied and edited the code from the MacroQuad crate
        let [r, g, b, a] = self.to_array4().map(|v| R::cast_range_from(v));
        let f = [r, g, b];

        let max = *f.max_element();
        let min = *f.min_element();

        // Luminosity is the average of the max and min rgb color intensities.
        let l= (max + min) / R::TWO;

        // Saturation
        let delta = max - min;
        if delta.is_zero() { return HslaOf::new(R::ZERO, R::ZERO, l, a); }

        // it's not gray
        let s = if l < R::HALF
        {
            delta / (max + min)
        } else {
            delta / (R::TWO - max - min)
        };

        // Hue
        let r2 = (((max - r) / R::SIX) + (delta / R::TWO)) / delta;
        let g2 = (((max - g) / R::SIX) + (delta / R::TWO)) / delta;
        let b2 = (((max - b) / R::SIX) + (delta / R::TWO)) / delta;

        let mut h = match max {
            x if x == r => b2 - g2,
            x if x == g => (R::ONE / R::THREE) + r2 - b2,
            _ => (R::TWO / R::THREE) + g2 - r2,
        };

        // Fix wraparounds
        if h < R::ZERO { h += R::ONE; } else if h > R::ONE { h -= R::ONE; }

        HslaOf::new(h, s, l, a)
    }
}

impl<T> ToColor<T> for HslaOf<T> where T: Float
{
    type ToRgba<R> = RgbaOf<R> where R: Primitive ;
    #[inline]
    fn to_rgba_of<R>(self) -> Self::ToRgba<R> where R: Primitive + CastRangeFrom<T> {
        // Thank to MacroQuad, the following code was copied and edited from the MacroQuad crate
        let r;
        let g;
        let b;

        if self.s == T::ZERO {  r = self.l; g = self.l; b = self.l; }
        else
        {
            #[inline]
            fn hue_to_rgb<T>(p: T, q: T, mut t: T) -> T where T: Float {
                if t < T::ZERO { t += T::ONE }
                if t > T::ONE { t -= T::ONE }
                if t < T::ONE / T::SIX { return p + (q - p) * T::SIX * t; }
                if t < T::ONE / T::TWO { return q; }
                if t < T::TWO / T::THREE { return p + (q - p) * (T::TWO / T::THREE - t) * T::SIX; }
                p
            }

            let q = if self.l < T::HALF {
                self.l * (T::ONE + self.s)
            } else {
                self.l + self.s - self.l * self.s
            };
            let p = T::TWO * self.l - q;
            r = hue_to_rgb(p, q, self.h + T::ONE / T::THREE);
            g = hue_to_rgb(p, q, self.h);
            b = hue_to_rgb(p, q, self.h - T::ONE / T::THREE);
        }
        RgbaOf::from_array([r, g, b, self.a].cast_range_into())
    }

    type ToHsla<R> = HslaOf<R> where R: Float;
    #[inline]
    fn to_hsla_of<R>(self) -> Self::ToHsla<R> where R: Float + CastRangeFrom<T> { self.cast_range_into() }
}
*/

/// Constant color name are based on <https://colornames.org/>
///
/// (+-1 u8 unit per channel, otherwise `#FF7F00` should be named `Orange Juice` and not `Orange`, because `Orange` is `#FF7F00`)
pub trait IColor: Sized + ToColor<Self::Component> //+ ToColor<Self::Component> //+ ToRgbaComposite<Output<Self::Component> = RgbaOf::<Self::Component>>
{
    type Component: Primitive;
    const TRANSPARENT: Self;

    /// `#000000`
    ///
    /// ⬛ : ⬛⬛⬛
    const BLACK: Self;
    /// `#777777`
    ///
    /// If you preferer the name `Grey`, just do :
    ///
    /// ```
    /// use hexga_image::prelude::*;
    /// use hexga_math::prelude::*;
    ///
    /// pub trait IPreferGrey
    /// {
    ///    const GREY : Self;
    /// }
    /// impl<C> IPreferGrey for C where C: IColor
    /// {
    ///    const GREY : Self = Self::GRAY;
    /// }
    /// ```
    const GRAY: Self;
    /// `#FFFFFF`
    ///
    /// ⬜ : 🟥🟩🟦
    const WHITE: Self;

    /// `#FF0000`
    ///
    /// 🟥 : 🟥⬛⬛
    const RED: Self;
    /// `#00FF00`
    ///
    /// 🟩 : ⬛🟩⬛
    const GREEN: Self;
    /// `#0000FF`
    ///
    /// 🟦 : ⬛⬛🟦
    const BLUE: Self;

    /// `#00FFFF`
    ///
    /// _ : ⬛🟩🟦
    const CYAN: Self;

    /// `#FF00FF`
    ///
    /// _ : 🟥⬛🟦
    const MAGENTA: Self;

    /// `#FFFF00`
    ///
    /// 🟨 : 🟥🟩⬛
    const YELLOW: Self;

    /// `#00FF7F`
    const SPRING: Self;
    /// `#007FFF`
    const AZURE: Self;
    /// `#7F00FF`
    const VIOLET: Self;
    /// `#FF007F`
    const ROSE: Self;
    /// `#FF7F00`
    const ORANGE: Self;
    /// `#7FFF00`
    const LIME: Self;
    /// `#FFFF7F`
    const CANARY: Self; // hard to find an official name for this one with the website
    /// `#FF7FFF`
    const PINK: Self; // hard to find an official name for this one with the website
    /// `#7FFFFF`
    const GLACE: Self; // hard to find an official name for this one with the website

    /*
    fn rgb_from_hex(rgb: u32) -> RgbaOf<Self::Component> where Self::Component: CastRangeFrom<u8>
    {
        let [r,g,b,_] = rgb.to_be_bytes();
        Self::rgb_from_u8(r,g,b)
    }
    fn rgba_from_hex(rgba: u32) -> RgbaOf<Self::Component> where Self::Component: CastRangeFrom<u8>
    {
        let [r,g,b,a] = rgba.to_be_bytes();
        Self::rgba_from_u8(r,g,b,a)
    }
    fn rgba_from_array(rgba : [u8;4]) -> RgbaOf<Self::Component> where Self::Component: CastRangeFrom<u8>
    {
        let [r,g,b,a] = rgba;
        Self::rgba_from_u8(r,g,b,a)
    }
    fn rgb_from_array(rgba : [u8;3]) -> RgbaOf<Self::Component> where Self::Component: CastRangeFrom<u8>
    {
        let [r,g,b] = rgba;
        Self::rgb_from_u8(r,g,b)
    }

    fn rgba_from_u8(r : u8, g : u8, b : u8, a : u8) -> RgbaOf<Self::Component> where Self::Component: CastRangeFrom<u8>
    {
        RgbaU8::rgba(r, g, b, a).to_rgba_of()
    }
    fn rgb_from_u8(r : u8, g : u8, b : u8) -> RgbaOf<Self::Component> where Self::Component: CastRangeFrom<u8>
    {
        RgbaU8::rgb(r, g, b).to_rgba_of()
    }
    */

    fn to_rgba_of<R>(self) -> Rgba<R>
    where
        R: Primitive + CastRangeFrom<Self::Component>;
    fn to_hsla_of<R>(self) -> HslaOf<R>
    where
        R: Float + CastRangeFrom<Self::Component>;

    fn from_rgba_u8(rgba: RgbaU8) -> Self;
    fn from_rgba_u16(rgba: RgbaU16) -> Self;
    fn from_rgba_f32(rgba: Rgba<f32>) -> Self;
    fn from_rgba_f64(rgba: Rgba<f64>) -> Self;
    fn from_rgba_float(rgba: RgbaFloat) -> Self;

    /*
    /// Cast to color byte and format the color : `#RRGGBBAA`
    fn to_rgba_u8_hex_string(self) -> String
    {
        let rgba = self.to_color_u8();
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            rgba.r,
            rgba.g,
            rgba.b,
            rgba.a,
        )
    }
    */
}

impl<S, T, const N: usize> ArrayToColor<T, N> for S where S: Array<T, N> {}
/// The components of any array, as they are: nothing is converted, unlike [`ToColor`].
pub trait ArrayToColor<T, const N: usize>: Array<T, N> {
    /// The first four components are the red, the green, the blue and the alpha.
    ///
    /// Not named `to_rgba`: it would be called instead of [`ToColor::to_rgba`], and an [`HslaOf`] is an array too.
    fn array_to_rgba(self) -> Rgba<T>
    where
        T: Default,
    {
        Rgba::from_array(self.to_array_resized())
    }
    /// The first four components are the hue, the saturation, the lightness and the alpha.
    fn array_to_hsla(self) -> HslaOf<T>
    where
        T: Default,
    {
        HslaOf::from_array(self.to_array_resized())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hue_wraps_around() {
        for hue in [0., 0.125, 0.25, 0.5, 0.75, 0.875] {
            let expected = hsla::<float>(hue, 0.8, 0.55, 1.).to_rgba();
            for turns in [-3., -1., 1., 2., 10.] {
                let color = hsla::<float>(hue + turns, 0.8, 0.55, 1.).to_rgba();
                let delta = [color.r - expected.r, color.g - expected.g, color.b - expected.b];
                assert!(delta.iter().all(|delta| delta.abs() < 1e-4), "{hue} + {turns}: {color:?} != {expected:?}");
            }
        }
    }

    #[test]
    fn to_rgba_converts_the_color_and_array_to_rgba_does_not() {
        let near = |a: Rgba<float>, b: Rgba<float>| [a.r - b.r, a.g - b.g, a.b - b.b, a.a - b.a].iter().all(|delta| delta.abs() < 1e-5);
        let green = HslaOf::<float>::GREEN;
        assert!(near(green.to_rgba(), Rgba::GREEN));
        assert!(near(Rgba::<float>::BLUE.to_hsla().to_rgba(), Rgba::BLUE));
        assert_eq!(RgbaU8::RED.to_rgba(), Rgba::<float>::RED);
        assert_eq!(green.array_to_rgba(), Rgba::rgba(green.h, green.s, green.l, green.a));
    }
}
