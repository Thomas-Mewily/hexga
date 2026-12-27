//! What has a stack in this renderer (see [`StackState`]), and `rect.with(state)`.
use super::*;

impl StackState for BlendMode {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        *self
    }
}
impl StackState for Font {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        self.clone_handle()
    }
}
impl StackState for ShaderState {
    type Value = Self;
    #[inline]
    fn stack_value(&self) -> Self {
        self.clone()
    }
}
/// With all its parameters at zero.
impl StackState for Shader {
    type Value = ShaderState;
    #[inline]
    fn stack_value(&self) -> ShaderState {
        ShaderState::from(self.clone())
    }
}
/// Drawing a blend mode makes it the one of the next draws: it replaces the last one of the stack.
impl<D: DrawStack<BlendMode>> Drawable<D> for BlendMode {
    type Output = ();
    #[inline]
    fn draw_in(&self, drawer: &mut D) {
        self.replace_in(drawer);
    }
}

macro_rules! impl_effect_state {
    ($($effect:ident),*) => {
        $(
            /// No shader when it changes nothing (its default value).
            impl<T: Float + CastInto<GpuFloat>> StackState for $effect<T> {
                type Value = ShaderState;
                #[inline]
                fn stack_value(&self) -> ShaderState {
                    self.shader_state()
                }
            }
            /// Drawing an effect makes it the one of the next draws: it replaces the last shader of the stack.
            impl<D: DrawStack<ShaderState>, T: Float + CastInto<GpuFloat>> Drawable<D> for $effect<T> {
                type Output = ();
                #[inline]
                fn draw_in(&self, drawer: &mut D) {
                    self.replace_in(drawer);
                }
            }
        )*
    };
}
impl_effect_state!(
    ShaderEffect, ColorShift, Fisheye, Pixelate, Blur, Bloom, ChromaticAberration, ColorGrade, Dither, EdgeDetect, FilmGrain, FrostedGlass, Glow,
    GradientMap, Halftone, Hologram, Holographic, LightRays, Posterize, Shockwave, Toon, Vignette, Voronoi, Wireframe, Wobble
);

/// Any [`Drawable`] with a state: `rect.with(Color::RED)` is `DrawWith::new(Color::RED, rect)`. To store it, or to put it in a list: a
/// [`Drawing`] has the same methods, to draw it.
pub trait DrawWithExt: Drawable<ImmediateRenderBuilder> + Sized {
    /// Drawn with `state` (a color, a thickness, a shader... see [`DrawState`]), then the previous state is restored.
    #[inline(always)]
    fn with<T: DrawState<ImmediateRenderBuilder>>(self, state: T) -> DrawWith<T, Self> {
        DrawWith::new(state, self)
    }
    /// Drawn with `color` (of any type), then the previous color is restored: `Draw.shape((circle.with_color(Color::RED), rect))`.
    ///
    /// The same as [`Self::with`] for a color.
    #[inline(always)]
    fn with_color<C>(self, color: C) -> DrawWith<Color, Self>
    where
        C: IColor,
        float: CastRangeFrom<C::Component>,
    {
        self.with(color.to_rgba_of::<float>())
    }
    /// Its lines drawn with `thickness`, then the previous thickness is restored: `Draw.shape((segment.with_thickness(0.1), rect))`.
    ///
    /// The same as [`Self::with`] for a [`LineThickness`].
    #[inline(always)]
    fn with_thickness(self, thickness: float) -> DrawWith<LineThickness, Self> {
        self.with(LineThickness(thickness))
    }
    /// Faded: from `0` (invisible) to `1` (unchanged). Added to the current [`ColorMix`], like the next ones.
    ///
    /// With a color too, in any order: `rect.with_color(Color::RED).with_opacity(0.5)`.
    #[inline(always)]
    fn with_opacity(self, opacity: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::opacity(opacity))
    }
    /// Its color multiplied by `tint`, see [`ColorMix::tint`].
    #[inline(always)]
    fn with_tint(self, tint: Color) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::tint(tint))
    }
    /// The hue of its color shifted, see [`ColorMix::hue`].
    #[inline(always)]
    fn with_hue(self, hue: Angle) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::hue(hue))
    }
    /// From `0` (gray) to `1` (unchanged), and more: more vivid, see [`ColorMix::saturation`].
    #[inline(always)]
    fn with_saturation(self, saturation: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::saturation(saturation))
    }
    /// From `0` (middle gray) to `1` (unchanged), and more: stronger, see [`ColorMix::contrast`].
    #[inline(always)]
    fn with_contrast(self, contrast: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::contrast(contrast))
    }
    /// From `-1` (black) to `0` (unchanged) to `1` (white), see [`ColorMix::brightness`].
    #[inline(always)]
    fn with_brightness(self, brightness: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::brightness(brightness))
    }
    /// More white, from `0` (unchanged) to `1` (white), see [`ColorMix::white`].
    #[inline(always)]
    fn with_white(self, white: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::white(white))
    }
    /// More black, from `0` (unchanged) to `1` (black), see [`ColorMix::black`].
    #[inline(always)]
    fn with_black(self, black: float) -> DrawWith<ColorMix, Self> {
        self.with(ColorMix::black(black))
    }
}
impl<T: Drawable<ImmediateRenderBuilder>> DrawWithExt for T {}
