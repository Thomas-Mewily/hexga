use super::*;

/// A popup window over the rest of the ui: a title bar (with a title, a text by default) that moves it, a button that closes
/// it, and a container for the next elements while its scope lives. Its place is kept by the drawer (centered at first).
///
/// Draw it after the rest: it is on top, and the clicks on it don't go through it.
///
/// ```ignore
/// if let Some(mut window) = ui.ui_window(&UiWindow::new(UiText::title("Options")), &mut options_open) {
///     window.ui_checkbox(&mut sound, "Sound");
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiWindow<C = UiText> {
    pub title: C,
    /// `None`: the one of [`UiWindowStyle`].
    pub size: Option<UiVec>,
    /// It has a button to close it. See [`Windowable::set_closable`].
    pub closable: bool,
    /// Its title bar moves it.
    pub movable: bool,
    /// It can be moved outside of the screen. `false`: its center stays on the screen.
    pub outside_screen: bool,
    /// How it is ordered with the other windows, in [`UiWindowMode::Native`]. See [`Windowable::set_level`].
    ///
    /// In [`UiWindowMode::Ui`], the windows are over the rest of the ui in the order they are drawn.
    pub level: WindowLevel,
    /// Drawn by the ui inside the window of the app, or in its own window.
    pub mode: UiWindowMode,
    /// The axis along which its elements follow each other.
    pub axis: UiSeparatorAxis,
    /// Where it is at first in the viewport, before it is moved.
    pub align: UiAlign,
}

/// How a [`UiWindow`] is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiWindowMode {
    /// Drawn by the ui, inside the window of the app.
    #[default]
    Ui,
    /// In its own window of the platform, when the drawer can open one (see [`UiDrawer::ui_can_open_native_window`]):
    /// else drawn by the ui, like [`UiWindowMode::Ui`].
    Native,
}

impl<C> UiWindow<C> {
    /// Movable (outside of the screen too), closable, drawn by the ui, and centered at first.
    pub const fn new(title: C) -> Self {
        Self {
            title,
            size: None,
            closable: true,
            movable: true,
            outside_screen: true,
            level: WindowLevel::Normal,
            mode: UiWindowMode::Ui,
            axis: UiSeparatorAxis::Y,
            align: UiAlign::CENTER,
        }
    }
    /// Where it is at first in the viewport, before it is moved: ex: [`UiAlign::TOP_RIGHT`].
    pub fn with_align(self, align: UiAlign) -> Self {
        Self { align, ..self }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    pub fn with_movable(self, movable: bool) -> Self {
        Self { movable, ..self }
    }
    /// It can be moved outside of the screen. `false`: its center stays on the screen.
    pub fn with_outside_screen(self, outside_screen: bool) -> Self {
        Self { outside_screen, ..self }
    }
    pub fn with_mode(self, mode: UiWindowMode) -> Self {
        Self { mode, ..self }
    }
    pub fn with_axis(self, axis: UiSeparatorAxis) -> Self {
        Self { axis, ..self }
    }

    /// The mode it is shown in by `ui`: [`UiWindowMode::Native`] only if `ui` can open a native window.
    pub fn shown_mode<D: UiDrawer>(&self, ui: &D) -> UiWindowMode {
        match self.mode {
            UiWindowMode::Native if ui.ui_can_open_native_window() => UiWindowMode::Native,
            _ => UiWindowMode::Ui,
        }
    }

    /// Draws it while `open`: the next elements go in it until the scope is dropped. Its close button sets `open` to `false`.
    /// See [`UiDrawer::ui_window`].
    pub fn show<'a, D: UiDrawer>(&self, ui: &'a mut D, open: &mut bool) -> Option<UiScope<'a, D>>
    where
        C: Drawable<D>,
    {
        if !*open {
            return None;
        }
        let style = ui.ui_style();
        let mut size = ui.ui_world(&self.size.unwrap_or(style.window.size));
        let current = ui.ui_current();
        let y_up = current.y_up;
        let id = ui.ui_next_id();
        let viewport = ui.viewport().rect;
        let pixel_per_unit = ui.ui_resolution().pixel_per_unit;
        let pixel_size = ui.with_ui(|ui| ui.memory.sizes.get(&id).copied())
            .unwrap_or(vec2((size.x * pixel_per_unit.x).abs(), (size.y * pixel_per_unit.y).abs()));
        // The pixels go down.
        let first = vec2((self.align.0.x - 0.5) * (viewport.size.x - pixel_size.x), (0.5 - self.align.0.y) * (viewport.size.y - pixel_size.y));
        let mut offset = ui.with_ui(|ui| ui.memory.positions.get(&id).copied()).unwrap_or(first);
        // Its title bar is dragged: it moves before it is placed, to follow the cursor in this frame.
        let title_id = id.child_hint(UiID::hash_hint("title"));
        if self.movable && ui.ui_active() == Some(title_id) {
            let half = viewport.size / 2.;
            let moved = offset + ui.ui_input().delta;
            offset = if self.outside_screen { moved } else { vec2(moved.x.clamp(-half.x, half.x), moved.y.clamp(-half.y, half.y)) };
            ui.with_ui(|ui| ui.memory.positions.insert(id, offset));
        }
        let mode = self.shown_mode(ui);
        let proposed = Rect2::new_centered(viewport.pos + viewport.size / 2. + offset, pixel_size);
        let pixel_rect = ui.ui_window_geometry(id, mode, proposed);
        offset = pixel_rect.pos + pixel_rect.size / 2. - viewport.pos - viewport.size / 2.;
        ui.with_ui(|ui| {
            if pixel_rect.pos != proposed.pos || pixel_rect.size != proposed.size {
                ui.memory.positions.insert(id, offset);
            }
            if pixel_rect.size != proposed.size {
                ui.memory.sizes.insert(id, pixel_rect.size);
            }
        });
        if mode == UiWindowMode::Native {
            return ui.ui_native_window(self, open);
        }
        size = pixel_rect.size / pixel_per_unit.abs();
        let rect = Rect2::new_centered(ui.ui_pixel_to_world(viewport.pos + viewport.size / 2. + offset), size);
        // Over the rest: clipped by the screen only.
        let screen = ui.with_ui(|ui| ui.layout.containers.first().map(|root| root.clip)).unwrap_or(current.clip);
        ui.ui_set_margin_coef(0.).ui_set_next_world(Some(rect));
        let alloc = ui.ui_alloc(UiVec::ZERO);
        let alloc = UiAlloc { clip: ui.ui_clip_of(rect, screen), ..alloc };
        let body = ui.ui_interact(&alloc, UiSense::COVER);

        // The title bar moves it.
        let title_height = ui.ui_world(&style.window.title).min(rect.size.y);
        let title_bar = Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y + rect.size.y - title_height } else { rect.pos.y }), vec2(rect.size.x, title_height));
        let title_alloc = UiAlloc { id: title_id, outer: title_bar, rect: title_bar, clip: ui.ui_clip_of(title_bar, alloc.clip), align: None };
        let title = ui.ui_interact(&title_alloc, if self.movable { UiSense::DRAG } else { UiSense::BLOCK });
        if self.movable {
            ui.ui_cursor_drag(&title);
        }
        if alloc.is_visible() {
            let look = UiLook { active: title.is_down(), ..body.look };
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| theme.window(ui, style, &look, rect, title_bar));
        }

        // Its title, and its close button.
        let padding = ui.ui_world(&UiVec::splat(style.padding));
        let close_width = if self.closable { title_height } else { 0. };
        let title_rect = Rect2::new(title_bar.pos + vec2(padding.x, 0.), vec2((title_bar.size.x - padding.x * 2. - close_width).max(0.), title_bar.size.y));
        draw_content(ui, title_alloc.id, title_rect, alloc.clip, UiAlign::LEFT, &self.title);
        if self.closable {
            let close = Rect2::new(vec2(title_bar.pos.x + title_bar.size.x - close_width, title_bar.pos.y), vec2(close_width, title_height));
            // Inside of the outline of the window.
            let close = close.crop_margin_intersect(ui.ui_world(&UiVec::splat(style.line)));
            let mut window = ui.ui_push_container(UiContainer::new(id, rect, UiAxis::Y, y_up, alloc.clip));
            window.ui_id("close").ui_place_next(close);
            if close_button(&mut *window) {
                *open = false;
            }
        }
        if !*open {
            return None;
        }

        // The rest is its content.
        let body = Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y } else { rect.pos.y + title_height }), vec2(rect.size.x, (rect.size.y - title_height).max(0.)));
        let inner = body.crop_margin_intersect(padding);
        let clip = ui.ui_clip_of(inner, alloc.clip);
        Some(ui.ui_push_container(UiContainer::new(id, inner, self.axis.resolve(inner.size, UiAxis::Y), y_up, clip)))
    }
}

impl<C> Windowable for UiWindow<C> {
    fn level(&self) -> WindowLevel {
        self.level
    }

    fn set_level(&mut self, level: WindowLevel) -> &mut Self {
        self.level = level;
        self
    }

    fn is_closable(&self) -> bool {
        self.closable
    }

    fn set_closable(&mut self, closable: bool) -> &mut Self {
        self.closable = closable;
        self
    }
}
