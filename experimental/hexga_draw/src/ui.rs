//! What the units of a user interface depend on: [`UiResolution`] (the units and their conversion are in `hexga_ui`).
use super::*;

/// What a `UiFloat` (in `hexga_ui`) depends on, in pixels.
///
/// The current one is given by [`GetUiResolution`]: `Draw.ui_resolution()` in `hexga_engine`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiResolution<F: Float = float> {
    pub monitor: Vector2<F>,
    pub window: Vector2<F>,
    pub viewport: Vector2<F>,
    /// The size in pixels of one unit of the world, on each axis of the world.
    pub pixel_per_unit: Vector2<F>,
}
impl<F: Float> UiResolution<F> {
    /// The scale of a monitor (or of the window without a monitor, ex: in a browser that doesn't say it), a window, and a
    /// viewport of these sizes, drawn with this matrix.
    pub fn new(monitor: Option<Vector2<F>>, window: Vector2<F>, viewport: Vector2<F>, matrix: &Matrix4<F>) -> Self {
        Self {
            monitor: monitor.filter(|size| size.x > F::ZERO && size.y > F::ZERO).unwrap_or(window),
            window,
            viewport,
            pixel_per_unit: Self::pixel_per_unit(matrix, viewport),
        }
    }
    /// For what only knows its viewport and its matrix: the window and the monitor are the size of the viewport.
    pub fn from_viewport(viewport: Vector2<F>, matrix: &Matrix4<F>) -> Self {
        Self::new(None, viewport, viewport, matrix)
    }

    /// The size in pixels of one unit of the world, drawn with this matrix in a viewport of this size.
    ///
    /// For a 2D matrix: in perspective, it depends on the depth.
    pub fn pixel_per_unit(matrix: &Matrix4<F>, viewport: Vector2<F>) -> Vector2<F> {
        let origin = *matrix * Vector4::new(F::ZERO, F::ZERO, F::ZERO, F::ONE);
        let half = viewport / F::TWO;
        let length = |axis: Vector4<F>| {
            let axis = *matrix * axis;
            let (x, y) = (axis.x * half.x / origin.w, axis.y * half.y / origin.w);
            (x * x + y * y).sqrt()
        };
        Vector2::new(length(Vector4::new(F::ONE, F::ZERO, F::ZERO, F::ZERO)), length(Vector4::new(F::ZERO, F::ONE, F::ZERO, F::ZERO)))
    }
}

/// Gives the current [`UiResolution`]: what knows the monitor, the window, the viewport and the matrix (ex: `Draw` in `hexga_engine`).
pub trait GetUiResolution<F: Float = float> {
    fn ui_resolution(&self) -> UiResolution<F>;
}
impl<F: Float> GetUiResolution<F> for UiResolution<F> {
    fn ui_resolution(&self) -> UiResolution<F> {
        *self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_follows_the_matrix() {
        // 16 by 9 units on a viewport of 1600 by 900 pixels.
        let matrix = Mat4::from_scale(vec4(2. / 16., 2. / 9., 1., 1.));
        let scale = UiResolution::pixel_per_unit(&matrix, vec2(1600., 900.));
        assert!((scale - vec2(100., 100.)).x.abs() < 0.01 && (scale - vec2(100., 100.)).y.abs() < 0.01, "{scale:?}");
    }
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::UiResolution;
}

pub mod traits {
    pub use super::GetUiResolution;
}
