//! The texts of a [`Drawer`]: measured and drawn with its current font ([`DrawerState::Font`]) and its current color.
use super::*;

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

pub mod traits {
    pub use super::DrawerText;
}
