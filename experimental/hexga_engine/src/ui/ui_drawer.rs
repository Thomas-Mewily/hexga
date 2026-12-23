use super::*;
use std::cell::RefCell;

thread_local! {
    /// The ui of [`Draw`]: its style, its theme, its layout and its memory. On the thread of the window (its theme can hold
    /// textures, that can't be sent to another thread on the web).
    pub(super) static UI: RefCell<UiState> = const { RefCell::new(UiState::new()) };
    /// The clipboard of the platform, where the ui copies its texts: opened at the first copy.
    static CLIPBOARD: RefCell<Option<Clipboard>> = const { RefCell::new(None) };
}

/// For a new frame: the first container is the whole screen again, and the input of the frame is made from the events received
/// since the previous one. The style, the theme and the memory are kept. A text copied in the ui goes to the clipboard.
pub(crate) fn begin_ui_frame() {
    super::native::begin_frame();
    let time = Time::since_launch().secs();
    let copied = UI.with_borrow_mut(|ui| {
        ui.begin_frame(time);
        ui.take_clipboard()
    });
    if let Some(text) = copied {
        CLIPBOARD.with_borrow_mut(|clipboard| {
            let _ = clipboard.get_or_insert_with(Clipboard::new).set_clipboard(text);
        });
    }
}

/// After the frame of the app: what goes over the rest of the ui (the popups, the tooltip, the toasts, the focus, what is
/// dragged).
pub(crate) fn end_ui_frame() {
    Draw.ui_end_frame();
}

/// The ui in the current world: in a `Draw.focus`, the whole screen is the visible part of the world.
impl UiDrawer for Draw {
    fn ui_window_geometry(&mut self, id: UiID, mode: UiWindowMode, rect: Rect2) -> Rect2 {
        super::native::geometry(id, mode, rect)
    }
    fn ui_can_open_native_window(&self) -> bool {
        !cfg!(target_arch = "wasm32")
    }
    fn ui_native_window<C: Drawable<Self>>(&mut self, window: &UiWindow<C>, open: &mut bool) -> Option<UiScope<'_, Self>> {
        super::native::begin(self, window, open)
    }

    fn with_ui<O>(&mut self, f: impl FnOnce(&mut UiState) -> O) -> O {
        UI.with_borrow_mut(f)
    }
}

/// The ui reads the mouse and the touches. An event over the ui drawn in the previous frame is consumed: it is not sent to the
/// app (but [`Input`] still sees it). Done by the engine before the app receives an event.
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
