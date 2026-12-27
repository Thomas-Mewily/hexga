//! [`Drawable`] for the types of other crates: the collections, the pointers and the tuples of drawables, and with the
//! features, the assets and the animations.
use super::*;

mod collection;

#[cfg(feature = "hexga_asset")]
mod asset;

#[cfg(feature = "hexga_animation")]
mod animation;

/// The structs of what can be drawn, to store them, to put them in a list, or to describe a scene in one value. Not in the main
/// prelude: to draw them, a [`Drawer`] has a method for each one (`Draw.circle()`, see [`Drawing`]).
///
/// ```ignore
/// use hexga_engine::graphics::drawable::prelude::*;
///
/// Draw.shape((DrawPush(Color::RED), DrawCircle::new(center, 0.1), DrawLine::new(a, b), DrawPop::<Color>::new()));
/// ```
pub mod prelude {
    pub use crate::{
        DrawAlong, DrawArc, DrawCircle, DrawDup, DrawEllipse, DrawLine, DrawOn, DrawOutline, DrawPath, DrawPolygon, DrawPop, DrawPush, DrawQuad, DrawSet, DrawTextAlong,
        DrawTextInRect, DrawTextUpright, DrawTriangle, DrawWith, RoundedRect,
    };
    #[cfg(feature = "hexga_time")]
    pub use crate::DashedLine;
}
