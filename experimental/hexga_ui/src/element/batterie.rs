use super::*;

/// The level of a battery, drawn as one: ex: the one of a gamepad ([`UiTutoGamepad::battery`]). Red when it is nearly empty.
///
/// ```ignore
/// ui.ui_add(UiBatterie::new(0.7));
/// // With `70%` written in it.
/// ui.ui_add(UiBatterie::new(0.7).with_percent(true));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiBatterie {
    /// From `0` (empty) to `1` (full).
    pub level: float,
    /// Writes the percentage in it, or under it on a gamepad, where it is too small.
    pub percent: bool,
    /// `None`: a bit lower than a button. The battery of a gamepad is always at the size of the gamepad.
    pub size: Option<UiVec>,
}
impl UiBatterie {
    /// Under this level, it is red.
    pub const LOW: float = 0.2;

    pub const fn new(level: float) -> Self {
        Self { level, percent: false, size: None }
    }
    pub const fn with_percent(self, percent: bool) -> Self {
        Self { percent, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }

    /// `70%`.
    pub(crate) fn percent_text<D: UiDrawer>(&self, ui: &mut D) -> UiStrID {
        ui.ui_str(&ui_format!("{}%", (self.level.clamp(0., 1.) * 100.).round()))
    }
    pub(crate) fn paint<D: UiDrawer>(&self, ui: &mut D, style: &UiStyle, rect: Rect2, clip: Rect2i, y_up: bool) {
        let level = self.level.clamp(0., 1.);
        let height = rect.size.y;
        let line = height * 0.1;
        // The tip on the right, against the shell.
        let tip = vec2(height * 0.12, height * 0.4);
        let shell = Rect2::new(rect.pos, vec2(rect.size.x - tip.x, height));
        let tip = Rect2::new(vec2(shell.pos.x + shell.size.x, rect.center().y - tip.y / 2.), tip);
        DrawWith::new(style.color.text_dim, tip).draw_in(ui);
        DrawWith::new(style.color.text_dim, RoundedRect::new(shell, height * 0.25)).draw_in(ui);
        let inside = Rect2::new(shell.pos + Vec2::splat(line), shell.size - Vec2::splat(line * 2.));
        DrawWith::new(style.color.background, RoundedRect::new(inside, height * 0.16)).draw_in(ui);
        let room = Rect2::new(inside.pos + Vec2::splat(line * 0.7), inside.size - Vec2::splat(line * 1.4));
        let (full, empty) = (Rect2::new(room.pos, vec2(room.size.x * level, room.size.y)), Rect2::new(room.pos + vec2(room.size.x * level, 0.), vec2(room.size.x * (1. - level), room.size.y)));
        let color = if level < Self::LOW { Color::rgba(0.85, 0.25, 0.2, 1.) } else { style.color.accent };
        if level > 0. {
            DrawWith::new(color, RoundedRect::new(full, (height * 0.1).min(full.size.x / 2.))).draw_in(ui);
        }
        if self.percent {
            let text = self.percent_text(ui);
            ui.with_ui_str(text, |ui, text| {
                let size = height * 0.9;
                let size = size * (room.size.x * 0.95 / ui.text_size(text, size).x.max(0.0001)).min(1.);
                let width = ui.text_size(text, size).x;
                let pos = vec2(room.center().x - width / 2., text_top(&*ui, room.center().y, size, y_up));
                // Read on what is full, and on what is empty.
                for (part, color) in [(full, style.color.on_accent), (empty, style.color.text)] {
                    let part = ui.ui_clip_of(part, clip);
                    let mut ui = ui.ui_clip(part);
                    DrawWith::new(color, DrawTextUpright::new(text, pos, size)).draw_in(&mut *ui);
                }
            });
        }
    }
}
impl From<float> for UiBatterie {
    fn from(level: float) -> Self {
        Self::new(level)
    }
}
impl<D: UiDrawer> Drawable<D> for UiBatterie {
    type Output = UiOutput;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        if alloc.is_visible() {
            let y_up = ui.ui_current().y_up;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| self.paint(ui, style, alloc.rect, alloc.clip, y_up));
        }
        UiOutput::new((), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiBatterie {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| {
            let height = ui.ui_style().button.size.y * 0.7;
            UiVec::new(height * 2.1, height)
        })
    }
}
