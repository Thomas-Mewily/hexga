//! A drawable seen as a wireframe: the edges of its triangles, drawn by the [`Wireframe`] effect.
//!
//! ```ignore
//! // The edges of the faces of a box, in red, and the ones behind it dimmed.
//! let faces: Vec<_> = box_rect.faces().collect();
//! Draw.wireframe(faces).wire(Wireframe { color: Color::RED, fill: 0.3, hidden: 0.25, ..___() });
//! ```

use super::*;
use std::collections::{HashMap, HashSet};

/// Draws a value as a wireframe: the edges of its triangles, with the [`Wireframe`] effect (the color and the thickness of the lines,
/// the faces under them, the lines hidden behind them...).
///
/// Each triangle gets its barycentric coordinates, that the effect reads. By default, an edge between two triangles in the same
/// plane is hidden (the inside of a polygon, of a circle...): only the edges of the faces are drawn. [`Self::with_triangles`]
/// draws them all.
///
/// A real wireframe: the triangles are seen from both sides, and without [`Wireframe::fill`] the faces don't hide the edges
/// behind them. With it, the faces are drawn first, then the edges they don't hide, then the hidden ones with
/// [`Wireframe::hidden`]: in any order of the triangles. The lines hidden by what is drawn after the value can't be known: draw
/// the whole value at once (an array, a `Vec`...), after the rest.
///
/// The value is drawn with the current matrix, color and thickness. It keeps its textures, but not the other parameters it
/// changes itself (its shader...), nor its stored meshes (see [`Drawer::draw_mesh`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawWireframe<V, T: Float = GpuFloat> {
    pub value: V,
    pub wire: Wireframe<T>,
    /// Draws the edges between two triangles in the same plane too.
    pub triangles: bool,
}
impl<V> DrawWireframe<V> {
    /// With the default [`Wireframe`]: white lines, without the faces.
    pub fn new(value: V) -> Self {
        Self { value, wire: ___(), triangles: false }
    }
}
impl<V, T: Float> DrawWireframe<V, T> {
    pub fn with_wire<W: Float>(self, wire: Wireframe<W>) -> DrawWireframe<V, W> {
        DrawWireframe { value: self.value, wire, triangles: self.triangles }
    }
    pub fn with_triangles(self, triangles: bool) -> Self {
        Self { triangles, ..self }
    }
}

impl<D: GraphicsDrawer, V, T> Drawable<D> for DrawWireframe<V, T>
where
    V: Drawable<ImmediateRenderBuilder>,
    T: Float + CastInto<GpuFloat>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let mut builder = ImmediateRenderBuilder::default();
        // The viewport too: the shapes with [`SegmentPrecision::AUTO`] are as detailed as when they are drawn.
        builder.set_matrix(drawer.matrix()).set_viewport(drawer.viewport()).set_color(drawer.color()).set_color_mix(drawer.color_mix()).set_thickness(drawer.thickness());
        self.value.draw_in(&mut builder);

        // The triangles of all the draw calls, one after the other, with the textures and the vertices of each call.
        let all = builder.render.geometry.vertices();
        let mut vertices = Vec::new();
        let mut calls = Vec::new();
        for call in builder.render.draw_call.iter() {
            let DrawGeometry::Immediate(range) = &call.geometry else {
                continue;
            };
            let start = vertices.len();
            wireframe_vertices(all, &builder.render.geometry.indices()[range.indices.start..range.indices.end], self.triangles, &mut vertices);
            calls.push((call.param.textures.each_ref().map(Option::as_ref), start..vertices.len()));
        }

        let state = drawer.render_state();
        let pass = |drawer: &mut D, wire: Wireframe<T>, render_state: RenderState| {
            drawer.set_render_state(render_state);
            wire.push_in(drawer);
            for (textures, range) in &calls {
                drawer.extend_indexed_with_textures(*textures, vertices[range.clone()].iter().copied(), 0..range.len() as VertexIndex);
            }
            drawer.pop_shader();
        };
        // Each triangle is drawn once (see `wireframe_vertices`): seen from behind too.
        let both_sides = RenderState { cull_mode: CullMode::None, ..state };
        let lines = Wireframe { fill: T::ZERO, ..self.wire };
        // The faces, then the lines over them: a face hides the lines behind it, whatever the order of the triangles.
        if self.wire.fill > T::ZERO {
            pass(drawer, Wireframe { color: Rgba { a: T::ZERO, ..self.wire.color }, ..self.wire }, both_sides);
        }
        pass(drawer, lines, both_sides);
        // Only where something nearer was drawn: the lines that weren't. They don't hide what comes after.
        if self.wire.hidden > T::ZERO && state.depth_test != DepthTest::Disabled {
            let amount = if self.wire.hidden < T::ONE { self.wire.hidden } else { T::ONE };
            let hidden = Wireframe { color: Rgba { a: lines.color.a * amount, ..lines.color }, ..lines };
            pass(drawer, hidden, RenderState { depth_test: DepthTest::Greater, keep_depth: true, ..both_sides });
        }
        drawer.set_render_state(state);
    }
}

/// Draws a [`DrawWireframe`] with any [`GraphicsDrawer`]: `Draw.wireframe(&faces)`.
pub trait DrawWireframeExt: GraphicsDrawer + Sized {
    /// The edges of the triangles of `value`: white lines, without the faces, by default.
    #[inline]
    fn wireframe<V: Drawable<ImmediateRenderBuilder>>(&mut self, value: V) -> Drawing<'_, Self, DrawWireframe<V>> {
        self.shape(DrawWireframe::new(value))
    }
}
impl<D: GraphicsDrawer> DrawWireframeExt for D {}

/// The methods of the [`Drawing`] of a [`DrawWireframe`].
pub trait DrawingWireframeExt<'a, D: GraphicsDrawer, V: Drawable<ImmediateRenderBuilder>, St: DrawState<D>>: Sized {
    /// See [`DrawWireframe::wire`].
    fn wire<W: Float + CastInto<GpuFloat>>(self, wire: Wireframe<W>) -> Drawing<'a, D, DrawWireframe<V, W>, St>;
    /// The edges between two triangles in the same plane too: see [`DrawWireframe::triangles`].
    fn triangles(self, triangles: bool) -> Self;
}
impl<'a, D, V, T, St> DrawingWireframeExt<'a, D, V, St> for Drawing<'a, D, DrawWireframe<V, T>, St>
where
    D: GraphicsDrawer,
    V: Drawable<ImmediateRenderBuilder>,
    T: Float + CastInto<GpuFloat>,
    St: DrawState<D>,
{
    #[inline]
    fn wire<W: Float + CastInto<GpuFloat>>(self, wire: Wireframe<W>) -> Drawing<'a, D, DrawWireframe<V, W>, St> {
        self.map_shape(|wireframe| wireframe.with_wire(wire))
    }
    #[inline]
    fn triangles(self, triangles: bool) -> Self {
        self.map_shape(|wireframe| wireframe.with_triangles(triangles))
    }
}

/// The three corners of each triangle, apart: the corner `k` has a barycentric coordinate of 1 at the index `k` of `uv[3].x`,
/// `uv[3].y` and `uv[2].x`, and 0 at the other ones. The coordinate `k` is 0 on the opposite edge, where the line is drawn: 1 is
/// added to it on a hidden edge (unless `triangles`), so it never reaches 0.
///
/// A triangle drawn on both sides (a face in 3D) is kept once: the wireframe is drawn without culling, so its lines and its fill
/// would be drawn twice.
pub(crate) fn wireframe_vertices(all: &[Vertex], indices: &[VertexIndex], triangles: bool, vertices: &mut Vec<Vertex>) {
    let mut seen = HashSet::new();
    let corners: Vec<[Vertex; 3]> = indices
        .chunks_exact(3)
        .map(|triangle| [0, 1, 2].map(|i| all[triangle[i] as usize]))
        .filter(|corners| {
            let mut keys = corners.map(|vertex| key(&vertex));
            keys.sort_unstable();
            seen.insert(keys)
        })
        .collect();
    let mut hidden = vec![[false; 3]; corners.len()];
    if !triangles {
        hide_inner_edges(&corners, &mut hidden);
    }
    for (corners, hidden) in corners.iter().zip(hidden) {
        let added = hidden.map(|hidden| if hidden { 1. } else { 0. });
        for (k, mut vertex) in corners.iter().copied().enumerate() {
            let coordinate = |i: usize| (if i == k { 1. } else { 0. }) + added[i];
            vertex.uv[3] = UV::new(coordinate(0), coordinate(1));
            vertex.uv[2] = UV::new(coordinate(2), 0.);
            vertices.push(vertex);
        }
    }
}

/// The same position has the same key (`+ 0.` makes `-0.` and `0.` equal).
fn key(vertex: &Vertex) -> [u64; 3] {
    [vertex.pos.x, vertex.pos.y, vertex.pos.z].map(|value| (value + 0.).to_bits() as u64)
}

/// Marks the edges between two triangles in the same plane: `hidden[t][k]` is the edge of the triangle `t` opposite to its corner
/// `k`.
fn hide_inner_edges(corners: &[[Vertex; 3]], hidden: &mut [[bool; 3]]) {
    // Zero for a flat triangle: it is in the plane of no other one.
    let normals: Vec<GVec3> = corners.iter().map(|corners| Triangle::from_array(corners.map(|vertex| vertex.pos)).normal()).collect();

    let mut edges: HashMap<[[u64; 3]; 2], Vec<(usize, usize)>> = HashMap::new();
    for (t, triangle) in corners.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (key(&triangle[(k + 1) % 3]), key(&triangle[(k + 2) % 3]));
            edges.entry(if a <= b { [a, b] } else { [b, a] }).or_default().push((t, k));
        }
    }
    for sharing in edges.values() {
        for (i, &(t, k)) in sharing.iter().enumerate() {
            for &(other, other_k) in &sharing[i + 1..] {
                let same_plane = normals[t].dot(normals[other]).abs() > 0.9999;
                let neighbor = key(&corners[t][k]) != key(&corners[other][other_k]);
                if same_plane && neighbor {
                    hidden[t][k] = true;
                    hidden[other][other_k] = true;
                }
            }
        }
    }
}
