use super::*;

/// What a [`UiIcon`] shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiIconKind {
    /// Straight when it is on, tilted when it is off.
    #[default]
    Pin,
    /// Three dots: more actions.
    More,
    /// An arrow that leaves a square: in its own window.
    Detach,
    /// A folder: where a file is.
    Folder,
    /// Two sheets: to copy.
    Copy,
}

/// A small icon drawn with shapes, with the colors of the style: bright when it is on, dim when it is off. Often the label of a
/// toggle ([`UiToggleLook::Icon`]) or of a button.
///
/// ```ignore
/// pinned = ui.ui_add(UiCheckbox::new(pinned).with_label(UiIcon::PIN.with_on(pinned)).with_look(UiToggleLook::Icon)).value.checked;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiIcon {
    pub kind: UiIconKind,
    pub on: bool,
    /// `None`: as high as a text, or as the space it is in.
    pub size: Option<UiVec>,
}
impl UiIcon {
    pub const PIN: Self = Self::new(UiIconKind::Pin);
    pub const MORE: Self = Self::new(UiIconKind::More);
    pub const DETACH: Self = Self::new(UiIconKind::Detach);
    pub const FOLDER: Self = Self::new(UiIconKind::Folder);
    pub const COPY: Self = Self::new(UiIconKind::Copy);
    /// On.
    pub const fn new(kind: UiIconKind) -> Self {
        Self { kind, on: true, size: None }
    }
    pub const fn with_on(self, on: bool) -> Self {
        Self { on, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }

    fn paint<D: UiDrawer>(&self, ui: &mut D, style: &UiStyle, rect: Rect2, y_up: bool) {
        let side = rect.size.x.min(rect.size.y);
        let center = rect.center();
        match self.kind {
            UiIconKind::Pin => {
                let color = if self.on { style.color.text } else { style.color.text_dim };
                let angle = Angle::from_turn(if self.on { 0. } else { 0.125 });
                let (cos, sin) = (angle.cos(), angle.sin());
                // `x` to the right, `y` going down, in parts of its side.
                let at = |x: float, y: float| {
                    let (x, y) = (x * cos - y * sin, x * sin + y * cos);
                    center + vec2(x, if y_up { -y } else { y }) * side
                };
                // The head, the body, the plate and the needle.
                ui.fill_polygon(&[at(-0.22, -0.46), at(0.22, -0.46), at(0.22, -0.36), at(-0.22, -0.36)], color);
                ui.fill_polygon(&[at(-0.14, -0.37), at(0.14, -0.37), at(0.2, 0.), at(-0.2, 0.)], color);
                ui.fill_polygon(&[at(-0.3, -0.01), at(0.3, -0.01), at(0.3, 0.09), at(-0.3, 0.09)], color);
                ui.fill_polygon(&[at(-0.045, 0.08), at(0.045, 0.08), at(0., 0.48)], color);
            }
            UiIconKind::Detach => {
                let color = if self.on { style.color.text } else { style.color.text_dim };
                let at = |x: float, y: float| center + vec2(x, if y_up { -y } else { y }) * side;
                let line = side * 0.09;
                // The square, open where the arrow goes out.
                ui.stroke_path(&[at(-0.04, -0.28), at(-0.36, -0.28), at(-0.36, 0.36), at(0.28, 0.36), at(0.28, 0.04)], false, line, 0., color);
                ui.stroke_path(&[at(-0.08, 0.08), at(0.3, -0.3)], false, line, 0., color);
                ui.fill_polygon(&[at(0.08, -0.4), at(0.4, -0.4), at(0.4, -0.08)], color);
            }
            UiIconKind::Folder => {
                let color = if self.on { style.color.text } else { style.color.text_dim };
                let at = |x: float, y: float| center + vec2(x, if y_up { -y } else { y }) * side;
                let line = side * 0.09;
                ui.stroke_path(&[at(-0.42, 0.32), at(-0.42, -0.3), at(-0.12, -0.3), at(0., -0.16), at(0.42, -0.16), at(0.42, 0.32)], true, line, 0., color);
                ui.stroke_path(&[at(-0.42, -0.01), at(0.42, -0.01)], false, line, 0., color);
            }
            UiIconKind::Copy => {
                let color = if self.on { style.color.text } else { style.color.text_dim };
                let at = |x: float, y: float| center + vec2(x, if y_up { -y } else { y }) * side;
                let line = side * 0.09;
                ui.stroke_path(&[at(-0.12, -0.16), at(0.34, -0.16), at(0.34, 0.42), at(-0.12, 0.42)], true, line, 0., color);
                // The sheet behind: what the first one doesn't hide.
                ui.stroke_path(&[at(-0.24, 0.2), at(-0.34, 0.2), at(-0.34, -0.38), at(0.12, -0.38), at(0.12, -0.28)], false, line, 0., color);
            }
            UiIconKind::More => {
                let color = if self.on { style.color.text } else { style.color.text_dim };
                for x in [-0.3, 0., 0.3] {
                    DrawWith::new(color, DrawEllipse::new(center + vec2(x * side, 0.), Vec2::splat(side * 0.09))).draw_in(ui);
                }
            }
        }
    }
}
impl<D: UiDrawer> Drawable<D> for UiIcon {
    type Output = UiOutput;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        if alloc.is_visible() {
            let y_up = ui.ui_current().y_up;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| self.paint(ui, style, alloc.rect, y_up));
        }
        UiOutput::new((), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiIcon {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| UiVec::splat(ui.ui_style().text.body))
    }
}
