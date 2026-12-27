//! The texts of a [`Drawer`]: measured and drawn with its current font ([`DrawerState::Font`]) and its current color.
use super::*;
use std::ops::Deref;

/// How high a line of a text is when its size isn't given, in the unit of the current matrix.
pub const DEFAULT_TEXT_SIZE: float = 0.1;

/// Measures and draws a text with the current font and the current color: implemented by the rendering api (by every
/// `GraphicsDrawer` in `hexga_graphics`).
///
/// A line is `size` high, in the unit of the current matrix: its ascent plus its descent (the gap between two lines is added to
/// the next ones). The `y` of the world goes up: `\n` goes to the next line, below.
///
/// ```ignore
/// let size = drawer.text_size("Hello", 0.1);
/// // Centered on the origin.
/// drawer.draw_text("Hello", vec2(-size.x / 2., size.y / 2.), 0.1);
/// ```
pub trait DrawerText<F: Float = float> {
    /// The size of `text`, a line being `size` high: the width of its widest line, and the height of all its lines.
    fn text_size(&self, text: &str, size: F) -> Vector2<F>;
    /// Draws `text`, a line being `size` high, the top left corner of its first line at `pos`.
    fn draw_text(&mut self, text: &str, pos: Vector2<F>, size: F) -> &mut Self;
}


/// A text along a trajectory ([`ITrajectory`]): each char on it, turned with it. Around a circle, on a curve, in the lines of
/// a rectangle ([`DrawTextInRect`]). Drawn by any [`Drawer`] that draws texts ([`DrawerText`]): the engine, the ui...
///
/// Where it is: [`Self::align`] from [`Self::distance`]. `\n` goes on after the next jump of the trajectory (the next line of a
/// [`RectLines`]...), or to a line under it (on the other side of the normal) without one. A word that would go over a jump
/// goes on after it: the text wraps. On a closed lap ([`ITrajectory::is_lap_closed`], a circle...), the chars past its end go
/// on from its start; on an open one, the chars past its ends aren't drawn.
///
/// Drawn with the current color, and the current font (or its own, [`Self::with_font`]). Each char is drawn with its own
/// matrix (pushed then popped).
///
/// ```ignore
/// // Around a circle, centered on its top, outside it.
/// Draw.text_along("Hello world", Circle::new(Vec2::ZERO, 0.5)).size(0.1).align(vec2(0., 1.));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct DrawTextAlong<T, P, F = ()>
where
    T: Deref<Target = str>,
{
    pub text: T,
    pub trajectory: P,
    /// Where the text is along the trajectory (see [`Self::align`]), from its start.
    pub distance: float,
    /// The height of a line (see [`DrawerText`]), in the unit of the current matrix.
    pub size: float,
    /// Where the text is from [`Self::distance`]:
    ///
    /// - `x`: `1` it starts there (after it), `0` its line is centered on it, `-1` it ends there. For each line.
    /// - `y`: `0` its line is centered on the trajectory, `1` on it (its bottom on the trajectory, on the side of the normal),
    ///   `-1` under it (its top on the trajectory). The normal of a [`Circle`] or a [`Rect`] is outside.
    pub align: Vec2,
    /// How the chars turn with the trajectory: `1` along its tangent, `0` not turned (upright), between them a part of the angle.
    pub turn: float,
    /// The font of the drawer ([`DrawerState::Font`]) pushed while it is drawn. `None`: the current one.
    pub font: Option<F>,
}

impl<T, P, F> DrawTextAlong<T, P, F>
where
    T: Deref<Target = str>,
{
    /// Starting at the start of `trajectory`, its line centered on it, turned with it.
    pub fn new(text: T, trajectory: P, size: float) -> Self {
        Self { text, trajectory, distance: 0., size, align: vec2(1., 0.), turn: 1., font: None }
    }
    pub fn with_distance(self, distance: float) -> Self {
        Self { distance, ..self }
    }
    /// `x`: `1` starting at [`Self::distance`], `0` centered on it. `y`: `0` centered on the trajectory, `1` on it: see [`Self::align`].
    pub fn with_align(self, align: Vec2) -> Self {
        Self { align, ..self }
    }
    /// `1` turned with the trajectory, `0` upright: see [`Self::turn`].
    pub fn with_turn(self, turn: float) -> Self {
        Self { turn, ..self }
    }
    /// Drawn with `font` (the font of the drawer), not the current one.
    pub fn with_font<F2>(self, font: F2) -> DrawTextAlong<T, P, F2> {
        let Self { text, trajectory, distance, size, align, turn, font: _ } = self;
        DrawTextAlong { text, trajectory, distance, size, align, turn, font: Some(font) }
    }
}

impl<T, P, F> DrawTextAlong<T, P, F>
where
    T: Deref<Target = str>,
    P: ITrajectory<float, 2>,
{
    /// The first jump of the trajectory after `distance` (not at it), from its start.
    fn jump_after(&self, distance: float) -> Option<float> {
        let (lap_start, within) = self.trajectory.locate(distance);
        self.trajectory.next_jump(within).map(|jump| lap_start + jump).filter(|jump| *jump > distance)
    }

    /// Draws it with the current font of `drawer`.
    fn draw_chars<D: Drawer + DrawerText>(&self, drawer: &mut D) {
        let size = self.size;
        let line_height = drawer.text_size("A\nA", size).y - drawer.text_size("A", size).y;
        // Where the top of a line is across the trajectory.
        let top = size * (1. + self.align.y) / 2.;
        let end = self.trajectory.length();
        let lap = self.trajectory.lap_length();
        let closed = lap > 0. && self.trajectory.is_lap_closed();
        let mut bytes = [0; 4];

        let placed = |drawer: &D, line: &str| self.distance - drawer.text_size(line, size).x * (1. - self.align.x) / 2.;
        let (mut pen, mut below) = (None, 0);
        for line in self.text.split('\n') {
            let mut distance = match pen {
                None => placed(drawer, line),
                Some(pen) => match self.jump_after(pen) {
                    Some(jump) => jump,
                    None => {
                        below += 1;
                        placed(drawer, line)
                    }
                },
            };
            let mut previous: Option<char> = None;
            for (byte, c) in line.char_indices() {
                let advance = drawer.text_size(c.encode_utf8(&mut bytes), size).x;
                // A space over a jump: the text goes on after it, without the space.
                if c.is_whitespace() {
                    if let Some(jump) = self.jump_after(distance).filter(|jump| *jump < distance + advance) {
                        distance = jump;
                        previous = None;
                        continue;
                    }
                }
                // A word over a jump goes on after it, and a char over one (a word longer than a line).
                let word = match previous.is_none_or(char::is_whitespace) && !c.is_whitespace() {
                    true => {
                        let word = &line[byte..];
                        drawer.text_size(&word[..word.find(char::is_whitespace).unwrap_or(word.len())], size).x
                    }
                    false => advance,
                };
                if let Some(jump) = self.jump_after(distance).filter(|jump| *jump < distance + float::max(word, advance)) {
                    distance = jump;
                }
                let middle = distance + advance / 2.;
                previous = Some(c);
                distance += advance;
                if c.is_whitespace() || c.is_control() || (!closed && (middle < 0. || end.is_some_and(|end| middle > end))) {
                    continue;
                }
                // Around a closed lap: the same point.
                let middle = if closed { middle.rem_euclid(lap) } else { middle };
                let matrix = drawer.matrix() * DrawOn::at(&self.trajectory, (), middle).with_turn(self.turn).matrix_at(middle);
                drawer.push_matrix(matrix);
                drawer.draw_text(c.encode_utf8(&mut bytes), vec2(-advance / 2., top - below as float * line_height), size);
                drawer.pop_matrix();
            }
            pen = Some(distance);
        }
    }
}

impl<D, T, P> Drawable<D> for DrawTextAlong<T, P, D::Font>
where
    D: Drawer + DrawerText,
    D::Font: Clone,
    T: Deref<Target = str>,
    P: ITrajectory<float, 2>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        match &self.font {
            Some(font) => {
                Push::push(drawer, font.clone());
                self.draw_chars(drawer);
                Pop::<D::Font>::pop(drawer);
            }
            None => self.draw_chars(drawer),
        }
    }
}

/// A text in a rectangle: from left to right on its lines ([`RectLines`], one for each line of the text, from its top), going
/// to the next one when a word doesn't fit. What doesn't fit in it isn't drawn. Drawn by a [`DrawTextAlong`].
///
/// ```ignore
/// Draw.text_in_rect("A long text, on several lines.").rect(rect2(-0.5, -0.5, 1., 1.)).size(0.1);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct DrawTextInRect<T = &'static str, F = ()>
where
    T: Deref<Target = str>,
{
    pub text: T,
    pub rect: Rect2,
    /// The height of a line, see [`DrawerText`].
    pub size: float,
    /// The font of the drawer pushed while it is drawn. `None`: the current one.
    pub font: Option<F>,
}

impl<T, F> DrawTextInRect<T, F>
where
    T: Deref<Target = str>,
{
    pub fn new(text: T, rect: Rect2, size: float) -> Self {
        Self { text, rect, size, font: None }
    }
    /// Drawn with `font` (the font of the drawer), not the current one.
    pub fn with_font<F2>(self, font: F2) -> DrawTextInRect<T, F2> {
        let Self { text, rect, size, font: _ } = self;
        DrawTextInRect { text, rect, size, font: Some(font) }
    }
    /// The lines of the text, with the current font of `drawer`: one for each line, from the top of the rectangle.
    pub fn lines_in<D: DrawerText>(&self, drawer: &D) -> RectLines<float> {
        RectLines::new(self.rect, drawer.text_size("A\nA", self.size).y - drawer.text_size("A", self.size).y)
    }
}

impl<D, T> Drawable<D> for DrawTextInRect<T, D::Font>
where
    D: Drawer + DrawerText,
    D::Font: Clone,
    T: Deref<Target = str>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        if let Some(font) = &self.font {
            Push::push(drawer, font.clone());
        }
        DrawTextAlong::<_, _, D::Font>::new(&*self.text, self.lines_in(drawer), self.size).draw_chars(drawer);
        if self.font.is_some() {
            Pop::<D::Font>::pop(drawer);
        }
    }
}

/// A text, the top left corner of its first line at `pos`, a line being `size` high, in the current color and font
/// ([`DrawerText::draw_text`]). Upright whatever the world: in a mirrored one (`y` going down, like the pixels of the popups of a
/// ui), it is mirrored back around `pos`. It can be slanted like an italic ([`Self::slant`]).
///
/// ```ignore
/// drawer.text_upright("Hello").pos(vec2(0., 1.)).size(0.1).slant(0.2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawTextUpright<T = &'static str> {
    pub text: T,
    pub pos: Vec2,
    pub size: float,
    /// The chars lean `slant` times their height to the right, around the middle of the line: `0.2` for an italic, `0` upright.
    pub slant: float,
}
impl<T> DrawTextUpright<T> {
    pub const fn new(text: T, pos: Vec2, size: float) -> Self {
        Self { text, pos, size, slant: 0. }
    }
    pub fn with_slant(self, slant: float) -> Self {
        Self { slant, ..self }
    }
}
impl<D: Drawer + DrawerText, T: AsRef<str>> Drawable<D> for DrawTextUpright<T> {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let matrix = drawer.matrix();
        let mut local = Mat4::IDENTITY;
        if self.slant != 0. {
            // `x += slant * (y - middle)`, `y` going up on the screen.
            let up = if matrix[1][1] >= 0. { 1. } else { -1. };
            let middle = self.pos.y - up * self.size / 2.;
            local[1][0] = self.slant * up;
            local[3][0] = -self.slant * up * middle;
        }
        if matrix[0][0] * matrix[1][1] - matrix[1][0] * matrix[0][1] < 0. {
            let mut mirror = Mat4::IDENTITY;
            mirror[1][1] = -1.;
            mirror[3][1] = self.pos.y * 2.;
            local = local * mirror;
        }
        if local == Mat4::IDENTITY {
            drawer.draw_text(self.text.as_ref(), self.pos, self.size);
        } else {
            drawer.push_matrix(matrix * local);
            drawer.draw_text(self.text.as_ref(), self.pos, self.size);
            drawer.pop_matrix();
        }
    }
}

/// Draws a [`DrawTextAlong`] with any [`Drawer`] that draws texts: `Draw.text_along("Hello", circle).size(0.1)`.
pub trait DrawTextAlongExt: Drawer + DrawerText + Sized {
    /// `text` turned along `trajectory`, from its start, [`DEFAULT_TEXT_SIZE`] high by default.
    #[inline]
    fn text_along<T, P>(&mut self, text: T, trajectory: P) -> Drawing<'_, Self, DrawTextAlong<T, P, Self::Font>>
    where
        T: Deref<Target = str>,
        P: ITrajectory<float, 2>,
        Self::Font: Clone,
    {
        self.shape(DrawTextAlong::new(text, trajectory, DEFAULT_TEXT_SIZE))
    }
}
impl<D: Drawer + DrawerText> DrawTextAlongExt for D {}
impl<D, T, P, St> Drawing<'_, D, DrawTextAlong<T, P, D::Font>, St>
where
    D: Drawer + DrawerText,
    D::Font: Clone,
    T: Deref<Target = str>,
    P: ITrajectory<float, 2>,
    St: DrawState<D>,
{
    /// With `font`, not the current one.
    #[inline]
    pub fn font(self, font: D::Font) -> Self {
        self.map_shape(|text| text.with_font(font))
    }
}
drawing_properties! {
    impl[T: Deref<Target = str>, P, F] DrawTextAlong<T, P, F> {
        /// The height of a line, see [`DrawerText`].
        size(float), map_size, get_size: float = |shape| shape.size;
        /// Where it is along the trajectory, from its start.
        distance(float), map_distance, get_distance: float = |shape| shape.distance;
        /// `x`: `1` starting at its distance, `0` centered on it. `y`: `1` on the trajectory: see [`DrawTextAlong::align`].
        align(Vec2), map_align, get_align: Vec2 = |shape| shape.align;
        /// `1` turned with the trajectory, `0` upright: see [`DrawTextAlong::turn`].
        turn(float), map_turn, get_turn: float = |shape| shape.turn;
    }
}

/// Draws a [`DrawTextInRect`] with any [`Drawer`] that draws texts: `Draw.text_in_rect("Hello").rect(rect).size(0.1)`.
pub trait DrawTextInRectExt: Drawer + DrawerText + Sized {
    /// `text` on the lines of a rectangle, from `(0, 0)` to `(1, 1)` and [`DEFAULT_TEXT_SIZE`] high by default.
    #[inline]
    fn text_in_rect<T>(&mut self, text: T) -> Drawing<'_, Self, DrawTextInRect<T, Self::Font>>
    where
        T: Deref<Target = str>,
        Self::Font: Clone,
    {
        self.shape(DrawTextInRect::new(text, Rect2::SIZED_ONE, DEFAULT_TEXT_SIZE))
    }
}
impl<D: Drawer + DrawerText> DrawTextInRectExt for D {}
impl<D, T, St> Drawing<'_, D, DrawTextInRect<T, D::Font>, St>
where
    D: Drawer + DrawerText,
    D::Font: Clone,
    T: Deref<Target = str>,
    St: DrawState<D>,
{
    /// With `font`, not the current one.
    #[inline]
    pub fn font(self, font: D::Font) -> Self {
        self.map_shape(|text| text.with_font(font))
    }
}
drawing_properties! {
    impl[T: Deref<Target = str>, F] DrawTextInRect<T, F> {
        rect(Rect2), map_rect, get_rect: Rect2 = |shape| shape.rect;
        /// The height of a line, see [`DrawerText`].
        size(float), map_size, get_size: float = |shape| shape.size;
    }
}

/// Draws a [`DrawTextUpright`] with any [`Drawer`] that draws texts: `Draw.text_upright("Hello").pos(pos).size(0.1)`.
pub trait DrawTextUprightExt: Drawer + DrawerText + Sized {
    /// `text` upright even in a mirrored world, on the origin and [`DEFAULT_TEXT_SIZE`] high by default.
    #[inline]
    fn text_upright<T: AsRef<str>>(&mut self, text: T) -> Drawing<'_, Self, DrawTextUpright<T>> {
        self.shape(DrawTextUpright::new(text, Vec2::ZERO, DEFAULT_TEXT_SIZE))
    }
}
impl<D: Drawer + DrawerText> DrawTextUprightExt for D {}
drawing_properties! {
    impl[T: AsRef<str>] DrawTextUpright<T> {
        /// The top left corner of its first line.
        pos(Vec2), map_pos, get_pos: Vec2 = |shape| shape.pos;
        /// The height of a line, see [`DrawerText`].
        size(float), map_size, get_size: float = |shape| shape.size;
        /// How much it leans to the right: `0.2` for an italic, see [`DrawTextUpright::slant`].
        slant(float), map_slant, get_slant: float = |shape| shape.slant;
    }
}

pub mod traits {
    pub use super::{DrawTextAlongExt, DrawTextInRectExt, DrawTextUprightExt, DrawerText};
}
