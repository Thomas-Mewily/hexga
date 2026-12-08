use super::*;

// Keep the graphics names as aliases of the shared math geometry container.
pub type TriangleVertex<const V: usize> = Triangle<VertexOf<V>>;
pub type GeometryVertex<const V: usize, const N: usize> = Geometry<VertexOf<V>, N>;
pub type GeometryTriangle<T> = Triangle<T>;
pub type TriangleVertexIndex = Triangle<VertexIndex>;
