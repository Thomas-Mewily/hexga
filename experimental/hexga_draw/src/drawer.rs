use super::*;

/// What draws the [`Drawable`]s: it takes triangles, and has a stack for each part of its state (the matrix, the color...).
///
/// It doesn't depend on a rendering api: the one of the implementation gives its own types (the texture, the shader...).
/// In `hexga_graphics`, they are the ones of `GraphicsDrawer`.
pub trait Drawer:
    MeshExtend
    + GetMatrix
    + SetMatrix
    + MatrixStackExt
    + GetDrawColor
    + SetDrawColor
    + ColorStackExtension
    + GetColorMix
    + SetColorMix
    + ColorMixStackExtension
    + GetLineThickness
    + SetLineThickness
    + LineThicknessStackExtension
    + DrawStack<Mat4>
    + DrawStack<Color>
    + DrawStack<ColorMix>
    + DrawStack<LineThickness>
    + DrawStack<<Self as Drawer>::Sampler>
    + DrawStack<<Self as Drawer>::Shader>
    + DrawStack<<Self as Drawer>::Font>
{
    /// A texture ready to be drawn, with how it is read.
    type Texture;
    /// How the textures are read: the value of its stack.
    type Sampler;
    /// The shader of the next draws, with its parameters: the value of its stack.
    type Shader;
    /// A mesh already stored by the rendering api (on the gpu...).
    type Mesh;
    /// The font of the next texts: the value of its stack.
    type Font;

    /// Adds geometry drawn with its own textures, without changing the textures of the next draws.
    ///
    /// `None` for a texture that isn't used (the first one is stretched on the shapes, the other ones are for the shaders).
    fn geometry_indexed_with_textures(&mut self, textures: [Option<&Self::Texture>; MAX_TEXTURES], vertex: &[Vertex], index: &[VertexIndex]);

    /// Adds `mesh` to the current frame. Clone its handle to draw it again later.
    fn draw_mesh(&mut self, mesh: Self::Mesh) -> &mut Self;
}

/// A stack of the state of a drawer, one for each type `T` of value. The last value is the current one.
pub trait DrawStack<T>: Push<T, Output = ()> + Pop<T> + Dup<T> {
    /// Replaces the current value by the one `f` makes from it, without pushing. Returns the old one.
    fn update_current<F>(&mut self, f: F) -> T
    where
        F: FnOnce(&T) -> T;
}
