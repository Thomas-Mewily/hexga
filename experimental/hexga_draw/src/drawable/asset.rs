//! The files and the assets (with the `hexga_asset` feature).
use super::*;
use hexga_asset::prelude::*;
use hexga_encoding::prelude::*;

/// Draws the value of the file.
impl<D, T> Drawable<D> for File<T>
where
    T: Load + Save + Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.value().draw_in(drawer);
    }
}

/// Draws the current value of the asset: it is read-locked while drawing, so a hot reload waits for the end of the draw.
impl<D, T> Drawable<D> for Asset<T>
where
    T: Load + Save + Async + Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.value().draw_in(drawer);
    }
}
