//! How a [`Trajectory`] goes from a point to the next one: [`TrajectoryInterpolation`], [`AxisOrder`].
use super::*;

/// How a [`Trajectory`] goes from a point to the next one.
///
/// Serialized as `step`, `linear`, `axis(<order>)` (ex: `axis(longest_first)`), `catmull_rom` or `b_spline`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum TrajectoryInterpolation {
    /// Stays on a point, then jumps to the next one: no length between them.
    Step,
    /// In a straight line.
    #[default]
    Linear,
    /// Along one axis at a time, like on a grid: the order of the axes gives the corners.
    Axis(AxisOrder),
    /// A smooth curve through every point (a centripetal Catmull-Rom spline): its direction doesn't change abruptly at a point,
    /// and it doesn't loop between close points.
    CatmullRom,
    /// An even smoother curve (a uniform cubic B-spline: its curvature doesn't change abruptly either), that goes near the
    /// points without reaching them, except the first and the last ones (and the ones next to a jump or another interpolation).
    BSpline,
}

impl TrajectoryInterpolation {
    /// [`Self::Axis`] in the order of the axes: `x`, then `y`...
    pub const AXIS: Self = Self::Axis(AxisOrder::Forward);

    /// A curve: its points are computed along it, not only at its corners.
    pub const fn is_curve(self) -> bool {
        matches!(self, Self::CatmullRom | Self::BSpline)
    }
}

/// The order of the axes of [`TrajectoryInterpolation::Axis`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum AxisOrder {
    /// `x`, then `y`, then `z`...
    #[default]
    Forward,
    /// The last axis first: ... `z`, then `y`, then `x`.
    Backward,
    /// The longest move first, the shortest one last.
    LongestFirst,
    /// The shortest move first, the longest one last. It is also the shortest move left at each moment.
    ShortestFirst,
    /// At each moment, along the axis with the longest move left: the longest one until it is as long as the next one, then both
    /// together (a diagonal)... So it ends in a straight line.
    LongestLeft,
}

impl AxisOrder {
    /// The corners from `from` to `to`, `to` included: at most `N` of them. Calls `corner` for each.
    pub(crate) fn corners<T: Float, const N: usize>(self, from: Vector<T, N>, to: Vector<T, N>, mut corner: impl FnMut(Vector<T, N>)) {
        let delta = to - from;
        let mut axes: [usize; N] = std::array::from_fn(|axis| axis);
        let longest = |a: &usize, b: &usize| delta[*b].abs().partial_cmp(&delta[*a].abs()).unwrap_or(std::cmp::Ordering::Equal);
        match self {
            Self::Forward => {}
            Self::Backward => axes.reverse(),
            Self::LongestFirst | Self::LongestLeft => axes.sort_by(longest),
            Self::ShortestFirst => axes.sort_by(|a, b| longest(b, a)),
        }
        let mut pos = from;
        if self == Self::LongestLeft {
            // The first `k + 1` axes go together until they have as much left as the next one.
            for k in 0..N {
                let left = if k + 1 < N { delta[axes[k + 1]].abs() } else { T::ZERO };
                let before = pos;
                for &axis in &axes[..=k] {
                    pos[axis] = to[axis] - delta[axis].signum() * left;
                }
                if pos != before {
                    corner(pos);
                }
            }
            return;
        }
        for axis in axes {
            if delta[axis] != T::ZERO {
                pos[axis] = to[axis];
                corner(pos);
            }
        }
    }
}

/// The point at `u` (from `0` to `1`) of the curve between `points[1]` and `points[2]`, the other ones being their neighbors.
pub(crate) fn curve_point<T: Float, const N: usize>(interpolation: TrajectoryInterpolation, points: [Vector<T, N>; 4], u: T) -> Vector<T, N> {
    match interpolation {
        TrajectoryInterpolation::BSpline => b_spline(points, u),
        _ => catmull_rom(points, u),
    }
}

/// A centripetal Catmull-Rom spline, with the pyramidal algorithm of Barry and Goldman: the knots are spaced by the square root of
/// the distance between the points.
fn catmull_rom<T: Float, const N: usize>([p0, p1, p2, p3]: [Vector<T, N>; 4], u: T) -> Vector<T, N> {
    let knot = |a: Vector<T, N>, b: Vector<T, N>| {
        let knot = (b - a).length_squared().sqrt().sqrt();
        if knot > T::ZERO { knot } else { T::ONE }
    };
    let t0 = T::ZERO;
    let t1 = t0 + knot(p0, p1);
    let t2 = t1 + knot(p1, p2);
    let t3 = t2 + knot(p2, p3);
    let t = t1 + (t2 - t1) * u;
    let lerp = |a: Vector<T, N>, b: Vector<T, N>, from: T, to: T| a + (b - a) * ((t - from) / (to - from));
    let a1 = lerp(p0, p1, t0, t1);
    let a2 = lerp(p1, p2, t1, t2);
    let a3 = lerp(p2, p3, t2, t3);
    let b1 = lerp(a1, a2, t0, t2);
    let b2 = lerp(a2, a3, t1, t3);
    lerp(b1, b2, t1, t2)
}

/// A uniform cubic B-spline.
fn b_spline<T: Float, const N: usize>([p0, p1, p2, p3]: [Vector<T, N>; 4], u: T) -> Vector<T, N> {
    let (three, four, six) = (T::cast_from(3), T::cast_from(4), T::cast_from(6));
    let (u2, u3) = (u * u, u * u * u);
    let v = T::ONE - u;
    let w0 = v * v * v;
    let w1 = three * u3 - six * u2 + four;
    let w2 = -three * u3 + three * u2 + three * u + T::ONE;
    let w3 = u3;
    (p0 * w0 + p1 * w1 + p2 * w2 + p3 * w3) / six
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners(order: AxisOrder, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let mut corners = Vec::new();
        order.corners(from, to, |corner| corners.push(corner));
        corners
    }

    #[test]
    fn the_axes_are_gone_along_in_order() {
        let (from, to) = (vec2(0., 0.), vec2(5., -2.));
        assert_eq!(corners(AxisOrder::Forward, from, to), vec![vec2(5., 0.), to]);
        assert_eq!(corners(AxisOrder::Backward, from, to), vec![vec2(0., -2.), to]);
        assert_eq!(corners(AxisOrder::ShortestFirst, from, to), vec![vec2(0., -2.), to]);
        // The longest one until both have as much left, then a diagonal.
        assert_eq!(corners(AxisOrder::LongestLeft, from, to), vec![vec2(3., 0.), to]);
        // Nothing to do on an axis without a move.
        assert_eq!(corners(AxisOrder::Forward, from, vec2(0., 3.)), vec![vec2(0., 3.)]);
    }

    #[test]
    fn the_splines_reach_their_ends() {
        let points = [vec2(-1., 0.), vec2(0., 0.), vec2(1., 1.), vec2(3., 1.)];
        assert!((catmull_rom(points, 0.) - points[1]).length() < 1e-5);
        assert!((catmull_rom(points, 1.) - points[2]).length() < 1e-5);
        // With the neighbors mirrored, a B-spline reaches the points too.
        let mirrored = [points[1] * 2. - points[2], points[1], points[2], points[2] * 2. - points[1]];
        assert!((b_spline(mirrored, 0.) - points[1]).length() < 1e-5);
        assert!((b_spline(mirrored, 1.) - points[2]).length() < 1e-5);
    }
}
