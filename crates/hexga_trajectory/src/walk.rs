//! A place on a trajectory: [`TrajectoryCursor`], and with the trajectory, an `IteratorStep`: [`TrajectoryWalk`].
use super::*;

/// A place on a trajectory: its distance from the start. It doesn't know the trajectory: it is given to each method, so many
/// cursors can share one, and it can change.
///
/// ```ignore
/// let mut cursor = TrajectoryCursor::default();
/// cursor.advance(&trajectory, speed * dt);
/// cursor.move_toward(&trajectory, mouse, speed * dt);
/// let pos = cursor.pos(&trajectory);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrajectoryCursor<T = float> {
    /// From the start, along the trajectory (the laps before included).
    pub distance: T,
}

impl<T: Float> TrajectoryCursor<T> {
    pub const fn new(distance: T) -> Self {
        Self { distance }
    }
    /// At `coef` of the trajectory, see [`ITrajectory::sample_coef`].
    pub fn at_coef<P: ITrajectory<T, N> + ?Sized, const N: usize>(trajectory: &P, coef: T) -> Self {
        Self::new(coef * trajectory.coef_length())
    }
    /// On the closest point of the trajectory to `pos`, in its first lap.
    pub fn nearest<P: ITrajectory<T, N> + ?Sized, const N: usize>(trajectory: &P, pos: Vector<T, N>) -> Self {
        Self::new(trajectory.nearest(pos).sample.distance)
    }

    pub fn sample<P: ITrajectory<T, N> + ?Sized, const N: usize>(&self, trajectory: &P) -> TrajectorySample<T, N> {
        trajectory.sample(self.distance)
    }
    pub fn pos<P: ITrajectory<T, N> + ?Sized, const N: usize>(&self, trajectory: &P) -> Vector<T, N> {
        self.sample(trajectory).pos
    }
    /// See [`ITrajectory::sample_coef`].
    pub fn coef<P: ITrajectory<T, N> + ?Sized, const N: usize>(&self, trajectory: &P) -> T {
        let length = trajectory.coef_length();
        if length <= T::ZERO { T::ZERO } else { self.distance / length }
    }
    /// At the end of the last lap (never, forever).
    pub fn is_at_end<P: ITrajectory<T, N> + ?Sized, const N: usize>(&self, trajectory: &P) -> bool {
        trajectory.length().is_some_and(|length| self.distance >= length)
    }

    /// Moves `step` along the trajectory, backward when negative. Gives back what is left of the step past an end (zero on a
    /// trajectory gone along forever).
    pub fn advance<P: ITrajectory<T, N> + ?Sized, const N: usize>(&mut self, trajectory: &P, step: T) -> T {
        let next = self.distance + step;
        let Some(length) = trajectory.length() else {
            self.distance = next;
            return T::ZERO;
        };
        self.distance = next.max_partial(T::ZERO).min_partial(length);
        next - self.distance
    }

    /// On the closest point of the trajectory to `pos`, in the current lap.
    pub fn go_to<P: ITrajectory<T, N> + ?Sized, const N: usize>(&mut self, trajectory: &P, pos: Vector<T, N>) {
        let (start, _) = trajectory.locate(self.distance);
        self.distance = start + trajectory.nearest(pos).sample.distance;
    }

    /// Moves along the trajectory toward its closest point to `pos`, `max_step` at most. Over the end of a lap when it is
    /// shorter, if there is a next (or previous) lap. Gives `true` once there.
    pub fn move_toward<P: ITrajectory<T, N> + ?Sized, const N: usize>(&mut self, trajectory: &P, pos: Vector<T, N>, max_step: T) -> bool {
        let lap = trajectory.lap_length();
        let (start, _) = trajectory.locate(self.distance);
        let target = start + trajectory.nearest(pos).sample.distance;
        let mut best = target;
        if trajectory.laps().is_repeated() && lap > T::ZERO {
            let length = trajectory.length();
            for other in [target - lap, target + lap] {
                let possible = other >= T::ZERO && length.is_none_or(|length| other <= length) || length.is_none();
                if possible && (other - self.distance).abs() < (best - self.distance).abs() {
                    best = other;
                }
            }
        }
        let delta = best - self.distance;
        if delta.abs() <= max_step {
            self.distance = best;
            return true;
        }
        self.distance = self.distance + max_step * delta.signum();
        false
    }
}

/// Goes along a trajectory: a [`TrajectoryCursor`] with its trajectory ([`ITrajectory::walk`]).
///
/// It is an `IteratorStep` of [`TrajectorySample`], the step being a distance: `walk().step_with(0.1)` gives a point every `0.1`,
/// `walk().ping_pong()` goes back and forth. A step past an end goes to it, and the rest is given back. A step from an end
/// that can't move is refused (`None`).
#[derive(Debug)]
pub struct TrajectoryWalk<'a, P: ?Sized, T = float, const N: usize = 2> {
    trajectory: &'a P,
    pub cursor: TrajectoryCursor<T>,
}
impl<P: ?Sized, T: Copy, const N: usize> Clone for TrajectoryWalk<'_, P, T, N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<P: ?Sized, T: Copy, const N: usize> Copy for TrajectoryWalk<'_, P, T, N> {}

impl<'a, P, T, const N: usize> TrajectoryWalk<'a, P, T, N>
where
    P: ITrajectory<T, N> + ?Sized,
    T: Float,
{
    pub const fn new(trajectory: &'a P, cursor: TrajectoryCursor<T>) -> Self {
        Self { trajectory, cursor }
    }
    pub fn trajectory(&self) -> &'a P {
        self.trajectory
    }
    pub fn distance(&self) -> T {
        self.cursor.distance
    }
    pub fn sample(&self) -> TrajectorySample<T, N> {
        self.cursor.sample(self.trajectory)
    }
    pub fn pos(&self) -> Vector<T, N> {
        self.sample().pos
    }
    /// The direction it goes, of length one.
    pub fn tangent(&self) -> Vector<T, N> {
        self.sample().tangent
    }
    pub fn coef(&self) -> T {
        self.cursor.coef(self.trajectory)
    }
}
impl<P, T> TrajectoryWalk<'_, P, T, 2>
where
    P: ITrajectory<T, 2> + ?Sized,
    T: Float,
{
    /// The tangent turned to the left, see [`TrajectorySample::normal`].
    pub fn normal(&self) -> Vector2<T> {
        self.sample().normal()
    }
}

impl<P, T, const N: usize> IteratorStep for TrajectoryWalk<'_, P, T, N>
where
    P: ITrajectory<T, N> + ?Sized,
    T: Float,
{
    type Step = T;
    type Item = TrajectorySample<T, N>;
    fn next_step(&mut self, step: T) -> Option<(TrajectorySample<T, N>, T)> {
        let unused = self.cursor.advance(self.trajectory, step);
        if unused == step && step != T::ZERO {
            return None;
        }
        Some((self.sample(), unused))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_gives_a_point_every_step_and_stops_at_the_end() {
        let segment = Segment::new(vec2(0., 0.), vec2(1., 0.));
        let xs: Vec<float> = segment.walk().post_step_with(0.25).map(|sample| sample.pos.x).collect();
        assert_eq!(xs, vec![0., 0.25, 0.5, 0.75, 1.]);
        // Back and forth.
        let mut walk = segment.walk().ping_pong();
        let xs: Vec<float> = (0..6).map(|_| walk.next_step(0.5).unwrap().0.pos.x).collect();
        assert_eq!(xs, vec![0.5, 1., 0.5, 0., 0.5, 1.]);
    }

    #[test]
    fn a_cursor_moves_toward_a_point_the_shorter_way() {
        let square = Trajectory::from_points([vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)]).with_closed(true).with_laps(Laps::FOREVER);
        let mut cursor = TrajectoryCursor::new(0.5);
        // (0, 0.5) is 3.5 ahead, or 1 behind.
        assert!(!cursor.move_toward(&square, vec2(-1., 0.5), 0.5));
        assert_eq!(cursor.distance, 0.);
        assert!(cursor.move_toward(&square, vec2(-1., 0.5), 0.5));
        assert!((cursor.pos(&square) - vec2(0., 0.5)).length() < 1e-5);
        let mut once = TrajectoryCursor::new(0.5);
        assert_eq!(once.advance(&Segment::new(vec2(0., 0.), vec2(1., 0.)), 2.), 1.5);
    }
}
