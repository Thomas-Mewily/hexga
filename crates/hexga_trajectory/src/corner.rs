//! How a [`Trajectory`] turns at its points: [`TrajectoryCorner`].
use super::*;

/// How a [`Trajectory`] turns at a point between two straight lines: the corner of a polygon, the elbow of a pipe...
///
/// The one of the trajectory ([`Trajectory::with_corner`]) is for every point, except the ones with their own
/// ([`TrajectoryPoint::with_corner`]). Along a curve ([`TrajectoryInterpolation::is_curve`]) there is no corner: it already turns
/// smoothly.
///
/// A size too big for the lines next to it is reduced to what fits, shared with the corner at their other end. So a huge one
/// (even infinite) makes the corner as round as it can be.
///
/// Serialized as `sharp`, `round(<radius>)`, `curve(<distance>)` or `bevel(<distance>)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum TrajectoryCorner<T = float> {
    /// Turns at once, on the point.
    #[default]
    Sharp,
    /// An arc of a circle, of this radius.
    Round(T),
    /// A curve that starts this far before the point and ends this far after it. Softer than [`Self::Round`]: it turns slowly at its
    /// ends, faster in its middle.
    Curve(T),
    /// The corner is cut: a straight line, from this far before the point to this far after it.
    Bevel(T),
}

impl<T: Copy> TrajectoryCorner<T> {
    /// Its radius or its distance. `None`: [`Self::Sharp`].
    pub const fn size(self) -> Option<T> {
        match self {
            Self::Sharp => None,
            Self::Round(size) | Self::Curve(size) | Self::Bevel(size) => Some(size),
        }
    }
    /// The same corner with another radius or distance ([`Self::Sharp`] has none: not changed).
    pub fn with_size(self, size: T) -> Self {
        match self {
            Self::Sharp => Self::Sharp,
            Self::Round(_) => Self::Round(size),
            Self::Curve(_) => Self::Curve(size),
            Self::Bevel(_) => Self::Bevel(size),
        }
    }
}

/// A corner to draw: a line arriving at `pos` along `before`, then leaving it along `after` (both of length one).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Turn<T, const N: usize> {
    pub corner: TrajectoryCorner<T>,
    pub pos: Vector<T, N>,
    pub before: Vector<T, N>,
    pub after: Vector<T, N>,
    /// How far from `pos` it starts and ends.
    pub cut: T,
}

impl<T: Float, const N: usize> Turn<T, N> {
    /// The corner at `pos`, between the points `from` and `to`. `None`: sharp (or no turn, or a line going back on itself).
    pub fn new(corner: TrajectoryCorner<T>, from: Vector<T, N>, pos: Vector<T, N>, to: Vector<T, N>) -> Option<Self> {
        let size = corner.size().filter(|size| *size > T::ZERO)?;
        let (before, after) = ((pos - from).normalized_euclid(), (to - pos).normalized_euclid());
        let cos = before.dot(after);
        let nearly = T::ONE - T::cast_from(1e-6);
        if before == Vector::ZERO || after == Vector::ZERO || cos.abs() > nearly {
            return None;
        }
        let turn = Self { corner, pos, before, after, cut: size };
        let cut = if let TrajectoryCorner::Round(radius) = corner { radius * turn.half_tan() } else { size };
        // At most the whole lines: also when it is infinite.
        let cut = cut.min_partial((pos - from).length()).min_partial((to - pos).length());
        Some(Self { cut, ..turn })
    }
    /// The tangent of half the angle it turns by.
    fn half_tan(&self) -> T {
        let cos = self.before.dot(self.after);
        ((T::ONE - cos) / (T::ONE + cos)).sqrt()
    }
    pub fn start(&self) -> Vector<T, N> {
        self.pos - self.before * self.cut
    }
    pub fn end(&self) -> Vector<T, N> {
        self.pos + self.after * self.cut
    }
    /// Straight from its start to its end.
    pub fn is_straight(&self) -> bool {
        matches!(self.corner, TrajectoryCorner::Sharp | TrajectoryCorner::Bevel(_))
    }
    /// The point at `u` (from `0` to `1`) between its start and its end, and its direction there.
    pub fn at(&self, u: T) -> (Vector<T, N>, Vector<T, N>) {
        match self.corner {
            TrajectoryCorner::Round(_) => {
                let half_tan = self.half_tan();
                let radius = self.cut / half_tan;
                let angle = T::TWO * half_tan.atan();
                let side = (self.after - self.before * angle.cos()).normalized_euclid();
                let (sin, cos) = ((angle * u).sin(), (angle * u).cos());
                (self.start() + self.before * (radius * sin) + side * (radius * (T::ONE - cos)), self.before * cos + side * sin)
            }
            _ => {
                let v = T::ONE - u;
                (self.start() * (v * v) + self.pos * (T::TWO * u * v) + self.end() * (u * u), (self.before * v + self.after * u).normalized_euclid())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 1e-4
    }
    const SQUARE: [Vec2; 4] = [vec2(0., 0.), vec2(4., 0.), vec2(4., 4.), vec2(0., 4.)];

    #[test]
    fn a_round_corner_is_an_arc() {
        let corner = Trajectory::from_points([vec2(0., 0.), vec2(4., 0.), vec2(4., 4.)]).with_corner(TrajectoryCorner::Round(1.));
        // Two lines of 3 and a quarter of a circle.
        assert!((corner.lap_length() - (6. + std::f64::consts::FRAC_PI_2 as float)).abs() < 1e-2);
        let middle = corner.sample_coef(0.5);
        let center = vec2(3., 1.);
        assert!(((middle.pos - center).length() - 1.).abs() < 1e-3);
        assert!((middle.tangent - vec2(1., 1.).normalized_euclid()).length() < 1e-2);
        // Its ends don't change.
        assert!(close(corner.pos_at(0.), vec2(0., 0.)) && close(corner.sample_coef(1.).pos, vec2(4., 4.)));
        // It turns smoothly: no jump of the direction.
        let mut distance = 0.;
        while distance < corner.lap_length() {
            assert!((corner.tangent_at(distance + 0.01) - corner.tangent_at(distance)).length() < 0.05);
            distance += 0.01;
        }
    }

    #[test]
    fn a_bevel_and_a_curve_start_at_their_distance() {
        let points = [vec2(0., 0.), vec2(4., 0.), vec2(4., 4.)];
        let bevel = Trajectory::from_points(points).with_corner(TrajectoryCorner::Bevel(1.));
        assert!((bevel.lap_length() - (6. + float::sqrt(2.))).abs() < 1e-4);
        assert!(close(bevel.sample_coef(0.5).pos, vec2(3.5, 0.5)));
        let curve = Trajectory::from_points(points).with_corner(TrajectoryCorner::Curve(1.));
        // Closer to the corner than the bevel, not on it.
        assert!(close(curve.sample_coef(0.5).pos, vec2(3.75, 0.25)));
        assert!(close(curve.pos_at(3.), vec2(3., 0.)));
    }

    #[test]
    fn a_point_can_have_its_own_corner() {
        let mut square = Trajectory::polygon(SQUARE).with_corner(TrajectoryCorner::Round(1.));
        square.points_mut()[1].corner = Some(TrajectoryCorner::Sharp);
        let nearest = |i: usize| square.nearest(SQUARE[i]).distance_to;
        assert!(nearest(1) < 1e-4);
        for i in [0, 2, 3] {
            assert!((nearest(i) - (float::sqrt(2.) - 1.)).abs() < 1e-3, "{i}: {}", nearest(i));
        }
        assert!(square.is_lap_closed());
    }

    #[test]
    fn too_big_corners_share_the_lines() {
        // A circle.
        let circle = Trajectory::polygon(SQUARE).with_corner(TrajectoryCorner::Round(float::INFINITY));
        for i in 0..64 {
            let pos = circle.sample_coef(i as float / 64.).pos;
            assert!(((pos - vec2(2., 2.)).length() - 2.).abs() < 1e-2, "{pos:?}");
        }
        // Twice as much room for the biggest one.
        let mut shared = Trajectory::from_points([vec2(0., 0.), vec2(9., 0.), vec2(9., 3.), vec2(0., 3.)]);
        shared.points_mut()[1].corner = Some(TrajectoryCorner::Bevel(6.));
        shared.points_mut()[2].corner = Some(TrajectoryCorner::Bevel(1.5));
        assert!(shared.nearest(vec2(9., 2.)).distance_to < 1e-4);
        assert!(shared.nearest(vec2(7., 0.)).distance_to < 1e-4);
    }

    #[test]
    fn what_does_not_turn_has_no_corner() {
        let round = TrajectoryCorner::Round(1.);
        let straight = Trajectory::from_points([vec2(0., 0.), vec2(1., 0.), vec2(3., 0.)]).with_corner(round);
        assert_eq!(straight.lap_length(), 3.);
        // Going back on itself.
        let back = Trajectory::from_points([vec2(0., 0.), vec2(3., 0.), vec2(1., 0.)]).with_corner(round);
        assert_eq!(back.lap_length(), 5.);
        // Twice the same point: a single corner.
        let twice = Trajectory::from_points([vec2(0., 0.), vec2(4., 0.), vec2(4., 0.), vec2(4., 4.)]).with_corner(round);
        assert!(twice.nearest(vec2(4., 0.)).distance_to > 0.4);
        // A jump.
        let jump = Trajectory::from_points([TrajectoryPoint::new(vec2(0., 0.)), TrajectoryPoint::new(vec2(4., 0.)).with_teleport(vec2(0., 4.)), TrajectoryPoint::new(vec2(0., 8.))]).with_corner(round);
        assert_eq!((jump.lap_length(), jump.next_jump(0.)), (8., Some(4.)));
        // Along the axes: the corners between two points are round too.
        let axes = Trajectory::from_points([vec2(0., 0.), vec2(4., 4.)]).with_interpolation(TrajectoryInterpolation::AXIS).with_corner(round);
        assert!(axes.nearest(vec2(4., 0.)).distance_to > 0.4);
        assert_eq!(Trajectory::<float, 2>::new().with_corner(round).lap_length(), 0.);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn the_corners_are_read_and_written() {
        let polygon = Trajectory::polygon([TrajectoryPoint::new(vec2(0., 0.)).with_corner(TrajectoryCorner::Bevel(0.5)), TrajectoryPoint::new(vec2(1., 0.)).with_tangent(vec2(0., 1.))]).with_corner(TrajectoryCorner::Round(2.));
        let text = ron::to_string(&polygon).unwrap();
        assert!(text.find("round(2").is_some() && text.find("bevel(0.5").is_some(), "{text}");
        assert_eq!(ron::from_str::<Trajectory>(&text).unwrap(), polygon);
    }
}
