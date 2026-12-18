use super::*;
use crate::event_loop::window::{UserAttentionType, WindowButtonFlags, WindowLevel};

singleton_zst!(
    pub struct CurrentWindow;
);

impl Debug for CurrentWindow {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{WINDOW:?}")
    }
}

impl SingletonEmptyStruct for CurrentWindow {
    fn is_init() -> bool {
        WINDOW.try_get_mut().is_ok()
    }
}

impl Windowable for CurrentWindow {
    fn request_draw(&mut self) -> &mut Self {
        WINDOW.get_mut().request_draw();
        crate::app::diagnostics::draw_requested();
        self
    }

    fn request_user_attention(&mut self, request_type: impl Into<Option<UserAttentionType>>) {
        WINDOW.get_mut().request_user_attention(request_type);
    }

    fn lib_winit_window(&self) -> crate::event_loop::window::experimental::WinitWindowShared {
        WINDOW.get_mut().lib_winit_window()
    }

    fn current_monitor(&self) -> Option<crate::event_loop::monitor::Monitor> {
        WINDOW.get_mut().current_monitor()
    }

    fn primary_monitor(&self) -> Option<crate::event_loop::monitor::Monitor> {
        WINDOW.get_mut().primary_monitor()
    }

    fn available_monitors(&self) -> impl Iterator<Item = crate::event_loop::monitor::Monitor> {
        WINDOW.get_mut().available_monitors().to_vec().into_iter()
    }

    fn has_focus(&self) -> bool {
        WINDOW.get_mut().has_focus()
    }

    fn focus(&mut self) -> &mut Self {
        WINDOW.get_mut().focus();
        self
    }

    fn is_minimised(&self) -> Option<bool> {
        WINDOW.get_mut().is_minimised()
    }

    fn set_minimised(&mut self, minimized: bool) -> &mut Self {
        WINDOW.get_mut().set_minimised(minimized);
        self
    }

    fn is_fullscreen(&self) -> bool {
        WINDOW.get_mut().is_fullscreen()
    }

    fn set_fullscreen(&mut self, fullscreen: bool) -> &mut Self {
        WINDOW.get_mut().set_fullscreen(fullscreen);
        self
    }

    fn set_cursor(&mut self, cursor: impl Into<crate::event_loop::window::Cursor>) -> &mut Self {
        WINDOW.get_mut().set_cursor(cursor);
        self
    }

    fn set_cursor_pos(&mut self, pos: Vec2i) -> &mut Self {
        WINDOW.get_mut().set_cursor_pos(pos);
        self
    }

    fn set_cursor_visible(&mut self, visible: bool) -> &mut Self {
        WINDOW.get_mut().set_cursor_visible(visible);
        self
    }

    fn set_cursor_grab(&mut self, mode: crate::event_loop::window::CursorGrab) -> crate::event_loop::window::CursorResult {
        WINDOW.get_mut().set_cursor_grab(mode)
    }

    fn set_cursor_hittest(&mut self, hittest: bool) -> crate::event_loop::window::CursorResult {
        WINDOW.get_mut().set_cursor_hittest(hittest)
    }

    fn destroy_surface(&mut self) -> &mut Self {
        WINDOW.get_mut().destroy_surface();
        self
    }
    
    fn set_skip_taskbar(&mut self, skip: bool) -> &mut Self {
        WINDOW.get_mut().set_skip_taskbar(skip);
        self
    }
    
    fn set_taskbar_icon(&mut self, taskbar_icon: impl Into<Option<Image>>) -> &mut Self {
        WINDOW.get_mut().set_taskbar_icon(taskbar_icon);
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
        WINDOW.get_mut().surface().map(GpuSurfaceConfigured::formats).unwrap_or_default()
    }

    /// The format the frames of the window are drawn in. `None` until the window has its surface.
    pub fn surface_format(&self) -> Option<TextureFormat> {
        WINDOW.get_mut().surface().and_then(GpuSurfaceConfigured::format)
    }

    /// Draws the frames of the window in this format, one of [`Self::surface_formats`]. Kept when the surface is recreated.
    ///
    /// Returns `false` (and does nothing) if the window can't, or has no surface yet.
    pub fn set_surface_format(&mut self, format: TextureFormat) -> bool {
        let mut window = WINDOW.get_mut();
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
    }
}

impl GetPosition<int, 2> for CurrentWindow {
    fn pos(&self) -> Vector<int, 2> {
        WINDOW.get_mut().pos()
    }
}
impl SetPosition<int, 2> for CurrentWindow {
    fn set_pos(&mut self, pos: Vector<int, 2>) -> bool {
        WINDOW.get_mut().set_pos(pos)
    }
}
impl GetSize<int, 2> for CurrentWindow {
    fn size(&self) -> Vector<int, 2> {
        WINDOW.get_mut().size()
    }
}
impl SetSize<int, 2> for CurrentWindow {
    fn set_size(&mut self, size: Vector<int, 2>) -> bool {
        WINDOW.get_mut().set_size(size)
    }
}

impl WindowAttribute for CurrentWindow {
    fn title(&self) -> String {
        WINDOW.get_mut().title()
    }

    fn set_title(&mut self, title: String) -> &mut Self {
        WINDOW.get_mut().set_title(title);
        self
    }

    fn level(&self) -> WindowLevel {
        WINDOW.get_mut().level()
    }

    fn set_level(&mut self, level: WindowLevel) -> &mut Self {
        WINDOW.get_mut().set_level(level);
        self
    }

    fn is_resizable(&self) -> bool {
        WINDOW.get_mut().is_resizable()
    }

    fn set_resizable(&mut self, resizable: bool) -> &mut Self {
        WINDOW.get_mut().set_resizable(resizable);
        self
    }

    fn buttons(&mut self) -> WindowButtonFlags {
        WINDOW.get_mut().buttons()
    }

    fn set_buttons(&mut self, buttons: WindowButtonFlags) -> &mut Self {
        WINDOW.get_mut().set_buttons(buttons);
        self
    }

    fn is_maximised(&self) -> bool {
        WINDOW.get_mut().is_maximised()
    }

    fn set_maximized(&mut self, maximized: bool) -> &mut Self {
        WINDOW.get_mut().set_maximized(maximized);
        self
    }

    fn is_visible(&self) -> bool {
        WINDOW.get_mut().is_visible()
    }

    fn set_visible(&mut self, visible: bool) -> &mut Self {
        WINDOW.get_mut().set_visible(visible);
        self
    }

    fn is_transparent(&self) -> bool {
        WINDOW.get_mut().is_transparent()
    }

    fn set_transparent(&mut self, transparent: bool) -> &mut Self {
        WINDOW.get_mut().set_transparent(transparent);
        self
    }

    fn have_blur(&self) -> bool {
        WINDOW.get_mut().have_blur()
    }

    fn set_blur(&mut self, blur: bool) -> &mut Self {
        WINDOW.get_mut().set_blur(blur);
        self
    }

    fn have_decoration(&self) -> bool {
        WINDOW.get_mut().have_decoration()
    }

    fn set_decoration(&mut self, decorations: bool) -> &mut Self {
        WINDOW.get_mut().set_decoration(decorations);
        self
    }

    fn is_content_protected(&self) -> bool {
        WINDOW.get_mut().is_content_protected()
    }

    fn set_content_protected(&mut self, protected: bool) -> &mut Self {
        WINDOW.get_mut().set_content_protected(protected);
        self
    }

    fn is_active(&self) -> bool {
        WINDOW.get_mut().is_active()
    }

    fn set_active(&mut self, active: bool) -> &mut Self {
        WINDOW.get_mut().set_active(active);
        self
    }

    fn theme(&self) -> Option<crate::event_loop::window::Theme> {
        WINDOW.get_mut().theme()
    }

    fn set_theme(&mut self, theme: Option<crate::event_loop::window::Theme>) -> &mut Self {
        WINDOW.get_mut().set_theme(theme);
        self
    }

    fn icon(&self) -> Option<Image> {
        WINDOW.get_mut().icon()
    }

    fn set_icon(&mut self, icon: impl Into<Option<Image>>) -> &mut Self {
        WINDOW.get_mut().set_icon(icon);
        self
    }
}
