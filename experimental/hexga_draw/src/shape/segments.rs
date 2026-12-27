//! How many segments a curve is drawn with, and where they are: [`SegmentPrecision`].
use super::*;
use hexga_core::range::Range;
use std::ops::{RangeFrom, RangeInclusive, RangeToInclusive};

/// How a curve is cut in segments: an ellipse, the outline of a circle, a trajectory, a texture along a trajectory...
///
/// Their count is chosen when it is drawn, from its size on the screen, in [`Self::precision`]: the segments aren't
/// visible, and a small curve has few of them. Times the detail of the drawer ([`Drawer::detail`]): the engine lowers it when the frames
/// take too long. Where they are along the curve is its [`SegmentSpacing`].
///
/// A number, a range or a spacing converts to it:
///
/// ```ignore
/// DrawCircle::new(center, radius).with_segments(6); // a hexagon
/// DrawOutline::new(curve).with_segments(8..=64); // the same as 8..65
/// DrawOutline::new(curve).with_segments(SegmentSpacing::Even);
/// DrawOutline::new(curve).with_segments(SegmentPrecision::exactly(20).with_spacing(SegmentSpacing::Even));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(default))]
pub struct SegmentPrecision {
    /// How many: at least its start (and never less than the fewest the shape needs), and less than its end. `8..65`: from 8 to 64. A
    /// single one in it (`20..21`): always that many.
    pub precision: Range<usize>,
    pub spacing: SegmentSpacing,
}

/// Where the segments of a curve are along it, in a [`SegmentPrecision`]. The same for a circle or an arc: it turns as much everywhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum SegmentSpacing {
    /// They all have the same length.
    Even,
    /// Where they are needed: many short ones where the direction of the curve changes fast (a sharp turn, a corner), a few long ones
    /// where it is almost straight.
    Curvature,
    /// The same, but how fast the direction changes counts twice: even more segments in the sharpest turns, however small they are. The
    /// outer side of a wide shape (a texture along a trajectory) stays round there.
    #[default]
    CurvatureSquared,
}

impl Default for SegmentPrecision {
    fn default() -> Self {
        Self::AUTO
    }
}
/// Always that many.
impl From<usize> for SegmentPrecision {
    fn from(count: usize) -> Self {
        Self::exactly(count)
    }
}
impl From<RangeInclusive<usize>> for SegmentPrecision {
    fn from(range: RangeInclusive<usize>) -> Self {
        Self::from(*range.start()..range.end().saturating_add(1))
    }
}
impl From<Range<usize>> for SegmentPrecision {
    fn from(precision: Range<usize>) -> Self {
        Self { precision, ..Self::AUTO }
    }
}
impl From<std::ops::Range<usize>> for SegmentPrecision {
    fn from(range: std::ops::Range<usize>) -> Self {
        Self::from(Range::from(range))
    }
}
impl From<RangeFrom<usize>> for SegmentPrecision {
    fn from(range: RangeFrom<usize>) -> Self {
        Self::from(range.start..=Self::MAX_AUTO)
    }
}
impl From<RangeToInclusive<usize>> for SegmentPrecision {
    fn from(range: RangeToInclusive<usize>) -> Self {
        Self::from(0..=range.end)
    }
}
impl From<SegmentSpacing> for SegmentPrecision {
    fn from(spacing: SegmentSpacing) -> Self {
        Self::AUTO.with_spacing(spacing)
    }
}

impl SegmentPrecision {
    /// The most segments of [`Self::AUTO`].
    pub const MAX_AUTO: usize = 512;
    /// How far from the true curve a segment can be, in pixels, at a detail of `1`.
    pub const TOLERANCE: float = 0.25;
    /// How far a texture along a trajectory can be from its true place, in pixels, at a detail of `1`.
    const TEXTURE_TOLERANCE: float = 1.;
    /// How many times more a sharp turn is seen, at most, with [`SegmentSpacing::CurvatureSquared`].
    const SHARPEST: float = 2.;

    /// As many as needed, where they are needed: the default one.
    pub const AUTO: Self = Self { precision: Range { start: 0, end: Self::MAX_AUTO + 1 }, spacing: SegmentSpacing::CurvatureSquared };

    /// Always that many (at least the fewest the shape needs).
    pub const fn exactly(count: usize) -> Self {
        Self { precision: Range { start: count, end: count.saturating_add(1) }, ..Self::AUTO }
    }
    pub const fn with_spacing(self, spacing: SegmentSpacing) -> Self {
        Self { spacing, ..self }
    }
    /// `count` more at least, and at most.
    pub(crate) fn more(self, count: usize) -> Self {
        let Range { start, end } = self.precision;
        Self { precision: Range { start: start.saturating_add(count), end: end.saturating_add(count) }, ..self }
    }
    /// For a part of the curve: `share` of its length.
    pub(crate) fn part(self, share: float) -> Self {
        let part = |count: usize| (count as float * share).ceil() as usize;
        Self { precision: Range { start: part(self.precision.start), end: part(self.most()) + 1 }, ..self }
    }

    /// The most segments in [`Self::precision`]: its start if it's empty.
    fn most(self) -> usize {
        Ord::max(self.precision.end.saturating_sub(1), self.precision.start)
    }
    /// `count` in the limits, and the fewest the shape needs.
    fn limit(self, count: usize, fewest: usize) -> usize {
        Ord::max(Ord::clamp(count, self.precision.start, self.most()), fewest)
    }

    /// The segments of an arc of `angle` radians and of `radius` (in the unit of the current matrix), drawn by `drawer`, `fewest` at
    /// least.
    pub fn for_arc<D: Drawer + ?Sized>(self, drawer: &D, radius: float, angle: float, fewest: usize) -> usize {
        let radius = radius.abs() * drawer.pixels_per_unit();
        let tolerance = Self::TOLERANCE / float::max(drawer.detail(), 0.01);
        if radius <= tolerance {
            return self.limit(0, fewest);
        }
        // The angle of a segment whose middle is `tolerance` away from the arc.
        let step = 2. * (1. - tolerance / radius).acos();
        self.limit((angle.abs() / step).ceil() as usize, fewest)
    }
    /// The segments of the same length of a line of `length` (in the unit of the current matrix) drawn by `drawer`: one every `pixels`
    /// on the screen (at a detail of `1`), `fewest` at least.
    pub fn for_length<D: Drawer + ?Sized>(self, drawer: &D, length: float, pixels: float, fewest: usize) -> usize {
        let length = length.abs() * drawer.pixels_per_unit() * float::max(drawer.detail(), 0.01);
        self.limit((length / float::max(pixels, 0.01)).ceil() as usize, fewest)
    }

    /// Where a line of `length` turns sharply, its two sides are closer than twice this.
    fn shortest<D: Drawer + ?Sized>(self, drawer: &D, length: float) -> float {
        // Smaller than a pixel, but a turn that small is still big on the outer side of a wide shape.
        let closer = if self.spacing == SegmentSpacing::CurvatureSquared { 32. } else { 1. };
        float::max(Self::TOLERANCE / float::max(drawer.pixels_per_unit() * float::max(drawer.detail(), 0.01), 1e-6), length / 2048.) / closer
    }
    /// The longest distance between the two [`Self::cuts`] around a sharp corner of a trajectory of `length`.
    pub(crate) fn corner_length<D: Drawer + ?Sized>(self, drawer: &D, length: float) -> float {
        self.shortest(drawer, length) * 2.1
    }

    /// Where to cut a trajectory from `from` to `to` (both in it): the distances of the ends of its segments, in order. `tangent`
    /// is its direction at a distance.
    ///
    /// With [`SegmentSpacing::Curvature`], a segment is as long as it can be without being seen, from how much the direction turns along
    /// it. What is drawn goes `across` on each side of the trajectory, turned with it: the wider it is, the more a turn is seen. Out of
    /// the limits, what can be seen is changed until the count is in them. With [`SegmentSpacing::CurvatureSquared`], it is seen up to
    /// [`Self::SHARPEST`] times more in a sharp turn. With [`SegmentSpacing::Even`], see [`Self::for_length`].
    pub(crate) fn cuts<D: Drawer + ?Sized>(self, drawer: &D, (from, to): (float, float), pixels: float, across: float, tangent: impl Fn(float) -> Vec2) -> Vec<float> {
        let length = to - from;
        let even = |count: usize| (0..=count).map(move |i| if i == count { to } else { from + length * i as float / count as float });
        if self.spacing == SegmentSpacing::Even {
            return even(self.for_length(drawer, length, pixels, 1)).collect();
        }
        let (scale, detail) = (drawer.pixels_per_unit(), float::max(drawer.detail(), 0.01));
        // Too far from the trajectory, or its texture too stretched: a segment of this length that turns by this angle.
        let squared = self.spacing == SegmentSpacing::CurvatureSquared;
        let is_seen = |length: float, turn: float, coef: float| {
            // `across * turn / length`: more than one when the turn is smaller than what is drawn is wide.
            let sharp = if squared { float::min(1. + turn + across * turn / float::max(length, 1e-9), Self::SHARPEST) } else { 1. };
            let coef = coef / sharp;
            let bow = (length + across * turn) * turn / 8. * scale;
            let stretch = across * turn / 2. * scale;
            bow > Self::TOLERANCE * coef / detail || stretch > Self::TEXTURE_TOLERANCE * coef / detail
        };
        let turn = |a: Vec2, b: Vec2| (a.x * b.y - a.y * b.x).atan2(a.x * b.x + a.y * b.y).abs();

        // Its direction every few pixels: a turn is never missed. More often in a sharp turn, down to a corner.
        let shortest = self.shortest(drawer, length);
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
                    && (turned > 0.3 || (turned > 0.01 || end - start > shortest * 64.) && is_seen(end - start, turned, 1.))
                {
                    let middle = (start + end) / 2.;
                    next.push((middle, tangent(middle)));
                } else {
                    found.extend(next.pop());
                }
            }
        }

        // Then the longest segments that aren't seen. `coef`: how many times more they can be.
        let cut = |coef: float| {
            let mut cuts = vec![from];
            let (mut start, mut turned) = (from, 0.);
            for pair in found.windows(2) {
                let ((before, a), (end, b)) = (pair[0], pair[1]);
                let more = turn(a, b);
                if before > start && is_seen(end - start, turned + more, coef) {
                    cuts.push(before);
                    (start, turned) = (before, 0.);
                }
                turned += more;
                // A sharp corner: cut on both of its sides, so neither of them is bent.
                if coef <= 1. && more > 0.3 && end - before <= shortest * 2.1 && end < to {
                    if before > start {
                        cuts.push(before);
                    }
                    cuts.push(end);
                    (start, turned) = (end, 0.);
                }
            }
            cuts.push(to);
            // A line: the two sides of a corner are a single point, to draw it sharp.
            if across == 0. {
                for i in (2..Ord::max(cuts.len(), 3) - 1).rev() {
                    if cuts[i] - cuts[i - 1] <= shortest * 2.1 {
                        cuts[i - 1] = (cuts[i - 1] + cuts[i]) / 2.;
                        cuts.remove(i);
                    }
                }
            }
            cuts
        };
        let mut cuts = cut(1.);
        let count = self.limit(cuts.len() - 1, 1);
        if cuts.len() - 1 != count {
            // The most segments up to `count`: from a coef that gives too many, to one that doesn't.
            let (mut low, mut high) = (1., 1.);
            if cuts.len() - 1 > count {
                while cuts.len() - 1 > count && high < 1e12 {
                    (low, high) = (high, high * 4.);
                    cuts = cut(high);
                }
            } else {
                low = 1e-4;
            }
            for _ in 0..12 {
                let middle = float::sqrt(low * high);
                let tried = cut(middle);
                if tried.len() - 1 > count {
                    low = middle;
                } else {
                    high = middle;
                    if tried.len() >= cuts.len() {
                        cuts = tried;
                    }
                }
            }
            // The ones still missing: the longest segments are split, each one in equal parts.
            let mut parts = vec![1usize; cuts.len() - 1];
            let part = |parts: &[usize], i: usize| (cuts[i + 1] - cuts[i]) / parts[i] as float;
            for _ in parts.len()..count {
                if let Some(longest) = (0..parts.len()).max_by(|a, b| part(&parts, *a).total_cmp(&part(&parts, *b))) {
                    parts[longest] += 1;
                }
            }
            if parts.len() < count {
                let split = |i: usize| (0..parts[i]).map({
                    let (start, length) = (cuts[i], part(&parts, i));
                    move |j| start + length * j as float
                });
                cuts = (0..parts.len()).flat_map(split).chain([to]).collect();
            }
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
