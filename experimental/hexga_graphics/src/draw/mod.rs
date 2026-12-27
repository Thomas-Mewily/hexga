//! What this renderer draws with `hexga_draw`: the textures, the meshes, the texts, and the states of its stacks.
use super::*;
use crate::texture::{prelude::*, traits::*};
pub use hexga_draw::*;

mod state;
pub use state::DrawWithExt;

mod texture;
pub use texture::draw_texture;

mod transformed;
pub use transformed::{DrawTransformed, DrawTransformedExt, DrawingTransformedExt, PowWarp};

mod text;
pub use text::{draw_text, text_size, DrawText, DrawTextExt, DrawingTextExt};

pub(crate) mod wireframe;
pub use wireframe::{DrawWireframe, DrawWireframeExt, DrawingWireframeExt};

#[cfg(test)]
mod tests;

/// A [`Drawer`] of this renderer, with its own types: the bound to draw a texture or a text, or to change the viewport, the shader...
///
/// ```ignore
/// impl<D: GraphicsDrawer> Drawable<D> for Label {
///     type Output = ();
///     fn draw_in(&self, drawer: &mut D) {
///         drawer.quad().rect(self.rect).texture(&self.background);
///         drawer.text(&*self.text).pos(self.rect.pos).size(0.1);
///     }
/// }
/// ```
pub trait GraphicsDrawer:
    Drawer<Texture = TextureSampled, Sampler = Option<Sampler>, Shader = ShaderState, Mesh = GMesh, Font = Font> + ImmediateRendering + DrawStyle + DrawStackExt
{
}
impl<D> GraphicsDrawer for D where
    D: Drawer<Texture = TextureSampled, Sampler = Option<Sampler>, Shader = ShaderState, Mesh = GMesh, Font = Font> + ImmediateRendering + DrawStyle + DrawStackExt
{
}

/// The structs of what can be drawn, and the ones of this renderer: see [`hexga_draw::drawable::prelude`].
pub mod drawable {
    pub mod prelude {
        pub use crate::draw::{DrawText, DrawTransformed, DrawWireframe};
        pub use hexga_draw::drawable::prelude::*;
    }
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::{draw_texture, PowWarp};
    pub use hexga_draw::prelude::*;
}

pub mod traits {
    pub use super::{DrawTextExt, DrawTransformedExt, DrawWireframeExt, DrawWithExt, DrawingTextExt, DrawingTransformedExt, DrawingWireframeExt, GraphicsDrawer};
    pub use hexga_draw::traits::*;
}
