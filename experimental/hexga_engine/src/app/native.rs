//! `Native` (see `hexga_native`) with the engine: its dialogs open over the window, and draw a new frame when they answer.
use super::*;

/// Wakes up the event loop from the thread of a dialog.
#[cfg(not(target_arch = "wasm32"))]
static PROXY: std::sync::Mutex<Option<AppInternalProxy>> = std::sync::Mutex::new(None);

// The web has one thread: the dialogs answer on it. (Its proxy can't go to another thread.)
#[cfg(target_arch = "wasm32")]
thread_local! {
    static PROXY: std::cell::RefCell<Option<AppInternalProxy>> = const { std::cell::RefCell::new(None) };
}

fn set_proxy(proxy: AppInternalProxy) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        *PROXY.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(proxy);
    }
    #[cfg(target_arch = "wasm32")]
    PROXY.set(Some(proxy));
}

/// When a dialog answers, from any thread: the event loop draws a new frame, so the app sees the answer even if it draws
/// only when something happens.
fn wake() {
    let wake = |proxy: &Option<AppInternalProxy>| {
        if let Some(proxy) = proxy {
            let _ = proxy.send_event(AppEventCustom::Custom(AppCustomEvent::Wake));
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    wake(&PROXY.lock().unwrap_or_else(|poisoned| poisoned.into_inner()));
    #[cfg(target_arch = "wasm32")]
    PROXY.with_borrow(wake);
}

/// When the event loop starts.
pub(crate) fn init(proxy: &AppInternalProxy) {
    set_proxy(proxy.clone());
    Native.set_on_answer(Some(wake));
}

/// When the window is created: the dialogs open over it.
pub(crate) fn window_created(window: &AppWindow) {
    Native.set_dialog_parent(&*window.lib_winit_window());
}

/// Before the window is destroyed.
pub(crate) fn window_destroyed() {
    Native.clear_dialog_parent();
}
