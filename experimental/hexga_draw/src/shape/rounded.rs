//! A rectangle with round corners ([`RoundedRect`]), a pill, and a part of a ring or of a disc ([`DrawArc`]).
use super::*;

/// A rectangle with round corners, filled in the current color. Its edges with a [`DrawOutline`]. A radius of half its smallest
/// side, or more, gives a pill: a half circle on each of its shortest sides ([`Self::pill`]).
///
/// ```ignore
/// Draw.rounded_rect().rect(rect2(0., 0., 4., 2.)).radius(0.3).color(Color::BLUE);
/// Draw.outline(RoundedRect::pill(rect2(0., 0., 4., 2.))).thickness(0.05);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RoundedRect {
    pub rect: Rect2,
    /// The radius of its corners: at most half of its smallest side.
    pub radius: float,
}
impl RoundedRect {
    pub const fn new(rect: Rect2, radius: float) -> Self {
        Self { rect, radius }
    }
    /// Round ends: a half circle on each of its shortest sides.
    pub const fn pill(rect: Rect2) -> Self {
        Self::new(rect, float::INFINITY)
    }
    /// The points of its edge, counterclockwise, each corner an arc of `segments` (see [`SegmentPrecision`]: from its size on the screen
    /// with [`SegmentPrecision::AUTO`]).
    pub fn points_in<D: Drawer + ?Sized>(&self, drawer: &D, segments: SegmentPrecision) -> Vec<GVec2> {
        let (min, max): (GVec2, GVec2) = (self.rect.min_corner().cast_into(), self.rect.max_corner().cast_into());
        let size = max - min;
        let radius = (self.radius as Gfloat).min(size.x / 2.).min(size.y / 2.).max(0.);
        if radius <= 0. {
            return vec![min, gvec2(max.x, min.y), max, gvec2(min.x, max.y)];
        }
        let quarter = Gfloat::HALF_PI;
        let steps = segments.for_arc(drawer, radius as float, quarter as float, 1);
        // From the top right corner, counterclockwise.
        let centers = [gvec2(max.x - radius, max.y - radius), gvec2(min.x + radius, max.y - radius), gvec2(min.x + radius, min.y + radius), gvec2(max.x - radius, min.y + radius)];
        let mut points = Vec::with_capacity(4 * (steps + 1));
        for (corner, center) in centers.into_iter().enumerate() {
            for step in 0..=steps {
                let angle = quarter * (corner as Gfloat + step as Gfloat / steps as Gfloat);
                points.push(center + gvec2(angle.cos(), angle.sin()) * radius);
            }
        }
        points
    }
}
impl<D: Drawer> Drawable<D> for RoundedRect {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let points = self.points_in(drawer, SegmentPrecision::AUTO);
        let color = drawer.mixed_color();
        drawer.fill_polygon(&points, color);
    }
}
/// Closed.
impl Outline for RoundedRect {
    type Precision = float;
    fn outline_in<D: Drawer>(&self, drawer: &D, segments: SegmentPrecision) -> Vec<OutlinePath> {
        vec![OutlinePath::closed(self.points_in(drawer, segments))]
    }
}

/// A part of a ring around `center`, in the current color: from the angle `start` to `end`, in radians from the axis `x` toward
/// the axis `y`. [`Self::inner`] is the part of the radius that is empty: `0` for a part of a disc (a pie), near `1` for a thin
/// ring.
///
/// ```ignore
/// // A quarter of a ring, a fifth of its radius wide.
/// Draw.arc().center(vec2(0., 0.)).radius(Vec2::splat(1.)).angles(0., TAU / 4.).inner(0.8);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawArc {
    pub center: Vec2,
    /// On each axis: an arc of an ellipse.
    pub radius: Vec2,
    /// The part of the radius that is empty, from `0` (a pie) to `1`.
    pub inner: float,
    pub start: float,
    pub end: float,
    pub segments: SegmentPrecision,
}
impl DrawArc {
    /// A part of a disc: [`Self::with_inner`] for a part of a ring.
    pub const fn new(center: Vec2, radius: Vec2, start: float, end: float) -> Self {
        Self { center, radius, inner: 0., start, end, segments: SegmentPrecision::AUTO }
    }
    pub const fn with_inner(self, inner: float) -> Self {
        Self { inner, ..self }
    }
    pub fn with_segments(self, segments: impl Into<SegmentPrecision>) -> Self {
        Self { segments: segments.into(), ..self }
    }
}
impl<D: Drawer> Drawable<D> for DrawArc {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        if self.start == self.end {
            return;
        }
        let color = drawer.mixed_color().cast_into();
        let (center, radius): (GVec2, GVec2) = (self.center.cast_into(), self.radius.cast_into());
        let segments = self.segments.for_arc(drawer, self.radius.x.abs().max(self.radius.y.abs()), self.end - self.start, 1);
        let inner = self.inner.clamp(0., 1.) as Gfloat;
        let at = |angle: Gfloat, scale: Gfloat| center + gvec2(angle.cos() * radius.x, angle.sin() * radius.y) * scale;
        let vertex = |pos: GVec2| Vertex::new().with_position(pos.with_z(0.)).with_color(color);
        let (start, end) = (self.start as Gfloat, self.end as Gfloat);
        // Each step: a point on the outer edge, then one on the inner edge (or the center).
        let vertices = (0..=segments).flat_map(|i| {
            let angle = start + (end - start) * i as Gfloat / segments as Gfloat;
            [vertex(at(angle, 1.)), vertex(at(angle, inner))]
        });
        // Counterclockwise whatever the direction of the arc: the other side isn't visible.
        let turn = (end - start) * radius.x * radius.y;
        let indices = (0..segments as VertexIndex).flat_map(|i| {
            let (outer, inside, next_outer, next_inside) = (i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 3);
            match turn > 0. {
                true => [inside, outer, next_outer, inside, next_outer, next_inside],
                false => [inside, next_outer, outer, inside, next_inside, next_outer],
            }
        });
        drawer.extend_indexed_with_textures([None; MAX_TEXTURES], vertices, indices);
    }
}

/// Draws a [`RoundedRect`] with any [`Drawer`]: `Draw.rounded_rect().rect(rect).radius(0.1)`.
pub trait DrawRoundedRectExt: Drawer + Sized {
    /// A filled rectangle with round corners, from `(0, 0)` to `(1, 1)` by default, its radius a quarter of its side.
    #[inline]
    fn rounded_rect(&mut self) -> Drawing<'_, Self, RoundedRect> {
        self.shape(RoundedRect::new(Rect2::SIZED_ONE, 0.25))
    }
}
impl<D: Drawer> DrawRoundedRectExt for D {}
impl<D: Drawer, T: DrawState<D>> Drawing<'_, D, RoundedRect, T> {
    /// Round ends, whatever its size: see [`RoundedRect::pill`].
    #[inline]
    pub fn pill(self) -> Self {
        self.map_shape(|shape| RoundedRect::pill(shape.rect))
    }
}
drawing_properties! {
    impl[] RoundedRect<> {
        rect(Rect2), map_rect, get_rect: Rect2 = |shape| shape.rect;
        /// The radius of its corners: at most half of its smallest side.
        radius(float), map_radius, get_radius: float = |shape| shape.radius;
    }
}

/// Draws a [`DrawArc`] with any [`Drawer`]: `Draw.arc().center(center).radius(radius).angles(0., TAU / 4.)`.
pub trait DrawArcExt: Drawer + Sized {
    /// A part of a disc, or of a ring ([`DrawArc::with_inner`]): the whole disc of radius `1` on the origin by default.
    #[inline]
    fn arc(&mut self) -> Drawing<'_, Self, DrawArc> {
        self.shape(DrawArc::new(Vec2::ZERO, Vec2::ONE, 0., float::TAU))
    }
}
impl<D: Drawer> DrawArcExt for D {}
impl<D: Drawer, T: DrawState<D>> Drawing<'_, D, DrawArc, T> {
    /// In radians, from the axis `x` toward the axis `y`.
    #[inline]
    pub fn angles(self, start: float, end: float) -> Self {
        self.map_shape(|arc| DrawArc { start, end, ..arc })
    }
    /// Its start and its end, in radians.
    #[inline]
    pub fn get_angles(&self) -> (float, float) {
        (self.get_shape().start, self.get_shape().end)
    }
}
drawing_properties! {
    impl[] DrawArc<> {
        center(Vec2), map_center, get_center: Vec2 = |shape| shape.center;
        /// On each axis: `Vec2::splat` for a part of a circle.
        radius(Vec2), map_radius, get_radius: Vec2 = |shape| shape.radius;
        /// The part of the radius that is empty, from `0` (a pie) to `1`.
        inner(float), map_inner, get_inner: float = |shape| shape.inner;
        /// How its curves are cut in segments: a number, or [`SegmentPrecision::AUTO`].
        segments(impl Into<SegmentPrecision>), map_segments, get_segments: SegmentPrecision = |shape| shape.segments;
    }
}
