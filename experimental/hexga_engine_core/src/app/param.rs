use super::*;
use hexga_event_loop::app::EventLoopParam;
use hexga_event_loop::window::traits::{WindowAttribute, Windowable};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AppParam {
    pub window: WindowParam,
    pub gpu: GpuParam,
    pub event_loop: EventLoopParam,
    /// The statistics shown after the title of the window.
    pub diagnostic: DiagnosticParam,
    /// The debug menu of the engine, opened with `F7` (see [`AppShortcut::debug_menu`]).
    pub debug_menu: DebugMenuParam,
}

impl AppParam {
    /// Ex: `AppParam::default().with_diagnostic(DiagnosticParam::NONE)`.
    pub fn with_diagnostic(self, diagnostic: DiagnosticParam) -> Self {
        Self { diagnostic, ..self }
    }

    /// Ex: `AppParam::default().with_debug_menu(DebugMenuParam::DEBUG.with_open(true))`.
    pub fn with_debug_menu(self, debug_menu: DebugMenuParam) -> Self {
        Self { debug_menu, ..self }
    }
}


impl WithAppParam for AppParam {
    fn control_flow(&self) -> hexga_event_loop::app::AppControlFlow {
        self.event_loop.control_flow()
    }

    fn custom_cursor(&self) -> hexga_event_loop::window::CursorIconFlags {
        self.event_loop.custom_cursor()
    }

    fn with_custom_cursor(mut self, custom_cursor: hexga_event_loop::window::CursorIconFlags) -> Self {
        self.event_loop = self.event_loop.with_custom_cursor(custom_cursor);
        self
    }

    fn software_cursor(&self) -> bool {
        self.event_loop.software_cursor()
    }

    fn with_software_cursor(mut self, software_cursor: bool) -> Self {
        self.event_loop = self.event_loop.with_software_cursor(software_cursor);
        self
    }

    fn with_control_flow(mut self, control_flow: hexga_event_loop::app::AppControlFlow) -> Self {
        self.event_loop = self.event_loop.with_control_flow(control_flow);
        self
    }

    fn update_rate(&self) -> hexga_event_loop::app::UpdateRate {
        self.event_loop.update_rate()
    }

    fn with_update_rate(mut self, update_rate: hexga_event_loop::app::UpdateRate) -> Self {
        self.event_loop = self.event_loop.with_update_rate(update_rate);
        self
    }

    fn manual_ui_events(&self) -> bool {
        self.event_loop.manual_ui_events()
    }

    fn with_manual_ui_events(mut self, manual_ui_events: bool) -> Self {
        self.event_loop = self.event_loop.with_manual_ui_events(manual_ui_events);
        self
    }
}

impl WithAppShortcut for AppParam {
    fn export_profiler_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.export_profiler_shortcut()
    }

    fn with_export_profiler_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_export_profiler_shortcut(shortcut);
        self
    }

    fn exit_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.exit_shortcut()
    }

    fn with_exit_shortcut(mut self, exit: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_exit_shortcut(exit);
        self
    }

    fn reload_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.reload_shortcut()
    }

    fn with_reload_shortcut(mut self, reload: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_reload_shortcut(reload);
        self
    }

    fn hot_reload_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.hot_reload_shortcut()
    }

    fn with_hot_reload_shortcut(mut self, hot_reload: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_hot_reload_shortcut(hot_reload);
        self
    }

    fn fullscreen_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.fullscreen_shortcut()
    }

    fn with_fullscreen_shortcut(mut self, fullscreen: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_fullscreen_shortcut(fullscreen);
        self
    }

    fn copy_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.copy_shortcut()
    }

    fn with_copy_shortcut(mut self, copy: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_copy_shortcut(copy);
        self
    }

    fn paste_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.paste_shortcut()
    }

    fn with_paste_shortcut(mut self, paste: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_paste_shortcut(paste);
        self
    }

    fn cut_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.cut_shortcut()
    }

    fn with_cut_shortcut(mut self, cut: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_cut_shortcut(cut);
        self
    }

    fn open_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.open_shortcut()
    }

    fn with_open_shortcut(mut self, open: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_open_shortcut(open);
        self
    }

    fn save_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.save_shortcut()
    }

    fn with_save_shortcut(mut self, save: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_save_shortcut(save);
        self
    }

    fn save_as_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.save_as_shortcut()
    }

    fn with_save_as_shortcut(mut self, save_as: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_save_as_shortcut(save_as);
        self
    }

    fn new_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.new_shortcut()
    }

    fn with_new_shortcut(mut self, new: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_new_shortcut(new);
        self
    }

    fn print_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.print_shortcut()
    }

    fn with_print_shortcut(mut self, print: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_print_shortcut(print);
        self
    }

    fn search_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.search_shortcut()
    }

    fn with_search_shortcut(mut self, search: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_search_shortcut(search);
        self
    }

    fn undo_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.undo_shortcut()
    }

    fn with_undo_shortcut(mut self, undo: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_undo_shortcut(undo);
        self
    }

    fn redo_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.redo_shortcut()
    }

    fn with_redo_shortcut(mut self, redo: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_redo_shortcut(redo);
        self
    }

    fn debug_menu_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.debug_menu_shortcut()
    }

    fn with_debug_menu_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_debug_menu_shortcut(shortcut);
        self
    }

    fn screenshot_shortcut(&self) -> Option<KeyShortcut> {
        self.event_loop.screenshot_shortcut()
    }

    fn with_screenshot_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.event_loop = self.event_loop.with_screenshot_shortcut(shortcut);
        self
    }
}

impl Windowable for AppParam {
    fn level(&self) -> hexga_event_loop::window::WindowLevel {
        self.window.level()
    }

    fn set_level(&mut self, level: hexga_event_loop::window::WindowLevel) -> &mut Self {
        self.window.set_level(level);
        self
    }

    fn is_closable(&self) -> bool {
        self.window.is_closable()
    }

    fn set_closable(&mut self, closable: bool) -> &mut Self {
        self.window.set_closable(closable);
        self
    }
}

impl WindowAttribute for AppParam {
    fn title(&self) -> String {
        self.window.title()
    }

    fn set_title(&mut self, title: String) -> &mut Self {
        self.window.set_title(title);
        self
    }

    fn is_resizable(&self) -> bool {
        self.window.is_resizable()
    }

    fn set_resizable(&mut self, resizable: bool) -> &mut Self {
        self.window.set_resizable(resizable);
        self
    }

    fn buttons(&mut self) -> hexga_event_loop::window::WindowButtonFlags {
        self.window.buttons()
    }

    fn set_buttons(&mut self, buttons: hexga_event_loop::window::WindowButtonFlags) -> &mut Self {
        self.window.set_buttons(buttons);
        self
    }

    fn is_maximised(&self) -> bool {
        self.window.is_maximised()
    }

    fn set_maximized(&mut self, maximized: bool) -> &mut Self {
        self.window.set_maximized(maximized);
        self
    }

    fn is_visible(&self) -> bool {
        self.window.is_visible()
    }

    fn set_visible(&mut self, visible: bool) -> &mut Self {
        self.window.set_visible(visible);
        self
    }

    fn is_transparent(&self) -> bool {
        self.window.is_transparent()
    }

    fn set_transparent(&mut self, transparent: bool) -> &mut Self {
        self.window.set_transparent(transparent);
        self
    }

    fn have_blur(&self) -> bool {
        self.window.have_blur()
    }

    fn set_blur(&mut self, blur: bool) -> &mut Self {
        self.window.set_blur(blur);
        self
    }

    fn have_decoration(&self) -> bool {
        self.window.have_decoration()
    }

    fn set_decoration(&mut self, decorations: bool) -> &mut Self {
        self.window.set_decoration(decorations);
        self
    }

    fn is_content_protected(&self) -> bool {
        self.window.is_content_protected()
    }

    fn set_content_protected(&mut self, protected: bool) -> &mut Self {
        self.window.set_content_protected(protected);
        self
    }

    fn is_active(&self) -> bool {
        self.window.is_active()
    }

    fn set_active(&mut self, active: bool) -> &mut Self {
        self.window.set_active(active);
        self
    }

    fn theme(&self) -> Option<hexga_event_loop::window::Theme> {
        self.window.theme()
    }

    fn set_theme(&mut self, theme: Option<hexga_event_loop::window::Theme>) -> &mut Self {
        self.window.set_theme(theme);
        self
    }

    fn icon(&self) -> Option<Image> {
        self.window.icon()
    }

    fn set_icon(&mut self, icon: impl Into<Option<Image>>) -> &mut Self {
        self.window.set_icon(icon);
        self
    }
}



/// What `#[hexga_engine::main(...)]` accepts to configure the app:
/// an [`AppParam`], a function returning one (macroquad style), or a window title.
pub trait IntoAppParam {
    fn into_app_param(self) -> AppParam;
}
impl IntoAppParam for AppParam {
    fn into_app_param(self) -> AppParam {
        self
    }
}
impl<F> IntoAppParam for F
where
    F: FnOnce() -> AppParam,
{
    fn into_app_param(self) -> AppParam {
        self()
    }
}
impl IntoAppParam for &str {
    fn into_app_param(self) -> AppParam {
        AppParam::default().with_title(self.to_owned())
    }
}
impl IntoAppParam for String {
    fn into_app_param(self) -> AppParam {
        AppParam::default().with_title(self)
    }
}
