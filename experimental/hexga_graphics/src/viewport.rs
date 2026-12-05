use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viewport<F: Float = float> {
    pub area: Rectangle2<F>,
    pub depth: Range<F>,
}

impl<F: Float> Default for Viewport<F> {
    fn default() -> Self {
        Self {
            area: ___(),
            depth: Range { start: F::ZERO, end: F::ONE },
        }
    }
}

impl<F: Float> Viewport<F> {
    /// Splits the area in `nb` columns of the same width, with the same depth.
    ///
    /// ```ignore
    /// // Split screen: draws the scene twice, side by side.
    /// for viewport in Draw.viewport().split_x(2) {
    ///     Draw.set_viewport(viewport);
    ///     draw_scene();
    /// }
    /// ```
    pub fn split_x(&self, nb: usize) -> impl Iterator<Item = Viewport<F>> + use<F> {
        self.split_axis(nb, 0)
    }
    /// Splits the area in `nb` rows of the same height, with the same depth.
    pub fn split_y(&self, nb: usize) -> impl Iterator<Item = Viewport<F>> + use<F> {
        self.split_axis(nb, 1)
    }

    /// Splits the area in `nb` parts of the same size along the axis, with the same depth.
    pub fn split_axis(&self, nb: usize, axis: usize) -> impl Iterator<Item = Viewport<F>> + use<F> {
        let viewport = *self;
        let begin = viewport.area.pos[axis];
        let size = viewport.area.size[axis];
        // Computed from the index (not by adding a step), so the last part always ends at the edge.
        let cut = move |i: usize| begin + size * (F::cast_from(i) / F::cast_from(nb));
        (0..nb).map(move |i| {
            let mut area = viewport.area;
            area.pos[axis] = cut(i);
            area.size[axis] = cut(i + 1) - cut(i);
            Viewport { area, ..viewport }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_covers_the_whole_area_with_nb_parts() {
        let viewport = Viewport {
            area: Rect2::new(vec2(0., 0.), vec2(800., 600.)),
            depth: Range { start: 0.25, end: 0.75 },
        };
        let columns: Vec<_> = viewport.split_x(3).collect();
        assert_eq!(columns.len(), 3);
        assert_eq!(columns[0].area.pos.x, 0.);
        assert_eq!(columns[2].area.pos.x + columns[2].area.size.x, 800.);
        assert!(columns.iter().all(|v| v.area.size.y == 600. && v.depth == viewport.depth));

        let rows: Vec<_> = viewport.split_y(2).collect();
        assert_eq!(rows[1].area.pos.y, 300.);
        assert_eq!(viewport.split_x(0).count(), 0);
    }
}

pub trait GetViewport<F: Float = float> {
    fn viewport(&self) -> Viewport<F>;
}
pub trait SetViewport<F: Float = float> {
    fn set_viewport(&mut self, viewport: Viewport<F>) -> &mut Self;
}

impl<F: Float> GetViewport<F> for DrawParam<F> {
    fn viewport(&self) -> Viewport<F> {
        self.viewport
    }
}
impl<F: Float> SetViewport<F> for DrawParam<F> {
    fn set_viewport(&mut self, viewport: Viewport<F>) -> &mut Self {
        self.viewport = viewport;
        self
    }
}

pub trait ViewportStackPush<F: Float = float>: Push<Viewport<F>> {
    fn push_viewport(&mut self, viewport: Viewport<F>) -> Self::Output {
        Push::push(self, viewport)
    }
}

impl<T, F: Float> ViewportStackPush<F> for T where T: Push<Viewport<F>> {}

pub trait ViewportStackDup<F: Float = float>: Dup<Viewport<F>> {
    fn dup_viewport(&mut self) -> bool {
        self.dup()
    }
}

impl<T, F: Float> ViewportStackDup<F> for T where T: Dup<Viewport<F>> {}

pub trait ViewportStackPop<F: Float = float>: Pop<Viewport<F>> {
    fn pop_viewport(&mut self) -> Option<Viewport<F>> {
        Pop::pop(self)
    }
}

impl<T, F: Float> ViewportStackPop<F> for T where T: Pop<Viewport<F>> {}

pub trait ViewportStackExtension<F: Float = float>: ViewportStackPush<F> + ViewportStackDup<F> + ViewportStackPop<F> {}
impl<T, F: Float> ViewportStackExtension<F> for T where T: ViewportStackPush<F> + ViewportStackDup<F> + ViewportStackPop<F> {}

pub mod prelude {
    pub use super::Viewport;
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{GetViewport, SetViewport, ViewportStackDup, ViewportStackExtension, ViewportStackPop, ViewportStackPush};
}
