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
    /// It has a button to close it.
    pub closable: bool,
    /// Its title bar moves it.
    pub movable: bool,
    /// The axis along which its elements follow each other.
    pub axis: UiSeparatorAxis,
    /// Where it is at first in the viewport, before it is moved.
    pub align: UiAlign,
}
impl<C> UiWindow<C> {
    /// Movable, closable, and centered at first.
    pub const fn new(title: C) -> Self {
        Self { title, size: None, closable: true, movable: true, axis: UiSeparatorAxis::Y, align: UiAlign::CENTER }
    }
    /// Where it is at first in the viewport, before it is moved: ex: [`UiAlign::TOP_RIGHT`].
    pub fn with_align(self, align: UiAlign) -> Self {
        Self { align, ..self }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    pub fn with_closable(self, closable: bool) -> Self {
        Self { closable, ..self }
    }
    pub fn with_movable(self, movable: bool) -> Self {
        Self { movable, ..self }
    }
    pub fn with_axis(self, axis: UiSeparatorAxis) -> Self {
        Self { axis, ..self }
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
        let size = ui.ui_world(&self.size.unwrap_or(style.window.size));
        let current = ui.ui_current();
        let y_up = current.y_up;
        let id = ui.ui_next_id();
        let viewport = ui.viewport().rect;
        let pixel_per_unit = ui.ui_resolution().pixel_per_unit;
        let pixel_size = vec2((size.x * pixel_per_unit.x).abs(), (size.y * pixel_per_unit.y).abs());
        // The pixels go down.
        let first = vec2((self.align.0.x - 0.5) * (viewport.size.x - pixel_size.x), (0.5 - self.align.0.y) * (viewport.size.y - pixel_size.y));
        let mut offset = ui.with_ui(|ui| ui.memory.positions.get(&id).copied()).unwrap_or(first);
        // Its title bar is dragged: it moves before it is placed, to follow the cursor in this frame.
        let title_id = id.child_hint(UiId::hash_hint("title"));
        if self.movable && ui.ui_active() == Some(title_id) {
            let half = viewport.size / 2.;
            let moved = offset + ui.ui_input().delta;
            offset = vec2(moved.x.clamp(-half.x, half.x), moved.y.clamp(-half.y, half.y));
            ui.with_ui(|ui| ui.memory.positions.insert(id, offset));
        }
        let rect = Rect2::new_centered(ui.ui_pixel_to_world(viewport.pos + viewport.size / 2. + offset), size);
        // Over the rest: clipped by the screen only.
        let screen = ui.with_ui(|ui| ui.layout.containers.first().map(|root| root.clip)).unwrap_or(current.clip);
        ui.ui_set_margin_coef(0.).ui_set_next_world(Some(rect));
        let alloc = ui.ui_alloc(UiVec::ZERO);
        let alloc = UiAlloc { clip: ui.ui_clip_of(rect, screen), ..alloc };
        let body = ui.ui_interact(&alloc, UiSense::CLICK);

        // The title bar moves it.
        let title_height = ui.ui_world(&style.window.title).min(rect.size.y);
        let title_bar = Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y + rect.size.y - title_height } else { rect.pos.y }), vec2(rect.size.x, title_height));
        let title_alloc = UiAlloc { id: title_id, outer: title_bar, rect: title_bar, clip: ui.ui_clip_of(title_bar, alloc.clip), align: None };
        let title = ui.ui_interact(&title_alloc, UiSense::CLICK);
        if alloc.is_visible() {
            let look = UiLook { active: title.is_down(), ..body.look };
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, painter, style| theme.window(painter, style, &look, rect, title_bar));
        }

        // Its title, and its close button.
        let padding = ui.ui_world(&UiVec::splat(style.padding));
        let close_width = if self.closable { title_height } else { 0. };
        let title_rect = Rect2::new(title_bar.pos + vec2(padding.x, 0.), vec2((title_bar.size.x - padding.x * 2. - close_width).max(0.), title_bar.size.y));
        draw_content(ui, title_alloc.id, title_rect, alloc.clip, UiAlign::LEFT, &self.title);
        if self.closable {
            let close = Rect2::new(vec2(title_bar.pos.x + title_bar.size.x - close_width, title_bar.pos.y), vec2(close_width, title_height));
            let mut window = ui.ui_push_container(UiContainer::new(id, rect, UiAxis::Y, y_up, alloc.clip));
            window.ui_id("close").ui_place_next(close);
            if window.ui_add(UiButton::new(UiText::new("x"))).is_clicked() {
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
