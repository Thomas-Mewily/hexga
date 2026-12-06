use super::*;

/// Nothing exported yet: use [`Shapes`] by its path, `hexga_math::collision::Shapes`.
pub mod prelude { pub use super::traits::*; }
pub mod traits {}

// TODO: review it. this file 100% LLM written:


// ---------- Vector, Rectangle, MinMax: any number ----------

/// The `(min, max)` corners, ordered on every axis.
fn rect_box<R: GetRectangle<T, N>, T: Number, const N: usize>(rect: &R) -> (Vector<T, N>, Vector<T, N>) {
    let (a, b) = (rect.min_corner(), rect.max_corner());
    (a.map_with(b, Min::min), a.map_with(b, Max::max))
}

/// A point is a box of size zero.
fn point_box<T: Number, const N: usize>(point: &Vector<T, N>) -> (Vector<T, N>, Vector<T, N>) {
    (*point, *point)
}

/// The gap between two boxes on each axis (positive).
fn box_gap<T: Number, const N: usize>((a_min, a_max): (Vector<T, N>, Vector<T, N>), (b_min, b_max): (Vector<T, N>, Vector<T, N>)) -> Vector<T, N> {
    Vector::from_array(core::array::from_fn(|i| {
        if a_max[i] < b_min[i] {
            b_min[i] - a_max[i]
        } else if b_max[i] < a_min[i] {
            a_min[i] - b_max[i]
        } else {
            T::ZERO
        }
    }))
}

/// The gap between two boxes on each axis, going from `a` to `b`.
fn box_direction<T: NumberSigned, const N: usize>((a_min, a_max): (Vector<T, N>, Vector<T, N>), (b_min, b_max): (Vector<T, N>, Vector<T, N>)) -> Vector<T, N> {
    Vector::from_array(core::array::from_fn(|i| {
        if a_max[i] < b_min[i] {
            b_min[i] - a_max[i]
        } else if b_max[i] < a_min[i] {
            b_max[i] - a_min[i]
        } else {
            T::ZERO
        }
    }))
}

macro_rules! impl_box_distance {
    (@pairs [$($a:ty => $fa:ident),*] $b:tt) => {
        $( impl_box_distance!(@one $a => $fa, $b); )*
    };
    (@one $a:ty => $fa:ident, [$($b:ty => $fb:ident),*]) => {
        $(
            impl<T, const N: usize> Distance<$b> for $a
            where
                T: Number,
                DistanceDefault: DistancePolicy<T>,
            {
                type Output = T;
                fn distance_to(&self, rhs: &$b) -> T {
                    DistanceDefault::length(box_gap($fa(self), $fb(rhs)))
                }
            }
            impl<T, const N: usize> ShapeDistance<T, $b, N> for $a
            where
                T: NumberSigned,
                DistanceDefault: DistancePolicy<T>,
            {
                fn direction_to(&self, rhs: &$b) -> Vector<T, N> {
                    box_direction($fa(self), $fb(rhs))
                }
            }
        )*
    };
}

// ---------- Every other pair: any primitive number, computed with floats ----------

// Every shape becomes a [`Shapes`] with a radius around it ([`ToRounded`]), with the float of [`DistanceScalar`].
// The closest points of two of them are built on the distance of each shape to a point, written below.

/// The direction from the closest point of an axis-aligned ellipse to `point` (zero inside it).
fn ellipse_direction<T: Float, const N: usize>(ellipse: &Ellipse<T, N>, point: Vector<T, N>) -> Vector<T, N> {
    let radius = ellipse.radius.map(Abs::abs);
    let y = point - ellipse.value;
    // The closest point is `r² y / (r² + t)` on each axis, with `t >= 0` putting it on the surface (`t = 0` inside):
    // the direction from it is `y t / (r² + t)`.
    let direction = |t: T| -> Vector<T, N> {
        Vector::from_array(core::array::from_fn(|i| {
            let r2 = radius[i] * radius[i];
            if r2 == T::ZERO { y[i] } else { y[i] * t / (r2 + t) }
        }))
    };
    let outside = |t: T| -> bool {
        let mut sum = T::ZERO;
        for i in 0..N {
            let r = radius[i];
            if r != T::ZERO {
                let q = r * y[i] / (r * r + t);
                sum += q * q;
            }
        }
        sum > T::ONE
    };
    if !outside(T::ZERO) {
        return direction(T::ZERO);
    }
    let (mut lo, mut hi) = (T::ZERO, radius.into_iter().fold(T::ZERO, Max::max) * y.length());
    for _ in 0..128 {
        let mid = (lo + hi) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        if outside(mid) { lo = mid } else { hi = mid }
    }
    direction(hi)
}

/// The direction from the closest point of a line, ray or segment whose radius goes from `radius[0]` at `from` to
/// `radius[1]` at `to`, changing linearly along it (every ball centered on it), to `point` (zero inside it).
fn tapered_direction<L: LineBounds<T, N>, T: Float, const N: usize>(line: &Tickness<L, [T; 2]>, point: Vector<T, N>) -> Vector<T, N> {
    let (from, dir) = (line.value.from_pos(), line.value.direction());
    let (lo, hi) = tapered_range(&line.value, line.radius);
    let k = line.radius[1] - line.radius[0];
    let length = dir.length();

    // The ball closest to `point`. `None`: the radius grows faster than the line, covering everything.
    let t = if length == T::ZERO {
        // Every ball has the same center: the biggest one.
        if k > T::ZERO { hi } else if k < T::ZERO { lo } else { Some(clamp_opt(T::ZERO, lo, hi)) }
    } else {
        let slope = k / length;
        if slope >= T::ONE {
            hi
        } else if slope <= -T::ONE {
            lo
        } else {
            let u = point - from;
            let along = u.dot(dir) / length;
            let perp = Float::sqrt(Max::max(u.length_squared() - along * along, T::ZERO));
            Some(clamp_opt((along + slope * perp / Float::sqrt(T::ONE - slope * slope)) / length, lo, hi))
        }
    };
    let Some(t) = t else {
        return Vector::ZERO;
    };

    let delta = point - (from + dir * t);
    let radius = Max::max(radius_at(line.radius, t), T::ZERO);
    let distance = delta.length();
    if distance <= radius { Vector::ZERO } else { delta * ((distance - radius) / distance) }
}

/// `t` in `lo..=hi` along `from + direction * t` (unbounded when `None`).
fn line_range<L: LineBounds<T, N>, T: Float, const N: usize>(line: &L) -> (Option<T>, Option<T>) {
    (line.start_bound().is_included().then_some(T::ZERO), line.end_bound().is_included().then_some(T::ONE))
}

/// [`line_range`] where the radius is not negative (a cone stops at its apex).
fn tapered_range<L: LineBounds<T, N>, T: Float, const N: usize>(line: &L, [r0, r1]: [T; 2]) -> (Option<T>, Option<T>) {
    let (mut lo, mut hi) = line_range(line);
    let k = r1 - r0;
    if k != T::ZERO {
        let apex = -r0 / k;
        if k > T::ZERO {
            lo = Some(lo.map_or(apex, |lo| Max::max(lo, apex)));
        } else {
            hi = Some(hi.map_or(apex, |hi| Min::min(hi, apex)));
        }
        // Every radius is negative: keep the whole line.
        if let (Some(lo), Some(hi)) = (lo, hi) {
            if lo > hi {
                return line_range(line);
            }
        }
    }
    (lo, hi)
}

fn radius_at<T: Float>([r0, r1]: [T; 2], t: T) -> T {
    r0 + (r1 - r0) * t
}

fn clamp_opt<T: Float>(t: T, lo: Option<T>, hi: Option<T>) -> T {
    let t = match lo {
        Some(lo) if t < lo => lo,
        _ => t,
    };
    match hi {
        Some(hi) if t > hi => hi,
        _ => t,
    }
}

/// A convex solid shape: one of the shapes the distances are computed with.
///
/// Has a [`Distance`] and a [`ShapeDistance`] with every other shape, and with itself.
///
/// ```rust
/// use hexga_math::prelude::*;
/// use hexga_math::collision::Shapes;
///
/// let a = Shapes::Rectangle(rect2(0., 0., 1., 1.));
/// let b = Shapes::Ellipse(Ellipse::new(vec2(4., 0.5), vec2(1., 1.)));
/// assert_eq!(a.distance_to(&b), 2.);
/// assert_eq!(a.distance_to(&vec2(1., 4.)), 3.);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum Shapes<T, const N: usize> {
    Point(Vector<T, N>),
    Rectangle(Rectangle<T, N>),
    Ellipse(Ellipse<T, N>),
    Linear(TickLineRange<T,N>),
}

impl<T: Float, const N: usize> Shapes<T, N> {
    /// The closest point of the shape to `point` (`point` itself when inside).
    fn closest_point(&self, point: Vector<T, N>) -> Vector<T, N> {
        match self {
            Shapes::Point(p) => *p,
            Shapes::Rectangle(r) => point - r.direction_to(&point),
            Shapes::Ellipse(e) => point - ellipse_direction(e, point),
            Shapes::Linear(l) => point - tapered_direction(l, point),
        }
    }

    /// A point inside the shape.
    fn center(&self) -> Vector<T, N> {
        match self {
            Shapes::Point(p) => *p,
            Shapes::Rectangle(r) => IRectangle::center(r),
            Shapes::Ellipse(e) => e.value,
            Shapes::Linear(l) => l.value.from_pos(),
        }
    }

    /// A line kind with the same radius on its two ends.
    fn line(line: line::LineRange<T, N>, radius: [T; 2]) -> Tickness<Self, T> {
        if radius[0] == radius[1] {
            Tickness { value: Shapes::Linear(Tickness { value: line, radius: [T::ZERO; 2] }), radius: radius[0] }
        } else {
            Tickness { value: Shapes::Linear(Tickness { value: line, radius }), radius: T::ZERO }
        }
    }
}

/// Grows a rounded shape: a rectangle on every side, other shapes get a bigger radius.
fn thicken<T: Float, const N: usize>(shape: Tickness<Shapes<T, N>, T>, radius: T) -> Tickness<Shapes<T, N>, T> {
    match shape.value {
        Shapes::Rectangle(r) => Tickness { value: Shapes::Rectangle(IRectangle::expand(r, radius)), radius: shape.radius },
        _ => shape.with_tickness(shape.radius + radius),
    }
}

/// A shape seen by the algorithms: a [`Shapes`] with the float of [`DistanceScalar`], and a radius around it.
type Rounded<F, const N: usize> = Tickness<Shapes<F, N>, F>;

trait ToRounded<T: DistanceScalar, const N: usize> {
    fn to_rounded(&self) -> Rounded<T::Float, N>;
}

fn float_vector<T: DistanceScalar, const N: usize>(vector: Vector<T, N>) -> Vector<T::Float, N> {
    Vector::from_array(vector.to_array().map(T::to_distance_float))
}

fn float_line<T: DistanceScalar, const N: usize>(line: line::LineRange<T, N>) -> line::LineRange<T::Float, N> {
    match line {
        line::LineRangeOf::Line(v) => line::LineRangeOf::Line(line::LineOf { from: float_vector(v.from), to: float_vector(v.to) }),
        line::LineRangeOf::Ray(v) => line::LineRangeOf::Ray(line::RayOf { from: float_vector(v.from), to: float_vector(v.to) }),
        line::LineRangeOf::Segment(v) => line::LineRangeOf::Segment(line::SegmentOf { from: float_vector(v.from), to: float_vector(v.to) }),
    }
}

impl<T: DistanceScalar, const N: usize> ToRounded<T, N> for Vector<T, N> {
    fn to_rounded(&self) -> Rounded<T::Float, N> {
        Tickness::from_value(Shapes::Point(float_vector(*self)))
    }
}
macro_rules! impl_rectangle_to_rounded {
    ($($shape:ident),*) => {
        $(
            impl<T: DistanceScalar, const N: usize> ToRounded<T, N> for $shape<T, N> {
                fn to_rounded(&self) -> Rounded<T::Float, N> {
                    let (min, max) = rect_box(self);
                    Tickness::from_value(Shapes::Rectangle(IRectangle::from_min_max(float_vector(min), float_vector(max))))
                }
            }
        )*
    };
}
impl_rectangle_to_rounded!(Rectangle, MinMax);
macro_rules! impl_line_to_rounded {
    ($($shape:ident),*) => {
        $(
            impl<T: DistanceScalar, const N: usize> ToRounded<T, N> for $shape<T, N> {
                fn to_rounded(&self) -> Rounded<T::Float, N> {
                    Shapes::line(float_line((*self).into()), [<T::Float as Zero>::ZERO; 2])
                }
            }
        )*
    };
}
impl_line_to_rounded!(Line, Ray, Segment, LineRange);
impl<T: DistanceScalar, const N: usize> ToRounded<T, N> for Ellipse<T, N> {
    fn to_rounded(&self) -> Rounded<T::Float, N> {
        Tickness::from_value(Shapes::Ellipse(Ellipse::new(float_vector(self.value), float_vector(self.radius).map(Abs::abs))))
    }
}
impl<X, T: DistanceScalar, const N: usize> ToRounded<T, N> for Tickness<X, T>
where
    X: ToRounded<T, N>,
{
    fn to_rounded(&self) -> Rounded<T::Float, N> {
        thicken(self.value.to_rounded(), self.radius.to_distance_float())
    }
}
impl<L, T: DistanceScalar, const N: usize> ToRounded<T, N> for Tickness<L, [T; 2]>
where
    L: Copy + Into<line::LineRange<T, N>>,
{
    fn to_rounded(&self) -> Rounded<T::Float, N> {
        Shapes::line(float_line(self.value.into()), self.radius.map(T::to_distance_float))
    }
}

impl<T: DistanceScalar, const N: usize> ToRounded<T, N> for Shapes<T, N> {
    fn to_rounded(&self) -> Rounded<T::Float, N> {
        match self {
            Shapes::Point(p) => p.to_rounded(),
            Shapes::Rectangle(r) => r.to_rounded(),
            Shapes::Ellipse(e) => e.to_rounded(),
            Shapes::Linear(l) => l.to_rounded(),
        }
    }
}

/// Closest points of two rectangles.
fn rectangle_rectangle<T: Float, const N: usize>(a: &Rectangle<T, N>, b: &Rectangle<T, N>) -> (Vector<T, N>, Vector<T, N>) {
    let ((a_min, a_max), (b_min, b_max)) = (rect_box(a), rect_box(b));
    let mut pa = Vector::ZERO;
    let mut pb = Vector::ZERO;
    for i in 0..N {
        if a_max[i] < b_min[i] {
            (pa[i], pb[i]) = (a_max[i], b_min[i]);
        } else if b_max[i] < a_min[i] {
            (pa[i], pb[i]) = (a_min[i], b_max[i]);
        } else {
            let mid = (Max::max(a_min[i], b_min[i]) + Min::min(a_max[i], b_max[i])) * T::HALF;
            (pa[i], pb[i]) = (mid, mid);
        }
    }
    (pa, pb)
}

/// The parameters of the closest points of two lines, rays or segments (without radius).
fn line_line_params<A, B, T: Float, const N: usize>(a: &A, b: &B) -> (T, T)
where
    A: LineBounds<T, N>,
    B: LineBounds<T, N>,
{
    let (p1, d1, (lo1, hi1)) = (a.from_pos(), a.direction(), line_range(a));
    let (p2, d2, (lo2, hi2)) = (b.from_pos(), b.direction(), line_range(b));
    let r = p1 - p2;
    let (a, e, f) = (d1.length_squared(), d2.length_squared(), d2.dot(r));
    if a == T::ZERO && e == T::ZERO {
        return (clamp_opt(T::ZERO, lo1, hi1), clamp_opt(T::ZERO, lo2, hi2));
    }
    if a == T::ZERO {
        return (clamp_opt(T::ZERO, lo1, hi1), clamp_opt(f / e, lo2, hi2));
    }
    let c = d1.dot(r);
    if e == T::ZERO {
        return (clamp_opt(-c / a, lo1, hi1), clamp_opt(T::ZERO, lo2, hi2));
    }
    let b = d1.dot(d2);
    let denom = a * e - b * b;
    let s = clamp_opt(if denom != T::ZERO { (b * f - c * e) / denom } else { T::ZERO }, lo1, hi1);
    let t = (b * s + f) / e;
    let clamped = clamp_opt(t, lo2, hi2);
    if clamped != t { (clamp_opt((clamped * b - c) / a, lo1, hi1), clamped) } else { (s, t) }
}

/// The `t` in `lo..=hi` minimizing a convex function, starting the search at `start`.
fn minimize_convex<T: Float>(f: impl Fn(T) -> T, lo: Option<T>, hi: Option<T>, start: T) -> T {
    let start = clamp_opt(start, lo, hi);
    let f_start = f(start);
    // An unbounded side is bracketed with doubling steps, until the function stops decreasing.
    let bracket = |bound: Option<T>, sign: T| -> T {
        if let Some(bound) = bound {
            return bound;
        }
        let mut step = T::ONE;
        for _ in 0..128 {
            if f(start + step * sign) >= f_start {
                break;
            }
            step += step;
        }
        start + step * sign
    };
    let (mut a, mut b) = (bracket(lo, -T::ONE), bracket(hi, T::ONE));

    // Golden section search.
    let five = T::ONE + T::ONE + T::ONE + T::ONE + T::ONE;
    let inv_phi = (Float::sqrt(five) - T::ONE) * T::HALF;
    let mut x1 = b - inv_phi * (b - a);
    let mut x2 = a + inv_phi * (b - a);
    let (mut f1, mut f2) = (f(x1), f(x2));
    for _ in 0..128 {
        if f1 < f2 {
            b = x2;
            (x2, f2) = (x1, f1);
            x1 = b - inv_phi * (b - a);
            f1 = f(x1);
        } else {
            a = x1;
            (x1, f1) = (x2, f2);
            x2 = a + inv_phi * (b - a);
            f2 = f(x2);
        }
    }
    (a + b) * T::HALF
}

/// Improves closest points with alternating projections (never increasing the gap).
fn refine<T: Float, const N: usize>(a: &Shapes<T, N>, b: &Shapes<T, N>, mut pa: Vector<T, N>, mut pb: Vector<T, N>, iterations: usize) -> (Vector<T, N>, Vector<T, N>) {
    for _ in 0..iterations {
        let na = a.closest_point(pb);
        let nb = b.closest_point(na);
        if (nb - na).length_squared() > (pb - pa).length_squared() || (na == pa && nb == pb) {
            break;
        }
        (pa, pb) = (na, nb);
    }
    (pa, pb)
}

/// Closest points of a line, ray or segment (with a radius) and another shape.
fn linear_other<T: Float, const N: usize>(a: &TickLineRange<T,N>, b: &Shapes<T, N>) -> (Vector<T, N>, Vector<T, N>) {
    let line = &a.value;
    let (from, dir) = (line.from_pos(), line.direction());
    let (lo, hi) = tapered_range(line, a.radius);
    let start = match b {
        Shapes::Linear(other) => line_line_params(line, &other.value).0,
        _ => {
            let dd = dir.length_squared();
            if dd == T::ZERO { T::ZERO } else { (b.center() - from).dot(dir) / dd }
        }
    };
    // The gap between the ball at `t` and `b`: convex along the line.
    let gap = |t: T| {
        let p = from + dir * t;
        (b.closest_point(p) - p).length() - radius_at(a.radius, t)
    };
    let t = minimize_convex(gap, lo, hi, start);
    let center = from + dir * t;
    let pb = b.closest_point(center);
    let (delta, radius) = (pb - center, Max::max(radius_at(a.radius, t), T::ZERO));
    let length = delta.length();
    if length <= radius {
        return (pb, pb);
    }
    refine(&Shapes::Linear(*a), b, center + delta * (radius / length), pb, 8)
}

fn closest_pair<T: Float, const N: usize>(a: &Shapes<T, N>, b: &Shapes<T, N>) -> (Vector<T, N>, Vector<T, N>) {
    match (a, b) {
        (Shapes::Point(p), _) => (*p, b.closest_point(*p)),
        (_, Shapes::Point(p)) => (a.closest_point(*p), *p),
        (Shapes::Rectangle(ra), Shapes::Rectangle(rb)) => rectangle_rectangle(ra, rb),
        (Shapes::Linear(la), Shapes::Linear(lb)) if la.radius == [T::ZERO; 2] && lb.radius == [T::ZERO; 2] => {
            let (s, t) = line_line_params(&la.value, &lb.value);
            (la.value.from_pos() + la.value.direction() * s, lb.value.from_pos() + lb.value.direction() * t)
        }
        (Shapes::Linear(la), _) => linear_other(la, b),
        (_, Shapes::Linear(lb)) => {
            let (pb, pa) = linear_other(lb, a);
            (pa, pb)
        }
        _ => {
            let pa = a.closest_point(b.center());
            refine(a, b, pa, b.closest_point(pa), 256)
        }
    }
}

fn rounded_distance<T: DistanceScalar, const N: usize>(a: Rounded<T::Float, N>, b: Rounded<T::Float, N>) -> T {
    let (pa, pb) = closest_pair(&a.value, &b.value);
    T::from_distance_float(Max::max(T::gap_length(pb - pa) - a.radius - b.radius, Zero::ZERO))
}

fn rounded_direction<T: DistanceScalar, const N: usize>(a: Rounded<T::Float, N>, b: Rounded<T::Float, N>) -> Vector<T, N> {
    let (pa, pb) = closest_pair(&a.value, &b.value);
    let delta = pb - pa;
    let length = T::gap_length(delta);
    let radius = a.radius + b.radius;
    let direction = if length <= radius { Vector::ZERO } else { delta * ((length - radius) / length) };
    Vector::from_array(direction.to_array().map(T::from_direction_float))
}

macro_rules! impl_rounded_distance {
    (@pairs [$($a:ty),*] $b:tt) => {
        $( impl_rounded_distance!(@one $a, $b); )*
    };
    (@one $a:ty, [$($b:ty),*]) => {
        $(
            impl<T, const N: usize> Distance<$b> for $a
            where
                T: DistanceScalar,
            {
                type Output = T;
                fn distance_to(&self, rhs: &$b) -> T {
                    rounded_distance::<T, N>(ToRounded::<T, N>::to_rounded(self), ToRounded::<T, N>::to_rounded(rhs))
                }
            }
            impl<T, const N: usize> ShapeDistance<T, $b, N> for $a
            where
                T: DistanceScalar + NumberSigned,
            {
                fn direction_to(&self, rhs: &$b) -> Vector<T, N> {
                    rounded_direction::<T, N>(ToRounded::<T, N>::to_rounded(self), ToRounded::<T, N>::to_rounded(rhs))
                }
            }
        )*
    };
}

/// - `boxes`: any number between them ([`DistanceDefault`]).
/// - every other pair: any [`DistanceScalar`], built on the distance of each shape to a point.
macro_rules! impl_shape_distance {
    (boxes: [$($box:ty => $f:ident),*], other: [$($other:ty),*]) => {
        impl_box_distance!(@pairs [$($box => $f),*] [$($box => $f),*]);
        impl_rounded_distance!(@pairs [$($other),*] [$($other),*, $($box),*]);
        impl_rounded_distance!(@pairs [$($box),*] [$($other),*]);
    };
}

impl_shape_distance!(
    boxes: [Vector<T, N> => point_box, Rectangle<T, N> => rect_box, MinMax<T, N> => rect_box],
    other: [
        Ray<T, N>, Line<T, N>, Segment<T, N>, LineRange<T, N>, Circle<T, N>, Ellipse<T, N>,
        TickRay<T, N>, TickLine<T, N>, TickSegment<T, N>, TickLineRange<T, N>,
        TickUniformRay<T, N>, TickUniformLine<T, N>, TickUniformSegment<T, N>, TickUniformLineRange<T, N>,
        Tickness<Rectangle<T, N>, T>, Tickness<MinMax<T, N>, T>,
        Tickness<Circle<T, N>, T>, Tickness<Ellipse<T, N>, T>,
        Shapes<T, N>
    ]
);

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn assert_near(a: float, b: float) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }
    #[track_caller]
    fn assert_near_vec(a: Vec2, b: Vec2) {
        assert!((a - b).length() < 1e-4, "{a:?} != {b:?}");
    }

    fn tick<X>(value: X, radius: float) -> Tickness<X, float> {
        Tickness { value, radius }
    }
    fn taper<X>(value: X, radius: [float; 2]) -> Tickness<X, [float; 2]> {
        Tickness { value, radius }
    }

    #[test]
    fn box_family_any_number() {
        assert_eq!(rect2i(0, 0, 1, 1).distance_to(&vec2i(4, 5)), 7);
        assert_eq!(vec2i(4, 5).direction_to(&rect2i(0, 0, 1, 1)), vec2i(-3, -4));
        assert_eq!(MinMax::from(rect2(0., 0., 1., 1.)).distance_to(&vec2(4., 5.)), 5.);
        assert_eq!(vec2(0.5, 0.5).distance_to(&rect2(0., 0., 1., 1.)), 0.);
        assert_eq!(vec2(1., 1.).distance_to(&vec2(4., 5.)), 5.);
    }

    #[test]
    fn box_inside_or_overlapping() {
        let big = rect2i(0, 0, 10, 10);
        // Inside.
        assert_eq!(big.distance_to(&rect2i(2, 3, 2, 2)), 0);
        assert_eq!(rect2i(2, 3, 2, 2).distance_to(&big), 0);
        assert_eq!(big.direction_to(&rect2i(2, 3, 2, 2)), vec2i(0, 0));
        // Overlapping.
        assert_eq!(big.distance_to(&rect2i(8, 8, 5, 5)), 0);
        assert_eq!(big.direction_to(&MinMax::from(rect2i(-3, 5, 5, 20))), vec2i(0, 0));
        // Touching.
        assert_eq!(big.distance_to(&rect2i(10, 0, 5, 5)), 0);
        // Overlapping on one axis only: the gap on the other.
        assert_eq!(big.distance_to(&rect2i(12, 5, 5, 5)), 2);

        let big = rect2(0., 0., 10., 10.);
        assert_eq!(big.distance_to(&rect2(2., 3., 2., 2.)), 0.);
        assert_eq!(MinMax::from(big).distance_to(&rect2(8., 8., 5., 5.)), 0.);
        assert_eq!(tick(big, 1.).distance_to(&rect2(2., 3., 2., 2.)), 0.);
        assert_eq!(tick(big, 1.).direction_to(&tick(rect2(8., 8., 5., 5.), 1.)), vec2(0., 0.));
        assert_eq!(tick(big, 1.).distance_to(&rect2(12., 5., 5., 5.)), 1.);
    }

    #[test]
    fn point_and_round_shapes() {
        let circle = Circle::new(vec2(0., 0.), 2.);
        assert_eq!(vec2(5., 0.).distance_to(&circle), 3.);
        assert_eq!(circle.direction_to(&vec2(5., 0.)), vec2(3., 0.));
        assert_eq!(vec2(1., 0.).distance_to(&circle), 0.);
        assert_eq!(circle.distance_to(&Circle::new(vec2(10., 0.), 3.)), 5.);

        let ellipse = Ellipse::new(vec2(0., 0.), vec2(4., 2.));
        assert_near(vec2(0., 5.).distance_to(&ellipse), 3.);
        assert_near(vec2(6., 0.).distance_to(&ellipse), 2.);
        assert_eq!(vec2(1., 1.).distance_to(&ellipse), 0.);
        assert_near(ellipse.distance_to(&Ellipse::new(vec2(10., 0.), vec2(2., 2.))), 4.);
        assert_near(ellipse.distance_to(&rect2(6., -1., 2., 2.)), 2.);
        assert_near_vec(ellipse.direction_to(&rect2(6., -1., 2., 2.)), vec2(2., 0.));
    }

    #[test]
    fn lines() {
        let segment = Segment::new(vec2(0., 3.), vec2(10., 3.));
        assert_near(rect2(0., 0., 1., 1.).distance_to(&segment), 2.);
        assert_near_vec(rect2(0., 0., 1., 1.).direction_to(&segment), vec2(0., 2.));

        // Crossing segments.
        assert_eq!(Segment::new(vec2(0., 0.), vec2(2., 2.)).distance_to(&Segment::new(vec2(0., 2.), vec2(2., 0.))), 0.);
        // Parallel segments.
        assert_eq!(Segment::new(vec2(0., 0.), vec2(2., 0.)).distance_to(&Segment::new(vec2(1., 1.), vec2(3., 1.))), 1.);
        // Segment end to segment.
        assert_eq!(Segment::new(vec2(0., 0.), vec2(1., 0.)).distance_to(&Segment::new(vec2(3., -1.), vec2(3., 1.))), 2.);

        // A ray only goes forward, a line goes both ways.
        let ray = Ray::new(vec2(0., 0.), vec2(1., 0.));
        assert_eq!(ray.distance_to(&vec2(-3., 4.)), 5.);
        assert_eq!(Line::from(ray).distance_to(&vec2(-3., 4.)), 4.);
        assert_near(ray.distance_to(&Circle::new(vec2(10., 5.), 1.)), 4.);
        assert_near(Line::new(vec2(0., 5.), vec2(1., 5.)).distance_to(&rect2(0., 0., 2., 2.)), 3.);
        assert_eq!(Line::new(vec2(0., 0.), vec2(1., 1.)).distance_to(&rect2(5., 5., 1., 1.)), 0.);
        assert_near(
            Segment::new(vec2(-1., 3.), vec2(3., -1.)).distance_to(&Ellipse::new(vec2(5., 5.), vec2(1., 1.))),
            5. * 2f32.sqrt() as float - 1. - 2f32.sqrt() as float,
        );
    }

    #[test]
    fn uniform_tickness() {
        // A rectangle grows on every side.
        let rect = tick(rect2(0., 0., 1., 1.), 1.);
        assert_eq!(rect.distance_to(&vec2(3., 0.5)), 1.);
        assert_near(rect.distance_to(&vec2(3., 3.)), 2f32.sqrt() as float);
        // Other shapes get a radius.
        let capsule: TickUniformSegment<float, 2> = tick(Segment::new(vec2(0., 0.), vec2(10., 0.)), 1.);
        assert_eq!(capsule.distance_to(&vec2(5., 4.)), 3.);
        assert_eq!(capsule.direction_to(&vec2(5., 4.)), vec2(0., 3.));
        assert_eq!(tick(vec2(0., 0.), 2.).distance_to(&tick(Circle::new(vec2(10., 0.), 3.), 1.)), 4.);
        assert_eq!(capsule.distance_to(&tick(rect2(4., 3., 2., 2.), 1.)), 1.);
        // The same radius on both ends.
        let same: TickSegment<float, 2> = taper(Segment::new(vec2(0., 0.), vec2(10., 0.)), [1., 1.]);
        assert_eq!(same.distance_to(&vec2(5., 4.)), 3.);
    }

    #[test]
    fn tapered_tickness() {
        // Radius 1 at `from`, 3 at `to`: the side leans by `asin(0.2)`.
        let cone: TickSegment<float, 2> = taper(Segment::new(vec2(0., 0.), vec2(10., 0.)), [1., 3.]);
        let cos = (1. - 0.2 * 0.2 as float).sqrt();
        assert_near(cone.distance_to(&vec2(5., 10.)), 10. * cos - 0.2 * 5. - 1.);
        assert_near(cone.distance_to(&vec2(0., 5.)), 5. * cos - 1.);
        assert_near(cone.distance_to(&vec2(-3., 0.)), 2.);
        assert_near(cone.distance_to(&vec2(14., 0.)), 1.);
        assert_eq!(cone.distance_to(&vec2(9., 2.)), 0.);
        assert_near(cone.distance_to(&Circle::new(vec2(5., 10.), 1.)), 10. * cos - 0.2 * 5. - 2.);
        assert_near(cone.distance_to(&rect2(4., 10., 2., 2.)), 10. * cos - 0.2 * 6. - 1.);
        // Mirrored cones: closest at the big ends.
        let mirrored: TickSegment<float, 2> = taper(Segment::new(vec2(0., 20.), vec2(10., 20.)), [1., 3.]);
        assert_near(cone.distance_to(&mirrored), 14.);
        assert_near_vec(cone.direction_to(&mirrored), vec2(0., 14.));
        // Tapered against uniform.
        let capsule: TickUniformSegment<float, 2> = tick(Segment::new(vec2(0., 20.), vec2(10., 20.)), 1.);
        assert_near(cone.distance_to(&capsule), 16.);

        // A cone from its apex, half angle 30°.
        let ray: TickRay<float, 2> = taper(Ray::new(vec2(0., 0.), vec2(1., 0.)), [0., 0.5]);
        assert_near(ray.distance_to(&vec2(-1., 0.)), 1.);
        assert_near(ray.distance_to(&vec2(0., 1.)), (3f32.sqrt() / 2.) as float);
        // A line shrinking to its apex at `x = 2`.
        let line: TickLine<float, 2> = taper(Line::new(vec2(0., 0.), vec2(1., 0.)), [1., 0.5]);
        assert_near(line.distance_to(&vec2(3., 0.)), 1.);
        assert_eq!(line.distance_to(&vec2(-50., 20.)), 0.);
        // A radius growing faster than the ray covers everything.
        let everything: TickRay<float, 2> = taper(Ray::new(vec2(0., 0.), vec2(1., 0.)), [0., 2.]);
        assert_eq!(everything.distance_to(&vec2(-100., 50.)), 0.);
    }

    #[test]
    fn three_dimensions() {
        let ellipse = Ellipse::new(vec3(0., 0., 0.), vec3(1., 2., 3.));
        assert_near(ellipse.distance_to(&vec3(0., 0., 5.)), 2.);
        assert_near(Segment::new(vec3(-5., 4., 0.), vec3(5., 4., 0.)).distance_to(&ellipse), 2.);
        assert_eq!(
            Segment::new(vec3(0., 0., 0.), vec3(1., 0., 0.)).distance_to(&Segment::new(vec3(0., 1., 2.), vec3(0., -1., 2.))),
            2.
        );
    }

    #[test]
    fn integers() {
        // Manhattan for integer: the point, minus the radius.
        assert_eq!(rect2i(0, 0, 1, 1).distance_to(&Circle::new(vec2i(4, 5), 2)), 5);
        assert_eq!(Circle::new(vec2i(4, 5), 0).distance_to(&rect2i(0, 0, 1, 1)), rect2i(0, 0, 1, 1).distance_to(&vec2i(4, 5)));
        assert_eq!(Circle::new(vec2i(0, 0), 2).direction_to(&vec2i(5, 0)), vec2i(3, 0));
        // Touching or overlapping: zero.
        assert_eq!(Segment::new(vec2i(0, 0), vec2i(4, 4)).distance_to(&rect2i(1, 1, 1, 1)), 0);
        assert_eq!(Segment::new(vec2i(0, 0), vec2i(4, 4)).direction_to(&rect2i(1, 1, 1, 1)), vec2i(0, 0));
        assert_eq!(Circle::new(vec2i(0, 0), 2).distance_to(&vec2i(1, 1)), 0);
        // Rounded up: only the shapes touching or overlapping are at zero.
        assert_eq!(Circle::new(vec2i(0, 0), 1).distance_to(&vec2i(1, 1)), 1);
        assert_eq!(Segment::new(vec2i(0, 3), vec2i(10, 3)).distance_to(&rect2i(0, 0, 1, 1)), 2);
        assert_eq!(Segment::new(vec2i(0, 3), vec2i(10, 3)).direction_to(&rect2i(0, 0, 1, 1)), vec2i(0, -2));
        assert_eq!(Ellipse::new(vec2i(0, 0), vec2i(4, 2)).distance_to(&vec2i(0, 5)), 3);
        // Unsigned: the distance only.
        let rect: Rectangle<u32, 2> = rectangle2(0, 0, 1, 1);
        assert_eq!(rect.distance_to(&Circle::new(vector2(4u32, 5), 2)), 5);
        assert_eq!(rect.distance_to(&vector2(4u32, 5)), 7);
        assert_eq!(Segment::new(vector2(0u8, 3), vector2(10, 3)).distance_to(&rectangle2(0u8, 0, 1, 1)), 2);
    }

    /// Every pair of shapes has a distance and a direction.
    fn every_pair<T>(c: impl Fn(i8) -> T)
    where
        T: DistanceScalar + NumberSigned + core::fmt::Debug,
    {
        macro_rules! shapes_at {
            ($o:expr) => {{
                let o: Vector2<T> = $o;
                let (zero, one, two) = (c(0), c(1), c(2));
                let s = (
                    o,
                    rectangle2(o.x, o.y, one, one),
                    MinMax::from(rectangle2(o.x, o.y, one, one)),
                    Ray::new(o, o + vector2(one, zero)),
                    Line::new(o, o + vector2(one, zero)),
                    Segment::new(o, o + vector2(one, zero)),
                    Circle::new(o, one),
                    Ellipse::new(o, vector2(one, two)),
                );
                let t = (
                    Tickness::new(s.0, one),
                    Tickness::new(s.1, one),
                    Tickness::new(s.2, one),
                    Tickness::new(s.3, one),
                    Tickness::new(s.4, one),
                    Tickness::new(s.5, one),
                    Tickness::new(s.6, one),
                    Tickness::new(s.7, one),
                );
                // A tapered infinite line always ends up touching a parallel one: only the segment is tapered.
                let r = (Tickness::new(s.3, [one, one]), Tickness::new(s.4, [one, one]), Tickness::new(s.5, [one, two]));
                let range = LineRange::from(s.5);
                let l = (range, Tickness::new(range, one), Tickness::new(range, [one, two]));
                (s, t, r, l)
            }};
        }
        let (s, t, r, l) = shapes_at!(vector2(c(0), c(0)));
        // Lines are infinite on x: move away on y.
        let (fs, ft, fr, fl) = shapes_at!(vector2(c(0), c(100)));
        macro_rules! check_pairs {
            ([$($a:expr),*] $near:tt $far:tt) => { $( check_pairs!(@one $a, $near, $far); )* };
            (@one $a:expr, [$($b:expr),*], [$($f:expr),*]) => {
                $(
                    assert_eq!($a.distance_to(&$b), T::ZERO, "{:?} {:?}", $a, $b);
                    assert_eq!($a.direction_to(&$b), Vector::ZERO, "{:?} {:?}", $a, $b);
                    assert!($a.distance_to(&$f) > c(90), "{:?} {:?}", $a, $f);
                    assert!($a.direction_to(&$f).y > c(90), "{:?} {:?}", $a, $f);
                )*
            };
        }
        check_pairs!(
            [s.0, s.1, s.2, s.3, s.4, s.5, s.6, s.7, t.0, t.1, t.2, t.3, t.4, t.5, t.6, t.7, r.0, r.1, r.2, l.0, l.1, l.2]
            [s.0, s.1, s.2, s.3, s.4, s.5, s.6, s.7, t.0, t.1, t.2, t.3, t.4, t.5, t.6, t.7, r.0, r.1, r.2, l.0, l.1, l.2]
            [fs.0, fs.1, fs.2, fs.3, fs.4, fs.5, fs.6, fs.7, ft.0, ft.1, ft.2, ft.3, ft.4, ft.5, ft.6, ft.7, fr.0, fr.1, fr.2, fl.0, fl.1, fl.2]
        );
    }

    #[test]
    fn every_pair_float() {
        every_pair(|x| x as f32);
        every_pair(|x| x as f64);
    }

    #[test]
    fn every_pair_integer() {
        every_pair(|x| x as i32);
        every_pair(|x| x as i64);
    }
}
