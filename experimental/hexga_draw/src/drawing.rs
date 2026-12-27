//! What a drawer gives to draw something: a [`Drawing`], changed by its methods, and drawn when it is dropped.
use super::*;

/// Something that will be drawn when it is dropped, given by a [`Drawer`]: `Draw.circle()`, `Draw.quad()`, `Draw.line()`...
///
/// It starts with the current state of the drawer (its color, its thickness, its font...) and with default values (a circle of
/// radius `1` on the origin...): each method changes one of them, for this drawing only.
///
/// ```ignore
/// // Drawn at the end of the instruction.
/// Draw.circle().center(vec2(0.3, 0.65)).radius(0.15).color(Color::BLUE);
/// // Half of the current color, and twice the current thickness.
/// Draw.line().from(a).to(b).map_color(|color| color * 0.5).map_thickness(|thickness| thickness * 2.);
/// // Any other drawable.
/// Draw.shape(&house).opacity(0.5);
/// ```
///
/// Each thing that can be changed has up to 3 methods, for the thickness:
///
/// - [`Self::thickness`] sets it;
/// - [`Self::map_thickness`] changes it from its value;
/// - [`Self::get_thickness`] reads it.
///
/// It is the same for the geometry of a shape: `radius`, `map_radius` and `get_radius` for a circle... The whole shape is read
/// with [`Self::get_shape`], and changed with [`Self::map_shape`].
///
/// It borrows the drawer until it is dropped. To keep one of [`Draw`](Drawer) in a variable, the drawer needs one too:
///
/// ```ignore
/// let mut draw = Draw;
/// let marker = draw.circle().center(pos).radius(0.1);
/// if hidden {
///     marker.cancel();
/// }
/// ```
///
/// - `S` is what is drawn: a [`DrawCircle`], a [`DrawPolygon`]...
/// - `T` is the state it is drawn with (see [`DrawState`]): what [`Self::with`] was given. The previous state is restored after.
pub struct Drawing<'a, D, S, T = ()>
where
    D: Drawer,
    S: Drawable<D>,
    T: DrawState<D>,
{
    /// `None` once it is drawn, cancelled, or changed to another type.
    parts: Option<DrawingParts<'a, D, S, T>>,
}
struct DrawingParts<'a, D, S, T> {
    drawer: &'a mut D,
    shape: S,
    state: T,
}

impl<'a, D: Drawer, S: Drawable<D>> Drawing<'a, D, S> {
    /// `shape`, with the current state of `drawer`. See [`DrawExt::shape`].
    #[inline]
    pub fn new(drawer: &'a mut D, shape: S) -> Self {
        Self { parts: Some(DrawingParts { drawer, shape, state: () }) }
    }
}

impl<'a, D: Drawer, S: Drawable<D>, T: DrawState<D>> Drawing<'a, D, S, T> {
    /// Always there: it is only taken by the methods that take `self`.
    #[inline]
    fn into_parts(mut self) -> DrawingParts<'a, D, S, T> {
        self.parts.take().expect("a drawing has its parts until it is dropped")
    }

    /// Doesn't draw it.
    #[inline]
    pub fn cancel(mut self) {
        self.parts = None;
    }

    /// What will be drawn.
    #[inline]
    pub fn get_shape(&self) -> &S {
        &self.parts.as_ref().expect("a drawing has its parts until it is dropped").shape
    }

    /// Draws another shape made from this one, with the same state: to add a method to the drawings of a type of shape.
    ///
    /// ```ignore
    /// Draw.circle().radius(0.1).map_shape(|circle| DrawOutline::new(circle.ellipse));
    /// ```
    #[inline]
    pub fn map_shape<S2: Drawable<D>>(self, f: impl FnOnce(S) -> S2) -> Drawing<'a, D, S2, T> {
        let DrawingParts { drawer, shape, state } = self.into_parts();
        Drawing { parts: Some(DrawingParts { drawer, shape: f(shape), state }) }
    }

    /// Drawn with `state` (a color, a thickness, a matrix, a shader, a tuple of them... see [`DrawState`]), then the previous state
    /// is restored.
    #[inline]
    pub fn with<T2: DrawState<D>>(self, state: T2) -> Drawing<'a, D, S, (T, T2)> {
        let DrawingParts { drawer, shape, state: before } = self.into_parts();
        Drawing { parts: Some(DrawingParts { drawer, shape, state: (before, state) }) }
    }

    /// What `f` reads from the drawer, with the state of this drawing.
    fn read<O>(&mut self, f: impl FnOnce(&D) -> O) -> O {
        let DrawingParts { drawer, state, .. } = self.parts.as_mut().expect("a drawing has its parts until it is dropped");
        drawer.batch(|drawer| {
            let old = state.mix_in(drawer);
            let value = f(drawer);
            T::restore_in(old, drawer);
            value
        })
    }

    /// In `color` (of any type), instead of the current one.
    #[inline]
    pub fn color<C>(self, color: C) -> Drawing<'a, D, S, (T, Color)>
    where
        C: IColor,
        float: CastRangeFrom<C::Component>,
    {
        self.with(color.to_rgba_of::<float>())
    }
    /// In the color `f` makes from its color: the current one of the drawer, or the one of [`Self::color`].
    #[inline]
    pub fn map_color(mut self, f: impl FnOnce(Color) -> Color) -> Drawing<'a, D, S, (T, Color)> {
        let color = self.get_color();
        self.with(f(color))
    }
    /// Its color: the current one of the drawer, or the one of [`Self::color`]. Without its [`ColorMix`], see [`Self::get_color_mix`].
    ///
    /// `&mut`, like the other ones that read the state: the drawer has the state of this drawing for the time of the call.
    #[inline]
    pub fn get_color(&mut self) -> Color {
        self.read(|drawer| drawer.color())
    }
    /// What is done to its color: the current [`ColorMix`] of the drawer, with the adjustments of this drawing ([`Self::opacity`]...).
    #[inline]
    pub fn get_color_mix(&mut self) -> ColorMix {
        self.read(|drawer| drawer.color_mix())
    }
    /// Its lines `thickness` wide, instead of the current thickness.
    #[inline]
    pub fn thickness(self, thickness: float) -> Drawing<'a, D, S, (T, LineThickness)> {
        self.with(LineThickness(thickness))
    }
    /// Its lines as wide as `f` makes from its thickness: the current one of the drawer, or the one of [`Self::thickness`].
    #[inline]
    pub fn map_thickness(mut self, f: impl FnOnce(float) -> float) -> Drawing<'a, D, S, (T, LineThickness)> {
        let thickness = self.get_thickness();
        self.with(LineThickness(f(thickness)))
    }
    /// How wide its lines are: the current thickness of the drawer, or the one of [`Self::thickness`].
    #[inline]
    pub fn get_thickness(&mut self) -> float {
        self.read(|drawer| drawer.thickness())
    }
}

/// A method for each adjustment of a [`ColorMix`].
macro_rules! color_mix_methods {
    ($($(#[$meta:meta])* $name:ident: $ty:ty;)*) => {
        /// The adjustments of its color, added to the current [`ColorMix`].
        impl<'a, D: Drawer, S: Drawable<D>, T: DrawState<D>> Drawing<'a, D, S, T> {
            $(
                $(#[$meta])*
                #[inline]
                pub fn $name(self, $name: $ty) -> Drawing<'a, D, S, (T, ColorMix)> {
                    self.with(ColorMix::$name($name))
                }
            )*
        }
    };
}
color_mix_methods! {
    /// Faded: from `0` (invisible) to `1` (unchanged).
    opacity: float;
    /// Its color multiplied by `tint`, see [`ColorMix::tint`].
    tint: Color;
    /// The hue of its color shifted, see [`ColorMix::hue`].
    hue: Angle;
    /// From `0` (gray) to `1` (unchanged), and more: more vivid, see [`ColorMix::saturation`].
    saturation: float;
    /// From `0` (middle gray) to `1` (unchanged), and more: stronger, see [`ColorMix::contrast`].
    contrast: float;
    /// From `-1` (black) to `0` (unchanged) to `1` (white), see [`ColorMix::brightness`].
    brightness: float;
    /// More white, from `0` (unchanged) to `1` (white), see [`ColorMix::white`].
    white: float;
    /// More black, from `0` (unchanged) to `1` (black), see [`ColorMix::black`].
    black: float;
}

/// Draws it.
impl<D: Drawer, S: Drawable<D>, T: DrawState<D>> Drop for Drawing<'_, D, S, T> {
    #[inline]
    fn drop(&mut self) {
        let Some(DrawingParts { drawer, shape, state }) = self.parts.take() else {
            return;
        };
        // Drawing could panic again, and abort.
        if std::thread::panicking() {
            return;
        }
        drawer.batch(|drawer| {
            let old = state.mix_in(drawer);
            shape.draw_in(drawer);
            T::restore_in(old, drawer);
        });
    }
}

/// The textures of a shape.
impl<'a, D: Drawer, S, T: DrawState<D>> Drawing<'a, D, S, T>
where
    S: Drawable<D> + DrawShape,
{
    /// With a texture stretched on it, multiplied by its color: see [`DrawShape::with_texture`].
    #[inline]
    pub fn texture(self, texture: impl IntoDrawTexture<Texture = D::Texture>) -> Drawing<'a, D, Textured<S, D::Texture>, T> {
        self.map_shape(|shape| shape.with_texture(texture))
    }
    /// With several textures, for a shader: the default one only uses the first.
    #[inline]
    pub fn textures(self, textures: DrawTextures<D::Texture>) -> Drawing<'a, D, Textured<S, D::Texture>, T> {
        self.map_shape(|shape| shape.with_textures(textures))
    }
}
impl<'a, D: Drawer, S: DrawShape, T: DrawState<D>> Drawing<'a, D, Textured<S, D::Texture>, T> {
    /// Sets one texture. Panics if `index` isn't less than [`MAX_TEXTURES`].
    #[inline]
    pub fn texture_at(self, index: usize, texture: impl IntoDrawTexture<Texture = D::Texture>) -> Self {
        self.map_shape(|shape| shape.with_texture_at(index, texture))
    }
}

/// Draws any [`Drawable`] with any [`Drawer`], as a [`Drawing`]: `Draw.shape(&house).opacity(0.5)`.
pub trait DrawExt: Drawer + Sized {
    /// `shape` (any [`Drawable`]: a value, a reference, a tuple...), drawn when what it gives is dropped.
    #[inline]
    fn shape<S: Drawable<Self>>(&mut self, shape: S) -> Drawing<'_, Self, S> {
        Drawing::new(self, shape)
    }
}
impl<D: Drawer> DrawExt for D {}

/// The methods of a [`Drawing`] to set, to change and to read each property of its shape.
///
/// `radius(R), map_radius, get_radius: R = |shape| shape.ellipse.radius;`: the setter with the type it takes (converted with
/// `into`), the two other methods, the type of the property, and where it is in the shape (a reference).
macro_rules! drawing_properties {
    ($(impl[$($generic:tt)*] $shape:ident<$($arg:ty),*> {
        $($(#[$meta:meta])* $set:ident($from:ty), $map:ident, $get:ident: $ty:ty = |$it:ident| $place:expr;)*
    })*) => {
        $(
            impl<'a, D: Drawer, St: DrawState<D>, $($generic)*> Drawing<'a, D, $shape<$($arg),*>, St>
            where
                $shape<$($arg),*>: Drawable<D>,
            {
                $(
                    $(#[$meta])*
                    #[inline]
                    pub fn $set(self, $set: $from) -> Self {
                        self.map_shape(|mut shape| {
                            let $it = &mut shape;
                            $place = $set.into();
                            shape
                        })
                    }
                    #[doc = concat!("Changes [`Self::", stringify!($set), "`] from its value.")]
                    #[inline]
                    pub fn $map(self, f: impl FnOnce($ty) -> $ty) -> Self {
                        let value = f(self.$get());
                        self.$set(value)
                    }
                    #[doc = concat!("See [`Self::", stringify!($set), "`].")]
                    #[inline]
                    pub fn $get(&self) -> $ty {
                        let $it = self.get_shape();
                        $place
                    }
                )*
            }
        )*
    };
}
pub(crate) use drawing_properties;
