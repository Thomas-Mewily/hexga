use super::*;

/// How a [`UiPlot`] draws its values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum UiPlotKind {
    /// A line through the values.
    #[default]
    Line,
    /// A bar for each value.
    Bar,
}

/// Values over time (the fps, the memory, a debug value): a line or bars, with its axes (its min and its max on the left). Its
/// value under the cursor is shown. Without axes, as high as a line of text: a sparkline ([`Self::sparkline`]).
///
/// ```ignore
/// ui.ui_add(UiPlot::new(&frame_times).with_range(0., 0.05));
/// ui.ui_add(UiPlot::sparkline(&last_scores));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiPlot<'a> {
    pub values: &'a [float],
    pub kind: UiPlotKind,
    /// The value at the bottom, and the one at the top. `None`: the min and the max of the values.
    pub range: Option<(float, float)>,
    /// Its min and its max written on the left, with lines.
    pub axes: bool,
    /// `None`: the one of [`UiPlotStyle`], or as high as a line of text for a sparkline.
    pub size: Option<UiVec>,
}
impl<'a> UiPlot<'a> {
    pub const fn new(values: &'a [float]) -> Self {
        Self { values, kind: UiPlotKind::Line, range: None, axes: true, size: None }
    }
    /// Without axes, as high as a line of text, 5 times wider.
    pub const fn sparkline(values: &'a [float]) -> Self {
        Self { axes: false, ..Self::new(values) }
    }
    pub const fn with_kind(self, kind: UiPlotKind) -> Self {
        Self { kind, ..self }
    }
    pub const fn with_range(self, min: float, max: float) -> Self {
        Self { range: Some((min, max)), ..self }
    }
    pub const fn with_axes(self, axes: bool) -> Self {
        Self { axes, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    /// The value at the bottom, and the one at the top.
    pub fn bounds(&self) -> (float, float) {
        let (min, max) = self.range.unwrap_or_else(|| self.values.iter().fold((float::MAX, float::MIN), |(min, max), value| (min.min(*value), max.max(*value))));
        if min > max { (0., 1.) } else if min == max { (min - 1., max + 1.) } else { (min, max) }
    }
}
impl<D: UiDrawer> Drawable<D> for UiPlot<'_> {
    /// The index of the value under the cursor.
    type Output = UiOutput<Option<usize>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let interaction = ui.ui_interact(&alloc, UiSense::BLOCK);
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let caption = ui.ui_world(&style.text.caption);
        let (min, max) = self.bounds();
        // The axes take the left.
        let labels = if self.axes {
            let (low, high) = (ui.ui_str(ui_format!("{min:.2}")), ui.ui_str(ui_format!("{max:.2}")));
            let low = ui.with_ui_str(low, |ui, low| ui.text_size(low, caption).x);
            let high = ui.with_ui_str(high, |ui, high| ui.text_size(high, caption).x);
            low.max(high) + caption * 0.5
        } else {
            0.
        };
        let area = Rect2::new(vec2(rect.pos.x + labels, rect.pos.y), vec2((rect.size.x - labels).max(0.), rect.size.y));
        let count = self.values.len();
        let x_of = |i: usize| -> float {
            match self.kind {
                UiPlotKind::Line if count > 1 => area.pos.x + area.size.x * i as float / (count - 1) as float,
                _ => area.pos.x + area.size.x * (i as float + 0.5) / Ord::max(count, 1) as float,
            }
        };
        let y_of = |value: float| -> float {
            let coef = ((value - min) / (max - min)).clamp(0., 1.);
            if y_up { area.pos.y + coef * area.size.y } else { area.pos.y + area.size.y - coef * area.size.y }
        };
        let hovered = match ui.ui_input().cursor {
            Some(cursor) if interaction.is_hot() && count > 0 => {
                let x = ui.ui_pixel_to_world(cursor).x;
                (0..count).min_by(|a, b| (x_of(*a) - x).abs().total_cmp(&(x_of(*b) - x).abs()))
            }
            _ => None,
        };
        if alloc.is_visible() {
            let look = interaction.look;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                let line = ui.ui_world(&style.line);
                if self.axes {
                    DrawWith::new(style.color.surface.faded(0.5), area).draw_in(ui);
                    for value in [min, (min + max) / 2., max] {
                        let y = y_of(value);
                        ui.stroke_path(&[vec2(area.pos.x, y), vec2(area.pos.x + area.size.x, y)], false, line * 0.5, 0., style.color.border);
                    }
                }
                match self.kind {
                    UiPlotKind::Line => {
                        let thickness = ui.ui_world(&style.plot.line);
                        let points: Vec<Vec2> = self.values.iter().enumerate().map(|(i, value)| vec2(x_of(i), y_of(*value))).collect();
                        ui.stroke_path(&points, false, thickness, 0., style.color.accent);
                    }
                    UiPlotKind::Bar => {
                        let width = area.size.x / Ord::max(count, 1) as float * 0.8;
                        let base = y_of(min.max(0.).min(max));
                        for (i, value) in self.values.iter().enumerate() {
                            let (a, b) = (base, y_of(*value));
                            let color = if hovered == Some(i) { style.color.accent.lerp(style.color.text, 0.3) } else { style.color.accent };
                            DrawWith::new(color, Rect2::new(vec2(x_of(i) - width / 2., a.min(b)), vec2(width, (a - b).abs()))).draw_in(ui);
                        }
                    }
                }
                if let Some(i) = hovered {
                    let x = x_of(i);
                    ui.stroke_path(&[vec2(x, area.pos.y), vec2(x, area.pos.y + area.size.y)], false, line * 0.5, 0., style.color.text_dim);
                    DrawWith::new(style.color.text, DrawEllipse::new(vec2(x, y_of(self.values[i])), Vec2::splat(line * 2.))).draw_in(ui);
                }
            });
            if self.axes {
                // As it is drawn: a pixel font at a whole number of times its size.
                let height = clip.text_size("A", caption).y;
                for value in [min, max] {
                    let text = clip.ui_str(ui_format!("{value:.2}"));
                    let y = y_of(value);
                    let y = if (value == max) == y_up { y } else if y_up { y + height } else { y - height };
                    clip.with_ui_str(text, |clip, text| clip.ui_paint(|theme, ui, style| theme.hint_text(ui, style, &look, text, vec2(rect.pos.x, y.clamp(rect.pos.y, rect.pos.y + rect.size.y)), caption)));
                }
            }
            if let Some(i) = hovered {
                let text = clip.ui_str(ui_format!("{:.3}", self.values[i]));
                let (x, y) = (x_of(i), y_of(self.values[i]));
                clip.with_ui_str(text, |clip, text| {
                    let width = clip.text_size(text, caption).x;
                    let x = (x + caption * 0.3).min(area.pos.x + area.size.x - width);
                    let y = if y_up { (y + caption * 1.2).min(area.pos.y + area.size.y) } else { (y - caption * 1.2).max(area.pos.y) };
                    clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Caption, text, vec2(x, y), caption));
                });
            }
        }
        UiOutput::new(hovered, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiPlot<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        if let Some(size) = self.size {
            return size;
        }
        let style = ui.ui_style();
        if self.axes {
            style.plot.size
        } else {
            let line = ui.ui_world(&style.text.body);
            UiFloat::value_vec(vec2(line * 5., line))
        }
    }
}

/// The shape of a [`UiRepartition`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum UiRepartitionShape {
    /// The parts of a disc.
    #[default]
    Pie,
    /// The parts of a ring.
    Donut,
    /// The parts of a bar, side by side.
    Bar,
}

/// How a whole is shared between its parts: a pie chart, a donut chart, or a bar of parts ([`UiRepartitionShape`]), with a
/// legend. The part under the cursor is highlighted, and its share shown.
///
/// ```ignore
/// ui.ui_add(UiRepartition::new(&[("Code", 60.), ("Art", 30.), ("Sound", 10.)]).with_shape(UiRepartitionShape::Donut));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiRepartition<'a, T> {
    /// The name and the value of each part.
    pub parts: &'a [(T, float)],
    pub shape: UiRepartitionShape,
    /// The color of each part. Empty: hues around the circle from the accent color.
    pub colors: &'a [Color],
    /// The names, their colors and their shares on the side.
    pub legend: bool,
    /// `None`: the one of [`UiPlotStyle`].
    pub size: Option<UiVec>,
}
impl<'a, T> UiRepartition<'a, T> {
    pub const fn new(parts: &'a [(T, float)]) -> Self {
        Self { parts, shape: UiRepartitionShape::Pie, colors: &[], legend: true, size: None }
    }
    pub const fn with_shape(self, shape: UiRepartitionShape) -> Self {
        Self { shape, ..self }
    }
    pub const fn with_colors(self, colors: &'a [Color]) -> Self {
        Self { colors, ..self }
    }
    pub const fn with_legend(self, legend: bool) -> Self {
        Self { legend, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    /// The color of the part `index`, among `count`.
    fn color(&self, accent: Color, index: usize) -> Color {
        self.colors.get(index).copied().unwrap_or_else(|| {
            let (hue, saturation, value) = rgb_to_hsv(accent);
            hsv_to_color(hue + index as float * 0.618034, saturation.max(0.4), value.max(0.6), 1.)
        })
    }
}
impl<D: UiDrawer, T: std::fmt::Display> Drawable<D> for UiRepartition<'_, T> {
    /// The index of the part under the cursor.
    type Output = UiOutput<Option<usize>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let interaction = ui.ui_interact(&alloc, UiSense::BLOCK);
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let caption = ui.ui_world(&style.text.caption);
        let total: float = self.parts.iter().map(|(_, value)| value.max(0.)).sum::<float>().max(0.0001);
        let tau = std::f32::consts::TAU as float;
        let (top, turn) = if y_up { (tau / 4., -1.) } else { (-tau / 4., 1.) };

        // The chart on the left, the legend on the right.
        let chart = match self.shape {
            UiRepartitionShape::Bar => {
                let height = (caption * 2.).min(rect.size.y);
                let legend_height = if self.legend { rect.size.y - height } else { 0. };
                Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y + legend_height } else { rect.pos.y }), vec2(rect.size.x, height))
            }
            _ => Rect2::new(rect.pos, Vec2::splat(rect.size.y.min(rect.size.x))),
        };
        // Where each part starts and ends: an angle, or a `x`.
        let mut bounds = Vec::with_capacity(self.parts.len());
        let mut at = 0.;
        for (_, value) in self.parts {
            let share = value.max(0.) / total;
            bounds.push((at, at + share));
            at += share;
        }
        let hovered = ui.ui_input().cursor.filter(|_| interaction.is_hot()).and_then(|cursor| {
            let cursor = ui.ui_pixel_to_world(cursor);
            let coef = match self.shape {
                UiRepartitionShape::Bar => contains(chart, cursor).then(|| (cursor.x - chart.pos.x) / chart.size.x.max(0.0001))?,
                _ => {
                    let d = cursor - chart.center();
                    let radius = chart.size.x / 2.;
                    if d.length() > radius || (self.shape == UiRepartitionShape::Donut && d.length() < radius * 0.6) {
                        return None;
                    }
                    ((d.y.atan2(d.x) - top) * turn).rem_euclid(tau) / tau
                }
            };
            bounds.iter().position(|(start, end)| coef >= *start && coef < *end)
        });
        if alloc.is_visible() {
            let look = interaction.look;
            let accent = style.color.accent;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                for (i, (start, end)) in bounds.iter().enumerate() {
                    let mut color = self.color(accent, i);
                    if hovered.is_some_and(|hovered| hovered != i) {
                        color = color.lerp(style.color.background, 0.4);
                    }
                    match self.shape {
                        UiRepartitionShape::Bar => DrawWith::new(color, Rect2::new(vec2(chart.pos.x + start * chart.size.x, chart.pos.y), vec2((end - start) * chart.size.x, chart.size.y))).draw_in(ui),
                        shape => {
                            let grow = if hovered == Some(i) { 1.04 } else { 1. };
                            let inner = if shape == UiRepartitionShape::Donut { 0.6 } else { 0. };
                            DrawWith::new(color, DrawArc::new(chart.center(), Vec2::splat(chart.size.x / 2. * grow), top + turn * tau * start, top + turn * tau * end).with_inner(inner)).draw_in(ui);
                        }
                    }
                }
            });
            // The share of the part under the cursor, in the middle of a donut.
            if let Some(i) = hovered
                && self.shape == UiRepartitionShape::Donut
            {
                let text = clip.ui_str(ui_format!("{:.0}%", (bounds[i].1 - bounds[i].0) * 100.));
                clip.with_ui_str(text, |clip, text| {
                    let width = clip.text_size(text, caption).x;
                    let c = chart.center();
                    let top = text_top(&*clip, c.y, caption, y_up);
                    clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Caption, text, vec2(c.x - width / 2., top), caption));
                });
            }
            if self.legend {
                let (left, top_y) = match self.shape {
                    UiRepartitionShape::Bar => (rect.pos.x, if y_up { chart.pos.y - caption * 0.5 } else { chart.pos.y + chart.size.y + caption * 0.5 }),
                    _ => (chart.pos.x + chart.size.x + caption, if y_up { rect.pos.y + rect.size.y } else { rect.pos.y }),
                };
                let mut x = left;
                let mut y = top_y;
                for (i, (name, _)) in self.parts.iter().enumerate() {
                    let color = self.color(accent, i);
                    let text = clip.ui_str(ui_format!("{} {:.0}%", name, (bounds[i].1 - bounds[i].0) * 100.));
                    let square = Rect2::new(vec2(x, if y_up { y - caption } else { y }), Vec2::splat(caption * 0.8));
                    let width = clip.with_ui_str(text, |clip, text| {
                        clip.ui_paint(|theme, ui, style| {
                            DrawWith::new(color, square).draw_in(ui);
                            let kind = if hovered == Some(i) { UiTextKind::Body } else { UiTextKind::Caption };
                            theme.text(ui, style, &look, kind, text, vec2(x + caption * 1.2, y), caption);
                        });
                        clip.text_size(text, caption).x
                    });
                    match self.shape {
                        UiRepartitionShape::Bar => x += width + caption * 2.5,
                        _ => y += if y_up { -caption * 1.4 } else { caption * 1.4 },
                    }
                }
            }
        }
        UiOutput::new(hovered, id, rect)
    }
}
impl<D: UiDrawer, T: std::fmt::Display> UiElement<D> for UiRepartition<'_, T> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| ui.ui_style().plot.size)
    }
}
