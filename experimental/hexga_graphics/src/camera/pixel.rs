use super::*;

/// Between the pixels of the window and the world: the positions drawn with the current matrix, in the current viewport.
///
/// ```ignore
/// let world = Draw.pixel_to_world(Input.mouse_pos());
/// ```
pub trait PixelWorldExt<F: Float = float>: GetMatrix<F, 4, 4> + GetViewport<F> {
    /// The position in the world of a pixel (`y` going down, from the top left of the window), ex: the one of the mouse.
    ///
    /// The one at `z = 0`: in 3D, where the line from the camera through this pixel reaches this plane.
    ///
    /// NaN when there is none: the plane is behind the camera or seen from its edge, or the viewport is empty.
    fn pixel_to_world(&self, pixel: Vector2<F>) -> Vector2<F> {
        let (matrix, viewport) = (self.matrix(), self.viewport().rect);
        let coef = (pixel - viewport.pos) / viewport.size;
        // In the normalized device coordinates: from -1 to 1, `y` going up.
        let (x, y) = (coef.x * F::TWO - F::ONE, F::ONE - coef.y * F::TWO);

        // For `z = 0`, the matrix is 3 equations of `(x, y, 1)`. Solved with the cross products of their coefficients.
        let row = |i: usize| [matrix[0][i], matrix[1][i], matrix[3][i]];
        let cross = |a: [F; 3], b: [F; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let (row_x, row_y, row_w) = (row(0), row(1), row(3));
        let (from_x, from_y, from_w) = (cross(row_y, row_w), cross(row_w, row_x), cross(row_x, row_y));
        let determinant = row_w[0] * from_w[0] + row_w[1] * from_w[1] + row_w[2] * from_w[2];
        let [world_x, world_y, w] = std::array::from_fn(|i| (from_x[i] * x + from_y[i] * y + from_w[i]) / determinant);
        if w > F::ZERO { Vector2::new(world_x / w, world_y / w) } else { Vector2::splat(F::NAN) }
    }

    /// The pixel (`y` going down, from the top left of the window) of a position in the world, at `z = 0`.
    fn world_to_pixel(&self, pos: Vector2<F>) -> Vector2<F> {
        let viewport = self.viewport().rect;
        let clip = self.matrix() * Vector4::new(pos.x, pos.y, F::ZERO, F::ONE);
        let (x, y) = (clip.x / clip.w, clip.y / clip.w);
        viewport.pos + viewport.size * Vector2::new((x + F::ONE) / F::TWO, (F::ONE - y) / F::TWO)
    }
}
impl<F: Float, T: GetMatrix<F, 4, 4> + GetViewport<F> + ?Sized> PixelWorldExt<F> for T {}

#[cfg(test)]
mod tests {
    use super::*;

    fn param(matrix: Mat4) -> DrawParam {
        let mut param = DrawParam::default();
        param.set_matrix(matrix);
        param.set_viewport(Viewport { rect: Rect2::new(vec2(100., 50.), vec2(800., 600.)).into(), ..___() });
        param
    }
    #[track_caller]
    fn assert_near(a: Vec2, b: Vec2) {
        assert!((a - b).length() < 1e-2, "{a:?} instead of {b:?}");
    }

    #[test]
    fn a_pixel_is_converted_with_the_matrix_and_the_viewport() {
        let identity = param(Mat4::IDENTITY);
        assert_near(identity.pixel_to_world(vec2(100., 50.)), vec2(-1., 1.));
        assert_near(identity.pixel_to_world(vec2(900., 650.)), vec2(1., -1.));
        assert_near(identity.pixel_to_world(vec2(500., 350.)), vec2(0., 0.));

        // The quarter turns have zeros on their diagonal.
        for turn in [0., 0.1, 0.25, 0.5, 0.75] {
            let matrix = Mat4::from_scale(vec4(0.1, 0.2, 1., 1.)) * Mat4::from_rotation_z(turn.turn()) * Mat4::from_translation(vec4(3., -2., 0., 0.));
            let param = param(matrix);
            for pos in [vec2(0., 0.), vec2(1.5, -4.), vec2(-7., 2.)] {
                assert_near(param.pixel_to_world(param.world_to_pixel(pos)), pos);
            }
        }
    }

    #[test]
    fn in_perspective_a_pixel_is_on_the_plane_at_zero_in_front_of_the_camera() {
        // Goes away from the camera as `y` grows: `w = 2 + y`.
        let mut matrix = Mat4::IDENTITY;
        matrix[1][3] = 1.;
        matrix[3][3] = 2.;
        let param = param(matrix);
        assert_near(param.pixel_to_world(param.world_to_pixel(vec2(3., 4.))), vec2(3., 4.));
        // Above the horizon (`y = 1`).
        assert!(param.pixel_to_world(vec2(500., 40.)).x.is_nan());
    }

    #[test]
    fn a_matrix_or_a_viewport_without_area_has_no_world() {
        assert!(param(Mat4::from_scale(vec4(0., 1., 1., 1.))).pixel_to_world(vec2(0., 0.)).x.is_nan());
        let mut empty = param(Mat4::IDENTITY);
        empty.set_viewport(Viewport { rect: Rect2::new(vec2(0., 0.), vec2(0., 0.)).into(), ..___() });
        assert!(empty.pixel_to_world(vec2(0., 0.)).x.is_nan());
    }
}
