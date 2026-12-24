//! [`UiDrawTheme`]: the theme of [`Draw`], whose slices ([`UiSlices`]) draw a [`UiThemeImage`]: a texture or frosted glass.
use super::*;

/// The theme of [`Draw`] ([`UiDrawer::Theme`]): [`UiDefaultTheme`], its slices drawn with a [`UiThemeImage`].
///
/// ```ignore
/// let frame = Texture::load("frame").unwrap();
/// let frame = UiSlice::new(NineSlice::uniform(UiThemeImage::from(frame), 1. / 3.), m(0.012));
/// Draw.ui_set_theme(UiDrawTheme::new().with_slices(UiSlices::new().with_panel(frame)));
/// ```
pub type UiDrawTheme = UiDefaultTheme<UiThemeImage>;

/// What a slice of the theme of [`Draw`] draws ([`UiSlice`]): a part of a texture, or frosted glass. Tinted by the slice.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum UiThemeImage {
    /// A part of a texture, read with its own sampler: [`Sampler::NEAREST`] keeps the pixel art crisp.
    Texture(TextureRegion<TextureSampled>),
    /// The part of a scene behind the element, blurred and distorted.
    Glass(UiGlass),
}
impl From<TextureRegion<TextureSampled>> for UiThemeImage {
    fn from(region: TextureRegion<TextureSampled>) -> Self {
        Self::Texture(region)
    }
}
/// The whole texture, read with the default sampler.
impl From<Texture> for UiThemeImage {
    fn from(texture: Texture) -> Self {
        Self::Texture(TextureRegion::whole(TextureSampled::from(texture)))
    }
}
impl From<UiGlass> for UiThemeImage {
    fn from(glass: UiGlass) -> Self {
        Self::Glass(glass)
    }
}
impl DrawableInRect<Draw> for UiThemeImage {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut Draw) {
        match self {
            Self::Texture(region) => region.draw_in_rect_in(rect, drawer),
            Self::Glass(glass) => glass.draw_in_rect_in(rect, drawer),
        }
    }
    fn draw_part_in_rect_in(&self, part: Rect2, rect: Rect2, drawer: &mut Draw) {
        match self {
            Self::Texture(region) => region.draw_part_in_rect_in(part, rect, drawer),
            Self::Glass(glass) => glass.draw_part_in_rect_in(part, rect, drawer),
        }
    }
}

/// Frosted glass ([`FrostedGlass`]): the part of [`Self::scene`] behind the element, blurred and distorted, tinted by the
/// current color (the tint of the slice: its alpha is how much the tint covers the scene), with a thin outline.
///
/// The scene is drawn on the whole viewport: draw it on a [`RenderTarget`] first, then on the screen, under the ui.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiGlass {
    pub scene: Texture,
    /// The radius of the blur, in pixels of the scene.
    pub blur: float,
    /// How far each grain reads aside, in pixels of the scene.
    pub distortion: float,
    /// The size of a grain, in pixels of the screen.
    pub grain: float,
    /// One pixel thick, inside. Transparent: none.
    pub outline: Color,
}
impl UiGlass {
    /// A blur of `blur` pixels, a bit distorted, with a light outline.
    pub fn new(scene: Texture, blur: float) -> Self {
        Self { scene, blur, distortion: 2.5, grain: 2., outline: Color::rgba(1., 1., 1., 0.3) }
    }
    pub fn with_blur(self, blur: float) -> Self {
        Self { blur, ..self }
    }
    pub fn with_distortion(self, distortion: float) -> Self {
        Self { distortion, ..self }
    }
    pub fn with_grain(self, grain: float) -> Self {
        Self { grain, ..self }
    }
    pub fn with_outline(self, outline: Color) -> Self {
        Self { outline, ..self }
    }
}
impl DrawableInRect<Draw> for UiGlass {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut Draw) {
        // The part of the scene behind the element, in its uv: 0 at the top, like the pixels.
        let viewport = drawer.viewport().rect;
        let pixel = drawer.ui_rect_to_pixel(rect);
        if viewport.size.x <= 0. || viewport.size.y <= 0. || pixel.size.x == 0. || pixel.size.y == 0. {
            return;
        }
        let uv = Rect2::new((pixel.pos - viewport.pos) / viewport.size, pixel.size / viewport.size);
        let tint = drawer.mixed_color();
        let glass = FrostedGlass { blur: self.blur, distortion: self.distortion, size: self.grain, tint };
        // The tint is the one of the glass: the scene itself isn't darkened.
        drawer.push_color(Color::WHITE);
        rect.with_texture(DrawTexture::new(self.scene.clone_handle()).with_uv(uv)).with(glass).draw_in(drawer);
        drawer.pop_color();
        if self.outline.a > 0. {
            let thickness = (rect.size.x / pixel.size.x).abs();
            DrawOutline::new(rect).with_thickness(thickness).with_align(-1.).with_color(self.outline).draw_in(drawer);
        }
    }
}
