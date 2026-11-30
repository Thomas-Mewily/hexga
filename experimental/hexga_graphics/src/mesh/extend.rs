use super::*;

pub trait MeshExtend<const N: usize = 3> {
    /// Index are relative to the vertex passed
    fn extend(&mut self, vertex: impl IntoIterator<Item = VertexOf<N>>, index: impl IntoIterator<Item = VertexIndex>);
    fn geometry(&mut self, vertex: &[VertexOf<N>], index: &[VertexIndex]);

    /*
    fn triangles_indexed(&mut self, vertex: impl IntoIterator<Item = VertexOf<N>>, index: impl IntoIterator<Item = TriangleVertexIndex>)
    {
        self.extend(vertex, index.into_iter().flatten())
    }
    */

    // triangle: see `MeshExtendTriangle`
    // circle, oval...
}

/// Draws triangles with any [`MeshExtend`].
pub trait MeshExtendTriangle<const N: usize = 3>: MeshExtend<N> {
    fn triangle(&mut self, triangle: TriangleVertex<N>) {
        self.extend(triangle.points, [0, 1, 2]);
    }
    fn triangles(&mut self, triangles: impl IntoIterator<Item = TriangleVertex<N>>) {
        for triangle in triangles.into_iter() {
            self.triangle(triangle)
        }
    }
}
impl<S, const N: usize> MeshExtendTriangle<N> for S where S: MeshExtend<N> + ?Sized {}
