//! A polygon as its points: its area, if it is convex, its triangles ([`PolygonPoints`]).
use super::*;

/// The points of a polygon, in order (the last one is linked to the first one), whatever its winding.
///
/// ```rust
/// use hexga_math::prelude::*;
/// // An arrow head: its third point is inside.
/// let arrow = [vec2(0., 2.), vec2(-2., -2.), vec2(0., -1.), vec2(2., -2.)];
/// assert_eq!(arrow.signed_area(), 6.);
/// assert!(!arrow.is_convex());
/// assert_eq!(arrow.triangulate().len(), 2);
/// ```
pub trait PolygonPoints<T> {
    /// Its area: positive if its points are counterclockwise, else negative. The parts a polygon crossing itself covers the other way
    /// are subtracted.
    fn signed_area(&self) -> T;
    /// It always turns the same way, a single time around. Straight points are allowed.
    fn is_convex(&self) -> bool;
    /// The triangles that cover it once, as the indices of its points: counterclockwise, whatever the winding of the polygon. It can
    /// be concave.
    ///
    /// A polygon that crosses itself has triangles too, but they don't cover exactly its inside. A flat one has none.
    fn triangulate(&self) -> Vec<Triangle<usize>>;
}

impl<T: Float> PolygonPoints<T> for [Vector2<T>] {
    fn signed_area(&self) -> T {
        // From the first point: more precise far from the origin.
        let mut area = T::ZERO;
        for pair in self.windows(2) {
            area = area + (pair[0] - self[0]).cross(pair[1] - self[0]);
        }
        area / T::TWO
    }

    fn is_convex(&self) -> bool {
        let nb = self.len();
        let (mut left, mut right) = (false, false);
        // How many times the edges change between going up and going down: twice for a single turn.
        let (mut first, mut last, mut changes) = (T::ZERO, T::ZERO, 0);
        for i in 0..nb {
            let (a, b, c) = (self[i], self[(i + 1) % nb], self[(i + 2) % nb]);
            let turn = (b - a).cross(c - b);
            left |= turn > T::ZERO;
            right |= turn < T::ZERO;
            let up = if b.y != a.y { (b.y - a.y).signum() } else { T::ZERO };
            if up != T::ZERO {
                if first == T::ZERO {
                    first = up;
                } else if up != last {
                    changes += 1;
                }
                last = up;
            }
        }
        if first != last {
            changes += 1;
        }
        nb >= 3 && !(left && right) && changes <= 2
    }

    fn triangulate(&self) -> Vec<Triangle<usize>> {
        let nb = self.len();
        if nb < 3 {
            return Vec::new();
        }
        // An ear is a triangle of three points in a row with no other point in it: it is cut, until nothing is left.
        // The points left, each one with the ones around it, counterclockwise.
        let (mut before, mut after): (Vec<usize>, Vec<usize>) = (0..nb).map(|i| ((i + nb - 1) % nb, (i + 1) % nb)).unzip();
        if self.signed_area() < T::ZERO {
            std::mem::swap(&mut before, &mut after);
        }
        let turn = |a: usize, b: usize, c: usize| (self[b] - self[a]).cross(self[c] - self[b]);
        // Only the points turning the other way can be in an ear.
        let mut hollow: Vec<bool> = (0..nb).map(|i| turn(before[i], i, after[i]) <= T::ZERO).collect();
        let is_inside = |a: usize, b: usize, c: usize, i: usize| {
            let pos = self[i];
            let is_left = |from: usize, to: usize| (self[to] - self[from]).cross(pos - self[from]) >= T::ZERO;
            pos != self[a] && pos != self[b] && pos != self[c] && is_left(a, b) && is_left(b, c) && is_left(c, a)
        };

        let mut triangles = Vec::with_capacity(nb - 2);
        let (mut left, mut i, mut failed) = (nb, 0, 0);
        while left >= 3 {
            let (a, c) = (before[i], after[i]);
            let area = turn(a, i, c);
            // Every point left was tried: the polygon crosses itself. Any triangle is cut, to end.
            let is_stuck = failed >= left;
            let is_ear = || {
                let mut other = after[c];
                while other != a {
                    if hollow[other] && is_inside(a, i, c, other) {
                        return false;
                    }
                    other = after[other];
                }
                true
            };
            // A flat one covers nothing.
            let is_flat = area == T::ZERO;
            if !(is_flat || is_stuck && (area > T::ZERO || failed >= left * 2) || area > T::ZERO && is_ear()) {
                failed += 1;
                i = c;
                continue;
            }
            if area > T::ZERO {
                triangles.push(Triangle::new(a, i, c));
            }
            (after[a], before[c]) = (c, a);
            left -= 1;
            failed = 0;
            for corner in [a, c] {
                hollow[corner] = turn(before[corner], corner, after[corner]) <= T::ZERO;
            }
            // Not the next one: the triangles would all be from the same point, long and thin.
            i = after[c];
        }
        triangles
    }
}

impl<T: Float> Triangles<Vector2<T>> for [Vector2<T>] {
    /// The ones of [`PolygonPoints::triangulate`].
    fn triangles(&self) -> impl Iterator<Item = Triangle<Vector2<T>>> {
        self.triangulate().into_iter().map(|triangle| Triangle::from_array(triangle.points.map(|i| self[i])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_inside(points: &[Vec2], pos: Vec2) -> bool {
        (0..points.len()).filter(|&i| {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            (a.y > pos.y) != (b.y > pos.y) && pos.x < a.x + (b.x - a.x) * (pos.y - a.y) / (b.y - a.y)
        }).count() % 2 == 1
    }
    /// Both windings, from any first point: the triangles cover it once.
    fn check(points: &[Vec2]) {
        let mut points = points.to_vec();
        for i in 0..points.len() * 2 {
            if i == points.len() {
                points.reverse();
            }
            points.rotate_left(1);
            let triangles: Vec<_> = points.triangles().collect();
            assert!(triangles.len() <= points.len() - 2);
            let mut sum = 0.;
            for triangle in triangles {
                let area = triangle.points.signed_area();
                assert!(area > 0.);
                sum += area;
                let [a, b, c] = triangle.points;
                assert!(area < 1e-3 || is_inside(&points, (a + b + c) / 3.), "{triangle:?} is outside of {points:?}");
            }
            assert!((sum - points.signed_area().abs()).abs() < 1e-3, "{sum} for {}", points.signed_area());
        }
    }

    #[test]
    fn a_concave_polygon_is_covered_once() {
        check(&[vec2(0., 0.), vec2(4., 0.), vec2(4., 4.), vec2(2., 1.), vec2(0., 4.)]);
        // A comb, a spiral, a star.
        let comb: Vec<Vec2> = (0..9).map(|i| vec2(i as float, if i % 2 == 0 { 3. } else { 0.5 })).chain([vec2(8., 0.), vec2(0., 0.)]).collect();
        check(&comb);
        let arm = |i: usize, radius: float| {
            let angle = i as float * 0.4;
            vec2(angle.cos(), angle.sin()) * (radius + i as float * 0.12)
        };
        let spiral: Vec<Vec2> = (0..40).map(|i| arm(i, 1.)).chain((0..40).rev().map(|i| arm(i, 0.7))).collect();
        check(&spiral);
        let star: Vec<Vec2> = (0..10).map(|i| (i as float / 10.).turn().to_vec2(if i % 2 == 0 { 2. } else { 0.7 })).collect();
        check(&star);
    }

    #[test]
    fn straight_and_repeated_points_are_fine() {
        check(&[vec2(0., 0.), vec2(1., 0.), vec2(2., 0.), vec2(2., 2.), vec2(2., 2.), vec2(0., 2.)]);
        // Flat, or too few points.
        assert!([vec2(0., 0.), vec2(1., 0.), vec2(2., 0.)].triangulate().is_empty());
        assert!([vec2(0., 0.), vec2(1., 0.)].triangulate().is_empty());
        // Crossing itself: it ends, with counterclockwise triangles.
        let crossed = [vec2(0., 0.), vec2(3., 2.), vec2(3., 0.), vec2(0., 2.), vec2(-2., 1.), vec2(5., 1.)];
        assert!(crossed.triangles().all(|triangle| triangle.points.signed_area() > 0.));
    }

    #[test]
    fn convex_or_not() {
        let mut square = [vec2(0., 0.), vec2(1., 0.), vec2(2., 0.), vec2(2., 2.), vec2(0., 2.)];
        assert!(square.is_convex() && square.signed_area() == 4.);
        square.reverse();
        assert!(square.is_convex() && square.signed_area() == -4.);
        assert!(![vec2(0., 0.), vec2(4., 0.), vec2(1., 1.), vec2(0., 4.)].is_convex());
        // It always turns left, twice around.
        let pentagram: Vec<Vec2> = (0..5).map(|i| (i as float * 0.4).turn().to_vec2(1.)).collect();
        assert!(!pentagram.is_convex());
    }
}
