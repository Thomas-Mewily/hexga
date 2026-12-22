//! Points to reach, and how to go from one to the next: [`Trajectory`], [`TrajectoryPoint`].
use super::*;

/// A point of a [`Trajectory`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrajectoryPoint<T = float, const N: usize = 2> {
    pub pos: Vector<T, N>,
    /// Once reached, the trajectory goes on from there: a jump, without length. `None`: from the point itself.
    /// Its own default: no bound on `T` to read it.
    #[cfg_attr(feature = "serde", serde(default = "Option::default", skip_serializing_if = "Option::is_none"))]
    pub teleport: Option<Vector<T, N>>,
    /// How the trajectory goes to the next point. `None`: the one of the trajectory.
    #[cfg_attr(feature = "serde", serde(default))]
    pub interpolation: Option<TrajectoryInterpolation>,
}

impl<T, const N: usize> TrajectoryPoint<T, N> {
    pub const fn new(pos: Vector<T, N>) -> Self {
        Self { pos, teleport: None, interpolation: None }
    }
    /// Once reached, the trajectory goes on from `teleport`.
    pub fn with_teleport(self, teleport: Vector<T, N>) -> Self {
        Self { teleport: Some(teleport), ..self }
    }
    /// Goes to the next point with `interpolation`, whatever the one of the trajectory.
    pub fn with_interpolation(self, interpolation: TrajectoryInterpolation) -> Self {
        Self { interpolation: Some(interpolation), ..self }
    }
}
impl<T, const N: usize> From<Vector<T, N>> for TrajectoryPoint<T, N> {
    fn from(pos: Vector<T, N>) -> Self {
        Self::new(pos)
    }
}

/// Points to reach, in order, and how to go from one to the next ([`TrajectoryInterpolation`]): a trajectory in `N`
/// dimensions ([`ITrajectory`]).
///
/// - A point can jump somewhere else once reached ([`TrajectoryPoint::teleport`]), and go to the next one in its own way
///   ([`TrajectoryPoint::interpolation`]).
/// - Closed, the last point goes back to the first one. It can be gone along several times, or forever ([`Laps`]).
///
/// It is computed once, when it is first gone along (a point every [`Self::CURVE_DIVISIONS`] of a curve), and again after a change.
///
/// ```ignore
/// let trajectory = Trajectory::from_points([vec2(0., 0.), vec2(1., 1.), vec2(2., 0.)])
///     .with_interpolation(TrajectoryInterpolation::CatmullRom)
///     .with_laps(Laps::FOREVER);
/// let middle = trajectory.sample_coef(0.5);
/// ```
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Trajectory<T = float, const N: usize = 2> {
    points: Vec<TrajectoryPoint<T, N>>,
    #[cfg_attr(feature = "serde", serde(default))]
    interpolation: TrajectoryInterpolation,
    #[cfg_attr(feature = "serde", serde(default))]
    closed: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    laps: Laps,
    /// The points along it, computed when it is first gone along. Its own default: no bound on `T` to read it.
    #[cfg_attr(feature = "serde", serde(skip, default = "OnceLock::new"))]
    flat: OnceLock<Flat<T, N>>,
}

impl<T, const N: usize> Default for Trajectory<T, N> {
    fn default() -> Self {
        Self { points: Vec::new(), interpolation: TrajectoryInterpolation::default(), closed: false, laps: Laps::ONCE, flat: OnceLock::new() }
    }
}

/// The points computed along it are not compared.
impl<T: PartialEq, const N: usize> PartialEq for Trajectory<T, N> {
    fn eq(&self, other: &Self) -> bool {
        self.points == other.points && self.interpolation == other.interpolation && self.closed == other.closed && self.laps == other.laps
    }
}

impl<T, const N: usize> Trajectory<T, N> {
    /// The number of points computed along each curve between two points.
    pub const CURVE_DIVISIONS: usize = 32;

    /// No point.
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_points<P: Into<TrajectoryPoint<T, N>>>(points: impl IntoIterator<Item = P>) -> Self {
        Self { points: points.into_iter().map(Into::into).collect(), ..Self::default() }
    }

    pub fn points(&self) -> &[TrajectoryPoint<T, N>] {
        &self.points
    }
    /// The points, to change them.
    pub fn points_mut(&mut self) -> &mut Vec<TrajectoryPoint<T, N>> {
        self.flat = OnceLock::new();
        &mut self.points
    }
    pub fn push(&mut self, point: impl Into<TrajectoryPoint<T, N>>) -> &mut Self {
        self.points_mut().push(point.into());
        self
    }
    /// With one more point.
    pub fn with(mut self, point: impl Into<TrajectoryPoint<T, N>>) -> Self {
        self.push(point);
        self
    }

    pub fn interpolation(&self) -> TrajectoryInterpolation {
        self.interpolation
    }
    pub fn set_interpolation(&mut self, interpolation: TrajectoryInterpolation) -> &mut Self {
        self.flat = OnceLock::new();
        self.interpolation = interpolation;
        self
    }
    pub fn with_interpolation(mut self, interpolation: TrajectoryInterpolation) -> Self {
        self.set_interpolation(interpolation);
        self
    }

    /// The last point goes back to the first one.
    pub fn is_closed(&self) -> bool {
        self.closed
    }
    pub fn set_closed(&mut self, closed: bool) -> &mut Self {
        self.flat = OnceLock::new();
        self.closed = closed;
        self
    }
    pub fn with_closed(mut self, closed: bool) -> Self {
        self.set_closed(closed);
        self
    }

    pub fn set_laps(&mut self, laps: Laps) -> &mut Self {
        self.laps = laps;
        self
    }
    pub fn with_laps(mut self, laps: Laps) -> Self {
        self.set_laps(laps);
        self
    }
}

impl<T: Float, const N: usize> Trajectory<T, N> {
    fn flat(&self) -> &Flat<T, N> {
        self.flat.get_or_init(|| Flat::new(self))
    }

    /// The number of ways from a point to the next one.
    fn way_count(&self) -> usize {
        match self.points.len() {
            0 | 1 => 0,
            len if self.closed => len,
            len => len - 1,
        }
    }
    /// The interpolation from the point `i` to the next one.
    fn way_interpolation(&self, i: usize) -> TrajectoryInterpolation {
        self.points[i].interpolation.unwrap_or(self.interpolation)
    }
    /// Where the way `i` starts and ends.
    fn way_ends(&self, i: usize) -> (Vector<T, N>, Vector<T, N>) {
        let point = &self.points[i];
        (point.teleport.unwrap_or(point.pos), self.points[(i + 1) % self.points.len()].pos)
    }
    /// The way `i` with the ones next to it: the 4 points of its curve. A missing neighbor (an end, a jump, a way that isn't a
    /// curve) is mirrored, so the curve reaches its ends.
    fn way_curve(&self, i: usize) -> [Vector<T, N>; 4] {
        let count = self.way_count();
        let interpolation = self.way_interpolation(i);
        let (p1, p2) = self.way_ends(i);
        // A B-spline doesn't reach its points: its neighbors have to be B-splines too.
        let joins = |other: usize| {
            let other = self.way_interpolation(other);
            other.is_curve() && (interpolation != TrajectoryInterpolation::BSpline || other == TrajectoryInterpolation::BSpline)
        };
        let previous = if i > 0 { Some(i - 1) } else if self.closed { Some(count - 1) } else { None };
        let next = if i + 1 < count { Some(i + 1) } else if self.closed { Some(0) } else { None };
        let previous = previous.filter(|previous| self.points[i].teleport.is_none() && joins(*previous));
        let next = next.filter(|next| self.points[*next].teleport.is_none() && joins(*next));
        let p0 = previous.map_or(p1 * T::TWO - p2, |previous| self.way_ends(previous).0);
        let p3 = next.map_or(p2 * T::TWO - p1, |next| self.way_ends(next).1);
        [p0, p1, p2, p3]
    }
}

impl<T: Float, const N: usize> ITrajectory<T, N> for Trajectory<T, N> {
    fn lap_length(&self) -> T {
        self.flat().length
    }
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, N> {
        self.flat().sample(distance)
    }
    fn laps(&self) -> Laps {
        self.laps
    }
    fn next_jump(&self, distance: T) -> Option<T> {
        self.flat().jumps.iter().copied().find(|jump| *jump > distance)
    }
    /// Exact on the points computed along it.
    fn lap_nearest(&self, pos: Vector<T, N>) -> TrajectoryNearest<T, N> {
        self.flat().nearest(pos)
    }
}

/// A point computed along a trajectory.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FlatPoint<T, const N: usize> {
    pos: Vector<T, N>,
    /// From the start of the lap.
    distance: T,
    /// The direction of the curve there. `None`: a corner, the direction is the one of the line to the next point.
    tangent: Option<Vector<T, N>>,
}

/// A trajectory as the points along it: two points at the same distance are a jump.
#[derive(Clone, Debug, PartialEq)]
struct Flat<T, const N: usize> {
    points: Vec<FlatPoint<T, N>>,
    /// Where it jumps, in order.
    jumps: Vec<T>,
    length: T,
}

impl<T: Float, const N: usize> Flat<T, N> {
    fn new(trajectory: &Trajectory<T, N>) -> Self {
        let mut flat = Self { points: Vec::new(), jumps: Vec::new(), length: T::ZERO };
        let Some(first) = trajectory.points.first() else {
            return flat;
        };
        let count = trajectory.way_count();
        let divisions = Trajectory::<T, N>::CURVE_DIVISIONS;
        let curve_tangent = |interpolation, curve: [Vector<T, N>; 4], u: T| {
            let h = T::ONE / T::cast_from(divisions * 4);
            let (before, after) = ((u - h).max_partial(T::ZERO), (u + h).min_partial(T::ONE));
            (curve_point(interpolation, curve, after) - curve_point(interpolation, curve, before)).normalized_euclid()
        };

        // The start: the one of the first way (a B-spline doesn't always start at its point).
        match count {
            0 => flat.push(first.pos, None),
            _ => {
                let interpolation = trajectory.way_interpolation(0);
                match interpolation.is_curve() {
                    true => {
                        let curve = trajectory.way_curve(0);
                        flat.push(curve_point(interpolation, curve, T::ZERO), Some(curve_tangent(interpolation, curve, T::ZERO)));
                    }
                    false => {
                        flat.push(first.pos, None);
                        if let Some(teleport) = first.teleport {
                            flat.jump(teleport);
                        }
                    }
                }
            }
        }
        for i in 0..count {
            if i > 0 {
                if let Some(teleport) = trajectory.points[i].teleport {
                    flat.jump(teleport);
                }
            }
            let (from, to) = trajectory.way_ends(i);
            match trajectory.way_interpolation(i) {
                TrajectoryInterpolation::Step => flat.jump(to),
                TrajectoryInterpolation::Linear => flat.push(to, None),
                TrajectoryInterpolation::Axis(order) => order.corners(from, to, |corner| flat.push(corner, None)),
                interpolation => {
                    let curve = trajectory.way_curve(i);
                    for division in 1..=divisions {
                        let u = T::cast_from(division) / T::cast_from(divisions);
                        flat.push(curve_point(interpolation, curve, u), Some(curve_tangent(interpolation, curve, u)));
                    }
                }
            }
        }
        flat.length = flat.points.last().map_or(T::ZERO, |last| last.distance);
        flat
    }

    fn push(&mut self, pos: Vector<T, N>, tangent: Option<Vector<T, N>>) {
        let distance = self.points.last().map_or(T::ZERO, |last| last.distance + (pos - last.pos).length());
        self.points.push(FlatPoint { pos, distance, tangent });
    }
    /// Goes on from `pos`, without length.
    fn jump(&mut self, pos: Vector<T, N>) {
        let Some(last) = self.points.last().copied() else {
            return self.push(pos, None);
        };
        if last.pos == pos {
            return;
        }
        self.points.push(FlatPoint { pos, distance: last.distance, tangent: None });
        if self.jumps.last() != Some(&last.distance) {
            self.jumps.push(last.distance);
        }
    }

    /// The line where `distance` is, with some length: the indices of its two points.
    fn line_at(&self, distance: T) -> Option<(usize, usize)> {
        let after = self.points.partition_point(|point| point.distance <= distance);
        if after > 0 && after < self.points.len() {
            return Some((after - 1, after));
        }
        // At the end (or before the start): the last (or first) line with a length.
        let lines = 1..self.points.len();
        let with_length = |i: &usize| self.points[*i].distance > self.points[*i - 1].distance;
        let end = if after == 0 { lines.clone().find(with_length) } else { lines.rev().find(with_length) };
        end.map(|end| (end - 1, end))
    }

    fn sample(&self, distance: T) -> TrajectorySample<T, N> {
        let distance = distance.max_partial(T::ZERO).min_partial(self.length);
        let Some((a, b)) = self.line_at(distance) else {
            let pos = self.points.last().map_or(Vector::ZERO, |point| point.pos);
            return TrajectorySample { distance, pos, tangent: Vector::ZERO };
        };
        let (a, b) = (self.points[a], self.points[b]);
        let coef = ((distance - a.distance) / (b.distance - a.distance)).max_partial(T::ZERO).min_partial(T::ONE);
        let pos = a.pos + (b.pos - a.pos) * coef;
        let tangent = match (a.tangent, b.tangent) {
            (Some(from), Some(to)) => (from + (to - from) * coef).normalized_euclid(),
            _ => (b.pos - a.pos).normalized_euclid(),
        };
        TrajectorySample { distance, pos, tangent }
    }

    fn nearest(&self, pos: Vector<T, N>) -> TrajectoryNearest<T, N> {
        let mut best: Option<(T, T)> = None;
        for i in 1..self.points.len() {
            let (a, b) = (self.points[i - 1], self.points[i]);
            let length = b.distance - a.distance;
            // A jump isn't a line.
            if length <= T::ZERO {
                continue;
            }
            let line = b.pos - a.pos;
            let coef = ((pos - a.pos).dot(line) / line.length_squared()).max_partial(T::ZERO).min_partial(T::ONE);
            let away = (a.pos + line * coef - pos).length_squared();
            if best.is_none_or(|(_, best)| away < best) {
                best = Some((a.distance + length * coef, away));
            }
        }
        let sample = self.sample(best.map_or(T::ZERO, |(distance, _)| distance));
        TrajectoryNearest { distance_to: (sample.pos - pos).length(), sample }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn a_line_is_gone_along_at_the_same_speed() {
        let trajectory = Trajectory::from_points([vec2(0., 0.), vec2(3., 0.), vec2(3., 4.)]);
        assert_eq!(trajectory.lap_length(), 7.);
        assert!(close(trajectory.pos_at(1.5), vec2(1.5, 0.)));
        assert!(close(trajectory.pos_at(5.), vec2(3., 2.)));
        assert!(close(trajectory.tangent_at(5.), vec2(0., 1.)));
        assert!(close(trajectory.sample_coef(1.).pos, vec2(3., 4.)));
        // Clamped to its ends.
        assert!(close(trajectory.pos_at(-1.), vec2(0., 0.)) && close(trajectory.pos_at(100.), vec2(3., 4.)));
        let nearest = trajectory.nearest(vec2(5., 1.));
        assert!(close(nearest.sample.pos, vec2(3., 1.)) && (nearest.distance_to - 2.).abs() < 1e-5);
        assert!((trajectory.coef_of(vec2(1., -1.)) - 1. / 7.).abs() < 1e-5);
    }

    #[test]
    fn a_teleport_is_a_jump_without_length() {
        let trajectory = Trajectory::from_points([TrajectoryPoint::new(vec2(0., 0.)), TrajectoryPoint::new(vec2(1., 0.)).with_teleport(vec2(0., 5.)), TrajectoryPoint::new(vec2(1., 5.))]);
        assert_eq!(trajectory.lap_length(), 2.);
        assert_eq!(trajectory.next_jump(0.), Some(1.));
        assert_eq!(trajectory.next_jump(1.), None);
        // At the jump, it is already at the other point.
        assert!(close(trajectory.pos_at(1.), vec2(0., 5.)));
        assert!(close(trajectory.pos_at(1.5), vec2(0.5, 5.)));
        // The step interpolation jumps too.
        let steps = Trajectory::from_points([vec2(0., 0.), vec2(2., 0.)]).with_interpolation(TrajectoryInterpolation::Step);
        assert_eq!((steps.lap_length(), steps.next_jump(-1.)), (0., Some(0.)));
    }

    #[test]
    fn laps_go_on_or_stop() {
        let square = Trajectory::from_points([vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)]).with_closed(true);
        assert_eq!(square.lap_length(), 4.);
        assert_eq!(square.length(), Some(4.));
        let forever = square.clone().with_laps(Laps::FOREVER);
        assert_eq!(forever.length(), None);
        assert!(close(forever.pos_at(9.5), vec2(1., 0.5)));
        assert!(close(forever.pos_at(-0.5), vec2(0., 0.5)));
        assert_eq!(forever.sample(9.5).distance, 9.5);
        let twice = square.with_laps(Laps::Times(2));
        assert_eq!(twice.length(), Some(8.));
        assert!(close(twice.pos_at(100.), vec2(0., 0.)));
        assert!(close(twice.sample_coef(0.5).pos, vec2(0., 0.)));
    }

    #[test]
    fn a_spline_goes_through_its_points_smoothly() {
        let points = [vec2(0., 0.), vec2(1., 1.), vec2(2., 0.), vec2(3., 1.)];
        for interpolation in [TrajectoryInterpolation::CatmullRom, TrajectoryInterpolation::BSpline] {
            let trajectory = Trajectory::from_points(points).with_interpolation(interpolation);
            assert!(close(trajectory.pos_at(0.), points[0]) && close(trajectory.sample_coef(1.).pos, points[3]), "{interpolation:?}");
            // No sudden turn: the tangent changes little for a small step.
            let length = trajectory.lap_length();
            let mut distance = 0.;
            while distance < length {
                let turn = (trajectory.tangent_at(distance + 0.01) - trajectory.tangent_at(distance)).length();
                assert!(turn < 0.1, "{interpolation:?} turns by {turn} at {distance}");
                distance += 0.01;
            }
        }
        let catmull = Trajectory::from_points(points).with_interpolation(TrajectoryInterpolation::CatmullRom);
        assert!(catmull.nearest(points[1]).distance_to < 1e-4);
    }

    #[test]
    fn axis_by_axis_has_the_length_of_its_moves() {
        let trajectory = Trajectory::from_points([vec3(0., 0., 0.), vec3(1., 2., 3.)]).with_interpolation(TrajectoryInterpolation::Axis(AxisOrder::Backward));
        assert_eq!(trajectory.lap_length(), 6.);
        assert!((trajectory.pos_at(3.) - vec3(0., 0., 3.)).length() < 1e-5);
        assert!((trajectory.pos_at(4.) - vec3(0., 1., 3.)).length() < 1e-5);
    }
}
