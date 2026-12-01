use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viewport {
    pub area: Rect2,
    pub depth: Range<float>,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            area: ___(),
            depth: Range { start: 0., end: 1. },
        }
    }
}

impl Viewport {
    /// Splits the area in `nb` columns of the same width, with the same depth.
    ///
    /// ```ignore
    /// // Split screen: draws the scene twice, side by side.
    /// for viewport in Draw.viewport().split_x(2) {
    ///     Draw.set_viewport(viewport);
    ///     draw_scene();
    /// }
    /// ```
    pub fn split_x(&self, nb: usize) -> impl Iterator<Item = Viewport> + use<> {
        self.split_axis(nb, 0)
    }
    /// Splits the area in `nb` rows of the same height, with the same depth.
    pub fn split_y(&self, nb: usize) -> impl Iterator<Item = Viewport> + use<> {
        self.split_axis(nb, 1)
    }

    /// Splits the area in `nb` parts of the same size along the axis, with the same depth.
    pub fn split_axis(&self, nb: usize, axis: usize) -> impl Iterator<Item = Viewport> + use<> {
        let viewport = *self;
        let begin = viewport.area.pos[axis];
        let size = viewport.area.size[axis];
        // Computed from the index (not by adding a step), so the last part always ends at the edge.
        let cut = move |i: usize| begin + size * (i as float / nb as float);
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

pub trait GetViewport {
    fn viewport(&self) -> Viewport;
}
pub trait SetViewport {
    fn set_viewport(&mut self, viewport: Viewport) -> &mut Self;
}

impl GetViewport for DrawParam {
    fn viewport(&self) -> Viewport {
        self.viewport
    }
}
impl SetViewport for DrawParam {
    fn set_viewport(&mut self, viewport: Viewport) -> &mut Self {
        self.viewport = viewport;
        self
    }
}

pub trait ViewportStackPush: Push<Viewport> {
    fn push_viewport(&mut self, viewport: Viewport) -> Self::Output {
        Push::push(self, viewport)
    }
}

impl<T> ViewportStackPush for T where T: Push<Viewport> {}

pub trait ViewportStackDup: Dup<Viewport> {
    fn dup_viewport(&mut self) -> bool {
        self.dup()
    }
}

impl<T> ViewportStackDup for T where T: Dup<Viewport> {}

pub trait ViewportStackPop: Pop<Viewport> {
    fn pop_viewport(&mut self) -> Option<Viewport> {
        Pop::pop(self)
    }
}

impl<T> ViewportStackPop for T where T: Pop<Viewport> {}

pub trait ViewportStackExtension: ViewportStackPush + ViewportStackDup + ViewportStackPop {}
impl<T> ViewportStackExtension for T where T: ViewportStackPush + ViewportStackDup + ViewportStackPop {}

pub mod prelude {
    pub use super::Viewport;
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{GetViewport, SetViewport, ViewportStackDup, ViewportStackExtension, ViewportStackPop, ViewportStackPush};
}
