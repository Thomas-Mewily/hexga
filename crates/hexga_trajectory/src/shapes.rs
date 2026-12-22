//! Shapes gone along, computed when asked: a segment, a circle, a rectangle, the lines of a rectangle ([`RectLines`]), and a
//! trajectory gone along backward ([`Reversed`]).
use super::*;

/// From `from` to `to`.
impl<T: Float, const N: usize> ITrajectory<T, N> for Segment<T, N> {
    fn lap_length(&self) -> T {
        (self.1 - self.0).length()
    }
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, N> {
        let length = self.lap_length();
        let distance = distance.max_partial(T::ZERO).min_partial(length);
        let tangent = (self.1 - self.0).normalized_euclid();
        TrajectorySample { distance, pos: self.0 + tangent * distance, tangent }
    }
    fn lap_nearest(&self, pos: Vector<T, N>) -> TrajectoryNearest<T, N> {
        let sample = self.lap_sample((pos - self.0).dot((self.1 - self.0).normalized_euclid()));
        TrajectoryNearest { distance_to: (sample.pos - pos).length(), sample }
    }
}

/// Clockwise, from its top: its normal ([`TrajectorySample::normal`]) points outward, a text along it is outside, upright at
/// the top. Use [`ITrajectory::reversed`] for the other way.
impl<T: Float> ITrajectory<T, 2> for Circle<T, 2> {
    fn lap_length(&self) -> T {
        T::TWO_PI * self.radius.abs()
    }
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, 2> {
        let radius = self.radius.abs();
        let distance = distance.max_partial(T::ZERO).min_partial(self.lap_length());
        if radius <= T::ZERO {
            return TrajectorySample { distance, pos: self.value, tangent: Vector2::ZERO };
        }
        let angle = T::PI / T::TWO - distance / radius;
        let (sin, cos) = (angle.sin(), angle.cos());
        TrajectorySample { distance, pos: self.value + Vector2::new(cos, sin) * radius, tangent: Vector2::new(sin, -cos) }
    }
    fn is_lap_closed(&self) -> bool {
        self.radius != T::ZERO
    }
    fn lap_nearest(&self, pos: Vector2<T>) -> TrajectoryNearest<T, 2> {
        let radius = self.radius.abs();
        let offset = pos - self.value;
        let angle = if offset == Vector2::ZERO { T::PI / T::TWO } else { offset.y.atan2(offset.x) };
        // Clockwise from the top.
        let mut turn = T::PI / T::TWO - angle;
        if turn < T::ZERO {
            turn = turn + T::TWO_PI;
        }
        let sample = self.lap_sample(turn * radius);
        TrajectoryNearest { distance_to: (offset.length() - radius).abs(), sample }
    }
}

/// Its sides, clockwise from its top left corner: its normal points outward.
impl<T: Float> ITrajectory<T, 2> for Rect<T, 2> {
    fn lap_length(&self) -> T {
        (self.size.x.abs() + self.size.y.abs()) * T::TWO
    }
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, 2> {
        let distance = distance.max_partial(T::ZERO).min_partial(self.lap_length());
        let mut along = distance;
        for side in rect_sides(*self) {
            let length = side.lap_length();
            if along <= length {
                let mut sample = side.lap_sample(along);
                sample.distance = distance;
                return sample;
            }
            along = along - length;
        }
        let mut sample = rect_sides(*self)[3].lap_sample(along);
        sample.distance = distance;
        sample
    }
    fn lap_nearest(&self, pos: Vector2<T>) -> TrajectoryNearest<T, 2> {
        let mut before = T::ZERO;
        let mut best: Option<TrajectoryNearest<T, 2>> = None;
        for side in rect_sides(*self) {
            let mut nearest = side.lap_nearest(pos);
            nearest.sample.distance = nearest.sample.distance + before;
            if best.is_none_or(|best| nearest.distance_to < best.distance_to) {
                best = Some(nearest);
            }
            before = before + side.lap_length();
        }
        best.unwrap_or_default()
    }
}

/// The 4 sides of `rect`, clockwise from its top left corner.
fn rect_sides<T: Float>(rect: Rect<T, 2>) -> [Segment<T, 2>; 4] {
    let (min, max) = (rect.pos, rect.pos + rect.size);
    let (top_left, top_right, bottom_right, bottom_left) = (Vector2::new(min.x, max.y), max, Vector2::new(max.x, min.y), min);
    [Segment::new(top_left, top_right), Segment::new(top_right, bottom_right), Segment::new(bottom_right, bottom_left), Segment::new(bottom_left, top_left)]
}

/// The lines of a rectangle, like the ones of a text: from the left to the right, then the next line below. Each line is in the
/// middle of its height, and jumps to the next one at its end.
///
/// A text drawn along it is a text in the rectangle, wrapped at its right side.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RectLines<T = float> {
    pub rect: Rect<T, 2>,
    /// The height of a line. As many lines as fit (at least one).
    pub line_height: T,
}

impl<T: Float> RectLines<T> {
    pub const fn new(rect: Rect<T, 2>, line_height: T) -> Self {
        Self { rect, line_height }
    }
    /// How many lines fit.
    pub fn line_count(&self) -> usize {
        if self.line_height <= T::ZERO {
            return 1;
        }
        Ord::max((self.rect.size.y / self.line_height).floor().to_usize(), 1)
    }
}

impl<T: Float> ITrajectory<T, 2> for RectLines<T> {
    fn lap_length(&self) -> T {
        self.rect.size.x.max_partial(T::ZERO) * T::cast_from(self.line_count())
    }
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, 2> {
        let width = self.rect.size.x.max_partial(T::ZERO);
        let distance = distance.max_partial(T::ZERO).min_partial(self.lap_length());
        let tangent = Vector2::new(T::ONE, T::ZERO);
        if width <= T::ZERO {
            return TrajectorySample { distance, pos: self.rect.pos, tangent };
        }
        let last = T::cast_from(self.line_count() - 1);
        let line = (distance / width).floor().min_partial(last);
        let x = distance - line * width;
        let top = self.rect.pos.y + self.rect.size.y;
        let y = top - (line + T::HALF) * self.line_height;
        TrajectorySample { distance, pos: Vector2::new(self.rect.pos.x + x, y), tangent }
    }
    fn next_jump(&self, distance: T) -> Option<T> {
        let width = self.rect.size.x;
        if width <= T::ZERO {
            return None;
        }
        let next = ((distance / width).floor() + T::ONE).max_partial(T::ONE) * width;
        (next < self.lap_length()).then_some(next)
    }
}

/// A trajectory gone along from its end to its start: see [`ITrajectory::reversed`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Reversed<P>(pub P);

impl<P, T, const N: usize> ITrajectory<T, N> for Reversed<P>
where
    P: ITrajectory<T, N>,
    T: Float,
{
    fn lap_length(&self) -> T {
        self.0.lap_length()
    }
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, N> {
        let length = self.0.lap_length();
        let distance = distance.max_partial(T::ZERO).min_partial(length);
        let sample = self.0.lap_sample(length - distance);
        TrajectorySample { distance, pos: sample.pos, tangent: -sample.tangent }
    }
    fn laps(&self) -> Laps {
        self.0.laps()
    }
    fn next_jump(&self, distance: T) -> Option<T> {
        // The jumps of the trajectory before `length - distance`: the last one is the next one backward.
        let length = self.0.lap_length();
        let before = length - distance;
        let mut last = None;
        let mut from = -T::ONE;
        while let Some(jump) = self.0.next_jump(from) {
            if jump >= before {
                break;
            }
            (last, from) = (Some(jump), jump);
        }
        last.map(|jump| length - jump)
    }
    fn is_lap_closed(&self) -> bool {
        self.0.is_lap_closed()
    }
    fn lap_nearest(&self, pos: Vector<T, N>) -> TrajectoryNearest<T, N> {
        let mut nearest = self.0.lap_nearest(pos);
        nearest.sample.distance = self.0.lap_length() - nearest.sample.distance;
        nearest.sample.tangent = -nearest.sample.tangent;
        nearest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn a_circle_is_gone_along_clockwise_from_its_top() {
        let circle = Circle::new(vec2(1., 1.), 2.);
        let quarter = circle.lap_length() / 4.;
        assert!(close(circle.pos_at(0.), vec2(1., 3.)));
        assert!(close(circle.pos_at(quarter), vec2(3., 1.)));
        // Outward.
        assert!(close(circle.sample(0.).normal(), vec2(0., 1.)));
        let nearest = circle.nearest(vec2(1., -5.));
        assert!((nearest.sample.distance - quarter * 2.).abs() < 1e-4 && (nearest.distance_to - 4.).abs() < 1e-4);
    }

    #[test]
    fn a_rect_is_gone_along_clockwise_and_its_lines_like_a_text() {
        let rect = Rect2::new(vec2(0., 0.), vec2(4., 2.));
        assert_eq!(rect.lap_length(), 12.);
        assert!(close(rect.pos_at(1.), vec2(1., 2.)) && close(rect.pos_at(5.), vec2(4., 1.)));
        assert!(close(rect.sample(1.).normal(), vec2(0., 1.)));
        assert!((rect.nearest(vec2(5., 0.5)).sample.distance - 5.5).abs() < 1e-4);

        let lines = RectLines::new(rect, 0.5);
        assert_eq!((lines.line_count(), lines.lap_length()), (4, 16.));
        assert!(close(lines.pos_at(1.), vec2(1., 1.75)) && close(lines.pos_at(5.), vec2(1., 1.25)));
        assert_eq!((lines.next_jump(1.), lines.next_jump(4.), lines.next_jump(13.)), (Some(4.), Some(8.), None));
    }

    #[test]
    fn reversed_goes_from_the_end() {
        let segment = Segment::new(vec2(0., 0.), vec2(2., 0.));
        let reversed = segment.reversed();
        assert!(close(reversed.pos_at(0.5), vec2(1.5, 0.)) && close(reversed.tangent_at(0.5), vec2(-1., 0.)));
        let lines = RectLines::new(Rect2::new(vec2(0., 0.), vec2(4., 2.)), 1.).reversed();
        assert_eq!(lines.next_jump(1.), Some(4.));
    }

    #[test]
    fn a_lap_is_closed_when_it_ends_where_it_starts() {
        assert!(Circle::new(vec2(1., 1.), 2.).is_lap_closed());
        assert!(Rect2::new(vec2(0., 0.), vec2(2., 1.)).is_lap_closed());
        assert!(!Segment::new(vec2(0., 0.), vec2(1., 0.)).is_lap_closed());
        assert!(!RectLines::new(Rect2::new(vec2(0., 0.), vec2(4., 2.)), 1.).is_lap_closed());
        let square = Trajectory::from_points([vec2(0., 0.), vec2(1., 0.), vec2(1., 1.)]);
        assert!(!square.is_lap_closed());
        assert!(square.clone().with_closed(true).is_lap_closed());
        assert!(square.with_closed(true).reversed().is_lap_closed());
    }
}
