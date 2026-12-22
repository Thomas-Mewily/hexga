//! A drawable seen as a wireframe: the edges of its triangles, drawn by the [`Wireframe`] effect.
//!
//! ```ignore
//! // The edges of the faces of a box, in red.
//! for face in box_rect.faces() {
//!     DrawWireframe::new(face).with_wire(Wireframe { color: Color::RED, ..___() }).draw();
//! }
//! ```

use super::*;
use std::collections::HashMap;

/// Draws a value as a wireframe: the edges of its triangles, with the [`Wireframe`] effect (the color and the thickness of the lines,
/// the faces under them...).
///
/// Each triangle gets its barycentric coordinates, that the effect reads. By default, an edge between two triangles in the same
/// plane is hidden (the inside of a polygon, of a circle...): only the edges of the faces are drawn. [`Self::with_triangles`]
/// draws them all.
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
        // The viewport too: the shapes with [`Segments::Auto`] are as detailed as when they are drawn.
        builder.set_matrix(drawer.matrix()).set_viewport(drawer.viewport()).set_color(drawer.color()).set_color_mix(drawer.color_mix()).set_thickness(drawer.thickness());
        self.value.draw_in(&mut builder);

        self.wire.push_in(drawer);
        let all = builder.render.geometry.vertices();
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        for call in builder.render.draw_call.iter() {
            let DrawGeometry::Immediate(range) = &call.geometry else {
                continue;
            };
            vertices.clear();
            wireframe_vertices(all, &builder.render.geometry.indices()[range.indices.start..range.indices.end], self.triangles, &mut vertices);
            indices.clear();
            indices.extend(0..vertices.len() as VertexIndex);
            let textures = call.param.textures.each_ref().map(Option::as_ref);
            drawer.geometry_indexed_with_textures(textures, &vertices, &indices);
        }
        drawer.pop_shader();
    }
}

/// The three corners of each triangle, apart: the corner `k` has a barycentric coordinate of 1 at the index `k` of `uv[3].x`,
/// `uv[3].y` and `uv[2].x`, and 0 at the other ones. The coordinate `k` is 0 on the opposite edge, where the line is drawn: 1 is
/// added to it on a hidden edge (unless `triangles`), so it never reaches 0.
fn wireframe_vertices(all: &[Vertex], indices: &[VertexIndex], triangles: bool, vertices: &mut Vec<Vertex>) {
    let corners: Vec<[Vertex; 3]> = indices.chunks_exact(3).map(|triangle| [0, 1, 2].map(|i| all[triangle[i] as usize])).collect();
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

/// Marks the edges between two triangles in the same plane: `hidden[t][k]` is the edge of the triangle `t` opposite to its corner
/// `k`. A triangle drawn twice (both sides of a face) isn't its own neighbor.
fn hide_inner_edges(corners: &[[Vertex; 3]], hidden: &mut [[bool; 3]]) {
    // The same position has the same key (`+ 0.` makes `-0.` and `0.` equal).
    let key = |vertex: &Vertex| [vertex.pos.x, vertex.pos.y, vertex.pos.z].map(|value| (value + 0.).to_bits() as u64);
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

