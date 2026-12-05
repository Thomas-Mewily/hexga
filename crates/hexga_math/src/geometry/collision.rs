use super::*;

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
                DistanceEuclideOrManhattan: DistancePolicy<T>,
            {
                type Output = T;
                fn distance_to(&self, rhs: &$b) -> T {
                    DistanceEuclideOrManhattan::length(box_gap($fa(self), $fb(rhs)))
                }
            }
            impl<T, const N: usize> ShapeDistance<T, $b, N> for $a
            where
                T: NumberSigned,
                DistanceEuclideOrManhattan: DistancePolicy<T>,
            {
                fn direction_to(&self, rhs: &$b) -> Vector<T, N> {
                    box_direction($fa(self), $fb(rhs))
                }
            }
        )*
    };
}

/// A convex shape, before being rounded.
#[derive(Clone, Copy)]
enum Core<T, const N: usize> {
    Point(Vector<T, N>),
    Box(Vector<T, N>, Vector<T, N>),
    /// `from + dir * t` with `t` in `lo..=hi` (unbounded when `None`).
    Linear {
        from: Vector<T, N>,
        dir: Vector<T, N>,
        lo: Option<T>,
        hi: Option<T>,
    },
    Ellipse {
        center: Vector<T, N>,
        radius: Vector<T, N>,
    },
}

/// Every point within `radius` of `core`.
#[derive(Clone, Copy)]
struct Rounded<T, const N: usize> {
    core: Core<T, N>,
    radius: T,
}

impl<T: Float, const N: usize> Rounded<T, N> {
    const fn new(core: Core<T, N>) -> Self {
        Self { core, radius: T::ZERO }
    }
    /// A box grows on every side, other shapes get a bigger radius.
    fn thicken(self, tickness: T) -> Self {
        match self.core {
            Core::Box(min, max) => {
                let t = Vector::splat(tickness);
                Self { core: Core::Box(min - t, max + t), radius: self.radius }
            }
            _ => Self { core: self.core, radius: self.radius + tickness },
        }
    }
}

trait ToRounded<T, const N: usize> {
    fn to_rounded(&self) -> Rounded<T, N>;
}

impl<T: Float, const N: usize> ToRounded<T, N> for Vector<T, N> {
    fn to_rounded(&self) -> Rounded<T, N> {
        Rounded::new(Core::Point(*self))
    }
}
impl<T: Float, const N: usize> ToRounded<T, N> for Rectangle<T, N> {
    fn to_rounded(&self) -> Rounded<T, N> {
        let (min, max) = rect_box(self);
        Rounded::new(Core::Box(min, max))
    }
}
impl<T: Float, const N: usize> ToRounded<T, N> for MinMax<T, N> {
    fn to_rounded(&self) -> Rounded<T, N> {
        let (min, max) = rect_box(self);
        Rounded::new(Core::Box(min, max))
    }
}
impl<T: Float, const N: usize> ToRounded<T, N> for Line<T, N> {
    fn to_rounded(&self) -> Rounded<T, N> {
        Rounded::new(Core::Linear { from: self.from, dir: self.to - self.from, lo: None, hi: None })
    }
}
impl<T: Float, const N: usize> ToRounded<T, N> for Ray<T, N> {
    fn to_rounded(&self) -> Rounded<T, N> {
        Rounded::new(Core::Linear { from: self.from, dir: self.to - self.from, lo: Some(T::ZERO), hi: None })
    }
}
impl<T: Float, const N: usize> ToRounded<T, N> for Segment<T, N> {
    fn to_rounded(&self) -> Rounded<T, N> {
        Rounded::new(Core::Linear { from: self.from, dir: self.to - self.from, lo: Some(T::ZERO), hi: Some(T::ONE) })
    }
}
impl<T: Float, const N: usize> ToRounded<T, N> for Circle<T, N> {
    fn to_rounded(&self) -> Rounded<T, N> {
        Rounded { core: Core::Point(self.center), radius: Abs::abs(self.radius) }
    }
}
impl<T: Float, const N: usize> ToRounded<T, N> for Ellipse<T, N> {
    fn to_rounded(&self) -> Rounded<T, N> {
        Rounded::new(Core::Ellipse { center: self.center, radius: self.radius.map(Abs::abs) })
    }
}
impl<X, T: Float, const N: usize> ToRounded<T, N> for Tickness<X, T>
where
    X: ToRounded<T, N>,
{
    fn to_rounded(&self) -> Rounded<T, N> {
        self.value.to_rounded().thicken(self.tickness)
    }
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

fn scale<T: Float, const N: usize>(v: Vector<T, N>, s: T) -> Vector<T, N> {
    v.map(|x| x * s)
}

fn length_squared<T: Float, const N: usize>(v: Vector<T, N>) -> T {
    v.dot(v)
}

/// The closest point of a solid axis-aligned ellipse to `point`.
fn ellipse_closest_point<T: Float, const N: usize>(center: Vector<T, N>, radius: Vector<T, N>, point: Vector<T, N>) -> Vector<T, N> {
    let y = point - center;
    // The closest point is `r² y / (r² + t)` on each axis, with `t >= 0` putting it on the surface (or `t = 0` inside).
    let at = |t: T| -> Vector<T, N> {
        Vector::from_array(core::array::from_fn(|i| {
            let r2 = radius[i] * radius[i];
            if r2 == T::ZERO { T::ZERO } else { r2 * y[i] / (r2 + t) }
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
        return center + at(T::ZERO);
    }
    let (mut lo, mut hi) = (T::ZERO, radius.into_iter().fold(T::ZERO, Max::max) * Float::sqrt(length_squared(y)));
    for _ in 0..128 {
        let mid = (lo + hi) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        if outside(mid) { lo = mid } else { hi = mid }
    }
    center + at(hi)
}

impl<T: Float, const N: usize> Core<T, N> {
    fn closest_point(&self, point: Vector<T, N>) -> Vector<T, N> {
        match *self {
            Core::Point(p) => p,
            Core::Box(min, max) => Vector::from_array(core::array::from_fn(|i| clamp_opt(point[i], Some(min[i]), Some(max[i])))),
            Core::Linear { from, dir, lo, hi } => {
                let dd = length_squared(dir);
                let t = if dd == T::ZERO { T::ZERO } else { (point - from).dot(dir) / dd };
                from + scale(dir, clamp_opt(t, lo, hi))
            }
            Core::Ellipse { center, radius } => ellipse_closest_point(center, radius, point),
        }
    }

    /// A point inside a bounded shape, and a radius around it containing the shape.
    fn bounding_ball(&self) -> (Vector<T, N>, T) {
        match *self {
            Core::Point(p) => (p, T::ZERO),
            Core::Box(min, max) => ((min + max).map(|x| x * T::HALF), Float::sqrt(length_squared(max - min)) * T::HALF),
            Core::Ellipse { center, radius } => (center, radius.into_iter().fold(T::ZERO, Max::max)),
            Core::Linear { from, .. } => (from, T::ZERO),
        }
    }
}

/// Closest points of two boxes.
fn box_box<T: Float, const N: usize>(a_min: Vector<T, N>, a_max: Vector<T, N>, b_min: Vector<T, N>, b_max: Vector<T, N>) -> (Vector<T, N>, Vector<T, N>) {
    let mut a = Vector::ZERO;
    let mut b = Vector::ZERO;
    for i in 0..N {
        if a_max[i] < b_min[i] {
            (a[i], b[i]) = (a_max[i], b_min[i]);
        } else if b_max[i] < a_min[i] {
            (a[i], b[i]) = (a_min[i], b_max[i]);
        } else {
            let mid = (Max::max(a_min[i], b_min[i]) + Min::min(a_max[i], b_max[i])) * T::HALF;
            (a[i], b[i]) = (mid, mid);
        }
    }
    (a, b)
}

/// Closest points of two lines, rays or segments.
fn linear_linear<T: Float, const N: usize>(
    (p1, d1, lo1, hi1): (Vector<T, N>, Vector<T, N>, Option<T>, Option<T>),
    (p2, d2, lo2, hi2): (Vector<T, N>, Vector<T, N>, Option<T>, Option<T>),
) -> (Vector<T, N>, Vector<T, N>) {
    let r = p1 - p2;
    let (a, e, f) = (length_squared(d1), length_squared(d2), d2.dot(r));
    let (s, t);
    if a == T::ZERO && e == T::ZERO {
        (s, t) = (clamp_opt(T::ZERO, lo1, hi1), clamp_opt(T::ZERO, lo2, hi2));
    } else if a == T::ZERO {
        s = clamp_opt(T::ZERO, lo1, hi1);
        t = clamp_opt(f / e, lo2, hi2);
    } else {
        let c = d1.dot(r);
        if e == T::ZERO {
            t = clamp_opt(T::ZERO, lo2, hi2);
            s = clamp_opt(-c / a, lo1, hi1);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let s0 = if denom != T::ZERO { clamp_opt((b * f - c * e) / denom, lo1, hi1) } else { clamp_opt(T::ZERO, lo1, hi1) };
            let t0 = (b * s0 + f) / e;
            let t1 = clamp_opt(t0, lo2, hi2);
            if t1 != t0 {
                t = t1;
                s = clamp_opt((t * b - c) / a, lo1, hi1);
            } else {
                (s, t) = (s0, t0);
            }
        }
    }
    (p1 + scale(d1, s), p2 + scale(d2, t))
}

/// Closest points of a line, ray or segment and a bounded convex shape.
fn linear_convex<T: Float, const N: usize>(
    (from, dir, lo, hi): (Vector<T, N>, Vector<T, N>, Option<T>, Option<T>),
    other: &Core<T, N>,
) -> (Vector<T, N>, Vector<T, N>) {
    let dd = length_squared(dir);
    if dd == T::ZERO {
        let p = from + scale(dir, clamp_opt(T::ZERO, lo, hi));
        return (p, other.closest_point(p));
    }
    let at = |t: T| from + scale(dir, t);
    let gap = |t: T| {
        let p = at(t);
        length_squared(other.closest_point(p) - p)
    };

    // The closest point is no further than this from the projection of the center.
    let (center, radius) = other.bounding_ball();
    let tp = (center - from).dot(dir) / dd;
    let reach = (Float::sqrt(length_squared(at(clamp_opt(tp, lo, hi)) - center)) + radius) / Float::sqrt(dd);
    let mut a = clamp_opt(tp - reach, lo, hi);
    let mut b = clamp_opt(tp + reach, lo, hi);

    // Golden section search: the gap is convex along the line.
    let five = T::ONE + T::ONE + T::ONE + T::ONE + T::ONE;
    let inv_phi = (Float::sqrt(five) - T::ONE) * T::HALF;
    let mut x1 = b - inv_phi * (b - a);
    let mut x2 = a + inv_phi * (b - a);
    let (mut f1, mut f2) = (gap(x1), gap(x2));
    for _ in 0..128 {
        if f1 < f2 {
            b = x2;
            (x2, f2) = (x1, f1);
            x1 = b - inv_phi * (b - a);
            f1 = gap(x1);
        } else {
            a = x1;
            (x1, f1) = (x2, f2);
            x2 = a + inv_phi * (b - a);
            f2 = gap(x2);
        }
    }
    // Refine with alternating projections (never increases the gap), to land exactly on flat parts.
    let linear = Core::Linear { from, dir, lo, hi };
    let mut p = at((a + b) * T::HALF);
    let mut q = other.closest_point(p);
    for _ in 0..8 {
        let np = linear.closest_point(q);
        let nq = other.closest_point(np);
        if length_squared(nq - np) > length_squared(q - p) || (np == p && nq == q) {
            break;
        }
        (p, q) = (np, nq);
    }
    (p, q)
}

/// Closest points of two bounded convex shapes, by alternating projections.
fn convex_convex<T: Float, const N: usize>(a: &Core<T, N>, b: &Core<T, N>) -> (Vector<T, N>, Vector<T, N>) {
    let mut pa = a.closest_point(b.bounding_ball().0);
    let mut pb = b.closest_point(pa);
    for _ in 0..256 {
        let na = a.closest_point(pb);
        let nb = b.closest_point(na);
        if na == pa && nb == pb {
            break;
        }
        (pa, pb) = (na, nb);
    }
    (pa, pb)
}

fn closest_pair<T: Float, const N: usize>(a: &Core<T, N>, b: &Core<T, N>) -> (Vector<T, N>, Vector<T, N>) {
    match (*a, *b) {
        (Core::Point(p), _) => (p, b.closest_point(p)),
        (_, Core::Point(p)) => (a.closest_point(p), p),
        (Core::Box(a_min, a_max), Core::Box(b_min, b_max)) => box_box(a_min, a_max, b_min, b_max),
        (Core::Linear { from: f1, dir: d1, lo: l1, hi: h1 }, Core::Linear { from: f2, dir: d2, lo: l2, hi: h2 }) => {
            linear_linear((f1, d1, l1, h1), (f2, d2, l2, h2))
        }
        (Core::Linear { from, dir, lo, hi }, _) => linear_convex((from, dir, lo, hi), b),
        (_, Core::Linear { from, dir, lo, hi }) => {
            let (pb, pa) = linear_convex((from, dir, lo, hi), a);
            (pa, pb)
        }
        _ => convex_convex(a, b),
    }
}

fn rounded_distance<T: Float, const N: usize>(a: Rounded<T, N>, b: Rounded<T, N>) -> T {
    let (pa, pb) = closest_pair(&a.core, &b.core);
    Max::max(Float::sqrt(length_squared(pb - pa)) - a.radius - b.radius, T::ZERO)
}

fn rounded_direction<T: Float, const N: usize>(a: Rounded<T, N>, b: Rounded<T, N>) -> Vector<T, N> {
    let (pa, pb) = closest_pair(&a.core, &b.core);
    let delta = pb - pa;
    let length = Float::sqrt(length_squared(delta));
    let radius = a.radius + b.radius;
    if length <= radius { Vector::ZERO } else { scale(delta, (length - radius) / length) }
}

macro_rules! impl_float_distance {
    (@pairs [$($a:ty),*] $b:tt) => {
        $( impl_float_distance!(@one $a, $b); )*
    };
    (@one $a:ty, [$($b:ty),*]) => {
        $(
            impl<T, const N: usize> Distance<$b> for $a
            where
                T: Float,
            {
                type Output = T;
                fn distance_to(&self, rhs: &$b) -> T {
                    rounded_distance(ToRounded::<T, N>::to_rounded(self), ToRounded::<T, N>::to_rounded(rhs))
                }
            }
            impl<T, const N: usize> ShapeDistance<T, $b, N> for $a
            where
                T: Float,
            {
                fn direction_to(&self, rhs: &$b) -> Vector<T, N> {
                    rounded_direction(ToRounded::<T, N>::to_rounded(self), ToRounded::<T, N>::to_rounded(rhs))
                }
            }
        )*
    };
}

macro_rules! impl_shape_distance {
    (box: [$($box:ty => $box_fn:ident),*], other: [$($other:ty),*]) => {
        impl_box_distance!(@pairs [$($box => $box_fn),*] [$($box => $box_fn),*]);
        impl_float_distance!(@pairs [$($other),*] [$($other),*, $($box),*]);
        impl_float_distance!(@pairs [$($box),*] [$($other),*]);
    };
}

impl_shape_distance!(
    box: [Vector<T, N> => point_box, Rectangle<T, N> => rect_box, MinMax<T, N> => rect_box],
    other: [
        Ray<T, N>, Line<T, N>, Segment<T, N>, Circle<T, N>, Ellipse<T, N>,
        Tickness<Vector<T, N>, T>, Tickness<Rectangle<T, N>, T>, Tickness<MinMax<T, N>, T>,
        Tickness<Ray<T, N>, T>, Tickness<Line<T, N>, T>, Tickness<Segment<T, N>, T>,
        Tickness<Circle<T, N>, T>, Tickness<Ellipse<T, N>, T>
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

    fn tick<X>(value: X, tickness: float) -> Tickness<X, float> {
        Tickness { value, tickness }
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
        assert_near(ellipse.distance_to(&circle.into_ellipse_at(vec2(10., 0.))), 4.);
        assert_near(ellipse.distance_to(&rect2(6., -1., 2., 2.)), 2.);
        assert_near_vec(ellipse.direction_to(&rect2(6., -1., 2., 2.)), vec2(2., 0.));
    }

    trait IntoEllipseAt {
        fn into_ellipse_at(self, center: Vec2) -> Ellipse<float, 2>;
    }
    impl IntoEllipseAt for Circle<float, 2> {
        fn into_ellipse_at(self, center: Vec2) -> Ellipse<float, 2> {
            Ellipse::new(center, Vector::splat(self.radius))
        }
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
        assert_near(Segment::new(vec2(-1., 3.), vec2(3., -1.)).distance_to(&Ellipse::new(vec2(5., 5.), vec2(1., 1.))), 5. * 2f32.sqrt() as float - 1. - 2f32.sqrt() as float);
    }

    #[test]
    fn tickness() {
        // A rectangle grows on every side.
        let rect = tick(rect2(0., 0., 1., 1.), 1.);
        assert_eq!(rect.distance_to(&vec2(3., 0.5)), 1.);
        assert_near(rect.distance_to(&vec2(3., 3.)), 2f32.sqrt() as float);
        // Other shapes get a radius.
        let capsule = tick(Segment::new(vec2(0., 0.), vec2(10., 0.)), 1.);
        assert_eq!(capsule.distance_to(&vec2(5., 4.)), 3.);
        assert_eq!(capsule.direction_to(&vec2(5., 4.)), vec2(0., 3.));
        assert_eq!(tick(vec2(0., 0.), 2.).distance_to(&tick(Circle::new(vec2(10., 0.), 3.), 1.)), 4.);
        assert_eq!(capsule.distance_to(&tick(rect2(4., 3., 2., 2.), 1.)), 1.);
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

    /// Every pair of shapes has a distance and a direction.
    #[test]
    fn every_pair() {
        macro_rules! shapes_at {
            ($o:expr) => {{
                let o: Vec2 = $o;
                let s = (
                    o,
                    rect2(o.x, o.y, 1., 1.),
                    MinMax::from(rect2(o.x, o.y, 1., 1.)),
                    Ray::new(o, o + vec2(1., 0.)),
                    Line::new(o, o + vec2(1., 0.)),
                    Segment::new(o, o + vec2(1., 0.)),
                    Circle::new(o, 1.),
                    Ellipse::new(o, vec2(1., 2.)),
                );
                let t = (tick(s.0, 1.), tick(s.1, 1.), tick(s.2, 1.), tick(s.3, 1.), tick(s.4, 1.), tick(s.5, 1.), tick(s.6, 1.), tick(s.7, 1.));
                (s, t)
            }};
        }
        let (s, t) = shapes_at!(vec2(0., 0.));
        // Lines are infinite on x: move away on y.
        let (fs, ft) = shapes_at!(vec2(0., 100.));
        macro_rules! check_pairs {
            ([$($a:expr),*] $near:tt $far:tt) => { $( check_pairs!(@one $a, $near, $far); )* };
            (@one $a:expr, [$($b:expr),*], [$($f:expr),*]) => {
                $(
                    assert_eq!($a.distance_to(&$b), 0., "{:?} {:?}", $a, $b);
                    assert_eq!($a.direction_to(&$b), Vector::ZERO, "{:?} {:?}", $a, $b);
                    assert!($a.distance_to(&$f) > 90., "{:?} {:?}", $a, $f);
                    assert!($a.direction_to(&$f).y > 90., "{:?} {:?}", $a, $f);
                )*
            };
        }
        check_pairs!(
            [s.0, s.1, s.2, s.3, s.4, s.5, s.6, s.7, t.0, t.1, t.2, t.3, t.4, t.5, t.6, t.7]
            [s.0, s.1, s.2, s.3, s.4, s.5, s.6, s.7, t.0, t.1, t.2, t.3, t.4, t.5, t.6, t.7]
            [fs.0, fs.1, fs.2, fs.3, fs.4, fs.5, fs.6, fs.7, ft.0, ft.1, ft.2, ft.3, ft.4, ft.5, ft.6, ft.7]
        );
    }
}
