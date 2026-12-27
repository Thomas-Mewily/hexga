//! Drawables whose vertices are moved by a [`TransformPoint`] before being drawn: a matrix, or a non-linear transformation like
//! [`PowWarp`].
//!
//! ```ignore
//! // The shapes are pulled toward the mouse.
//! let warp = PowWarp::new(mouse, 0.5).with_radius(3.);
//! Draw.transformed(warp, (Color::RED, rect2(0., 0., 4., 4.)));
//! ```

use super::*;

// Replaced by `PowWarp::kind`, a coefficient between the two.
// /// How [`PowWarp`] measures the distance to its center.
// #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
// pub enum PowWarpKind {
//     /// On each axis apart: `center + sign(d) * |d|^exponent`, for each component of `d = point - center`. The lines along the
//     /// axes stay straight, like a grid.
//     #[default]
//     Axis,
//     /// From the center: the points stay on their line from the center, and only their distance changes. The circles around the
//     /// center stay circles.
//     Radial,
// }

/// A non-linear transformation of the points: `target = (point - center)^exponent + center`.
///
/// The distance is divided by the `radius` before, and multiplied by it after: the points at the radius don't move. With an
/// exponent more than 1, the points inside the radius go toward the center, and the ones outside away from it. Less than 1:
/// the opposite. An exponent of 1 changes nothing.
///
/// It moves points, not pixels: draw with it in a [`DrawTransformed`], which cuts the triangles so that their edges bend.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PowWarp {
    pub center: Vec2,
    /// The distance at which the points don't move, on each axis. `1` by default: the formula as it is.
    pub radius: Vec2,
    /// On each axis. `1` changes nothing.
    pub exponent: Vec2,
    /// How the distance to the center is measured, from `0` to `1` (`0` by default):
    ///
    /// - `0`: on each axis apart, `center + sign(d) * |d|^exponent` for each component of `d = point - center`. The lines
    ///   along the axes stay straight, like a grid.
    /// - `1`: from the center. The points stay on their line from the center, and only their distance changes: the circles
    ///   around the center stay circles.
    /// - In between: the distance is a mix of the two (lerped).
    pub kind: float,
}
impl PowWarp {
    /// The same exponent on both axes, with a radius of 1, on each axis apart (a [`kind`](Self::kind) of 0).
    pub fn new(center: Vec2, exponent: float) -> Self {
        Self { center, exponent: Vec2::splat(exponent), ..___() }
    }
    pub fn with_radius(self, radius: float) -> Self {
        Self { radius: Vec2::splat(radius), ..self }
    }
    /// See [`Self::kind`]: from `0` (on each axis apart) to `1` (from the center).
    pub fn with_kind(self, kind: float) -> Self {
        Self { kind, ..self }
    }
}
impl Default for PowWarp {
    /// Changes nothing.
    fn default() -> Self {
        Self { center: Vec2::ZERO, radius: Vec2::ONE, exponent: Vec2::ONE, kind: 0. }
    }
}

impl TransformPoint<float, 2> for PowWarp {
    fn transform_point(&self, point: Vector<float, 2>) -> Vector<float, 2> {
        self.center + self.transform_vector(point - self.center)
    }
    /// The vector from the center: moved like the point `center + vector`.
    fn transform_vector(&self, vector: Vector<float, 2>) -> Vector<float, 2> {
        let normalized = vector / self.radius;
        let radial = normalized.length();
        let axis = |i: usize| {
            let distance = normalized[i].abs() + (radial - normalized[i].abs()) * self.kind;
            // The center doesn't move, whatever the exponent.
            if distance == 0. { 0. } else { vector[i] * distance.powf(self.exponent[i] - 1.) }
        };
        vec2(axis(0), axis(1))
    }
}

/// Draws a value with its vertices moved by `transform` (a [`TransformPoint`]): a matrix (`Mat3`...), a [`PowWarp`]...
///
/// Each triangle is first cut in `subdivisions²` triangles, so that a non-linear transformation bends its edges. Only the
/// positions move: the colors and the uv follow, so a texture bends with them.
///
/// The value is drawn with the current matrix, color and thickness. It keeps its textures, but not the other parameters it
/// changes itself (its shader...), nor its stored meshes (see [`Drawer::draw_mesh`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawTransformed<T, V> {
    pub transform: T,
    pub value: V,
    /// At least 1: what a linear transformation (a matrix) needs.
    pub subdivisions: usize,
}
impl<T, V> DrawTransformed<T, V> {
    pub const DEFAULT_SUBDIVISIONS: usize = 16;

    /// With [`Self::DEFAULT_SUBDIVISIONS`].
    pub const fn new(transform: T, value: V) -> Self {
        Self { transform, value, subdivisions: Self::DEFAULT_SUBDIVISIONS }
    }
    pub fn with_subdivisions(self, subdivisions: usize) -> Self {
        Self { subdivisions, ..self }
    }
}

impl<D: GraphicsDrawer, T, V> Drawable<D> for DrawTransformed<T, V>
where
    T: TransformPoint<float, 2>,
    V: Drawable<ImmediateRenderBuilder>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let mut builder = ImmediateRenderBuilder::default();
        builder.set_matrix(drawer.matrix()).set_color(drawer.color()).set_color_mix(drawer.color_mix()).set_thickness(drawer.thickness());
        self.value.draw_in(&mut builder);

        let cuts = Ord::max(self.subdivisions, 1);
        let all = builder.render.geometry.vertices();
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        for call in builder.render.draw_call.iter() {
            let DrawGeometry::Immediate(range) = &call.geometry else {
                continue;
            };
            vertices.clear();
            indices.clear();
            for triangle in builder.render.geometry.indices()[range.indices.start..range.indices.end].chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| all[triangle[i] as usize]);
                subdivide(a, b, c, cuts, &mut vertices, &mut indices);
            }
            for vertex in &mut vertices {
                let moved = self.transform.transform_point(vec2(vertex.pos.x as float, vertex.pos.y as float));
                vertex.pos.x = moved.x as Gfloat;
                vertex.pos.y = moved.y as Gfloat;
            }
            let textures = call.param.textures.each_ref().map(Option::as_ref);
            drawer.geometry_indexed_with_textures(textures, &vertices, &indices);
        }
    }
}

/// Draws a [`DrawTransformed`] with any [`GraphicsDrawer`]: `Draw.transformed(warp, rect)`.
pub trait DrawTransformedExt: GraphicsDrawer + Sized {
    /// `value` with its vertices moved by `transform`: a matrix, a [`PowWarp`]...
    #[inline]
    fn transformed<T, V>(&mut self, transform: T, value: V) -> Drawing<'_, Self, DrawTransformed<T, V>>
    where
        T: TransformPoint<float, 2>,
        V: Drawable<ImmediateRenderBuilder>,
    {
        self.shape(DrawTransformed::new(transform, value))
    }
}
impl<D: GraphicsDrawer> DrawTransformedExt for D {}

/// The methods of the [`Drawing`] of a [`DrawTransformed`].
pub trait DrawingTransformedExt: Sized {
    /// At least 1: see [`DrawTransformed::subdivisions`].
    fn subdivisions(self, subdivisions: usize) -> Self;
    fn get_subdivisions(&self) -> usize;
}
impl<D, T, V, St> DrawingTransformedExt for Drawing<'_, D, DrawTransformed<T, V>, St>
where
    D: GraphicsDrawer,
    T: TransformPoint<float, 2>,
    V: Drawable<ImmediateRenderBuilder>,
    St: DrawState<D>,
{
    #[inline]
    fn subdivisions(self, subdivisions: usize) -> Self {
        self.map_shape(|transformed| transformed.with_subdivisions(subdivisions))
    }
    #[inline]
    fn get_subdivisions(&self) -> usize {
        self.get_shape().subdivisions
    }
}

/// Adds the triangle `a, b, c` cut in `cuts²` triangles, with the same winding.
fn subdivide(a: Vertex, b: Vertex, c: Vertex, cuts: usize, vertices: &mut Vec<Vertex>, indices: &mut Vec<VertexIndex>) {
    let first = vertices.len();
    // Row `i` goes from the side `a c` to the side `b c`, with `cuts - i + 1` points: the last row is `c`.
    let coef = |i: usize, of: usize| if of == 0 { 0. } else { i as Gfloat / of as Gfloat };
    for i in 0..=cuts {
        let (left, right) = (a.lerp_unclamped(c, coef(i, cuts)), b.lerp_unclamped(c, coef(i, cuts)));
        for j in 0..=cuts - i {
            vertices.push(left.lerp_unclamped(right, coef(j, cuts - i)));
        }
    }
    // The point `j` of the row `i`: the rows before it have `cuts + 1`, `cuts`, ... points.
    let index = |i: usize, j: usize| (first + i * (cuts + 1) - i * i.saturating_sub(1) / 2 + j) as VertexIndex;
    for i in 0..cuts {
        for j in 0..cuts - i {
            indices.extend([index(i, j), index(i, j + 1), index(i + 1, j)]);
            if j + 1 < cuts - i {
                indices.extend([index(i, j + 1), index(i + 1, j + 1), index(i + 1, j)]);
            }
        }
    }
}
