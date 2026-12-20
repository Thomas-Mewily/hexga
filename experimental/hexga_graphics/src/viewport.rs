use super::*;

pub type ViewportRect<F:Float=float> = Rectangle2<F>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viewport<F: Float = float> {
    pub rect: ViewportRect<F>,
    pub depth: Range<F>,
}

impl<F: Float> Default for Viewport<F> {
    fn default() -> Self {
        Self {
            rect: ___(),
            depth: Range { start: F::ZERO, end: F::ONE },
        }
    }
}

// The area is the rectangle of the viewport: with `RectangleSplit`, each part keeps the depth.
//
// ```ignore
// // Split screen: draws the scene twice, side by side.
// for viewport in Draw.viewport().split_x(2.) {
//     Draw.set_viewport(viewport);
//     draw_scene();
// }
// ```
impl<F: Float> GetPosition<F, 2> for Viewport<F> {
    fn pos(&self) -> Vector2<F> {
        self.rect.pos
    }
}
impl<F: Float> GetSize<F, 2> for Viewport<F> {
    fn size(&self) -> Vector2<F> {
        self.rect.size
    }
}
impl<F: Float> SetPosition<F, 2> for Viewport<F> {
    fn set_pos(&mut self, pos: Vector2<F>) -> bool {
        self.rect.set_pos(pos)
    }
}
impl<F: Float> SetSize<F, 2> for Viewport<F> {
    fn set_size(&mut self, size: Vector2<F>) -> bool {
        self.rect.set_size(size)
    }
}
impl<F: Float> SetRectangle<F, 2> for Viewport<F> {
    fn set_rect(&mut self, rect: Rectangle2<F>) -> bool {
        self.rect.set_rect(rect)
    }
}
impl<F: Float> RectangleSplit<F, 2> for Viewport<F> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_covers_the_whole_area_with_nb_parts() {
        let viewport = Viewport {
            rect: Rect2::new(vec2(0., 0.), vec2(800., 600.)),
            depth: Range { start: 0.25, end: 0.75 },
        };
        let columns: Vec<_> = viewport.split_x(3.).collect();
        assert_eq!(columns.len(), 3);
        assert_eq!(columns[0].rect.pos.x, 0.);
        assert_eq!(columns[2].rect.pos.x + columns[2].rect.size.x, 800.);
        assert!(columns.iter().all(|v| v.rect.size.y == 600. && v.depth == viewport.depth));

        let rows: Vec<_> = viewport.split_y(2.).collect();
        assert_eq!(rows[1].rect.pos.y, 300.);
        assert_eq!(viewport.split_x(0.).count(), 0);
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
