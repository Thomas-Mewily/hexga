//! A point of a trajectory: [`TrajectorySample`], and the closest one to another point: [`TrajectoryNearest`].
use super::*;

/// A point of a trajectory, and where it goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrajectorySample<T = float, const N: usize = 2> {
    /// From the start of the trajectory, along it (the laps before included).
    pub distance: T,
    pub pos: Vector<T, N>,
    /// The direction it goes, of length one. Zero where it doesn't go anywhere (a trajectory without length).
    pub tangent: Vector<T, N>,
}

impl<T: Float> TrajectorySample<T, 2> {
    /// The tangent turned to the left (+90°): up for a trajectory going right. Outward for a circle or a rectangle (they are
    /// gone along clockwise), so a text along them is outside, upright at their top.
    pub fn normal(&self) -> Vector2<T> {
        Vector2::new(-self.tangent.y, self.tangent.x)
    }
    /// The angle of the tangent.
    pub fn angle(&self) -> AngleOf<T> {
        self.tangent.angle()
    }
}

/// The closest point of a trajectory to another point (see [`ITrajectory::nearest`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrajectoryNearest<T = float, const N: usize = 2> {
    pub sample: TrajectorySample<T, N>,
    /// How far the other point is from the trajectory: zero on it.
    pub distance_to: T,
}
