//! How many segments a curve is drawn with: [`Segments`].
use super::*;

/// How many segments a curve is drawn with: an ellipse, the outline of a circle, a trajectory, a texture along a trajectory...
///
/// A number converts to it: `DrawCircle::new(center, radius).with_segments(6)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum Segments {
    /// That many (at least the fewest the shape needs).
    Count(usize),
    /// Chosen when it is drawn, from its size on the screen: its segments aren't visible, and a small one has few of them.
    /// Times the detail of the drawer ([`Drawer::detail`]): the engine lowers it when the frames take too long.
    ///
    /// They all have the same length: see [`Self::Auto`].
    CountAuto,
    /// As [`Self::CountAuto`], but along a trajectory they are where they are needed: many short ones where its direction changes
    /// fast (a sharp turn, a corner), a few long ones where it is almost straight.
    #[default]
    Auto,
}

impl From<usize> for Segments {
    fn from(count: usize) -> Self {
        Self::Count(count)
    }
}

impl Segments {
    /// The most segments [`Self::Auto`] and [`Self::CountAuto`] give.
    pub const MAX_AUTO: usize = 512;
    /// How far from the true curve a segment can be with [`Self::Auto`] and [`Self::CountAuto`], in pixels, at a detail of `1`.
    pub const AUTO_TOLERANCE: float = 0.25;
    /// How far a texture along a trajectory can be from its true place with [`Self::Auto`], in pixels, at a detail of `1`.
    const TEXTURE_TOLERANCE: float = 1.;

    /// The segments of an arc of `angle` radians and of `radius` (in the unit of the current matrix), drawn by `drawer`, `min` at
    /// least. It turns as much everywhere: the segments have the same length.
    pub fn for_arc<D: Drawer + ?Sized>(self, drawer: &D, radius: float, angle: float, min: usize) -> usize {
        match self {
            Self::Count(count) => Ord::max(count, min),
            Self::CountAuto | Self::Auto => {
                let radius = radius.abs() * drawer.pixels_per_unit();
                let tolerance = Self::AUTO_TOLERANCE / float::max(drawer.detail(), 0.01);
                if radius <= tolerance {
                    return min;
                }
                // The angle of a segment whose middle is `tolerance` away from the arc.
                let step = 2. * (1. - tolerance / radius).acos();
                Ord::clamp((angle.abs() / step).ceil() as usize, min, Ord::max(min, Self::MAX_AUTO))
            }
        }
    }
    /// The segments (of the same length) of a line of `length` (in the unit of the current matrix) drawn by `drawer`: one every `pixels` on the
    /// screen (at a detail of `1`) with [`Self::CountAuto`] and [`Self::Auto`], `min` at least.
    pub fn for_length<D: Drawer + ?Sized>(self, drawer: &D, length: float, pixels: float, min: usize) -> usize {
        match self {
            Self::Count(count) => Ord::max(count, min),
            Self::CountAuto | Self::Auto => {
                let length = length.abs() * drawer.pixels_per_unit() * float::max(drawer.detail(), 0.01);
                Ord::clamp((length / float::max(pixels, 0.01)).ceil() as usize, min, Ord::max(min, Self::MAX_AUTO))
            }
        }
    }

    /// The shortest segment of [`Self::Auto`] on a trajectory of `length`, at a corner.
    pub(crate) fn shortest<D: Drawer + ?Sized>(drawer: &D, length: float) -> float {
        let pixels = drawer.pixels_per_unit() * float::max(drawer.detail(), 0.01);
        float::max(Self::AUTO_TOLERANCE / float::max(pixels, 1e-6), length / 2048.)
    }

    /// Where to cut a trajectory from `from` to `to` (both in it): the distances of the ends of its segments, in order. `tangent`
    /// is its direction at a distance.
    ///
    /// With [`Self::Auto`], a segment is as long as it can be without being seen, from how much the direction turns along it. What is
    /// drawn goes `across` on each side of the trajectory, turned with it: the wider it is, the more a turn is seen. Otherwise, as many
    /// as [`Self::for_length`] says, of the same length.
    pub(crate) fn cuts<D: Drawer + ?Sized>(self, drawer: &D, (from, to): (float, float), pixels: float, min: usize, across: float, tangent: impl Fn(float) -> Vec2) -> Vec<float> {
        let length = to - from;
        let count = Ord::max(self.for_length(drawer, length, pixels, min), 1);
        let even = |count: usize| (0..=count).map(move |i| if i == count { to } else { from + length * i as float / count as float });
        if self != Self::Auto {
            return even(count).collect();
        }
        let (scale, detail) = (drawer.pixels_per_unit(), float::max(drawer.detail(), 0.01));
        // Too far from the trajectory, or its texture too stretched: a segment of this length that turns by this angle.
        let is_seen = |length: float, turn: float| {
            let bow = (length + across * turn) * turn / 8. * scale;
            let stretch = across * turn / 2. * scale;
            bow > Self::AUTO_TOLERANCE / detail || stretch > Self::TEXTURE_TOLERANCE / detail
        };
        let turn = |a: Vec2, b: Vec2| (a.x * b.y - a.y * b.x).atan2(a.x * b.x + a.y * b.y).abs();

        // Its direction every few pixels: a turn is never missed. More often in a sharp turn, down to a corner.
        let shortest = Self::shortest(drawer, length);
        let probes = Ord::clamp((length * scale / 4.).ceil() as usize, 8, Self::MAX_AUTO / 2);
        let mut found: Vec<(float, Vec2)> = Vec::with_capacity(probes + 1);
        let mut next: Vec<(float, Vec2)> = Vec::new();
        for distance in even(probes) {
            next.push((distance, tangent(distance)));
            while let Some(&(end, direction)) = next.last() {
                if let Some(&(start, before)) = found.last()
                    && end - start > shortest * 2.
                    && let turned = turn(before, direction)
                    // A corner is found exactly, even when it's too small to be seen: it's drawn sharp.
                    && (turned > 0.3 || is_seen(end - start, turned))
                {
                    let middle = (start + end) / 2.;
                    next.push((middle, tangent(middle)));
                } else {
                    found.extend(next.pop());
                }
            }
        }

        // Then the longest segments.
        let mut cuts = vec![from];
        let (mut start, mut turned) = (from, 0.);
        for pair in found.windows(2) {
            let ((before, a), (end, b)) = (pair[0], pair[1]);
            let more = turn(a, b);
            if before > start && is_seen(end - start, turned + more) {
                cuts.push(before);
                (start, turned) = (before, 0.);
            }
            turned += more;
        }
        cuts.push(to);
        // The fewest asked: the longest ones are cut again.
        while cuts.len() <= min {
            let longest = (1..cuts.len()).max_by(|a, b| (cuts[*a] - cuts[a - 1]).total_cmp(&(cuts[*b] - cuts[b - 1]))).unwrap_or(1);
            cuts.insert(longest, (cuts[longest - 1] + cuts[longest]) / 2.);
        }
        cuts
    }
}

/// How big a unit of the current matrix is on the screen.
pub trait PixelsPerUnitExt: Drawer {
    /// The pixels of a unit of the current matrix (the longest of its axes, without perspective).
    fn pixels_per_unit(&self) -> float {
        let (matrix, viewport) = (self.matrix(), self.viewport().rect);
        let origin = matrix * vec4(0., 0., 0., 1.);
        let w = if origin.w == 0. { 1. } else { origin.w };
        let half = viewport.size / 2.;
        let axis = |v: Vec4| (vec2(v.x, v.y) / w * half).length();
        float::max(axis(matrix * vec4(1., 0., 0., 0.)), axis(matrix * vec4(0., 1., 0., 0.)))
    }
}
impl<D: Drawer + ?Sized> PixelsPerUnitExt for D {}
