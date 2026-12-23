//! [`NineSlice`]: a frame that keeps its corners whatever its size.
use super::*;

/// Something drawn in a rectangle ([`DrawableInRect`]), cut in 9 cells to keep its corners: the corners keep their size, the
/// edges are stretched along their side, and the center in both directions. For the frames of the windows, of the buttons, of
/// the dialogs...
///
/// What is inside is generic: a texture (only its parts are drawn), an animation (a gif), or anything drawn in a rectangle (cut
/// by the scissor, see [`DrawableInRect::draw_part_in_rect_in`]). A nine slice is drawn in a rectangle too: it can be anywhere a
/// texture can, ex: in a `UiImage` of `hexga_ui`.
///
/// ```ignore
/// // A frame of 16 x 16 pixels with a border of 4 pixels, its corners 12 units big wherever it is drawn.
/// let frame = NineSlice::uniform(&texture, 4. / 16.).with_corner(Vec2::splat(12.));
/// frame.draw_in_rect(window_rect);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct NineSlice<T> {
    pub value: T,
    /// The center of the value, from `(0, 0)` (the min corner of the rectangle it is drawn on) to `(1, 1)` (its max corner):
    /// the corners are outside of it.
    pub inner: Rect2,
    /// The size of the corners where it is drawn, in the world. They shrink when the rectangle is smaller than two of them: they
    /// never overlap.
    pub corner: Vec2,
    /// Draws the center: `false` for a frame with nothing inside.
    pub center: bool,
}
impl<T> NineSlice<T> {
    /// The center of `value` is `inner` (see [`Self::inner`]), its corners `1` big where it is drawn.
    pub const fn new(value: T, inner: Rect2) -> Self {
        Self { value, inner, corner: Vec2::ONE, center: true }
    }
    /// The same border on each side, as a part of the size of `value`: `4. / 16.` for 4 pixels of a texture of 16.
    pub fn uniform(value: T, border: float) -> Self {
        Self::new(value, Rect2::new(Vec2::splat(border), Vec2::splat(1. - border * 2.)))
    }
    /// The border of each side, in the pixels of a value of `size` pixels (ex: a texture), `top` being the top of the image.
    pub fn from_pixels(value: T, size: Vec2, left: float, right: float, bottom: float, top: float) -> Self {
        Self::new(value, Rect2::from_corners(vec2(left / size.x, bottom / size.y), vec2(1. - right / size.x, 1. - top / size.y)))
    }
    pub fn with_inner(self, inner: Rect2) -> Self {
        Self { inner, ..self }
    }
    pub fn with_corner(self, corner: Vec2) -> Self {
        Self { corner, ..self }
    }
    pub fn with_center(self, center: bool) -> Self {
        Self { center, ..self }
    }
    /// The same nine slice, with a reference to its value: to change the size of its corners while drawing, without cloning it.
    pub fn as_ref(&self) -> NineSlice<&T> {
        NineSlice { value: &self.value, inner: self.inner, corner: self.corner, center: self.center }
    }

    /// The 9 cells of `rect`, as `(part of the value, part of rect)`: the corners, the edges and the center (the last one), the
    /// empty ones included.
    pub fn cells(&self, rect: Rect2) -> [(Rect2, Rect2); 9] {
        let (inner_min, inner_max) = (self.inner.min_corner(), self.inner.max_corner());
        // Each corner keeps its size, unless two of them don't fit: then they share the size.
        let wanted = self.corner.abs() * 2.;
        let fit = vec2(if wanted.x > rect.size.x.abs() && wanted.x > 0. { rect.size.x.abs() / wanted.x } else { 1. }, if wanted.y > rect.size.y.abs() && wanted.y > 0. { rect.size.y.abs() / wanted.y } else { 1. });
        let corner = self.corner.abs() * fit * vec2(rect.size.x.signum(), rect.size.y.signum());
        let (min, max) = (rect.pos, rect.pos + rect.size);
        let xs = [(0., inner_min.x, min.x, min.x + corner.x), (inner_min.x, inner_max.x, min.x + corner.x, max.x - corner.x), (inner_max.x, 1., max.x - corner.x, max.x)];
        let ys = [(0., inner_min.y, min.y, min.y + corner.y), (inner_min.y, inner_max.y, min.y + corner.y, max.y - corner.y), (inner_max.y, 1., max.y - corner.y, max.y)];
        // The center last: it is the one that can be skipped.
        const ORDER: [(usize, usize); 9] = [(0, 0), (2, 0), (0, 2), (2, 2), (1, 0), (1, 2), (0, 1), (2, 1), (1, 1)];
        ORDER.map(|(i, j)| {
            let ((part_x0, part_x1, x0, x1), (part_y0, part_y1, y0, y1)) = (xs[i], ys[j]);
            (Rect2::new(vec2(part_x0, part_y0), vec2(part_x1 - part_x0, part_y1 - part_y0)), Rect2::new(vec2(x0, y0), vec2(x1 - x0, y1 - y0)))
        })
    }
}
impl<D: Drawer, T: DrawableInRect<D>> DrawableInRect<D> for NineSlice<T> {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut D) {
        let cells = self.cells(rect);
        let count = if self.center { 9 } else { 8 };
        for (part, cell) in &cells[..count] {
            if part.size.x > 0. && part.size.y > 0. && cell.size.x != 0. && cell.size.y != 0. {
                self.value.draw_part_in_rect_in(*part, *cell, drawer);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corners_keep_their_size_and_the_center_takes_the_rest() {
        let slice = NineSlice::uniform((), 0.25).with_corner(Vec2::splat(10.));
        let cells = slice.cells(Rect2::new(Vec2::ZERO, vec2(100., 50.)));
        // The first corner: the bottom left one.
        assert_eq!(cells[0], (Rect2::new(Vec2::ZERO, Vec2::splat(0.25)), Rect2::new(Vec2::ZERO, Vec2::splat(10.))));
        // The center.
        assert_eq!(cells[8], (Rect2::new(Vec2::splat(0.25), Vec2::splat(0.5)), Rect2::new(Vec2::splat(10.), vec2(80., 30.))));
    }

    #[test]
    fn the_corners_shrink_when_they_dont_fit() {
        let slice = NineSlice::uniform((), 0.25).with_corner(Vec2::splat(10.));
        let cells = slice.cells(Rect2::new(Vec2::ZERO, vec2(100., 10.)));
        assert_eq!(cells[0].1, Rect2::new(Vec2::ZERO, vec2(10., 5.)));
        // No height left for the edges of the sides.
        assert_eq!(cells[8].1.size, vec2(80., 0.));
    }
}
