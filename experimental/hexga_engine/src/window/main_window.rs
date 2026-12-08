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
