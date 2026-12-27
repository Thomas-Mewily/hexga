//! Drawing along a trajectory ([`ITrajectory`]): its line ([`Curve`], with [`DrawOutline`]), any shape on its points
//! ([`DrawOn`]), a texture bent along it ([`DrawAlong`]).
use super::*;

/// Where the copies of a [`DrawOn`] are along its trajectory.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum Spread {
    /// One, at this distance from the start (the laps after the first one included).
    At(float),
    /// That many, the same distance between them on a lap: at its start and at its end if it is open, and its end left out if it
    /// is closed (it is its start).
    Count(usize),
    /// One every this distance on a lap, from its start.
    Every(float),
    /// Side by side on a lap, each one as long as the size of the shape (its `x`): as many as fit, the gap between them
    /// shared out so they cover the lap.
    #[default]
    Fit,
}

/// Any shape drawn on points of a trajectory: a circle, a texture, a text... It is drawn around its origin, which is moved on
/// the trajectory, its `x` turned along the tangent there and its `y` along the normal.
///
/// Where it is from that point: [`Self::align`] times half its [`Self::size`] (`(0, 0)` centered on it, `(0, 1)` on it on the
/// side of the normal, `(-1, 0)` before it...). How many there are: [`Self::spread`].
///
/// Each one is drawn with its own matrix (pushed then popped): a draw call each. To bend a texture with the trajectory, see
/// [`DrawAlong`].
///
/// ```ignore
/// // A circle every 0.1 along the curve.
/// Draw.on(&trajectory).drawn(Circle::new(Vec2::ZERO, 0.02)).spread(Spread::Every(0.1));
/// // Rocks side by side, on the curve.
/// let rock = Rect2::new_centered(Vec2::ZERO, vec2(0.1, 0.1)).with_texture(&rock);
/// Draw.on(&trajectory).drawn(rock).size(vec2(0.1, 0.1)).align(vec2(0., 1.));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawOn<P, S> {
    pub trajectory: P,
    /// Drawn around its origin.
    pub shape: S,
    pub spread: Spread,
    /// Added to the distance of each copy. On a closed trajectory ([`ITrajectory::is_lap_closed`]), they go around (to make them move along it); on an open
    /// one, the ones past its ends aren't drawn.
    pub offset: float,
    /// The size of the shape, around its origin: [`Self::align`] moves it by half of it, and [`Spread::Fit`] puts them side by
    /// side.
    pub size: Vec2,
    /// Where the shape is from its point, times half [`Self::size`]: `x` along the tangent (`1` after it), `y` along the normal
    /// (`1` on the side of the normal, `-1` on the other side).
    pub align: Vec2,
    /// How it turns with the trajectory: `1` its `x` along the tangent, `0` not turned (its `y` up), between them a part of the
    /// angle.
    pub turn: float,
}

impl<P, S> DrawOn<P, S> {
    /// Side by side on `trajectory` ([`Spread::Fit`], so give it a [`Self::size`]), turned with it, centered on it.
    pub const fn new(trajectory: P, shape: S) -> Self {
        Self { trajectory, shape, spread: Spread::Fit, offset: 0., size: Vec2::ZERO, align: Vec2::ZERO, turn: 1. }
    }
    /// One, at `distance` from the start.
    pub fn at(trajectory: P, shape: S, distance: float) -> Self {
        Self::new(trajectory, shape).with_spread(Spread::At(distance))
    }
    pub fn with_spread(self, spread: Spread) -> Self {
        Self { spread, ..self }
    }
    /// That many on a lap: see [`Spread::Count`].
    pub fn with_count(self, count: usize) -> Self {
        self.with_spread(Spread::Count(count))
    }
    /// One every `spacing` on a lap: see [`Spread::Every`].
    pub fn with_every(self, spacing: float) -> Self {
        self.with_spread(Spread::Every(spacing))
    }
    pub fn with_offset(self, offset: float) -> Self {
        Self { offset, ..self }
    }
    pub fn with_size(self, size: Vec2) -> Self {
        Self { size, ..self }
    }
    /// `(0, 0)` centered on its point, `(0, 1)` on it on the side of the normal: see [`Self::align`].
    pub fn with_align(self, align: Vec2) -> Self {
        Self { align, ..self }
    }
    /// `1` turned with the trajectory, `0` not turned: see [`Self::turn`].
    pub fn with_turn(self, turn: float) -> Self {
        Self { turn, ..self }
    }
    pub fn with_shape<S2>(self, shape: S2) -> DrawOn<P, S2> {
        let Self { trajectory, shape: _, spread, offset, size, align, turn } = self;
        DrawOn { trajectory, shape, spread, offset, size, align, turn }
    }
}

impl<P: ITrajectory<float, 2>, S> DrawOn<P, S> {
    /// Calls `f` with the distance of each copy, from the start of the trajectory.
    pub fn for_each_distance(&self, mut f: impl FnMut(float)) {
        let lap = self.trajectory.lap_length();
        let closed = self.trajectory.is_lap_closed();
        let place = |distance: float| -> Option<float> {
            let distance = distance + self.offset;
            if lap <= 0. {
                None
            } else if closed {
                Some(distance.rem_euclid(lap))
            } else {
                let margin = lap * 1e-5;
                (distance >= -margin && distance <= lap + margin).then(|| distance.clamp(0., lap))
            }
        };
        match self.spread {
            // Around a closed lap: the same point.
            Spread::At(distance) => f(if closed && lap > 0. { (distance + self.offset).rem_euclid(lap) } else { distance + self.offset }),
            Spread::Count(0) => {}
            Spread::Count(count) => {
                let gaps = if closed || count == 1 { count } else { count - 1 };
                for i in 0..count {
                    place(lap * i as float / gaps as float).map(&mut f);
                }
            }
            Spread::Every(spacing) => {
                if spacing <= 0. || lap <= 0. {
                    return;
                }
                let ratio = lap / spacing;
                // On a closed one, the last one isn't on the first one.
                let count = if closed { (ratio - 1e-4).ceil() as usize } else { (ratio + 1e-4).floor() as usize + 1 };
                for i in 0..count {
                    place(spacing * i as float).map(&mut f);
                }
            }
            Spread::Fit => {
                if self.size.x <= 0. || lap <= 0. {
                    return;
                }
                let count = Ord::max((lap / self.size.x).round() as usize, 1);
                let each = lap / count as float;
                for i in 0..count {
                    place(each * (i as float + 0.5)).map(&mut f);
                }
            }
        }
    }

    /// The matrix that moves the origin of the shape to where it is drawn at `distance` (multiplied with the current one).
    pub fn matrix_at(&self, distance: float) -> Mat4 {
        let sample = self.trajectory.sample(distance);
        let angle = if sample.tangent == Vec2::ZERO { 0.0.radian() } else { sample.angle() * self.turn };
        let (sin, cos) = angle.sin_cos();
        let (x, y) = (vec2(cos, sin), vec2(-sin, cos));
        let offset = self.align * self.size / 2.;
        let pos = sample.pos + x * offset.x + y * offset.y;
        let mut matrix = Mat4::IDENTITY;
        matrix[0][0] = x.x;
        matrix[0][1] = x.y;
        matrix[1][0] = y.x;
        matrix[1][1] = y.y;
        matrix[3][0] = pos.x;
        matrix[3][1] = pos.y;
        matrix
    }
}

impl<D: Drawer, P: ITrajectory<float, 2>, S: Drawable<D>> Drawable<D> for DrawOn<P, S> {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.for_each_distance(|distance| {
            let matrix = drawer.matrix() * self.matrix_at(distance);
            drawer.push_matrix(matrix);
            self.shape.draw_in(drawer);
            drawer.pop_matrix();
        });
    }
}

/// A trajectory as a line: its [`Outline`], cut at its jumps. Drawn with [`DrawOutline`] (its thickness, its color, its
/// [`DrawOutline::align`]: `1` on the side of its normal).
///
/// ```ignore
/// Draw.outline(Curve::new(&trajectory)).thickness(0.02);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Curve<P> {
    pub trajectory: P,
    /// The part drawn, from the start of a lap. `None`: a lap.
    pub range: Option<(float, float)>,
}
impl<P> Curve<P> {
    pub const fn new(trajectory: P) -> Self {
        Self { trajectory, range: None }
    }
    /// Only from `from` to `to`, from the start of a lap.
    pub fn with_range(self, from: float, to: float) -> Self {
        Self { range: Some((from, to)), ..self }
    }
}

impl<P: ITrajectory<float, 2>> Outline for Curve<P> {
    type Precision = float;
    /// With [`SegmentSpacing::Even`], a point every 4 pixels of its length on the screen. With the others, only where it turns.
    fn outline_in<D: Drawer>(&self, drawer: &D, segments: SegmentPrecision) -> Vec<OutlinePath> {
        let lap = self.trajectory.lap_length();
        let (from, to) = self.range.unwrap_or((0., lap));
        let (from, to) = (from.clamp(0., lap), to.clamp(0., lap));
        let length = to - from;
        if length <= 0. {
            return Vec::new();
        }
        let count = segments.for_length(drawer, length, 4., 1);
        // Just before a jump: at the jump, the trajectory is already somewhere else.
        let before_jump = float::max(length * 1e-5, 1e-6);
        let mut paths = Vec::new();
        let mut start = from;
        loop {
            let jump = self.trajectory.next_jump(start).filter(|jump| *jump < to);
            let end = jump.unwrap_or(to);
            let last = if jump.is_some() { end - before_jump } else { end };
            let segments = match segments.spacing {
                // The same length on both sides of a jump.
                SegmentSpacing::Even => SegmentPrecision::exactly(count).with_spacing(SegmentSpacing::Even),
                SegmentSpacing::Curvature | SegmentSpacing::CurvatureSquared => segments,
            };
            let cuts = segments.part((end - start) / length).cuts(drawer, (start, last), 4., 0., |distance| self.trajectory.lap_sample(distance).tangent);
            let points = cuts.into_iter().map(|distance| self.trajectory.lap_sample(distance).pos.cast_into()).collect();
            paths.push(OutlinePath::open(points));
            match jump {
                Some(jump) => start = jump,
                None => break,
            }
        }
        // A whole lap that ends where it starts: closed.
        if let [path] = &mut paths[..] {
            let (first, last) = (path.points[0], path.points[path.points.len() - 1]);
            if self.range.is_none() && path.points.len() > 3 && (first - last).length() <= (length / count as float * 1e-3) as Gfloat {
                path.points.pop();
                path.closed = true;
            }
        }
        paths
    }
}

/// A texture bent along a trajectory (or a quad in the current color): its length along it, its height across it.
///
/// Its points are on the trajectory from `distance - size.x / 2` to `distance + size.x / 2`, each one going across along the
/// normal of the trajectory there (see [`Self::bend`]). So it is a deformed quad, cut in [`Self::splits`] parts.
///
/// ```ignore
/// // A rock rolling on a curve.
/// Draw.along(&trajectory).distance(distance).size(vec2(0.2, 0.2)).align(1.).texture(&rock);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawAlong<P> {
    pub trajectory: P,
    /// Where its middle is, from the start of the trajectory.
    pub distance: float,
    /// Its length along the trajectory (`x`), and its height across it (`y`).
    pub size: Vec2,
    /// How many times it is cut along its length. `Count(0)`: one quad, its 4 corners on the trajectory (its sides straight).
    /// By default, where the trajectory turns.
    pub splits: SegmentPrecision,
    /// How its sides follow the trajectory: `1` along its normal (bent with it), `0` straight up (the `y` axis, the one of the
    /// texture), between them a mix.
    pub bend: float,
    /// Where it is across the trajectory: `0` centered on it, `1` on it (its bottom on the trajectory, on the side of the normal),
    /// `-1` under it (its top on the trajectory).
    pub align: float,
}

impl<P> DrawAlong<P> {
    /// Its middle at `distance` along `trajectory`, bent with it, centered on it.
    pub const fn new(trajectory: P, distance: float, size: Vec2) -> Self {
        Self { trajectory, distance, size, splits: SegmentPrecision::AUTO, bend: 1., align: 0. }
    }
    /// All along a lap of `trajectory`, `height` across it: a road, the edge of a polygon... Its texture is stretched on the whole
    /// lap, or repeated: [`Self::with_texture_every`].
    pub fn whole(trajectory: P, height: float) -> Self
    where
        P: ITrajectory<float, 2>,
    {
        let length = trajectory.lap_length();
        Self::new(trajectory, length / 2., vec2(length, height))
    }
    /// With a texture repeated along it, about every `length`: a bit more or less, to have a whole number of them. The sampler has to
    /// repeat it, and it repeats a whole texture: not a region of one (a frame of a sprite sheet).
    ///
    /// ```ignore
    /// let repeat = Sampler::NEAREST.with_address(SamplerAddress::Repeat);
    /// Draw.along(&polygon).height(0.1).texture_every(0.1, &grass).with(repeat);
    /// ```
    pub fn with_texture_every<T: IntoDrawTexture>(self, length: float, texture: T) -> Textured<Self, T::Texture>
    where
        P: ITrajectory<float, 2>,
    {
        let count = if length > 0. { float::max((self.size.x / length).round(), 1.) } else { 1. };
        let mut texture = texture.into_draw_texture();
        texture.uv.size.x *= count as Gfloat;
        self.with_texture(texture)
    }
    /// How many times it is cut along its length (`0`: one quad), or a [`SegmentPrecision`].
    pub fn with_splits(self, splits: impl Into<SegmentPrecision>) -> Self {
        Self { splits: splits.into(), ..self }
    }
    /// `1` its sides along the normal of the trajectory, `0` straight up: see [`Self::bend`].
    pub fn with_bend(self, bend: float) -> Self {
        Self { bend, ..self }
    }
    /// `0` centered on the trajectory, `1` on it, `-1` under it: see [`Self::align`].
    pub fn with_align(self, align: float) -> Self {
        Self { align, ..self }
    }
    pub fn with_distance(self, distance: float) -> Self {
        Self { distance, ..self }
    }
}

/// A corner of a triangle of a [`DrawAlong`]: where it is ([`Self::pos`]), and from what, to move it, to color it...
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AlongPoint {
    /// How far along the trajectory, from its start.
    pub distance: float,
    /// The point of the trajectory there.
    pub middle: Vec2,
    /// The direction across the trajectory, on the side of its normal. Of length one, or longer at a sharp corner.
    pub across: Vec2,
    /// How far across.
    pub offset: float,
    /// Where it is in the [`DrawAlong`]: `x` from `0` at its start to `1` at its end, `y` from `0` at its bottom to `1` at its top.
    pub coef: Vec2,
}
impl AlongPoint {
    pub fn pos(&self) -> Vec2 {
        self.middle + self.across * self.offset
    }
    /// Closer to the trajectory, or farther. With a function of [`Self::coef`], the shape gets thinner at an end...
    ///
    /// Farther than the other side, its triangle turns over: only a counterclockwise one is visible.
    pub fn with_offset(self, offset: float) -> Self {
        Self { offset, ..self }
    }
    /// The uv of a texture stretched on the whole [`DrawAlong`].
    pub fn uv(&self) -> UV {
        UV::new(self.coef.x as Gfloat, 1. - self.coef.y as Gfloat)
    }
    /// To draw it, in this color.
    pub fn vertex(&self, color: Color) -> Vertex {
        let pos: GVec2 = self.pos().cast_into();
        Vertex::new().with_position(pos.with_z(0.)).with_color(color.cast_into()).with_uv(self.uv())
    }
}

impl<P: ITrajectory<float, 2>> DrawAlong<P> {
    /// The triangles that are drawn, counterclockwise: to build something else on the trajectory (thinner at an end, with a color that
    /// fades...), or to know what is in them ([`Triangle::is_inside`]).
    ///
    /// `drawer` isn't drawn on: how many there are depends on their size on it (see [`Self::splits`]).
    ///
    /// ```ignore
    /// // The trail of a sword: nothing at its start, whole at its end.
    /// for triangle in DrawAlong::new(&path, distance, vec2(0.5, 0.1)).with_splits(12..).triangles_in(&Draw) {
    ///     triangle.map_into(|p| p.with_offset(p.offset * p.coef.x).vertex(Color::WHITE.faded(p.coef.x))).draw();
    /// }
    /// ```
    pub fn triangles_in<D: Drawer>(&self, drawer: &D) -> impl Iterator<Item = Triangle<AlongPoint>> + use<P, D> {
        let mesh = self.mesh_in(drawer);
        (0..mesh.quads()).filter_map(move |i| mesh.quad(i).map(|quad| quad.map(|triangle| triangle.map_into(|i| mesh.point(i))))).flatten()
    }

    fn mesh_in<D: Drawer>(&self, drawer: &D) -> AlongMesh {
        let (bottom, top) = (self.size.y * (self.align - 1.) / 2., self.size.y * (self.align + 1.) / 2.);
        let up = vec2(0., 1.);

        // How many times it is cut: one quad more.
        let segments = self.splits.more(1);
        let start = self.distance - self.size.x * 0.5;
        let across = float::max(bottom.abs(), top.abs()) * self.bend.abs();
        // From its start: precise even far along the trajectory.
        let cuts = segments.cuts(drawer, (0., self.size.x), 8., across, |along| self.trajectory.sample(start + along).tangent);
        // Its sides there: its position, and the direction across it.
        let side = |along: float| {
            let sample = self.trajectory.sample(start + along);
            let across = (up + (sample.normal() - up) * self.bend).normalized_euclid();
            (sample.pos, if across == Vec2::ZERO { up } else { across })
        };
        // Where two lines `height` wide meet. Limited: it goes to the infinite when they fold back.
        let miter = |a: Vec2, b: Vec2| (a + b) / float::max(1. + a.dot(b), 0.25);
        // How far along the texture is a point of a miter, for each unit across it: the texture isn't skewed, it is cut by the corner.
        let slant = |across: Vec2, miter: Vec2| across.y * miter.x - across.x * miter.y;
        // Where, its position, across, its slant.
        let mut sides: Vec<(float, Vec2, Vec2, float)> = Vec::with_capacity(cuts.len());
        let corner_length = self.splits.corner_length(drawer, self.size.x);
        for along in cuts {
            let (pos, across) = side(along);
            // A sharp corner: its two sides are at the same place, like the corner of a frame.
            // Not twice in a row: the last side is already the one of a corner.
            let is_corner = matches!(sides[..], [.., before, last] if before.0 == last.0);
            if let Some((last, before, last_across, last_slant)) = sides.last_mut()
                && !is_corner
                && self.splits.spacing != SegmentSpacing::Even
                && along - *last <= corner_length
                && last_across.dot(across) < 0.95
            {
                let corner = miter(*last_across, across);
                (*last, *before, *last_slant) = ((*last + along) / 2., (*before + pos) / 2., slant(*last_across, corner));
                *last_across = corner;
                let after = (*last, *before, corner, slant(across, corner));
                sides.push(after);
                continue;
            }
            sides.push((along, pos, across, 0.));
        }
        // A whole closed lap: its start and its end meet too.
        let lap = self.trajectory.lap_length();
        if let [first, .., last] = &mut sides[..]
            && (self.size.x - lap).abs() <= lap * 1e-4
            && self.trajectory.is_lap_closed()
            && first.2.dot(last.2) > -0.99
        {
            let across = miter(first.2, last.2);
            (first.3, last.3) = (slant(first.2, across), slant(last.2, across));
            (first.2, last.2) = (across, across);
        }
        AlongMesh { sides, start, length: self.size.x, bottom, top }
    }
}

/// The sides of the quads of a [`DrawAlong`]: its points and its triangles are made from them when they are read.
struct AlongMesh {
    /// Its distance from the start, its position, the direction across it, its slant.
    sides: Vec<(float, Vec2, Vec2, float)>,
    start: float,
    length: float,
    bottom: float,
    top: float,
}
impl AlongMesh {
    /// Two for each side: at its bottom, then at its top.
    fn points(&self) -> impl Iterator<Item = AlongPoint> + '_ {
        (0..self.sides.len() as VertexIndex * 2).map(|i| self.point(i))
    }
    fn point(&self, i: VertexIndex) -> AlongPoint {
        let (along, middle, across, slant) = self.sides[i as usize / 2];
        let (offset, y) = if i % 2 == 0 { (self.bottom, 0.) } else { (self.top, 1.) };
        let x = if self.length == 0. { 0. } else { (along + slant * offset) / self.length };
        AlongPoint { distance: self.start + along, middle, across, offset, coef: vec2(x, y) }
    }
    fn quads(&self) -> usize {
        self.sides.len().saturating_sub(1)
    }
    /// The triangles from the side `i` to the next one. `None` between the two sides of a corner: they are at the same place.
    fn quad(&self, i: usize) -> Option<[TriangleVertexIndex; 2]> {
        if self.sides[i].0 == self.sides[i + 1].0 {
            return None;
        }
        // Counterclockwise, even where the trajectory turns back: the other side isn't visible.
        let counterclockwise = |[a, b, c]: [VertexIndex; 3]| {
            let [a, b, c] = [a, b, c].map(|i| self.point(i).pos());
            (b - a).cross(c - a) >= 0.
        };
        let i = i as VertexIndex;
        let (low, high, next_low, next_high) = (i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 3);
        Some([[low, next_low, next_high], [low, next_high, high]].map(|[a, b, c]| if counterclockwise([a, b, c]) { Triangle::new(a, b, c) } else { Triangle::new(a, c, b) }))
    }
}

impl<D: Drawer, P: ITrajectory<float, 2>> Drawable<D> for DrawAlong<P> {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        self.draw_textured_in(&[DrawTexture::NONE; MAX_TEXTURES], drawer);
    }
}

/// The texture goes from its left (the start of the part of the trajectory) to its right, from its bottom (`-align`) to its top.
impl<P: ITrajectory<float, 2>> DrawShape for DrawAlong<P> {
    /// With [`SegmentSpacing::Even`], a cut every 8 pixels of its length on the screen. With the others, only where the trajectory
    /// turns.
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, renderer: &mut D) {
        let color = renderer.mixed_color();
        let mesh = self.mesh_in(renderer);
        let vertices = mesh.points().map(|point| {
            let uv = point.uv();
            Vertex { uv: std::array::from_fn(|t| textures[t].uv_of(uv)), ..point.vertex(color) }
        });
        let indices = (0..mesh.quads()).filter_map(|i| mesh.quad(i)).flatten().flatten();
        renderer.extend_indexed_with_textures(textures.each_ref().map(DrawTexture::texture), vertices, indices);
    }
}

/// Draws a [`DrawOn`] with any [`Drawer`]: `Draw.on(&trajectory).drawn(circle).count(10)`.
pub trait DrawOnExt: Drawer + Sized {
    /// Copies of a drawable ([`Drawing::drawn`]) on the points of `trajectory`: see [`DrawOn`]. Nothing by default.
    #[inline]
    fn on<P: ITrajectory<float, 2>>(&mut self, trajectory: P) -> Drawing<'_, Self, DrawOn<P, ()>> {
        self.shape(DrawOn::new(trajectory, ()))
    }
}
impl<D: Drawer> DrawOnExt for D {}
impl<'a, D: Drawer, P: ITrajectory<float, 2>, S: Drawable<D>, T: DrawState<D>> Drawing<'a, D, DrawOn<P, S>, T> {
    /// What is drawn on each point, around its origin.
    #[inline]
    pub fn drawn<S2: Drawable<D>>(self, shape: S2) -> Drawing<'a, D, DrawOn<P, S2>, T> {
        self.map_shape(|on| on.with_shape(shape))
    }
    /// Only one, at `distance` from the start: see [`Spread::At`].
    #[inline]
    pub fn at(self, distance: float) -> Self {
        self.spread(Spread::At(distance))
    }
    /// See [`DrawOn::with_count`].
    #[inline]
    pub fn count(self, count: usize) -> Self {
        self.map_shape(|on| on.with_count(count))
    }
    /// See [`DrawOn::with_every`].
    #[inline]
    pub fn every(self, spacing: float) -> Self {
        self.map_shape(|on| on.with_every(spacing))
    }
}
drawing_properties! {
    impl[P: ITrajectory<float, 2>, S: Drawable<D>] DrawOn<P, S> {
        /// How many there are, and where.
        spread(Spread), map_spread, get_spread: Spread = |shape| shape.spread;
        /// Added to the distance of each copy: see [`DrawOn::offset`].
        offset(float), map_offset, get_offset: float = |shape| shape.offset;
        /// The size of the shape, around its origin: see [`DrawOn::size`].
        size(Vec2), map_size, get_size: Vec2 = |shape| shape.size;
        /// Where the shape is from its point, times half its size: see [`DrawOn::align`].
        align(Vec2), map_align, get_align: Vec2 = |shape| shape.align;
        /// `1` turned with the trajectory, `0` not turned: see [`DrawOn::turn`].
        turn(float), map_turn, get_turn: float = |shape| shape.turn;
    }
}

/// Draws a [`DrawAlong`] with any [`Drawer`]: `Draw.along(&trajectory).height(0.1).texture(&road)`.
pub trait DrawAlongExt: Drawer + Sized {
    /// A rectangle bent along `trajectory`, to stretch a texture on it: on a whole lap, `1` high, by default. See [`DrawAlong`].
    #[inline]
    fn along<P: ITrajectory<float, 2>>(&mut self, trajectory: P) -> Drawing<'_, Self, DrawAlong<P>> {
        self.shape(DrawAlong::whole(trajectory, 1.))
    }
}
impl<D: Drawer> DrawAlongExt for D {}
impl<'a, D: Drawer, P: ITrajectory<float, 2>, T: DrawState<D>> Drawing<'a, D, DrawAlong<P>, T> {
    /// With a texture repeated along it: see [`DrawAlong::with_texture_every`].
    #[inline]
    pub fn texture_every(self, length: float, texture: impl IntoDrawTexture<Texture = D::Texture>) -> Drawing<'a, D, Textured<DrawAlong<P>, D::Texture>, T> {
        self.map_shape(|along| along.with_texture_every(length, texture))
    }
}
drawing_properties! {
    impl[P: ITrajectory<float, 2>] DrawAlong<P> {
        /// Where its middle is, from the start of the trajectory.
        distance(float), map_distance, get_distance: float = |shape| shape.distance;
        /// Its length along the trajectory (`x`), and its height across it (`y`).
        size(Vec2), map_size, get_size: Vec2 = |shape| shape.size;
        /// Its height across the trajectory, its length unchanged.
        height(float), map_height, get_height: float = |shape| shape.size.y;
        /// How many times it is cut along its length (`0`: one quad), or a [`SegmentPrecision`].
        splits(impl Into<SegmentPrecision>), map_splits, get_splits: SegmentPrecision = |shape| shape.splits;
        /// `1` its sides along the normal of the trajectory, `0` straight up: see [`DrawAlong::bend`].
        bend(float), map_bend, get_bend: float = |shape| shape.bend;
        /// `0` centered on the trajectory, `1` on it, `-1` under it: see [`DrawAlong::align`].
        align(float), map_align, get_align: float = |shape| shape.align;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distances<P: ITrajectory<float, 2>>(on: DrawOn<P, ()>) -> Vec<float> {
        let mut distances = Vec::new();
        on.for_each_distance(|distance| distances.push((distance * 1000.).round() / 1000.));
        distances
    }

    #[test]
    fn spread_on_an_open_trajectory_includes_its_ends() {
        let segment = Segment::new(vec2(0., 0.), vec2(4., 0.));
        assert_eq!(distances(DrawOn::new(segment, ()).with_count(3)), [0., 2., 4.]);
        assert_eq!(distances(DrawOn::new(segment, ()).with_every(1.5)), [0., 1.5, 3.]);
        assert_eq!(distances(DrawOn::new(segment, ()).with_size(vec2(1., 1.))), [0.5, 1.5, 2.5, 3.5]);
        // Past its ends: not drawn.
        assert_eq!(distances(DrawOn::new(segment, ()).with_count(3).with_offset(1.)), [1., 3.]);
    }

    #[test]
    fn spread_on_a_closed_lap_goes_around() {
        let square = Rect2::new(vec2(0., 0.), vec2(1., 1.));
        // Its end is its start: left out.
        assert_eq!(distances(DrawOn::new(square, ()).with_count(4)), [0., 1., 2., 3.]);
        assert_eq!(distances(DrawOn::new(square, ()).with_every(1.)), [0., 1., 2., 3.]);
        assert_eq!(distances(DrawOn::new(square, ()).with_count(4).with_offset(3.5)), [3.5, 0.5, 1.5, 2.5]);
        assert_eq!(distances(DrawOn::at(square, (), -1.)), [3.]);
    }

    #[test]
    fn the_triangles_are_the_ones_drawn() {
        let recorder = recorder();
        // Going back to the left: its normal is down.
        let curve = Trajectory::from_points([vec2(0., 0.), vec2(2., 1.), vec2(3., 0.), vec2(1., -1.)]).with_interpolation(TrajectoryInterpolation::CatmullRom);
        let along = DrawAlong::whole(&curve, 0.2).with_align(1.);
        let triangles: Vec<_> = along.triangles_in(&recorder).collect();
        assert!(triangles.len() > 10);
        for triangle in &triangles {
            let [a, b, c] = triangle.points.map(|point| point.pos());
            assert!((b - a).cross(c - a) >= 0.);
            for point in triangle {
                assert!((point.middle - curve.sample(point.distance).pos).length() < 1e-4);
                assert!((point.offset - point.coef.y * 0.2).abs() < 1e-4 && (0. ..=1.).contains(&point.coef.x), "{point:?}");
            }
        }
        // What is on the side of the normal is in one of them, what is on the other side isn't.
        let middle = curve.sample(1.);
        let is_inside = |pos| triangles.iter().any(|triangle| triangle.map_into(|point| point.pos()).is_inside(pos));
        assert!(is_inside(middle.pos + middle.normal() * 0.1) && !is_inside(middle.pos - middle.normal() * 0.1));
        // The same corners as what is drawn.
        let mut drawn = self::recorder();
        along.draw_in(&mut drawn);
        for triangle in &triangles {
            for point in triangle {
                let vertex = point.vertex(Color::WHITE);
                assert!(drawn.vertices.iter().any(|drawn| drawn.pos == vertex.pos && drawn.uv[0] == vertex.uv[0]));
            }
        }
    }

    #[test]
    fn a_sharp_corner_is_a_miter() {
        let square = Trajectory::polygon([vec2(0., 0.), vec2(4., 0.), vec2(4., 4.), vec2(0., 4.)]);
        let mut recorder = recorder();
        DrawAlong::whole(&square, 0.2).draw_in(&mut recorder);
        // Two points for each side of a corner. The first corner is at both ends.
        let corners = [(0., 0.), (4., 0.), (4., 0.), (4., 4.), (4., 4.), (0., 4.), (0., 4.), (0., 0.)].map(|(x, y)| vec2(x, y));
        assert_eq!(recorder.vertices.len(), corners.len() * 2);
        for (i, corner) in corners.into_iter().enumerate() {
            let out = (corner - vec2(2., 2.)) / 2. * 0.1;
            for (vertex, pos) in recorder.vertices[i * 2..].iter().zip([corner + out, corner - out]) {
                let away = (gvec2(vertex.pos.x, vertex.pos.y) - gvec2(pos.x as Gfloat, pos.y as Gfloat)).length();
                assert!(away < 0.01, "{:?} for {pos:?}", vertex.pos);
            }
        }
        // The texture isn't skewed: along the first side, its uv follows `x`.
        for vertex in &recorder.vertices[..4] {
            assert!((vertex.uv[0].x - vertex.pos.x / 16.).abs() < 1e-3, "{:?}", vertex.uv[0]);
        }
    }

    #[test]
    fn a_tiny_turn_is_round_and_whole() {
        let recorder = recorder();
        for half in [0.03, 0.01, 0.004, 0.0015, 0.0004] {
            let curve = Trajectory::from_points([vec2(-1., -2.), vec2(-half, 0.), vec2(half, 0.), vec2(1., -2.)]).with_interpolation(TrajectoryInterpolation::CatmullRom);
            let middle = curve.lap_length() / 2.;
            let triangles = |spacing| DrawAlong::new(&curve, middle, vec2(1., 1.)).with_splits(spacing).triangles_in(&recorder).collect::<Vec<_>>();
            let (squared, curvature) = (triangles(SegmentSpacing::CurvatureSquared), triangles(SegmentSpacing::Curvature));
            assert!(squared.len() > curvature.len(), "{half}: {} and {}", squared.len(), curvature.len());
            // Around the tip, on its outer side: in a triangle, up to the height of the shape and not farther.
            for i in -10..=10 {
                let (sin, cos) = (i as float * 0.1).sin_cos();
                let is_inside = |away: float| squared.iter().any(|triangle| triangle.map_into(|point| point.pos()).is_inside(vec2(sin, cos) * away));
                assert!([0.1, 0.25, 0.4, 0.48].into_iter().all(is_inside) && !is_inside(0.55), "{half}: {i}");
            }
        }
    }

    /// One unit is 100 pixels.
    fn recorder() -> crate::tests::Recorder {
        crate::tests::Recorder::pixels_per_unit(100.)
    }

    #[test]
    fn auto_puts_its_points_where_it_turns() {
        let recorder = recorder();
        let points = |points: &[Vec2], segments| {
            let trajectory = Trajectory::from_points(points.iter().copied());
            Curve::new(&trajectory).outline_in(&recorder, segments).remove(0).points
        };
        // Straight: its two ends.
        assert_eq!(points(&[vec2(0., 0.), vec2(5., 0.)], SegmentPrecision::AUTO).len(), 2);
        assert_eq!(points(&[vec2(0., 0.), vec2(5., 0.)], SegmentPrecision::from(SegmentSpacing::Even)).len(), 126);
        // A corner: one point more, on it.
        let corner = points(&[vec2(0., 0.), vec2(5., 0.), vec2(5., 3.)], SegmentPrecision::AUTO);
        assert_eq!(corner.len(), 3, "{corner:?}");
        assert!((corner[1] - gvec2(5., 0.)).length() < 0.005);
    }

    #[test]
    fn the_corners_of_a_line_are_exact() {
        let recorder = recorder();
        for i in 0..200 {
            let x = i as float * 0.0137;
            let house = [vec2(x, 0.), vec2(x + 0.24, 0.), vec2(x + 0.24, 0.16), vec2(x + 0.12, 0.26), vec2(x, 0.16)];
            let points = Trajectory::polygon(house).outline_in(&recorder, SegmentPrecision::AUTO).remove(0).points;
            assert_eq!(points.len(), 5, "{points:?}");
        }
    }

    #[test]
    fn auto_is_close_to_the_curve_with_fewer_segments() {
        let recorder = recorder();
        // Almost straight, then a sharp turn.
        let curve = Trajectory::from_points([vec2(0., 0.), vec2(3., 0.1), vec2(6., 0.), vec2(6.2, 0.4), vec2(5.9, 0.7), vec2(3., 1.)]).with_interpolation(TrajectoryInterpolation::CatmullRom);
        let length = curve.lap_length();
        let tangent = |distance| curve.lap_sample(distance).tangent;
        let cuts = SegmentPrecision::AUTO.cuts(&recorder, (0., length), 8., 0., tangent);
        let even = SegmentPrecision::from(SegmentSpacing::Even).cuts(&recorder, (0., length), 8., 0., tangent);
        assert!(cuts.len() * 2 < even.len(), "{} and {}", cuts.len(), even.len());
        assert!(cuts.windows(2).all(|pair| pair[0] < pair[1]) && cuts[0] == 0. && cuts[cuts.len() - 1] == length);
        // The segments of the sharp turn are shorter.
        let lengths: Vec<float> = cuts.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let (shortest, longest) = lengths.iter().fold((float::MAX, 0. as float), |(a, b), length| (a.min(*length), b.max(*length)));
        assert!(longest > shortest * 4., "{lengths:?}");
        // Each one is less than half a pixel away from the curve.
        for pair in cuts.windows(2) {
            let (a, b) = (curve.lap_sample(pair[0]).pos, curve.lap_sample(pair[1]).pos);
            for i in 1..10 {
                let pos = curve.lap_sample(pair[0] + (pair[1] - pair[0]) * i as float / 10.).pos;
                let away = Segment::new(a, b).lap_nearest(pos).distance_to;
                assert!(away * 100. < 0.5, "{away}");
            }
        }
        // Wider, a turn is seen more: more segments. Less detailed: fewer.
        assert!(SegmentPrecision::AUTO.cuts(&recorder, (0., length), 8., 0.3, tangent).len() > cuts.len());
        // At least the fewest asked.
        assert_eq!(SegmentPrecision::from(5..).cuts(&recorder, (0., 1.), 8., 0., |_| vec2(1., 0.)).len(), 6);
    }

    #[test]
    fn the_count_stays_in_its_limits() {
        let recorder = recorder();
        let curve = Trajectory::from_points([vec2(0., 0.), vec2(3., 0.1), vec2(6., 0.), vec2(6.2, 0.4), vec2(5.9, 0.7), vec2(3., 1.)]).with_interpolation(TrajectoryInterpolation::CatmullRom);
        let length = curve.lap_length();
        let cuts = |precision: SegmentPrecision, across| precision.cuts(&recorder, (0., length), 8., across, |distance| curve.lap_sample(distance).tangent);
        for spacing in [SegmentSpacing::Even, SegmentSpacing::Curvature, SegmentSpacing::CurvatureSquared] {
            for count in [1, 2, 3, 7, 20, 100, 700] {
                for across in [0., 0.3] {
                    let cuts = cuts(SegmentPrecision::exactly(count).with_spacing(spacing), across);
                    assert_eq!(cuts.len(), count + 1, "{spacing:?}");
                    assert!(cuts.windows(2).all(|pair| pair[0] < pair[1]) && cuts[0] == 0. && cuts[count] == length);
                }
            }
        }
        // A fixed count is where it turns too: the sharp turn is after the middle.
        let few = cuts(20.into(), 0.);
        assert!(few.iter().filter(|cut| (5.5..7.2).contains(*cut)).count() > 6, "{few:?}");
        let auto = cuts(SegmentPrecision::AUTO, 0.).len() - 1;
        assert_eq!(cuts((..=auto - 3).into(), 0.).len(), auto - 2);
        assert_eq!(cuts((auto + 3..).into(), 0.).len(), auto + 4);
        assert_eq!(cuts((1..=auto + 3).into(), 0.).len(), auto + 1);
        // A range without its end, and an empty one: its start.
        assert_eq!(cuts((1..11).into(), 0.).len(), 11);
        assert_eq!(cuts((7..7).into(), 0.).len(), 8);
        // Straight: of the same length.
        let straight = SegmentPrecision::exactly(3).cuts(&recorder, (0., 3.), 8., 0., |_| vec2(1., 0.));
        assert!(straight.iter().zip([0., 1., 2., 3.]).all(|(a, b)| (a - b).abs() < 1e-4), "{straight:?}");
    }

    #[test]
    fn a_shape_on_a_point_is_turned_and_aligned() {
        // Going up: `x` along the tangent (up), `y` along the normal (left).
        let segment = Segment::new(vec2(1., 0.), vec2(1., 2.));
        let on = DrawOn::at(segment, (), 1.).with_size(vec2(0.5, 0.5)).with_align(vec2(0., 1.));
        let origin = on.matrix_at(1.) * vec4(0., 0., 0., 1.);
        assert!((vec2(origin.x, origin.y) - vec2(0.75, 1.)).length() < 1e-5);
        let x = on.matrix_at(1.) * vec4(1., 0., 0., 0.);
        assert!((vec2(x.x, x.y) - vec2(0., 1.)).length() < 1e-5);
        // Not turned: its `x` stays along `x`.
        let x = on.with_turn(0.).matrix_at(1.) * vec4(1., 0., 0., 0.);
        assert!((vec2(x.x, x.y) - vec2(1., 0.)).length() < 1e-5);
    }
}
