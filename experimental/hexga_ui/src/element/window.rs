use super::*;

/// A popup window over the rest of the ui: a title bar (with a title, a text by default) that moves it, a button that closes
/// it, and a container for the next elements while its scope lives. Its place and its size are kept by the drawer (centered at
/// first). Its edges and its corners are dragged to resize it.
///
/// It can have a button to minimize it (only its title bar is shown), and one to maximize it (as big as the viewport): each one
/// becomes a button to restore it. Another one shows it in its own window of the platform, then back in the one of the app
/// ([`Self::switchable`]).
///
/// Draw it after the rest: it is on top, and the clicks on it don't go through it.
///
/// ```ignore
/// if let Some(mut window) = ui.ui_window(&UiWindow::new(UiText::title("Options")), &mut options_open) {
///     window.ui_checkbox(&mut sound, "Sound");
/// }
/// // Minimized, it gives `None` but stays open.
/// let tools = UiWindow::new(UiText::title("Tools")).with_minimizable(true).with_maximizable(true);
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
    /// Its edges and its corners resize it.
    pub resizable: bool,
    /// It has a button to only show its title bar, then to restore it. Drawn by the ui only: a native window always has one.
    pub minimizable: bool,
    /// It has a button to take the whole viewport, then to restore it. A double click on its title bar does it too. Drawn by the
    /// ui only: a native window has one if it is [`Self::resizable`].
    pub maximizable: bool,
    /// It has a button to switch between the two [`UiWindowMode`]s, when the drawer can open a native window. The mode chosen is
    /// kept in [`UiMemory::windows`], and replaces [`Self::mode`].
    #[cfg_attr(feature = "serde", serde(default))]
    pub switchable: bool,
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

/// If a [`UiWindow`] is minimized or maximized, and the mode chosen with its button, kept in [`UiMemory::windows`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiWindowState {
    /// Only its title bar is shown.
    pub minimized: bool,
    /// As big as the viewport. Minimized too: it is maximized again once it is restored.
    pub maximized: bool,
    /// The mode chosen with its button ([`UiWindow::switchable`]): `None` for the one of the window.
    pub mode: Option<UiWindowMode>,
}

/// A button of the title bar of a [`UiWindow`], beside the one that closes it: what [`UiTheme::window_button`] draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiWindowButton {
    Minimize,
    Maximize,
    /// Back to its size.
    Restore,
    /// In its own window of the platform.
    Native,
    /// Back in the window of the app: drawn in the native window.
    Ui,
}

/// The edges that a handle of a window moves, from `-1` (left, top) to `1` (right, bottom). The corners are last: they are over
/// the edges.
const HANDLES: [(i8, i8); 8] = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];

/// `rect` (in pixels) after the cursor moved by `delta` with one of its [`HANDLES`]. An edge only moves toward the cursor: it
/// waits for it when the cursor comes back from a window already as small as `min`.
fn resized(rect: Rect2, handle: (i8, i8), cursor: Vec2, delta: Vec2, min: Vec2) -> Rect2 {
    let side = |edge: i8, pos: float, size: float, cursor: float, delta: float, min: float| {
        let (start, end) = (pos, pos + size);
        let follow = |edge: float| if delta > 0. { edge.max(cursor) } else if delta < 0. { edge.min(cursor) } else { edge };
        let (start, end) = match edge {
            -1 => (follow(start).min(end - min), end),
            1 => (start, follow(end).max(start + min)),
            _ => (start, end),
        };
        (start, end - start)
    };
    let (x, width) = side(handle.0, rect.pos.x, rect.size.x, cursor.x, delta.x, min.x);
    let (y, height) = side(handle.1, rect.pos.y, rect.size.y, cursor.y, delta.y, min.y);
    Rect2::new(vec2(x, y), vec2(width, height))
}

impl<C> UiWindow<C> {
    /// Movable (outside of the screen too), resizable, closable, drawn by the ui, and centered at first.
    pub const fn new(title: C) -> Self {
        Self {
            title,
            size: None,
            closable: true,
            movable: true,
            resizable: true,
            minimizable: false,
            maximizable: false,
            switchable: false,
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
    /// Its edges and its corners resize it.
    pub fn with_resizable(self, resizable: bool) -> Self {
        Self { resizable, ..self }
    }
    /// It has a button to only show its title bar, then to restore it.
    pub fn with_minimizable(self, minimizable: bool) -> Self {
        Self { minimizable, ..self }
    }
    /// It has a button to take the whole viewport, then to restore it.
    pub fn with_maximizable(self, maximizable: bool) -> Self {
        Self { maximizable, ..self }
    }
    /// It has a button to show it in its own window of the platform, then back in the window of the app. Only when the drawer can
    /// open a native window (see [`UiDrawer::ui_can_open_native_window`]).
    pub fn with_switchable(self, switchable: bool) -> Self {
        Self { switchable, ..self }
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

    /// The mode it is shown in by `ui`, before the user changes it with its button ([`Self::switchable`]): [`UiWindowMode::Native`]
    /// only if `ui` can open a native window.
    pub fn shown_mode<D: UiDrawer>(&self, ui: &D) -> UiWindowMode {
        Self::possible_mode(self.mode, ui)
    }
    fn possible_mode<D: UiDrawer>(mode: UiWindowMode, ui: &D) -> UiWindowMode {
        match mode {
            UiWindowMode::Native if ui.ui_can_open_native_window() => UiWindowMode::Native,
            _ => UiWindowMode::Ui,
        }
    }

    /// Draws it while `open`: the next elements go in it until the scope is dropped. Its close button sets `open` to `false`.
    /// Minimized, it gives `None` too: its content isn't drawn.
    ///
    /// See [`UiDrawer::ui_window`].
    pub fn show<'a, D: UiDrawer>(&self, ui: &'a mut D, open: &mut bool) -> Option<UiScope<'a, D>>
    where
        C: Drawable<D>,
    {
        if !*open {
            return None;
        }
        let style = ui.ui_style();
        let size = ui.ui_world(&self.size.unwrap_or(style.window.size));
        let current = ui.ui_current();
        let y_up = current.y_up;
        let id = ui.ui_next_id();
        let viewport = ui.viewport().rect;
        let pixel_per_unit = ui.ui_resolution().pixel_per_unit;
        let mut pixel_size = ui.with_ui(|ui| ui.memory.sizes.get(&id).copied())
            .unwrap_or(vec2((size.x * pixel_per_unit.x).abs(), (size.y * pixel_per_unit.y).abs()));
        // The pixels go down.
        let first = vec2((self.align.0.x - 0.5) * (viewport.size.x - pixel_size.x), (0.5 - self.align.0.y) * (viewport.size.y - pixel_size.y));
        let mut offset = ui.with_ui(|ui| ui.memory.positions.get(&id).copied()).unwrap_or(first);
        // Its title bar is dragged: it moves before it is placed, to follow the cursor in this frame.
        let title_id = id.child_hint(UiID::hash_hint("title"));
        let handle_id = |index: usize| id.child_hint(UiID::hash_hint(&("resize", index)));
        let title_pixels = ui.ui_world(&style.window.title) * pixel_per_unit.y.abs();
        let switchable = self.switchable && ui.ui_can_open_native_window();
        let buttons = self.closable as usize + self.minimizable as usize + self.maximizable as usize + switchable as usize;
        let mut state = ui.with_ui(|ui| ui.memory.windows.get(&id).copied()).unwrap_or_default();
        let mode = Self::possible_mode(state.mode.filter(|_| switchable).unwrap_or(self.mode), ui);
        // A native window is minimized and maximized by the platform.
        if mode == UiWindowMode::Native {
            state = UiWindowState { mode: state.mode, ..UiWindowState::default() };
        }
        let kept = state;
        let center = viewport.pos + viewport.size / 2.;
        let (input, active) = (ui.ui_input(), ui.ui_active());
        if self.movable && active == Some(title_id) && state.maximized && !state.minimized {
            // Dragged out of its place: it is restored, its title bar under the cursor.
            if let Some(cursor) = input.cursor
                && cursor.y > viewport.pos.y + title_pixels
            {
                state.maximized = false;
                let part = (cursor.x - viewport.pos.x) / viewport.size.x.max(1.);
                let corner = cursor - vec2(pixel_size.x * part, title_pixels / 2.);
                offset = corner + pixel_size / 2. - center;
                ui.with_ui(|ui| ui.memory.positions.insert(id, offset));
            }
        } else if self.movable && active == Some(title_id) {
            let half = viewport.size / 2.;
            let moved = offset + input.delta;
            offset = if self.outside_screen { moved } else { vec2(moved.x.clamp(-half.x, half.x), moved.y.clamp(-half.y, half.y)) };
            ui.with_ui(|ui| ui.memory.positions.insert(id, offset));
        }
        // The same for its handles.
        let resizable = self.resizable && mode == UiWindowMode::Ui && !state.minimized && !state.maximized;
        let handle = active.and_then(|active| (0..HANDLES.len()).find(|index| handle_id(*index) == active));
        if resizable
            && let Some(handle) = handle
            && let Some(cursor) = input.cursor
        {
            let min = vec2(title_pixels * (buttons + 3) as float, title_pixels * 2.);
            let rect = resized(Rect2::new_centered(center + offset, pixel_size), HANDLES[handle], cursor, input.delta, min);
            (offset, pixel_size) = (rect.pos + rect.size / 2. - center, rect.size);
            ui.with_ui(|ui| {
                ui.memory.positions.insert(id, offset);
                ui.memory.sizes.insert(id, pixel_size);
            });
        }
        let proposed = Rect2::new_centered(center + offset, pixel_size);
        let pixel_rect = ui.ui_window_geometry(id, mode, proposed);
        offset = pixel_rect.pos + pixel_rect.size / 2. - center;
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
        // What is shown of it: its title bar stays at the same place when it is minimized.
        let shown = match state {
            UiWindowState { minimized: true, .. } => Rect2::new(pixel_rect.pos, vec2(pixel_rect.size.x, title_pixels)),
            UiWindowState { maximized: true, .. } => viewport,
            _ => pixel_rect,
        };
        let rect = Rect2::new_centered(ui.ui_pixel_to_world(shown.pos + shown.size / 2.), shown.size / pixel_per_unit.abs());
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
        if title.double_clicked {
            if state.minimized {
                state.minimized = false;
            } else if self.maximizable {
                state.maximized = !state.maximized;
            } else {
                state.minimized = self.minimizable;
            }
        }
        if alloc.is_visible() {
            let look = UiLook { active: title.is_down(), ..body.look };
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| theme.window(ui, style, &look, rect, title_bar));
        }

        // Its handles, over its edges: a part of them is outside of it, and none is under its content.
        let padding = ui.ui_world(&UiVec::splat(style.padding));
        if resizable {
            let (outside, inside) = (padding * 0.5, padding * 0.8);
            let corner = Vec2::splat(title_height * 0.5);
            for (index, (x, y)) in HANDLES.into_iter().enumerate() {
                let inside = if x != 0 && y != 0 { corner } else { inside };
                let along = |edge: i8, pos: float, size: float, outside: float, inside: float| match edge {
                    -1 => (pos - outside, outside + inside),
                    1 => (pos + size - inside, outside + inside),
                    _ => (pos, size),
                };
                let (left, width) = along(x, rect.pos.x, rect.size.x, outside.x, inside.x);
                let (low, height) = along(if y_up { -y } else { y }, rect.pos.y, rect.size.y, outside.y, inside.y);
                let handle = Rect2::new(vec2(left, low), vec2(width, height));
                let handle = UiAlloc { id: handle_id(index), outer: handle, rect: handle, clip: ui.ui_clip_of(handle, screen), align: None };
                let interaction = ui.ui_interact(&handle, UiSense::DRAG);
                let cursor = match (x, y) {
                    (_, 0) => UiCursor::ColResize,
                    (0, _) => UiCursor::RowResize,
                    _ if x == y => UiCursor::NwseResize,
                    _ => UiCursor::NeswResize,
                };
                ui.ui_cursor_over(&interaction, cursor);
            }
        }

        // Its title, and its buttons.
        let close_width = title_height * buttons as float;
        let title_rect = Rect2::new(title_bar.pos + vec2(padding.x, 0.), vec2((title_bar.size.x - padding.x * 2. - close_width).max(0.), title_bar.size.y));
        draw_content(ui, title_alloc.id, title_rect, alloc.clip, UiAlign::LEFT, &self.title);
        if buttons > 0 {
            // Inside of the outline of the window.
            let line = ui.ui_world(&UiVec::splat(style.line));
            let end = title_bar.pos.x + title_bar.size.x;
            // From the end.
            let place = |index: usize| Rect2::new(vec2(end - title_height * (index + 1) as float, title_bar.pos.y), Vec2::splat(title_height)).crop_margin_intersect(line);
            let mut index = 0;
            let mut window = ui.ui_push_container(UiContainer::new(id, rect, UiAxis::Y, y_up, alloc.clip));
            if self.closable {
                window.ui_id("close").ui_place_next(place(index));
                index += 1;
                if close_button(&mut *window) {
                    *open = false;
                }
            }
            if self.maximizable {
                let restore = state.maximized && !state.minimized;
                window.ui_id("maximize").ui_place_next(place(index));
                index += 1;
                if window_button(&mut *window, if restore { UiWindowButton::Restore } else { UiWindowButton::Maximize }) {
                    state = UiWindowState { minimized: false, maximized: !restore, ..state };
                }
            }
            if self.minimizable {
                window.ui_id("minimize").ui_place_next(place(index));
                index += 1;
                if window_button(&mut *window, if state.minimized { UiWindowButton::Restore } else { UiWindowButton::Minimize }) {
                    state.minimized = !state.minimized;
                }
            }
            if switchable {
                window.ui_id("native").ui_place_next(place(index));
                if window_button(&mut *window, UiWindowButton::Native) {
                    state = UiWindowState { mode: Some(UiWindowMode::Native), ..UiWindowState::default() };
                }
            }
        }
        if state != kept {
            ui.with_ui(|ui| ui.memory.windows.insert(id, state));
        }
        // As it is drawn in this frame.
        if !*open || shown.size.y <= title_pixels {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handle_moves_its_edges_toward_the_cursor() {
        let rect = Rect2::new(vec2(100., 100.), vec2(200., 100.));
        let min = vec2(50., 40.);
        // The bottom right corner: the top left one stays.
        assert_eq!(resized(rect, (1, 1), vec2(320., 210.), vec2(20., 10.), min), Rect2::new(vec2(100., 100.), vec2(220., 110.)));
        // The left edge: the right one stays, and the height too.
        assert_eq!(resized(rect, (-1, 0), vec2(80., 500.), vec2(-20., 300.), min), Rect2::new(vec2(80., 100.), vec2(220., 100.)));
        // Not smaller than the minimum, with the opposite edge at its place.
        let small = resized(rect, (-1, -1), vec2(290., 190.), vec2(190., 90.), min);
        assert_eq!(small, Rect2::new(vec2(250., 160.), min));
        // The cursor comes back: the edges wait for it.
        assert_eq!(resized(small, (-1, -1), vec2(280., 180.), vec2(-10., -10.), min), small);
        assert_eq!(resized(small, (-1, -1), vec2(240., 150.), vec2(-40., -30.), min).pos, vec2(240., 150.));
    }
}
