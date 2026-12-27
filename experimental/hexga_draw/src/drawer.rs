use super::*;

/// What draws the [`Drawable`]s: it takes triangles, and has a stack for each part of its state (the matrix, the color...).
///
/// It doesn't depend on a rendering api: the one of the implementation gives its own types (the texture, the shader...).
/// In `hexga_graphics`, they are the ones of `GraphicsDrawer`.
///
/// `F` is the number of its matrix, its thickness and its viewport.
pub trait Drawer<F: Float = float>: DrawerCore<F> + DrawerStack<F> {
    /// Adds `mesh` to the current frame. Clone its handle to draw it again later.
    fn draw_mesh(&mut self, mesh: Self::Mesh) -> &mut Self;

    /// How detailed the curves are with [`SegmentPrecision::AUTO`]: `1` by default. Lower, they have fewer segments (the engine lowers
    /// it when the frames take too long, and raises it back).
    fn detail(&self) -> float {
        1.
    }

    /// Draws several things as one: a drawer shared by the whole app is locked once for all of them, so another thread can't draw
    /// between them, nor with their state.
    #[inline]
    fn batch<O>(&mut self, f: impl FnOnce(&mut Self) -> O) -> O {
        f(self)
    }
}

/// What takes the geometry of a [`Drawer`]: with or without its own textures.
pub trait DrawerMesh: MeshExtend + TexturedMeshExtend {}
impl<T: MeshExtend + TexturedMeshExtend + ?Sized> DrawerMesh for T {}

/// The getters of the current state of a [`Drawer`]: the matrix, the color, the color mix, the thickness, the viewport, the
/// scissor, and the [`UiResolution`].
pub trait DrawerGet<F: Float = float>: GetMatrix<F> + GetDrawColor + GetColorMix + GetLineThickness<F> + GetViewport<F> + GetScissor + GetUiResolution<F> {}
impl<F: Float, T: GetMatrix<F> + GetDrawColor + GetColorMix + GetLineThickness<F> + GetViewport<F> + GetScissor + GetUiResolution<F> + ?Sized> DrawerGet<F> for T {}

/// The setters of the current state of a [`Drawer`]: they replace the current value, without pushing (see [`DrawerStack`]).
pub trait DrawerSet<F: Float = float>: SetMatrix<F> + SetDrawColor + SetColorMix + SetLineThickness<F> + SetViewport<F> + SetScissor {}
impl<F: Float, T: SetMatrix<F> + SetDrawColor + SetColorMix + SetLineThickness<F> + SetViewport<F> + SetScissor + ?Sized> DrawerSet<F> for T {}

/// The current state of a [`Drawer`], with a getter and a setter for each part: the matrix, the color, the color mix, the
/// thickness, the viewport and the scissor. See [`DrawerStack`] for their stacks.
///
/// It chooses the types of the rendering api (its sampler, its shader...): implement it for a drawer.
pub trait DrawerState<F: Float = float>: DrawerGet<F> + DrawerSet<F> {
    /// How the textures are read: the value of its stack.
    type Sampler;
    /// The shader of the next draws, with its parameters: the value of its stack.
    type Shader;
    /// A mesh already stored by the rendering api (on the gpu...).
    type Mesh;
    /// The font of the next texts: the value of its stack.
    type Font;
}

/// A [`Drawer`] without the stacks: what takes the geometry ([`DrawerMesh`]), and its current state ([`DrawerState`]).
pub trait DrawerCore<F: Float = float>: DrawerMesh + DrawerState<F> {}
impl<F: Float, T: DrawerMesh + DrawerState<F> + ?Sized> DrawerCore<F> for T {}

/// The stacks of the state of a [`Drawer`] ([`DrawerState`]): push, pop, dup and scope for each part, and the stacks of the
/// types it chooses (its sampler, its shader, its font).
pub trait DrawerStack<F: Float = float>:
    DrawerState<F>
    + MatrixStackExt<F>
    + ColorStackExtension
    + ColorMixStackExtension
    + LineThicknessStackExtension<F>
    + ViewportStackExtension<F>
    + ScissorStackExtension
    + DrawStack<Matrix4<F>>
    + DrawStack<Color>
    + DrawStack<ColorMix>
    + DrawStack<LineThickness<F>>
    + DrawStack<Viewport<F>>
    + DrawStack<Scissor>
    + DrawStack<<Self as DrawerState<F>>::Sampler>
    + DrawStack<<Self as DrawerState<F>>::Shader>
    + DrawStack<<Self as DrawerState<F>>::Font>
{
}
impl<F: Float, T> DrawerStack<F> for T where
    T: DrawerState<F>
        + MatrixStackExt<F>
        + ColorStackExtension
        + ColorMixStackExtension
        + LineThicknessStackExtension<F>
        + ViewportStackExtension<F>
        + ScissorStackExtension
        + DrawStack<Matrix4<F>>
        + DrawStack<Color>
        + DrawStack<ColorMix>
        + DrawStack<LineThickness<F>>
        + DrawStack<Viewport<F>>
        + DrawStack<Scissor>
        + DrawStack<<T as DrawerState<F>>::Sampler>
        + DrawStack<<T as DrawerState<F>>::Shader>
        + DrawStack<<T as DrawerState<F>>::Font>
        + ?Sized
{
}

/// Takes geometry with its own textures: see [`MeshExtend`] for the one without.
pub trait TexturedMeshExtend {
    /// A texture ready to be drawn, with how it is read.
    type Texture;

    /// Adds geometry drawn with its own textures, without changing the textures of the next draws. The vertices and the indices (relative
    /// to these vertices) go straight in the frame: no need to collect them first. Like [`MeshExtend::extend_indexed`]. All the vertices are read before the first
    /// index.
    ///
    /// `None` for a texture that isn't used (the first one is stretched on the shapes, the other ones are for the shaders).
    ///
    /// The iterators are read while the drawer is used: they can't draw, nor read the state of a drawer shared by the whole app.
    fn extend_indexed_with_textures(&mut self, textures: [Option<&Self::Texture>; MAX_TEXTURES], vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>);

    /// The same with triangles, whatever their number: each one has its own vertices, counterclockwise.
    ///
    /// ```ignore
    /// let triangles = along.triangles_in(drawer).map(|triangle| triangle.map_into(|point| point.vertex(color)));
    /// drawer.triangles_with_textures([None; MAX_TEXTURES], triangles);
    /// ```
    fn triangles_with_textures(&mut self, textures: [Option<&Self::Texture>; MAX_TEXTURES], triangles: impl IntoIterator<Item = Triangle<Vertex>>) {
        // Known once the vertices are read.
        let count = std::cell::Cell::new(0);
        let vertices = triangles.into_iter().flat_map(|triangle| {
            count.set(count.get() + 3);
            triangle.points
        });
        let mut next: VertexIndex = 0;
        let indices = std::iter::from_fn(|| {
            let index = (next < count.get()).then_some(next);
            next += 1;
            index
        });
        self.extend_indexed_with_textures(textures, vertices, indices);
    }

    /// [`Self::extend_indexed_with_textures`] with vertices and indices already stored.
    fn geometry_indexed_with_textures(&mut self, textures: [Option<&Self::Texture>; MAX_TEXTURES], vertex: &[Vertex], index: &[VertexIndex]) {
        self.extend_indexed_with_textures(textures, vertex.iter().copied(), index.iter().copied());
    }
}

/// A stack of the state of a drawer, one for each type `T` of value. The last value is the current one.
pub trait DrawStack<T>: Push<T, Output = ()> + Pop<T> + Dup<T> {
    /// Replaces the current value by the one `f` makes from it, without pushing. Returns the old one.
    fn update_current<F>(&mut self, f: F) -> T
    where
        F: FnOnce(&T) -> T;
}
