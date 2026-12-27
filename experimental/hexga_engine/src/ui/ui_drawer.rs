use super::*;
use crate::event_loop::window::CursorIcon;
use std::cell::RefCell;

thread_local! {
    /// The ui of [`Draw`]: its style, its theme, its layout and its memory. On the thread of the window (its theme can hold
    /// textures, that can't be sent to another thread on the web).
    pub(super) static UI: RefCell<UiState<UiDrawTheme>> = const { RefCell::new(UiState::new()) };
    /// The keyboard of the screen was shown for a text of the ui.
    static KEYBOARD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The ui reads this event: gives `true` if it is for the ui, and not for the app.
pub(crate) fn ui_takes(event: &AppEventAction) -> bool {
    UI.with_borrow_mut(|ui| ui.memory.consumes(event))
}

/// For a new frame: the first container is the whole screen again, and the input of the frame is made from the events received
/// since the previous one. The style, the theme and the memory are kept. A text copied in the ui goes to the clipboard, and the
/// clipboard is pasted in the focused text that asks for it.
pub(crate) fn begin_ui_frame() {
    super::native::begin_frame();
    let time = Time::since_launch().secs();
    let (copied, paste) = UI.with_borrow_mut(|ui| (ui.take_clipboard(), ui.take_paste_request()));
    if let Some(text) = copied {
        let _ = Native.set_clipboard(text);
    }
    if paste && let Some(text) = Native.get_clipboard() {
        UI.with_borrow_mut(|ui| ui.paste(&text));
    }
    let scale = CurrentWindow::try_with(|window| window.scale_factor()).unwrap_or(1.);
    UI.with_borrow_mut(|ui| {
        ui.memory.touch_scale = scale;
        ui.begin_frame(time);
        #[cfg(feature = "serde")]
        super::ui_design::style_ui(ui);
    });
}

/// After the frame of the app: what goes over the rest of the ui (the popups, the tooltip, the toasts, the focus, what is
/// dragged).
///
/// Drawn in pixels, `y` going down: its triangles turn the other way, and would be culled by the default [`CullMode::Back`].
/// Over the depth of the app too.
///
/// The keyboard of the screen is shown for a text focused with a finger.
///
/// Then the cursor the ui asks for ([`UiCursor`]: a bar to resize...) is shown on the window, instead of the one of the app.
pub(crate) fn end_ui_frame() {
    let state = Draw.render_state();
    Draw.set_render_state(RenderState { depth_test: DepthTest::Disabled, cull_mode: CullMode::None, ..state });
    Draw.ui_end_frame();
    Draw.set_render_state(state);
    let (needed, touched) = UI.with_borrow(|ui| (ui.memory.needs_keyboard(), ui.memory.device == UiDevice::Touch && ui.memory.input.pressed));
    // Asked again at each touch on the text: the user may have closed it.
    if needed && touched {
        KEYBOARD.set(true);
        CurrentWindow.show_screen_keyboard(true);
    } else if !needed && KEYBOARD.replace(false) {
        CurrentWindow.show_screen_keyboard(false);
    }
    let cursor = match UI.with_borrow(|ui| ui.cursor()) {
        UiCursor::Default => None,
        UiCursor::Pointer => Some(CursorIcon::Pointer),
        UiCursor::Text => Some(CursorIcon::Text),
        UiCursor::Grab => Some(CursorIcon::Grab),
        UiCursor::Grabbing => Some(CursorIcon::Grabbing),
        UiCursor::Move => Some(CursorIcon::Move),
        UiCursor::NotAllowed => Some(CursorIcon::NotAllowed),
        UiCursor::ColResize => Some(CursorIcon::ColResize),
        UiCursor::RowResize => Some(CursorIcon::RowResize),
        UiCursor::NwseResize => Some(CursorIcon::NwseResize),
        UiCursor::NeswResize => Some(CursorIcon::NeswResize),
    };
    CurrentWindow.show_ui_cursor(cursor);
}

/// The ui in the current world: in a `Draw.focus`, the whole screen is the visible part of the world.
impl UiDrawer for Draw {
    fn ui_window_geometry(&mut self, id: UiID, mode: UiWindowMode, rect: Rect2) -> Rect2 {
        super::native::geometry(id, mode, rect)
    }
    fn ui_can_open_native_window(&self) -> bool {
        !cfg!(any(target_arch = "wasm32", target_os = "android"))
    }
    /// The one of the [`Locale`]: of the language and the region of the system, unless another locale is set.
    fn ui_keyboard_layout(&self) -> UiKeyboardLayout {
        match Locale.format().keyboard {
            KeyboardLayout::Qwerty => UiKeyboardLayout::Qwerty,
            KeyboardLayout::Azerty => UiKeyboardLayout::Azerty,
            KeyboardLayout::Qwertz => UiKeyboardLayout::Qwertz,
        }
    }
    fn ui_native_window<C: Drawable<Self>>(&mut self, window: &UiWindow<C>, open: &mut bool) -> Option<UiScope<'_, Self>> {
        super::native::begin(self, window, open)
    }

    type Theme = UiDrawTheme;
    fn with_ui<O>(&mut self, f: impl FnOnce(&mut UiState<UiDrawTheme>) -> O) -> O {
        UI.with_borrow_mut(f)
    }
}

/// The ui reads the mouse and the touches. An event over the ui drawn in the previous frame is consumed: neither [`Input`] nor the app
/// sees it. Done by the engine before the app receives an event.
impl EventHandler<AppEventAction> for Draw {
    type Error = ();
    fn handle_event(&mut self, event: AppEventAction) -> EventResult<AppEventAction, Self::Error> {
        UI.with_borrow_mut(|ui| ui.handle_event(event))
    }
}

/// Pass the app's event directly to the ui. `Ok(None)` means it was consumed; `Ok(Some(event))` lets the app handle it.
/// Flow events pass through unchanged: the engine still manages the ui frame boundaries.
/// Enable `AppParam::with_manual_ui_events(true)` when forwarding events from the app to avoid processing input twice.
impl EventHandler<AppEvent> for Draw {
    type Error = ();
    fn handle_event(&mut self, event: AppEvent) -> EventResult<AppEvent, Self::Error> {
        UI.with_borrow_mut(|ui| ui.handle_event(event))
    }
}
