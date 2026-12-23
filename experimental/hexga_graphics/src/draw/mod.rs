//! What this renderer draws with `hexga_draw`: the textures, the meshes, the texts, and the states of its stacks.
use super::*;
use crate::texture::{prelude::*, traits::*};
pub use hexga_draw::*;

mod state;
pub use state::DrawWithExt;

mod texture;
pub use texture::draw_texture;

mod transformed;
pub use transformed::{DrawTransformed, PowWarp};

mod text;
pub use text::{draw_text, text_size, DrawText, DrawTextExt};

pub(crate) mod wireframe;
pub use wireframe::DrawWireframe;

#[cfg(test)]
mod tests;

/// A [`Drawer`] of this renderer, with its own types: the bound to draw a texture or a text, or to change the viewport, the shader...
///
/// ```ignore
/// impl<D: GraphicsDrawer> Drawable<D> for Label {
///     type Output = ();
///     fn draw_in(&self, drawer: &mut D) {
///         self.rect.with_texture(&self.background).draw_in(drawer);
///         DrawText::new(&*self.text, self.rect.pos, 0.1).draw_in(drawer);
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

pub mod prelude {
    pub use super::traits::*;
    pub use super::{draw_texture, DrawText, DrawTransformed, DrawWireframe, PowWarp};
    pub use hexga_draw::prelude::*;
}

pub mod traits {
    pub use super::{DrawTextExt, DrawWithExt, GraphicsDrawer};
    pub use hexga_draw::traits::*;
}
