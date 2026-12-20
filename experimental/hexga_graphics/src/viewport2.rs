use hexga::{math::prelude::*, range::Range};

pub type ViewportRect<F:Float=float> = Rectangle2<F>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viewport2<F: Float = float> {

    pub rect: ViewportRect<F>,
    pub depth: Range<F>,
    pub clip: bool,

}

impl<F> From<ViewportRect<F>> for Rectangle2<F>
    where F: Float
{
    /// The portion of the render target the viewport covers.
    fn from(value: ViewportRect<F>) -> Self {
        value.render_target
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ViewportRect<F: Float = float> {
    /// The portion of the current render target
    pub render_target: Rectangle2<F>,
    /// How source coordinate remap to the current rectangle (litteraly use the `remap` fn)
    pub remapped : Rectangle2<F>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ViewportParam<F: Float = float>
{
    pub depth: Range<F>,
    pub clip: bool, // <- scissor api is removeed, replaced by this field.
}


#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viewport<F: Float = float> {

    pub rect: ViewportRect<F>, // + Deref/Deref
    pub param: ViewportParam<F>,
}


