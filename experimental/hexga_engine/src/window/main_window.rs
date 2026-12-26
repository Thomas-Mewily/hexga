use super::*;
use crate::guard::GuardedMut;
use std::cell::RefCell;
use crate::event_loop::window::{CursorIcon, UserAttentionType, WindowButtonFlags, WindowLevel};

singleton_zst!(
    /// The window of the app.
    ///
    /// The draw of a frame is in a [`CurrentWindow::batch`] by default (`lock_window` in the `WindowParam`): the window is
    /// locked once. Outside of a batch, each call locks it.
    pub struct CurrentWindow;
);

/// The window, locked for writing.
type WindowGuard = <SingletonOptionRw<AppWindow> as GuardedMut<AppWindow>>::GuardMut<'static>;

thread_local! {
    /// The window locked by the [`CurrentWindow::batch`] running on this thread: the [`CurrentWindow`] calls of this thread use it.
    static BATCH: RefCell<Option<WindowGuard>> = const { RefCell::new(None) };
    /// The cursor the app asked for last: shown again when the ui no longer asks for one.
    static APP_CURSOR: std::cell::Cell<CursorIcon> = const { std::cell::Cell::new(CursorIcon::Default) };
    /// The cursor the ui asks for, shown instead of the one of the app (a bar to resize...).
    static UI_CURSOR: std::cell::Cell<Option<CursorIcon>> = const { std::cell::Cell::new(None) };
}

impl CurrentWindow {
    /// Uses the window locked once for the whole closure, instead of once for each call. Without a window, only runs `f`.
    ///
    /// Inside, `window` and [`CurrentWindow`] are the same: both use the batch.
    ///
    /// The other threads that use the window wait for the end of the batch.
    pub fn batch<O>(&mut self, f: impl FnOnce(&mut CurrentWindow) -> O) -> O {
        if BATCH.with_borrow(Option::is_some) {
            // Already in a batch.
            return f(self);
        }
        /// Unlocks the window at the end of the batch, even if it panics.
        struct EndBatch;
        impl Drop for EndBatch {
            fn drop(&mut self) {
                drop(BATCH.take());
            }
        }
        let Ok(window) = WINDOW.try_get_mut() else {
            return f(self);
        };
        BATCH.set(Some(window));
        let _end = EndBatch;
        f(self)
    }

    /// Shows the cursor the ui asks for instead of the one of the app, `None` for the one of the app. Changes the window only when
    /// it changes.
    pub(crate) fn show_ui_cursor(&mut self, cursor: Option<CursorIcon>) {
        if UI_CURSOR.get() == cursor {
            return;
        }
        UI_CURSOR.set(cursor);
        let icon = cursor.unwrap_or(APP_CURSOR.get());
        Self::try_with_mut(|window| { window.set_cursor(icon); });
    }

    /// Runs `f` with the window: the one of the running [`Self::batch`], else read locked for the call. `None` without a window.
    pub(crate) fn try_with<O>(f: impl FnOnce(&AppWindow) -> O) -> Option<O> {
        BATCH.with_borrow(|batch| match batch {
            Some(window) => Some(f(window)),
            None => WINDOW.try_get().ok().map(|window| f(&window)),
        })
    }
    /// Like [`Self::try_with`], to change the window.
    fn try_with_mut<O>(f: impl FnOnce(&mut AppWindow) -> O) -> Option<O> {
        BATCH.with_borrow_mut(|batch| match batch {
            Some(window) => Some(f(window)),
            None => WINDOW.try_get_mut().ok().map(|mut window| f(&mut window)),
        })
    }
    /// Like [`Self::try_with`]. Panics without a window.
    fn with<O>(f: impl FnOnce(&AppWindow) -> O) -> O {
        Self::try_with(f).expect("there is no window")
    }
    /// Like [`Self::try_with_mut`]. Panics without a window.
    fn with_mut<O>(f: impl FnOnce(&mut AppWindow) -> O) -> O {
        Self::try_with_mut(f).expect("there is no window")
    }
}

impl Debug for CurrentWindow {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{WINDOW:?}")
    }
}

impl SingletonIsInit for CurrentWindow {
    fn is_init() -> bool {
        CurrentWindow::try_with(|_| ()).is_some()
    }
}

impl Windowable for CurrentWindow {
    fn level(&self) -> WindowLevel {
        Self::with(|window| window.level())
    }

    fn set_level(&mut self, level: WindowLevel) -> &mut Self {
        Self::with_mut(|window| { window.set_level(level); });
        self
    }

    fn is_closable(&self) -> bool {
        Self::with(|window| window.is_closable())
    }

    fn set_closable(&mut self, closable: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_closable(closable); });
        self
    }
}

impl WindowableNative for CurrentWindow {
    fn request_draw(&mut self) -> &mut Self {
        Self::with_mut(|window| { window.request_draw(); });
        crate::app::diagnostics::draw_requested();
        self
    }

    fn request_user_attention(&mut self, request_type: impl Into<Option<UserAttentionType>>) {
        Self::with_mut(|window| { window.request_user_attention(request_type); });
    }

    fn lib_winit_window(&self) -> crate::event_loop::window::experimental::WinitWindowShared {
        Self::with(|window| window.lib_winit_window())
    }

    fn current_monitor(&self) -> Option<crate::event_loop::monitor::Monitor> {
        Self::with(|window| window.current_monitor())
    }
    fn scale_factor(&self) -> float {
        Self::with(|window| window.scale_factor())
    }
    fn safe_area(&self) -> Rect2 {
        Self::with(|window| window.safe_area())
    }

    fn primary_monitor(&self) -> Option<crate::event_loop::monitor::Monitor> {
        Self::with(|window| window.primary_monitor())
    }

    fn available_monitors(&self) -> impl Iterator<Item = crate::event_loop::monitor::Monitor> {
        Self::with(|window| window.available_monitors().to_vec().into_iter())
    }

    fn has_focus(&self) -> bool {
        Self::with(|window| window.has_focus())
    }

    fn focus(&mut self) -> &mut Self {
        Self::with_mut(|window| { window.focus(); });
        self
    }

    fn is_minimised(&self) -> Option<bool> {
        Self::with(|window| window.is_minimised())
    }

    fn set_minimised(&mut self, minimized: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_minimised(minimized); });
        self
    }

    fn show_screen_keyboard(&mut self, show: bool) -> &mut Self {
        Self::with_mut(|window| { window.show_screen_keyboard(show); });
        self
    }

    fn is_fullscreen(&self) -> bool {
        Self::with(|window| window.is_fullscreen())
    }

    fn set_fullscreen(&mut self, fullscreen: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_fullscreen(fullscreen); });
        self
    }

    /// Shown once the ui no longer asks for its own cursor (see `UiCursor`).
    fn set_cursor(&mut self, cursor: impl Into<crate::event_loop::window::Cursor>) -> &mut Self {
        let cursor = cursor.into();
        match cursor {
            crate::event_loop::window::Cursor::Icon(icon) => APP_CURSOR.set(icon),
        }
        if UI_CURSOR.get().is_none() {
            Self::with_mut(|window| { window.set_cursor(cursor); });
        }
        self
    }

    fn set_cursor_pos(&mut self, pos: Vec2i) -> &mut Self {
        Self::with_mut(|window| { window.set_cursor_pos(pos); });
        self
    }

    fn set_cursor_visible(&mut self, visible: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_cursor_visible(visible); });
        self
    }

    fn set_cursor_grab(&mut self, mode: crate::event_loop::window::CursorGrab) -> crate::event_loop::window::CursorResult {
        Self::with_mut(|window| window.set_cursor_grab(mode))
    }

    fn set_cursor_hittest(&mut self, hittest: bool) -> crate::event_loop::window::CursorResult {
        Self::with_mut(|window| window.set_cursor_hittest(hittest))
    }

    fn destroy_surface(&mut self) -> &mut Self {
        Self::with_mut(|window| { window.destroy_surface(); });
        self
    }
    
    fn set_skip_taskbar(&mut self, skip: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_skip_taskbar(skip); });
        self
    }
    
    fn set_taskbar_icon(&mut self, taskbar_icon: impl Into<Option<Image>>) -> &mut Self {
        Self::with_mut(|window| { window.set_taskbar_icon(taskbar_icon); });
        self
    }
}

/// The format chosen with [`CurrentWindow::set_surface_format`]: applied again when the surface is recreated.
pub(crate) static SURFACE_FORMAT: std::sync::Mutex<Option<TextureFormat>> = std::sync::Mutex::new(None);

/// The format of the frames of the window (see [`GpuSurfaceConfigured::formats`]).
///
/// By default an sRGB one, on every platform (also on the web, where the canvas has none: its frames are drawn in the
/// sRGB twin of its format), so the colors are the same everywhere.
impl CurrentWindow {
    /// The formats the frames of the window can be drawn in. Empty until the window has its surface (after the first frame).
    ///
    /// Most windows have the 8 bits ones ([`TextureFormat::RgbaU8Srgb`], [`TextureFormat::BgraU8Srgb`] and their linear
    /// twins), and [`TextureFormat::RgbaF16`] for HDR screens and on the web. A screen never takes [`TextureFormat::RgbaU16`]
    /// nor [`TextureFormat::RgbaF32`]: draw them in a [`RenderTarget`] instead.
    pub fn surface_formats(&self) -> Vec<TextureFormat> {
        Self::with(|window| window.surface().map(GpuSurfaceConfigured::formats).unwrap_or_default())
    }

    /// The format the frames of the window are drawn in. `None` until the window has its surface.
    pub fn surface_format(&self) -> Option<TextureFormat> {
        Self::with(|window| window.surface().and_then(GpuSurfaceConfigured::format))
    }

    /// Draws the frames of the window in this format, one of [`Self::surface_formats`]. Kept when the surface is recreated.
    ///
    /// Returns `false` (and does nothing) if the window can't, or has no surface yet.
    pub fn set_surface_format(&mut self, format: TextureFormat) -> bool {
        Self::with_mut(|window| {
            let Some(mut surface) = window.replace_surface(None) else {
                return false;
            };
            let done = surface.set_format(format);
            window.replace_surface(Some(surface));
            if done {
                *SURFACE_FORMAT.lock().unwrap() = Some(format);
                window.request_draw();
            }
            done
        })
    }
}

impl GetPosition<int, 2> for CurrentWindow {
    fn pos(&self) -> Vector<int, 2> {
        Self::with(|window| window.pos())
    }
}
impl SetPosition<int, 2> for CurrentWindow {
    fn set_pos(&mut self, pos: Vector<int, 2>) -> bool {
        Self::with_mut(|window| window.set_pos(pos))
    }
}
impl GetSize<int, 2> for CurrentWindow {
    fn size(&self) -> Vector<int, 2> {
        Self::with(|window| window.size())
    }
}
impl SetSize<int, 2> for CurrentWindow {
    fn set_size(&mut self, size: Vector<int, 2>) -> bool {
        Self::with_mut(|window| window.set_size(size))
    }
}

impl WindowAttribute for CurrentWindow {
    fn title(&self) -> String {
        Self::with(|window| window.title())
    }

    fn set_title(&mut self, title: String) -> &mut Self {
        Self::with_mut(|window| { window.set_title(title); });
        self
    }

    fn is_resizable(&self) -> bool {
        Self::with(|window| window.is_resizable())
    }

    fn set_resizable(&mut self, resizable: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_resizable(resizable); });
        self
    }

    fn buttons(&mut self) -> WindowButtonFlags {
        Self::with_mut(|window| window.buttons())
    }

    fn set_buttons(&mut self, buttons: WindowButtonFlags) -> &mut Self {
        Self::with_mut(|window| { window.set_buttons(buttons); });
        self
    }

    fn is_maximised(&self) -> bool {
        Self::with(|window| window.is_maximised())
    }

    fn set_maximized(&mut self, maximized: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_maximized(maximized); });
        self
    }

    fn is_visible(&self) -> bool {
        Self::with(|window| window.is_visible())
    }

    fn set_visible(&mut self, visible: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_visible(visible); });
        self
    }

    fn is_transparent(&self) -> bool {
        Self::with(|window| window.is_transparent())
    }

    fn set_transparent(&mut self, transparent: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_transparent(transparent); });
        self
    }

    fn have_blur(&self) -> bool {
        Self::with(|window| window.have_blur())
    }

    fn set_blur(&mut self, blur: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_blur(blur); });
        self
    }

    fn have_decoration(&self) -> bool {
        Self::with(|window| window.have_decoration())
    }

    fn set_decoration(&mut self, decorations: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_decoration(decorations); });
        self
    }

    fn is_content_protected(&self) -> bool {
        Self::with(|window| window.is_content_protected())
    }

    fn set_content_protected(&mut self, protected: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_content_protected(protected); });
        self
    }

    fn is_active(&self) -> bool {
        Self::with(|window| window.is_active())
    }

    fn set_active(&mut self, active: bool) -> &mut Self {
        Self::with_mut(|window| { window.set_active(active); });
        self
    }

    fn theme(&self) -> Option<crate::event_loop::window::Theme> {
        Self::with(|window| window.theme())
    }

    fn set_theme(&mut self, theme: Option<crate::event_loop::window::Theme>) -> &mut Self {
        Self::with_mut(|window| { window.set_theme(theme); });
        self
    }

    fn icon(&self) -> Option<Image> {
        Self::with(|window| window.icon())
    }

    fn set_icon(&mut self, icon: impl Into<Option<Image>>) -> &mut Self {
        Self::with_mut(|window| { window.set_icon(icon); });
        self
    }
}
