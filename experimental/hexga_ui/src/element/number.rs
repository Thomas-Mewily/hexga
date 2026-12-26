use super::*;

/// A number to edit, between a min and a max. A [`UiNumberLook`] says how it is shown: a field, a slider, a knob, stars...
///
/// Without a range, or with a big one, some looks don't fit: another one is used, see [`UiNumberLook`].
///
/// ```ignore
/// volume = ui.ui_add(UiNumber::new(volume).with_range(0., 1.)).value.value;
/// // The same, shown like the style says:
/// ui.ui_number(&mut volume, 0. ..=1.);
/// // A knob, by steps of 5:
/// UiNumber::new(tempo).with_range(60., 200.).with_step(5.).with_continuity(Continuity::Discrete).with_look(UiNumberLook::Knob);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiNumber {
    pub value: float,
    pub min: float,
    pub max: float,
    /// How much a key or a button changes it, and the steps of a discrete one. `None`: a hundredth of the range, or `1`.
    pub step: Option<float>,
    /// [`Continuity::Discrete`]: only on the steps.
    pub continuity: Continuity,
    /// The number of decimals shown in a field.
    pub decimals: usize,
    /// `None`: the one of the style ([`UiLooks::number`]).
    pub look: Option<UiNumberLook>,
    /// `None`: the one of its look.
    pub size: Option<UiVec>,
}
impl UiNumber {
    /// Any number.
    pub const fn new(value: float) -> Self {
        Self { value, min: float::MIN, max: float::MAX, step: None, continuity: Continuity::Continuous, decimals: 2, look: None, size: None }
    }
    pub const fn with_range(self, min: float, max: float) -> Self {
        Self { min, max, ..self }
    }
    pub const fn with_step(self, step: float) -> Self {
        Self { step: Some(step), ..self }
    }
    /// [`Continuity::Discrete`]: an integer, without decimals.
    pub const fn with_continuity(self, continuity: Continuity) -> Self {
        let decimals = if matches!(continuity, Continuity::Discrete) { 0 } else { self.decimals };
        Self { continuity, decimals, ..self }
    }
    pub const fn with_decimals(self, decimals: usize) -> Self {
        Self { decimals, ..self }
    }
    pub const fn with_look(self, look: UiNumberLook) -> Self {
        Self { look: Some(look), ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }

    /// The most stars that can be shown.
    const STARS: float = 10.;

    /// `look`, or another one if it can't show this range.
    pub fn fitting(&self, look: UiNumberLook) -> UiNumberLook {
        let ranged = self.max > self.min && self.min > float::MIN && self.max < float::MAX;
        match look {
            UiNumberLook::Slider | UiNumberLook::Knob | UiNumberLook::Stars if !ranged => UiNumberLook::Field,
            UiNumberLook::Stars if self.min != 0. || !(3. ..=Self::STARS).contains(&self.max) => UiNumberLook::Slider,
            look => look,
        }
    }

    fn slider(&self) -> UiSlider {
        let slider = UiSlider::new(self.value, self.min, self.max);
        let slider = match self.step {
            Some(step) => slider.with_step(step),
            None => slider,
        };
        slider.with_continuity(self.continuity)
    }
    fn field(&self) -> UiNumberInput {
        let discrete = self.continuity == Continuity::Discrete;
        // The same share of the range for a click or for a pixel dragged, whatever the range.
        let ranged = self.fitting(UiNumberLook::Slider) == UiNumberLook::Slider;
        let step = self.step.unwrap_or(if ranged && !discrete { (self.max - self.min) / 100. } else { 1. });
        let field = UiNumberInput::new(self.value).with_range(self.min, self.max).with_step(step);
        UiNumberInput { decimals: self.decimals, continuity: self.continuity, size: self.size, ..field }
    }
}
impl<D: UiDrawer> Drawable<D> for UiNumber {
    type Output = UiOutput<UiNumberEdited>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let look = ui.ui_look_of(self.look);
        let look = self.fitting(look);
        let size = self.ui_size(ui);
        match look {
            UiNumberLook::Field => self.field().show(ui),
            UiNumberLook::Spin => self.field().with_buttons().show(ui),
            UiNumberLook::Slider => ui.ui_add(self.slider().with_size(size)).map(|slid| UiNumberEdited { value: slid.value, changed: slid.changed }),
            UiNumberLook::Knob => self.knob(ui, size),
            UiNumberLook::Stars => {
                let mut stars = self.value.round().clamp(0., self.max) as u32;
                let changed = rating(ui, &mut stars, self.max as u32);
                let value = if changed.value { stars as float } else { self.value };
                changed.map(|changed| UiNumberEdited { value, changed })
            }
        }
    }
}
impl<D: UiDrawer> UiElement<D> for UiNumber {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        if let Some(size) = self.size {
            return size;
        }
        let look = ui.ui_look_of(self.look);
        let style = ui.ui_style();
        let row = ui.ui_axis() == UiAxis::X;
        match self.fitting(look) {
            UiNumberLook::Field | UiNumberLook::Spin => style.field.size,
            // In a row: all its room, like the row of a property.
            UiNumberLook::Slider if row => UiVec::ZERO,
            UiNumberLook::Slider => style.slider.size,
            UiNumberLook::Knob if row => UiVec::new(UiFloat::value(ui.ui_remaining().size.y), UiFloat::ZERO),
            UiNumberLook::Knob => UiVec::splat(style.button.size.y * 1.6),
            UiNumberLook::Stars => UiVec::new(style.toggle.size * self.max, style.toggle.size),
        }
    }
}
impl UiNumber {
    /// The pixels to drag to go from the min to the max.
    const KNOB_DRAG: float = 180.;

    fn knob<D: UiDrawer>(&self, ui: &mut D, size: UiVec) -> UiOutput<UiNumberEdited> {
        let slider = self.slider();
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        // Up and down move the focus: else a gamepad could not leave it.
        let interaction = ui.ui_interact(&alloc, UiSense { horizontal: true, ..UiSense::FIELD.with_drag(UiFingerAxes::Both) });
        ui.ui_cursor_drag(&interaction);
        let input = ui.ui_input();
        // Where the drag is, not on a step: a slow drag goes from one to the next.
        let drag_id = id.child_hint(UiID::hash_hint("drag"));
        let mut value = slider.fix(self.value);
        if interaction.pressed {
            ui.with_ui(|ui| ui.memory.numbers.insert(drag_id, value));
        } else if interaction.is_down() {
            // To the right or to the top.
            let moved = (input.delta.x - input.delta.y) / Self::KNOB_DRAG * (self.max - self.min);
            let dragged = ui.with_ui(|ui| ui.memory.numbers.get(&drag_id).copied()).unwrap_or(value) + moved;
            let dragged = dragged.clamp(self.min, self.max);
            ui.with_ui(|ui| ui.memory.numbers.insert(drag_id, dragged));
            value = slider.fix(dragged);
        }
        if let Some(direction) = interaction.direction {
            value = slider.fix(value + direction.sign() * slider.step);
        }
        if interaction.focused {
            for key in ui.with_ui(|ui| std::mem::take(&mut ui.memory.keys)) {
                let change = match key.code {
                    KeyCode::PageDown => -slider.step * 10.,
                    KeyCode::PageUp => slider.step * 10.,
                    KeyCode::Home => self.min - value,
                    KeyCode::End => self.max - value,
                    _ => continue,
                };
                value = slider.fix(value + change);
            }
        }
        if alloc.is_visible() {
            let look = interaction.look;
            let y_up = ui.ui_current().y_up;
            let coef = ((value - self.min) / (self.max - self.min)).clamp(0., 1.);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                let tau = std::f32::consts::TAU as float;
                let (center, radius) = (rect.center(), rect.size.x.min(rect.size.y) * 0.46);
                // From the bottom left to the bottom right, by the top.
                let turn = if y_up { -1. } else { 1. };
                let angle = |coef: float| turn * tau * (0.375 + coef * 0.75);
                DrawWith::new(style.color.border, DrawArc::new(center, Vec2::splat(radius), angle(0.), angle(1.)).with_inner(0.8)).draw_in(ui);
                if coef > 0. {
                    DrawWith::new(style.color.accent, DrawArc::new(center, Vec2::splat(radius), angle(0.), angle(coef)).with_inner(0.8)).draw_in(ui);
                }
                DrawWith::new(style.color.surface_for(&look), DrawEllipse::new(center, Vec2::splat(radius * 0.7))).draw_in(ui);
                let to = vec2(angle(coef).cos(), angle(coef).sin());
                ui.stroke_path(&[center + to * radius * 0.25, center + to * radius * 0.62], false, radius * 0.12, 0., style.color.text);
            });
        }
        UiOutput::new(UiNumberEdited { value, changed: value != self.value }, id, rect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_that_does_not_fit_is_replaced() {
        let any = UiNumber::new(3.);
        assert_eq!(any.fitting(UiNumberLook::Slider), UiNumberLook::Field);
        assert_eq!(any.fitting(UiNumberLook::Stars), UiNumberLook::Field);
        assert_eq!(any.fitting(UiNumberLook::Spin), UiNumberLook::Spin);
        assert_eq!(any.with_range(0., 5.).fitting(UiNumberLook::Stars), UiNumberLook::Stars);
        assert_eq!(any.with_range(0., 100.).fitting(UiNumberLook::Stars), UiNumberLook::Slider);
        assert_eq!(any.with_range(0., 100.).fitting(UiNumberLook::Knob), UiNumberLook::Knob);
    }
}
