//! The inside of a closed line, convex or not: [`DrawPolygon`].
use super::*;

/// The inside of anything with an [`Outline`], filled with the current color or with textures: some points, a closed
/// [`Trajectory`] (a polygon with its corners, a closed curve), a circle... Convex or not, whatever its winding. An open line is closed.
///
/// Each line of the outline is filled alone: no hole. If a line crosses itself, its inside isn't exact.
///
/// A texture is stretched on the rectangle around it, or on [`Self::frame`]: seamless, repeated every [`Self::with_tile`], with a
/// repeating sampler.
///
/// ```ignore
/// let polygon = Trajectory::polygon([vec2(0., 0.), vec2(4., 0.), vec2(1., 1.), vec2(0., 4.)]).with_corner(TrajectoryCorner::Round(0.2));
/// Draw.polygon(&polygon).tile(vec2(0.5, 0.5)).texture(&rock).with(Sampler::LINEAR.with_address(SamplerAddress::Repeat));
/// Draw.outline(&polygon).thickness(0.02);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawPolygon<S> {
    pub shape: S,
    /// The rectangle the textures are stretched on, whatever the size of the shape: outside of it, they are read like their sampler
    /// says (ex: repeated). `None`: the rectangle around the shape.
    pub frame: Option<Rect2>,
    /// The segments of the curves of the shape.
    pub segments: SegmentPrecision,
}
impl<S> DrawPolygon<S> {
    pub const fn new(shape: S) -> Self {
        Self { shape, frame: None, segments: SegmentPrecision::AUTO }
    }
    /// See [`Self::frame`].
    pub fn with_frame(self, frame: impl Into<Option<Rect2>>) -> Self {
        Self { frame: frame.into(), ..self }
    }
    /// The textures are `size` big, from the origin: the shapes with the same tile are seamless together. The sampler has to repeat
    /// them.
    pub fn with_tile(self, size: Vec2) -> Self {
        self.with_frame(Rect2::new(Vec2::ZERO, size))
    }
    pub fn with_segments(self, segments: impl Into<SegmentPrecision>) -> Self {
        Self { segments: segments.into(), ..self }
    }
}

impl<D: Drawer, S: Outline> Drawable<D> for DrawPolygon<S> {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.draw_textured_in(&[DrawTexture::NONE; MAX_TEXTURES], drawer);
    }
}
impl<S: Outline> DrawShape for DrawPolygon<S> {
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, renderer: &mut D) {
        let color = renderer.mixed_color().cast_into();
        for path in self.shape.outline_in(renderer, self.segments) {
            let points = path.points;
            let indices = polygon_indices(&points);
            if indices.is_empty() {
                continue;
            }
            let (pos, size) = match self.frame {
                Some(frame) => (frame.pos.cast_into(), frame.size.cast_into()),
                None => {
                    let (min, max) = points.iter().fold((points[0], points[0]), |(min, max), pos| {
                        (gvec2(Gfloat::min(min.x, pos.x), Gfloat::min(min.y, pos.y)), gvec2(Gfloat::max(max.x, pos.x), Gfloat::max(max.y, pos.y)))
                    });
                    (min, max - min)
                }
            };
            let vertices = points.iter().map(|point| {
                // The top of a texture is up.
                let local = UV::new((point.x - pos.x) / size.x, 1. - (point.y - pos.y) / size.y);
                Vertex { pos: point.with_z(0.), color, uv: std::array::from_fn(|t| textures[t].uv_of(local)) }
            });
            renderer.extend_indexed_with_textures(textures.each_ref().map(DrawTexture::texture), vertices, indices);
        }
    }
}

/// Draws a [`DrawPolygon`] with any [`Drawer`]: `Draw.polygon(&points).color(Color::RED)`.
pub trait DrawPolygonExt: Drawer + Sized {
    /// The inside of `shape`: some points, a closed trajectory, anything with an [`Outline`]. Convex or not.
    #[inline]
    fn polygon<S: Outline>(&mut self, shape: S) -> Drawing<'_, Self, DrawPolygon<S>> {
        self.shape(DrawPolygon::new(shape))
    }
}
impl<D: Drawer> DrawPolygonExt for D {}
impl<D: Drawer, S: Outline, T: DrawState<D>> Drawing<'_, D, DrawPolygon<S>, T> {
    /// The textures are `size` big, from the origin: see [`DrawPolygon::with_tile`].
    #[inline]
    pub fn tile(self, size: Vec2) -> Self {
        self.map_shape(|polygon| polygon.with_tile(size))
    }
}
drawing_properties! {
    impl[S: Outline] DrawPolygon<S> {
        /// The rectangle the textures are stretched on: see [`DrawPolygon::frame`].
        frame(impl Into<Option<Rect2>>), map_frame, get_frame: Option<Rect2> = |shape| shape.frame;
        /// How its curves are cut in segments: a number, or [`SegmentPrecision::AUTO`].
        segments(impl Into<SegmentPrecision>), map_segments, get_segments: SegmentPrecision = |shape| shape.segments;
    }
}

/// The triangles of a polygon, counterclockwise: the other side isn't visible.
pub(crate) fn polygon_indices(points: &[GVec2]) -> Vec<VertexIndex> {
    if points.len() < 3 {
        return Vec::new();
    }
    if !points.is_convex() {
        return points.triangulate().into_iter().flatten().map(|i| i as VertexIndex).collect();
    }
    let mut indices = Vec::with_capacity((points.len() - 2) * 3);
    triangulate_convex(points, 0, points.len() - 1, points.signed_area() < 0., &mut indices);
    indices
}

/// The triangles of the convex polygon `points[first..=last]`: the largest one on the edge from `first` to `last`, then the ones
/// of what is left on its two other sides. A round corner is cut from its middle: a fan would make long and thin triangles, all
/// from the same point.
fn triangulate_convex(points: &[GVec2], first: usize, last: usize, clockwise: bool, indices: &mut Vec<VertexIndex>) {
    if last - first < 2 {
        return;
    }
    let (from, edge) = (points[first], points[last] - points[first]);
    let height = |i: usize| edge.cross(points[i] - from).abs();
    // The one in the middle if they are all the same: `first` and `last` at the same place.
    let middle = (first + last) / 2;
    let farthest = (first + 1..last).fold(middle, |best, i| if height(i) > height(best) { i } else { best });
    let [a, b, c] = [first, farthest, last].map(|i| i as VertexIndex);
    indices.extend(if clockwise { [a, c, b] } else { [a, b, c] });
    triangulate_convex(points, first, farthest, clockwise, indices);
    triangulate_convex(points, farthest, last, clockwise, indices);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_triangles_of_a_convex_polygon_cover_it_once() {
        // A pill: two half circles, the first point repeated at the end.
        let mut points: Vec<GVec2> = (0..=32)
            .map(|i| {
                let angle = i as Gfloat / 32. * Gfloat::TAU;
                gvec2(angle.cos() + if (8..24).contains(&i) { -3. } else { 3. }, angle.sin())
            })
            .collect();
        for clockwise in [false, true] {
            if clockwise {
                points.reverse();
            }
            let mut indices = Vec::new();
            triangulate_convex(&points, 0, points.len() - 1, clockwise, &mut indices);
            assert_eq!(indices.len(), (points.len() - 2) * 3);
            let areas: Vec<Gfloat> = indices
                .chunks(3)
                .map(|t| {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| points[i as usize]);
                    (b - a).cross(c - a) / 2.
                })
                .collect();
            // Counterclockwise, and as large as the polygon in total.
            assert!(areas.iter().all(|area| *area > -0.0001));
            let area: Gfloat = (0..points.len()).map(|i| points[i].cross(points[(i + 1) % points.len()])).sum::<Gfloat>().abs() / 2.;
            assert!((areas.iter().sum::<Gfloat>() - area).abs() < 0.001);
        }
    }

    #[test]
    fn the_textures_are_stretched_on_the_frame() {
        let shape = [vec2(0., 0.), vec2(4., 0.), vec2(1., 1.), vec2(0., 2.)];
        let uvs = |polygon: DrawPolygon<[Vec2; 4]>| {
            let mut recorder = crate::tests::Recorder::pixels_per_unit(100.);
            polygon.draw_in(&mut recorder);
            recorder.vertices.iter().map(|vertex| (vertex.uv[0].x, vertex.uv[0].y)).collect::<Vec<_>>()
        };
        // The rectangle around it, the top of the texture up.
        assert_eq!(uvs(DrawPolygon::new(shape)), [(0., 1.), (1., 1.), (0.25, 0.5), (0., 0.)]);
        assert_eq!(uvs(DrawPolygon::new(shape).with_tile(vec2(2., 1.))), [(0., 1.), (2., 1.), (0.5, 0.), (0., -1.)]);
    }
}
