use super::*;

/// What a [`UiSlider`] did in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiSlid {
    /// The new value: of the first thumb.
    pub value: float,
    /// The new value of the second thumb, of a range ([`UiSlider::range`]). [`Self::value`] without it.
    pub end: float,
    pub changed: bool,
}

/// A thumb dragged along a track, to choose a value between a min and a max: continuous, or by steps ([`Continuity::Discrete`]).
/// With two thumbs ([`Self::range`]): a min and a max. Horizontal, or vertical ([`Self::vertical`]).
///
/// A click on the track moves the nearest thumb there. Focused, the arrows change it by a step (`Page Up` and `Page Down` by
/// 10 steps, `Home` and `End` to the min and the max): the other arrows move the focus.
///
/// ```ignore
/// ui.ui_slider(&mut volume, 0. ..=1.);
/// ui.ui_range_slider(&mut low, &mut high, 0. ..=100.);
/// let level = UiSlider::new(level as float, 1., 10.).with_continuity(Continuity::Discrete).with_value_shown(0);
/// let level = ui.ui_add(level).value.value as u32;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSlider {
    pub value: float,
    /// The second thumb: a range from [`Self::value`] to it.
    pub end: Option<float>,
    pub min: float,
    pub max: float,
    /// How much a key changes it, and the steps of a discrete one.
    pub step: float,
    /// [`Continuity::Discrete`]: only on the steps (from the min).
    pub continuity: Continuity,
    /// Along `y`: the min at the bottom.
    pub vertical: bool,
    /// Its value shown after it, with this number of decimals.
    pub shown: Option<usize>,
    /// `None`: the one of the [`UiSliderStyle`] (all the width, or all the height when vertical).
    pub size: Option<UiVec>,
}
impl UiSlider {
    /// From `min` to `max`, continuous, by steps of a hundredth of its range for the keys.
    pub const fn new(value: float, min: float, max: float) -> Self {
        Self { value, end: None, min, max, step: (max - min) / 100., continuity: Continuity::Continuous, vertical: false, shown: None, size: None }
    }
    /// With two thumbs: from `low` to `high`.
    pub const fn range(low: float, high: float, min: float, max: float) -> Self {
        Self { end: Some(high), ..Self::new(low, min, max) }
    }
    pub const fn with_step(self, step: float) -> Self {
        Self { step, ..self }
    }
    /// [`Continuity::Discrete`]: by steps of `1` if the step wasn't changed.
    pub const fn with_continuity(self, continuity: Continuity) -> Self {
        let step = if matches!(continuity, Continuity::Discrete) && self.step < 1. { 1. } else { self.step };
        Self { continuity, step, ..self }
    }
    pub const fn with_vertical(self, vertical: bool) -> Self {
        Self { vertical, ..self }
    }
    /// Shows its value after it, with `decimals`.
    pub const fn with_value_shown(self, decimals: usize) -> Self {
        Self { shown: Some(decimals), ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }

    /// `value` in its range, on its steps if it is discrete.
    pub fn fix(&self, value: float) -> float {
        let (low, high) = (self.min.min(self.max), self.max.max(self.min));
        let value = match self.continuity {
            Continuity::Discrete if self.step > 0. => self.min + ((value - self.min) / self.step).round() * self.step,
            _ => value,
        };
        if value.is_finite() { value.clamp(low, high) } else { low }
    }
    /// Where `value` is, from `0` (the min) to `1` (the max).
    fn coef(&self, value: float) -> float {
        if self.max == self.min { 0. } else { ((value - self.min) / (self.max - self.min)).clamp(0., 1.) }
    }
}
impl<D: UiDrawer> Drawable<D> for UiSlider {
    type Output = UiOutput<UiSlid>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let thumb = ui.ui_world(&style.slider.thumb);
        let track = ui.ui_world(&style.slider.track);
        let text_size = ui.ui_world(&style.text.body);
        let mut value = self.fix(self.value);
        let mut end = self.fix(self.end.unwrap_or(value)).max(value);

        // The value shown takes the end of its space.
        let shown_width = match self.shown {
            Some(decimals) if !self.vertical => {
                let widest = ui.ui_str(ui_format!("{:.*}", decimals, if self.min.abs() > self.max.abs() { self.min } else { self.max }));
                ui.with_ui_str(widest, |ui, widest| ui.text_size(widest, text_size).x) + thumb
            }
            _ => 0.,
        };
        let bar = Rect2::new(rect.pos, vec2((rect.size.x - shown_width).max(0.), rect.size.y));
        // The center of the thumb at `coef`, from the min to the max.
        let along = |coef: float| -> Vec2 {
            if self.vertical {
                let (bottom, length) = (if y_up { bar.pos.y + thumb } else { bar.pos.y + bar.size.y - thumb }, (bar.size.y - thumb * 2.).max(0.));
                vec2(bar.center().x, if y_up { bottom + coef * length } else { bottom - coef * length })
            } else {
                vec2(bar.pos.x + thumb + coef * (bar.size.x - thumb * 2.).max(0.), bar.center().y)
            }
        };
        let coef_at = |point: Vec2| -> float {
            let (start, stop) = (along(0.), along(1.));
            let (from, to) = if self.vertical { (start.y, stop.y) } else { (start.x, stop.x) };
            let at = if self.vertical { point.y } else { point.x };
            if from == to { 0. } else { ((at - from) / (to - from)).clamp(0., 1.) }
        };

        let interaction = ui.ui_interact(&alloc, UiSense::FIELD);
        ui.ui_cursor_drag(&interaction);
        // Which thumb moves: `1` for the second one.
        let thumb_id = id.child_hint(UiID::hash_hint("thumb"));
        let saved = ui.with_ui(|ui| ui.memory.numbers.get(&thumb_id).copied()).unwrap_or(0.);
        let mut second = saved > 0.5;
        let mut pending = saved < 0.;
        let origin_id = id.child_hint(UiID::hash_hint("thumb origin"));
        let input = ui.ui_input();
        if let Some(cursor) = input.cursor.map(|cursor| ui.ui_pixel_to_world(cursor))
            && (interaction.pressed || interaction.is_down())
        {
            let coef = coef_at(cursor);
            let target = self.fix(self.min + coef * (self.max - self.min));
            if interaction.pressed && self.end.is_some() {
                // Thumbs on each other (the same value, or close ones): the one held is known from where it goes first, to the
                // min or to the max. Even when the press is off-center within them.
                let (low, high) = (along(self.coef(value)), along(self.coef(end)));
                let on_them = (cursor - low).length() <= thumb * 1.5 || (cursor - high).length() <= thumb * 1.5;
                pending = (low - high).length() < thumb && on_them;
                ui.with_ui(|ui| ui.memory.numbers.insert(origin_id, coef));
                if !pending { second = nearest_thumb(value, end, target); }
            } else if pending {
                let origin = ui.with_ui(|ui| ui.memory.numbers.get(&origin_id).copied()).unwrap_or(coef);
                if (coef - origin).abs() > 0.00001 {
                    second = coef > origin;
                    pending = false;
                }
            }
            if !pending {
                if self.end.is_some() {
                    // Dragged past the other thumb: the other one stays there, the one held takes its side.
                    if second && target < value {
                        (end, second) = (value, false);
                    } else if !second && target > end {
                        (value, second) = (end, true);
                    }
                    if second { end = target.max(value) } else { value = target.min(end) }
                } else {
                    value = target;
                }
            }
        }
        // The keys, while focused.
        if interaction.focused {
            let keys = ui.with_ui(|ui| std::mem::take(&mut ui.memory.keys));
            let big = self.step * 10.;
            for key in keys {
                let change = match key.code {
                    KeyCode::Left if !self.vertical => Some(-self.step),
                    KeyCode::Right if !self.vertical => Some(self.step),
                    KeyCode::Down if self.vertical => Some(-self.step),
                    KeyCode::Up if self.vertical => Some(self.step),
                    KeyCode::PageDown => Some(-big),
                    KeyCode::PageUp => Some(big),
                    KeyCode::Home => Some(float::MIN),
                    KeyCode::End => Some(float::MAX),
                    KeyCode::Left => {
                        ui.ui_navigate(vec2(-1., 0.));
                        None
                    }
                    KeyCode::Right => {
                        ui.ui_navigate(vec2(1., 0.));
                        None
                    }
                    KeyCode::Up => {
                        ui.ui_navigate(vec2(0., -1.));
                        None
                    }
                    KeyCode::Down => {
                        ui.ui_navigate(vec2(0., 1.));
                        None
                    }
                    _ => None,
                };
                if let Some(change) = change {
                    if self.end.is_some() && value == end {
                        second = change > 0.;
                        pending = false;
                    }
                    let moved = |from: float| self.fix(if change.abs() >= float::MAX { change.signum() * float::MAX } else { from + change });
                    if second && self.end.is_some() { end = moved(end).max(value) } else { value = if self.end.is_some() { moved(value).min(end) } else { moved(value) } }
                }
            }
        }
        ui.with_ui(|ui| ui.memory.numbers.insert(thumb_id, if pending { -1. } else if second { 1. } else { 0. }));
        if self.end.is_none() {
            end = value;
        }

        if alloc.is_visible() {
            let look = interaction.look;
            let (start, stop) = (along(0.), along(1.));
            let track_rect = Rect2::from_corners(start - Vec2::splat(track / 2.), stop + Vec2::splat(track / 2.));
            let (from, to) = (along(if self.end.is_some() { self.coef(value) } else { 0. }), along(self.coef(end)));
            let fill = Rect2::from_corners(from - Vec2::splat(track / 2.), to + Vec2::splat(track / 2.));
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, painter, style| {
                theme.slider(painter, style, &look, track_rect, fill);
                if self.end.is_some() {
                    theme.slider_thumb(painter, style, &look, along(self.coef(value)), Vec2::splat(thumb));
                }
                theme.slider_thumb(painter, style, &look, along(self.coef(end)), Vec2::splat(thumb));
            });
            if let Some(decimals) = self.shown
                && !self.vertical
            {
                let text = if self.end.is_some() { clip.ui_str(ui_format!("{:.*}", decimals, end)) } else { clip.ui_str(ui_format!("{:.*}", decimals, value)) };
                clip.with_ui_str(text, |clip, text| {
                    let pos = vec2(bar.pos.x + bar.size.x + thumb * 0.5, text_top(&*clip, rect.center().y, text_size, y_up));
                    clip.ui_paint(|theme, painter, style| theme.text(painter, style, &look, UiTextKind::Body, text, pos, text_size));
                });
            }
        }
        let changed = value != self.value || (self.end.is_some() && Some(end) != self.end);
        UiOutput::new(UiSlid { value, end, changed }, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiSlider {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        if let Some(size) = self.size {
            return size;
        }
        let size = ui.ui_style().slider.size;
        if self.vertical { UiVec::new(size.y, size.x) } else { size }
    }
}


fn nearest_thumb(low: float, high: float, target: float) -> bool {
    (target - high).abs() < (target - low).abs() || target > high
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_thumbs_follow_the_drag_direction() {
        assert!(!nearest_thumb(0.5, 0.5, 0.4));
        assert!(nearest_thumb(0.5, 0.5, 0.6));
        assert!(!nearest_thumb(0.2, 0.8, 0.3));
        assert!(nearest_thumb(0.2, 0.8, 0.7));
    }
    #[test]
    fn invalid_or_out_of_range_values_are_fixed() {
        let slider = UiSlider::new(1., 0., 1.);
        assert_eq!(slider.fix(float::NAN), 0.);
        assert_eq!(slider.fix(2.), 1.);
    }
}
