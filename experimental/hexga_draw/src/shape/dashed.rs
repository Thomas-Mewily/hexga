use super::*;

/// How the dashes of a [`DashedLine`] move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DashDirection {
    /// From `from` to `to`.
    #[default]
    Forward,
    /// From `to` to `from`.
    Backward,
    /// From the center to both ends.
    Outward,
    /// From both ends to the center.
    Inward,
}

/// A line made of dashes, which can move.
///
/// ```ignore
/// // From the middle to both ends, half a unit each second.
/// Draw.dashed_line().from(vec2(0., 0.)).to(vec2(4., 0.)).center(0.5).moving(DashDirection::Outward, 0.5);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DashedLine<F: Float = float, const N: usize = 2> {
    /// A line or a ray goes up to the sides of the viewport.
    pub line: LineRange<F, N>,
    /// `None` for the current color.
    pub color: Option<Color>,
    /// `None` for the current thickness.
    pub thickness: Option<F>,
    /// The length of a dash.
    pub dash: F,
    /// The length between two dashes.
    pub gap: F,
    /// Where the dashes are centered: there is a dash in the middle of it when they don't move. `0` is `from` and `1` is `to`.
    pub center: F,
    pub direction: DashDirection,
    /// How much the dashes move each second, in the direction.
    pub speed: F,
    /// How long the dashes have been moving. `None` for the time since the launch of the app.
    pub time: Option<Time>,
}

impl<F: Float, const N: usize> DashedLine<F, N> {
    /// With more dashes than that (ex: zoomed out a lot), the line is drawn without gap.
    pub const MAX_DASHES: usize = 4096;

    pub fn new(line: impl Into<LineRange<F, N>>) -> Self {
        let dash = F::cast_from(0.1);
        Self { line: line.into(), color: None, thickness: None, dash, gap: dash, center: F::ZERO, direction: ___(), speed: F::ZERO, time: None }
    }
    pub fn with_color(self, color: impl Into<Option<Color>>) -> Self {
        Self { color: color.into(), ..self }
    }
    pub fn with_thickness(self, thickness: impl Into<Option<F>>) -> Self {
        Self { thickness: thickness.into(), ..self }
    }
    /// The length of a dash, and the length between two dashes.
    pub fn with_dash(self, dash: F, gap: F) -> Self {
        Self { dash, gap, ..self }
    }
    /// See [`Self::center`].
    pub fn with_center(self, center: F) -> Self {
        Self { center, ..self }
    }
    /// The direction of the dashes, and how much they move each second.
    pub fn moving(self, direction: DashDirection, speed: F) -> Self {
        Self { direction, speed, ..self }
    }
    /// The dashes at this time, instead of the time since the launch of the app: to pause them, or to slow them down.
    pub fn at(self, time: impl Into<Option<Time>>) -> Self {
        Self { time: time.into(), ..self }
    }

    /// The dashes between `min` and `max`, two distances from the center. `None` if there are too many of them.
    fn dashes(&self, min: float, max: float) -> Option<Vec<(float, float)>>
    where
        float: CastFrom<F>,
    {
        let [dash, gap, speed] = [self.dash, self.gap, self.speed].map(float::cast_from);
        let period = dash + gap;
        if !(dash > 0. && gap > 0. && (max - min) / period <= Self::MAX_DASHES as float) {
            return None;
        }
        // In `f64`: the offset stays precise when the time is long.
        let seconds = if speed == 0. { 0. } else { self.time.map_or_else(|| TimeOf::<f64>::since_launch().secs(), |time| time.secs() as f64) };
        let offset = (seconds * speed as f64).rem_euclid(period as f64) as float;

        let mut dashes = Vec::new();
        let mut add = |offset: float, min: float, max: float, mirrored: bool| {
            let first = ((min - offset) / period - 0.5).floor() as i64;
            let last = ((max - offset) / period + 0.5).ceil() as i64;
            for i in first..=last {
                let middle = offset + i as float * period;
                let (from, to) = (float::max(middle - dash / 2., min), float::min(middle + dash / 2., max));
                if from < to {
                    dashes.push(if mirrored { (-to, -from) } else { (from, to) });
                }
            }
        };
        match self.direction {
            DashDirection::Forward => add(offset, min, max, false),
            DashDirection::Backward => add(-offset, min, max, false),
            DashDirection::Outward | DashDirection::Inward => {
                let offset = if self.direction == DashDirection::Outward { offset } else { -offset };
                // Each side of the center: the other one is mirrored.
                add(offset, float::max(min, 0.), max, false);
                add(offset, float::max(-max, 0.), -min, true);
            }
        }
        Some(dashes)
    }
}

impl<D: Drawer, F> Drawable<D> for DashedLine<F>
where
    F: Float,
    float: CastFrom<F>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let color = self.color.unwrap_or_else(|| drawer.color());
        let thickness = self.thickness.map_or_else(|| drawer.thickness(), float::cast_from);
        let (from, to): (Vec2, Vec2) = (self.line.from_pos().cast_into(), self.line.to_pos().cast_into());
        let length = (to - from).length();
        if length == 0. {
            return;
        }
        let direction = (to - from) / length;

        let mut min = if self.line.start_bound().is_included() { 0. } else { float::NEG_INFINITY };
        let mut max = if self.line.end_bound().is_included() { length } else { float::INFINITY };
        // A short segment is drawn completely: it can be captured in a mesh, then drawn with another camera.
        let is_short = (max - min) / float::cast_from(self.dash + self.gap) <= 256.;
        if !is_short {
            let Some(visible) = drawer.visible_part(from, direction, thickness, min, max) else {
                return;
            };
            (min, max) = visible;
        }

        let center = length * float::cast_from(self.center);
        let dashes = self.dashes(min - center, max - center).unwrap_or_else(|| vec![(min - center, max - center)]);
        for (start, end) in dashes {
            let dash = DrawLine::new(from + direction * (center + start), from + direction * (center + end));
            DrawWith::new((color, LineThickness(thickness)), dash).draw_in(drawer);
        }
    }
}

/// Draws a [`DashedLine`] with any [`Drawer`]: `Draw.dashed_line().from(a).to(b).dash(0.1, 0.05)`.
pub trait DrawDashedLineExt: Drawer + Sized {
    /// A line made of dashes, which can move ([`DashedLine::moving`]), from `(0, 0)` to `(1, 1)` by default.
    #[inline]
    fn dashed_line(&mut self) -> Drawing<'_, Self, DashedLine> {
        self.shape(DashedLine::new(Segment2::SIZED_ONE))
    }
}
impl<D: Drawer> DrawDashedLineExt for D {}
impl<D: Drawer, T: DrawState<D>> Drawing<'_, D, DashedLine, T> {
    /// A segment from this point.
    #[inline]
    pub fn from(self, from: Vec2) -> Self {
        self.map_shape(|dashed| DashedLine { line: Segment2::new(from, dashed.line.to_pos()).into(), ..dashed })
    }
    /// A segment to this point.
    #[inline]
    pub fn to(self, to: Vec2) -> Self {
        self.map_shape(|dashed| DashedLine { line: Segment2::new(dashed.line.from_pos(), to).into(), ..dashed })
    }
    /// The first point of its line.
    #[inline]
    pub fn get_from(&self) -> Vec2 {
        self.get_shape().line.from_pos()
    }
    /// The second point of its line.
    #[inline]
    pub fn get_to(&self) -> Vec2 {
        self.get_shape().line.to_pos()
    }
    /// The length of a dash, and the length between two dashes.
    #[inline]
    pub fn dash(self, dash: float, gap: float) -> Self {
        self.map_shape(|dashed| dashed.with_dash(dash, gap))
    }
    /// The length of a dash, and the length between two dashes.
    #[inline]
    pub fn get_dash(&self) -> (float, float) {
        (self.get_shape().dash, self.get_shape().gap)
    }
    /// The direction of the dashes, and how much they move each second.
    #[inline]
    pub fn moving(self, direction: DashDirection, speed: float) -> Self {
        self.map_shape(|dashed| dashed.moving(direction, speed))
    }
    /// The dashes at this time: see [`DashedLine::at`].
    #[inline]
    pub fn at(self, time: impl Into<Option<Time>>) -> Self {
        self.map_shape(|dashed| dashed.at(time))
    }
}
drawing_properties! {
    impl[] DashedLine<> {
        /// A segment, or a line or a ray: up to the sides of the viewport.
        line(impl Into<LineRange<float, 2>>), map_line, get_line: LineRange<float, 2> = |shape| shape.line;
        /// Where the dashes are centered: `0` is `from` and `1` is `to`, see [`DashedLine::center`].
        center(float), map_center, get_center: float = |shape| shape.center;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn assert_dashes(line: DashedLine, min: float, max: float, expected: &[(float, float)]) {
        let dashes = line.dashes(min, max).unwrap();
        assert_eq!(dashes.len(), expected.len(), "{dashes:?}");
        for ((from, to), (expected_from, expected_to)) in dashes.iter().zip(expected) {
            assert!((from - expected_from).abs() < 1e-4 && (to - expected_to).abs() < 1e-4, "{dashes:?}");
        }
    }

    #[test]
    fn a_dash_is_in_the_middle_of_the_center_and_cut_at_the_ends() {
        let line = DashedLine::new(Segment2::new(vec2(0., 0.), vec2(10., 0.))).with_dash(2., 1.);
        assert_dashes(line, 0., 6., &[(0., 1.), (2., 4.), (5., 6.)]);
        assert_dashes(line, -3., 3., &[(-3., -2.), (-1., 1.), (2., 3.)]);
    }

    #[test]
    fn dashes_move_in_the_direction() {
        let line = DashedLine::new(Segment2::new(vec2(0., 0.), vec2(10., 0.))).with_dash(2., 2.);
        // Moved by one unit.
        let at = |direction| line.moving(direction, 0.5).at(Time::from_secs(2.));
        assert_dashes(at(DashDirection::Forward), 0., 6., &[(0., 2.), (4., 6.)]);
        assert_dashes(at(DashDirection::Backward), 0., 6., &[(2., 4.)]);
        assert_dashes(at(DashDirection::Outward), -3., 6., &[(0., 2.), (4., 6.), (-2., 0.)]);
        assert_dashes(at(DashDirection::Inward), -3., 6., &[(2., 4.), (-3., -2.)]);
    }

    #[test]
    fn the_number_can_be_chosen() {
        let segment = Segment::new(Vector2::<f64>::new(0., 0.), Vector2::<f64>::new(10., 0.));
        let line: DashedLine<f64> = DashedLine::new(segment).with_dash(2., 1.);
        assert_eq!(line.dashes(0., 6.).unwrap(), [(0., 1.), (2., 4.), (5., 6.)]);
    }

    #[test]
    fn too_many_dashes_is_a_line() {
        let line = DashedLine::new(Segment2::new(vec2(0., 0.), vec2(10., 0.))).with_dash(1e-4, 1e-4);
        assert_eq!(line.dashes(0., 10.), None);
        assert_eq!(line.with_dash(1., 0.).dashes(0., 10.), None);
    }
}
