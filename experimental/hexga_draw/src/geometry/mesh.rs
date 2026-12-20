//! Adding geometry to a mesh, or to a frame.
use super::*;

// Keep the graphics names as aliases of the shared math geometry container.
pub type TriangleVertex<const V: usize> = Triangle<VertexOf<V>>;
pub type GeometryVertex<const V: usize, const N: usize> = Geometry<VertexOf<V>, N>;
pub type GeometryTriangle<T> = Triangle<T>;
pub type TriangleVertexIndex = Triangle<VertexIndex>;

pub trait MeshExtend<const N: usize = 3> {
    /// Indices are relative to the vertices passed in this call.
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = VertexOf<N>>, index: impl IntoIterator<Item = VertexIndex>);

    /// Appends vertices with automatically generated triangle indices.
    /// Four vertices form a quad visible from both sides.
    fn extend(&mut self, vertex: impl IntoIterator<Item = VertexOf<N>>) {
        let vertices = vertex.into_iter();
        let (lower, upper) = vertices.size_hint();
        if upper == Some(lower) {
            if lower == 4 {
                self.extend_indexed(vertices, [0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0]);
            } else {
                assert!(lower % 3 == 0, "geometry needs triangles or four quad vertices");
                let count = VertexIndex::try_from(lower).expect("too many vertices for VertexIndex");
                self.extend_indexed(vertices, 0..count);
            }
        } else {
            let vertices: Vec<_> = vertices.collect();
            if vertices.len() == 4 {
                self.extend_indexed(vertices, [0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0]);
            } else {
                assert!(vertices.len() % 3 == 0, "geometry needs triangles or four quad vertices");
                let count = VertexIndex::try_from(vertices.len()).expect("too many vertices for VertexIndex");
                self.extend_indexed(vertices, 0..count);
            }
        }
    }
    /// Submits vertices with explicit indices.
    fn geometry_indexed(&mut self, vertex: &[VertexOf<N>], index: &[VertexIndex]);

    /// Submits vertices from an array, slice, `Geometry`, or iterator.
    /// Four vertices form a quad visible from both sides; other vertices form sequential triangles.
    fn geometry<V>(&mut self, vertices: impl IntoIterator<Item = V>)
    where
        V: std::borrow::Borrow<VertexOf<N>>,
    {
        let vertices: Vec<VertexOf<N>> = vertices.into_iter().map(|vertex| *vertex.borrow()).collect();
        self.geometry_indexed(&vertices, &automatic_indices(vertices.len()));
    }

    /*
    fn triangles_indexed(&mut self, vertex: impl IntoIterator<Item = VertexOf<N>>, index: impl IntoIterator<Item = TriangleVertexIndex>)
    {
        self.extend_indexed(vertex, index.into_iter().flatten())
    }
    */

    // triangle: see `MeshExtendTriangle`
    // circle, oval...
}

/// Draws triangles with any [`MeshExtend`].
pub trait MeshExtendTriangle<const N: usize = 3>: MeshExtend<N> {
    fn triangle(&mut self, triangle: TriangleVertex<N>) {
        self.extend(triangle.points);
    }
    fn triangles(&mut self, triangles: impl IntoIterator<Item = TriangleVertex<N>>) {
        for triangle in triangles.into_iter() {
            self.triangle(triangle)
        }
    }
}
impl<S, const N: usize> MeshExtendTriangle<N> for S where S: MeshExtend<N> + ?Sized {}

fn automatic_indices(len: usize) -> Vec<VertexIndex> {
    if len == 4 {
        vec![0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0]
    } else {
        assert!(len % 3 == 0, "geometry needs triangles or four quad vertices");
        (0..len).map(|i| VertexIndex::try_from(i).expect("too many vertices for VertexIndex")).collect()
    }
}
