use super::*;
use std::sync::{Mutex, PoisonError};

/// The layout of the ui of [`Draw`]: cleared before each frame is drawn.
static UI_LAYOUT: Mutex<UiLayout> = Mutex::new(UiLayout::new());

/// For a new frame: the first container is the whole screen again. The style is kept.
pub(crate) fn clear_ui_layout() {
    UI_LAYOUT.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// The ui in the current world: in a `Draw.focus`, the whole screen is the visible part of the world.
impl UiDrawer for Draw {
    fn with_ui_layout<O>(&mut self, f: impl FnOnce(&mut UiLayout) -> O) -> O {
        f(&mut UI_LAYOUT.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The mouse in the current world, and its left button.
    fn ui_input(&self) -> UiInput {
        let cursor = Input.is_mouse_inside().then(|| Input.mouse_pos_world());
        UiInput::new(cursor, Input.was_down(MouseButton::Left), Input.is_down(MouseButton::Left))
    }

    /// The current viewport, in the current world.
    fn ui_root(&self) -> Rect2 {
        let viewport = self.viewport().rect;
        let (a, b) = (self.pixel_to_world(viewport.pos), self.pixel_to_world(viewport.pos + viewport.size));
        let min = vec2(a.x.min(b.x), a.y.min(b.y));
        Rect2::new(min, vec2(a.x.max(b.x), a.y.max(b.y)) - min)
    }

    /// If the top of the viewport has the largest `y` of the world.
    fn ui_y_up(&self) -> bool {
        let viewport = self.viewport().rect;
        self.pixel_to_world(viewport.pos).y >= self.pixel_to_world(viewport.pos + viewport.size).y
    }
}
