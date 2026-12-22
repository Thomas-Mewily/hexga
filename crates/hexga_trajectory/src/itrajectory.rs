//! What can be gone along: [`ITrajectory`].
use super::*;

/// Something that can be gone along, in `N` dimensions: a [`Trajectory`], a circle, a segment, a rectangle, the lines of a
/// text ([`RectLines`])...
///
/// It is told a lap ([`Self::lap_length`], [`Self::lap_sample`]) and how many laps ([`Self::laps`]): the rest is computed when it
/// is asked, from them (a trajectory computes each point when it is asked, nothing has to be stored).
///
/// The distances are along the trajectory: a jump ([`Self::next_jump`], a point teleporting somewhere else) has no length.
pub trait ITrajectory<T: Float = float, const N: usize = 2> {
    /// The length of a lap, the jumps excluded.
    fn lap_length(&self) -> T;
    /// The point at `distance` from the start of a lap, clamped from `0` to [`Self::lap_length`]. Its
    /// [`TrajectorySample::distance`] is `distance`.
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, N>;

    /// How many times it is gone along.
    fn laps(&self) -> Laps {
        Laps::ONCE
    }
    /// The first jump of a lap after `distance` (not at it): where the trajectory goes on from another point (a teleport, the
    /// next line of a text...). At a jump, it is already at the other point.
    fn next_jump(&self, distance: T) -> Option<T> {
        let _ = distance;
        None
    }
    /// A lap ends where it starts (a circle, a closed [`Trajectory`]...): what goes past its end goes on from its start (a
    /// text along it, shapes spread on it...).
    ///
    /// By default, its two ends are at the same position.
    fn is_lap_closed(&self) -> bool {
        let length = self.lap_length();
        if length <= T::ZERO {
            return false;
        }
        let gap = (self.lap_sample(length).pos - self.lap_sample(T::ZERO).pos).length();
        gap <= (length * T::cast_from(1e-5)).max_partial(T::cast_from(1e-6))
    }
    /// The closest point of a lap to `pos`.
    ///
    /// By default, the closest one of points every 1/256 of the lap, refined: implement it when it can be exact.
    fn lap_nearest(&self, pos: Vector<T, N>) -> TrajectoryNearest<T, N> {
        let length = self.lap_length();
        let away = |distance: T| (self.lap_sample(distance).pos - pos).length_squared();
        let count = 256;
        let step = length / T::cast_from(count);
        let mut best = T::ZERO;
        let mut best_away = away(T::ZERO);
        for i in 1..=count {
            let distance = step * T::cast_from(i);
            let away = away(distance);
            if away < best_away {
                (best, best_away) = (distance, away);
            }
        }
        // Between the neighbors of the closest point, a third of the range is left out each time.
        let (mut low, mut high) = ((best - step).max_partial(T::ZERO), (best + step).min_partial(length));
        let three = T::cast_from(3);
        for _ in 0..32 {
            let third = (high - low) / three;
            if away(low + third) < away(high - third) {
                high = high - third;
            } else {
                low = low + third;
            }
        }
        let sample = self.lap_sample((low + high) / T::TWO);
        let sample = if (sample.pos - pos).length_squared() <= best_away { sample } else { self.lap_sample(best) };
        TrajectoryNearest { distance_to: (sample.pos - pos).length(), sample }
    }

    /// The length of every lap: `None` forever.
    fn length(&self) -> Option<T> {
        self.laps().count().map(|count| self.lap_length() * T::cast_from(count))
    }
    /// The length a coef goes along: every lap, or one lap when it goes on forever.
    fn coef_length(&self) -> T {
        self.length().unwrap_or_else(|| self.lap_length())
    }
    /// Where `distance` is: the start of its lap, and how far from it. Clamped to the ends when it doesn't go on forever.
    fn locate(&self, distance: T) -> (T, T) {
        let lap = self.lap_length();
        if lap <= T::ZERO {
            return (T::ZERO, T::ZERO);
        }
        let laps = match self.laps().count() {
            Some(0) => return (T::ZERO, T::ZERO),
            Some(count) => Some(T::cast_from(count)),
            None => None,
        };
        let distance = match laps {
            Some(laps) => distance.max_partial(T::ZERO).min_partial(lap * laps),
            None => distance,
        };
        let mut index = (distance / lap).floor();
        // The end of the last lap is in it.
        if let Some(laps) = laps {
            index = index.min_partial(laps - T::ONE);
        }
        let start = index * lap;
        (start, (distance - start).max_partial(T::ZERO).min_partial(lap))
    }
    /// The point at `distance` from the start (the laps before included), clamped to the ends when it doesn't go on forever.
    fn sample(&self, distance: T) -> TrajectorySample<T, N> {
        let (start, within) = self.locate(distance);
        let mut sample = self.lap_sample(within);
        sample.distance = start + within;
        sample
    }
    /// The position at `distance`, see [`Self::sample`].
    fn pos_at(&self, distance: T) -> Vector<T, N> {
        self.sample(distance).pos
    }
    /// The direction at `distance`, of length one.
    fn tangent_at(&self, distance: T) -> Vector<T, N> {
        self.sample(distance).tangent
    }
    /// The point at `coef` of [`Self::coef_length`]: `0` the start, `1` the end (of a lap when it goes on forever).
    fn sample_coef(&self, coef: T) -> TrajectorySample<T, N> {
        self.sample(coef * self.coef_length())
    }
    /// The closest point of a lap to `pos`, see [`Self::lap_nearest`].
    fn nearest(&self, pos: Vector<T, N>) -> TrajectoryNearest<T, N> {
        self.lap_nearest(pos)
    }
    /// The coef of the closest point to `pos` in the first lap (see [`Self::sample_coef`]).
    fn coef_of(&self, pos: Vector<T, N>) -> T {
        let length = self.coef_length();
        if length <= T::ZERO { T::ZERO } else { self.nearest(pos).sample.distance / length }
    }
    /// Goes along it from its start, step by step: an `IteratorStep` (`walk().step_with(0.1)` for an [`Iterator`] of points,
    /// `walk().ping_pong()` to go back and forth).
    fn walk(&self) -> TrajectoryWalk<'_, Self, T, N> {
        TrajectoryWalk::new(self, TrajectoryCursor::new(T::ZERO))
    }
    /// Like [`Self::walk`], from `distance`.
    fn walk_from(&self, distance: T) -> TrajectoryWalk<'_, Self, T, N> {
        TrajectoryWalk::new(self, TrajectoryCursor::new(distance))
    }
    /// Gone along from its end to its start.
    fn reversed(self) -> Reversed<Self>
    where
        Self: Sized,
    {
        Reversed(self)
    }
}

/// A shared trajectory is the same trajectory: drawn, walked, given by reference.
impl<P, T, const N: usize> ITrajectory<T, N> for &P
where
    P: ITrajectory<T, N> + ?Sized,
    T: Float,
{
    fn lap_length(&self) -> T {
        (**self).lap_length()
    }
    fn lap_sample(&self, distance: T) -> TrajectorySample<T, N> {
        (**self).lap_sample(distance)
    }
    fn laps(&self) -> Laps {
        (**self).laps()
    }
    fn next_jump(&self, distance: T) -> Option<T> {
        (**self).next_jump(distance)
    }
    fn is_lap_closed(&self) -> bool {
        (**self).is_lap_closed()
    }
    fn lap_nearest(&self, pos: Vector<T, N>) -> TrajectoryNearest<T, N> {
        (**self).lap_nearest(pos)
    }
}
