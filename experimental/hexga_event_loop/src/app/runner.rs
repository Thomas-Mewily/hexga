use super::*;
use crate::window::CursorIconFlags;

#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub struct EventLoopParam {
    /// On Linux, use the system's backend preference (normally Wayland) instead
    /// of preferring X11/XWayland when DISPLAY is available. False by default so
    /// detachable windows can read and preserve their desktop positions.
    /// Wayland does not expose global window coordinates or placement requests.
    #[cfg_attr(feature = "serde", serde(default))]
    pub prefer_system_window_backend: bool,
    /// Controls the blocking behavior of the event loop
    pub control_flow: AppControlFlow,
    /// Translated unhandled KeyEvent into KeyboardEvent during event processing
    pub shortcut: AppShortcut,
    /// The cursors replaced by the bundled ones of Chromium (see `assets/cursors`), among the ones the system doesn't
    /// have: the `Pan*` ones everywhere, and on Windows also the grab, zoom, copy... ones. The other ones, and the ones
    /// without a Chromium image, are the ones of the system. All of them by default.
    #[cfg_attr(feature = "serde", serde(default))]
    pub custom_cursor: CursorIconFlags,
    /// The app draws the cursor in its frames instead of the system (see [`CurrentCursor::set_software`]): it then moves
    /// with what is drawn under the mouse, without being a frame ahead. Off by default.
    #[cfg_attr(feature = "serde", serde(default))]
    pub software_cursor: bool,
    /// How often the app is updated ([`AppFlow::Update`]): 60 times per second by default.
    #[cfg_attr(feature = "serde", serde(default))]
    pub update_rate: UpdateRate,
    /// The app passes the events to the ui itself (with `Draw.handle_event` in `hexga_engine`): it chooses which ones the ui
    /// sees, and what to do with the ones it doesn't take. Off by default: the engine gives each event to the ui first, and the
    /// app and its `Input` only see the ones the ui didn't take (a click on a button isn't for the game behind it).
    #[cfg_attr(feature = "serde", serde(default))]
    pub manual_ui_events: bool,
}

/// How often the app is updated ([`AppFlow::Update`]): 60 times per second by default ([`UpdateRate::per_second`]).
///
/// Between two updates: at least [`min`](UpdateRate::min) and at most [`max`](UpdateRate::max) (then updated, even
/// without a frame), and, with [`before_draw`](UpdateRate::before_draw), right before each frame (once `min` passed).
/// A fixed rate is `min` = `max`.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(default))]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct UpdateRate {
    before_draw: bool,
    min: Option<Duration>,
    max: Option<Duration>,
}

impl Default for UpdateRate {
    fn default() -> Self {
        Self::per_second(60.)
    }
}

impl UpdateRate {
    /// Every `dt`, with or without frames.
    pub fn fixed(dt: Duration) -> Self {
        Self { before_draw: false, min: Some(dt), max: Some(dt) }
    }
    /// `updates` times per second: [`UpdateRate::fixed`].
    pub fn per_second(updates: float) -> Self {
        Self::fixed(Duration::from_secs(1. / updates))
    }
    /// Before each frame, at least `min` and at most `max` apart (each optional).
    pub fn range(min: Option<Duration>, max: Option<Duration>) -> Self {
        Self { before_draw: true, min, max }
    }
    /// Once before each frame, only then.
    pub fn every_frame() -> Self {
        Self::range(None, None)
    }
    /// Each time the event loop is about to wait: with [`AppControlFlow::Poll`], as often as possible (many times per
    /// frame).
    pub fn unlimited() -> Self {
        Self { before_draw: false, min: None, max: Some(zero()) }
    }

    /// Updated right before each frame (once [`UpdateRate::min`] passed).
    pub fn before_draw(&self) -> bool {
        self.before_draw
    }
    pub fn set_before_draw(&mut self, before_draw: bool) -> &mut Self {
        self.before_draw = before_draw;
        self
    }
    pub fn with_before_draw(mut self, before_draw: bool) -> Self {
        self.before_draw = before_draw;
        self
    }
    /// The shortest time between two updates (`None`: no limit).
    pub fn min(&self) -> Option<Duration> {
        self.min
    }
    pub fn set_min(&mut self, min: Option<Duration>) -> &mut Self {
        self.min = min;
        self
    }
    pub fn with_min(mut self, min: Option<Duration>) -> Self {
        self.min = min;
        self
    }
    /// The longest time without an update: then updated, even without a frame (`None`: no limit).
    pub fn max(&self) -> Option<Duration> {
        self.max
    }
    pub fn set_max(&mut self, max: Option<Duration>) -> &mut Self {
        self.max = max;
        self
    }
    pub fn with_max(mut self, max: Option<Duration>) -> Self {
        self.max = max;
        self
    }

    /// Whether to update now, `elapsed` after the last update. `drawing`: right before a frame.
    pub fn is_due(&self, elapsed: Duration, drawing: bool) -> bool {
        if self.min.is_some_and(|min| elapsed < min) {
            return false;
        }
        (drawing && self.before_draw) || self.max.is_some_and(|max| elapsed >= max)
    }

    /// How late an update is, `elapsed` after the last one, for a fixed rate: to remove from the wait for the next one.
    /// Zero for the other rates, and when a whole update was missed (no burst of updates to catch up).
    fn lateness(&self, elapsed: Duration) -> Duration {
        match self.max {
            Some(max) if self.min == self.max && elapsed >= max && elapsed < max + max => elapsed - max,
            _ => zero(),
        }
    }

    /// When to wake up the event loop for the next update, `elapsed` after the last one, if nothing else does.
    fn control_flow(&self, elapsed: Duration) -> winit::event_loop::ControlFlow {
        match self.max {
            Some(max) if max <= zero() => winit::event_loop::ControlFlow::Poll,
            Some(max) => winit::event_loop::ControlFlow::wait_duration(std::time::Duration::from_secs_f32((max - elapsed).secs().max(0.) as f32)),
            None => winit::event_loop::ControlFlow::Wait,
        }
    }
}

pub trait WithAppParam: WithAppShortcut {
    fn control_flow(&self) -> AppControlFlow;
    fn with_control_flow(self, control_flow: AppControlFlow) -> Self;
    /// See [`EventLoopParam::update_rate`].
    fn update_rate(&self) -> UpdateRate;
    fn with_update_rate(self, update_rate: UpdateRate) -> Self;
    /// See [`EventLoopParam::custom_cursor`].
    fn custom_cursor(&self) -> CursorIconFlags;
    fn with_custom_cursor(self, custom_cursor: CursorIconFlags) -> Self;
    /// See [`EventLoopParam::software_cursor`].
    fn software_cursor(&self) -> bool;
    fn with_software_cursor(self, software_cursor: bool) -> Self;
    /// See [`EventLoopParam::manual_ui_events`].
    fn manual_ui_events(&self) -> bool;
    fn with_manual_ui_events(self, manual_ui_events: bool) -> Self;
}

impl WithAppShortcut for EventLoopParam {
    fn export_profiler_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.export_profiler_shortcut()
    }

    fn with_export_profiler_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_export_profiler_shortcut(shortcut);
        self
    }

    fn debug_menu_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.debug_menu_shortcut()
    }

    fn with_debug_menu_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_debug_menu_shortcut(shortcut);
        self
    }

    fn screenshot_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.screenshot_shortcut()
    }

    fn with_screenshot_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_screenshot_shortcut(shortcut);
        self
    }

    fn exit_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.exit_shortcut()
    }

    fn with_exit_shortcut(mut self, exit: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_exit_shortcut(exit);
        self
    }

    fn reload_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.reload_shortcut()
    }

    fn with_reload_shortcut(mut self, reload: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_reload_shortcut(reload);
        self
    }

    fn hot_reload_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.hot_reload_shortcut()
    }

    fn with_hot_reload_shortcut(mut self, hot_reload: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_hot_reload_shortcut(hot_reload);
        self
    }

    fn fullscreen_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.fullscreen_shortcut()
    }

    fn with_fullscreen_shortcut(mut self, fullscreen: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_fullscreen_shortcut(fullscreen);
        self
    }

    fn copy_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.copy_shortcut()
    }

    fn with_copy_shortcut(mut self, copy: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_copy_shortcut(copy);
        self
    }

    fn paste_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.paste_shortcut()
    }

    fn with_paste_shortcut(mut self, paste: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_paste_shortcut(paste);
        self
    }

    fn cut_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.cut_shortcut()
    }

    fn with_cut_shortcut(mut self, cut: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_cut_shortcut(cut);
        self
    }

    fn open_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.open_shortcut()
    }

    fn with_open_shortcut(mut self, open: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_open_shortcut(open);
        self
    }

    fn save_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.save_shortcut()
    }

    fn with_save_shortcut(mut self, save: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_save_shortcut(save);
        self
    }

    fn save_as_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.save_as_shortcut()
    }

    fn with_save_as_shortcut(mut self, save_as: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_save_as_shortcut(save_as);
        self
    }

    fn new_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.new_shortcut()
    }

    fn with_new_shortcut(mut self, new: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_new_shortcut(new);
        self
    }

    fn print_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.print_shortcut()
    }

    fn with_print_shortcut(mut self, print: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_print_shortcut(print);
        self
    }

    fn search_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.search_shortcut()
    }

    fn with_search_shortcut(mut self, search: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_search_shortcut(search);
        self
    }

    fn undo_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.undo_shortcut()
    }

    fn with_undo_shortcut(mut self, undo: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_undo_shortcut(undo);
        self
    }

    fn redo_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.redo_shortcut()
    }

    fn with_redo_shortcut(mut self, redo: Option<KeyShortcut>) -> Self {
        self.shortcut = self.shortcut.with_redo_shortcut(redo);
        self
    }
}

impl WithAppParam for EventLoopParam {
    fn control_flow(&self) -> AppControlFlow {
        self.control_flow
    }

    fn custom_cursor(&self) -> CursorIconFlags {
        self.custom_cursor
    }

    fn with_custom_cursor(mut self, custom_cursor: CursorIconFlags) -> Self {
        self.custom_cursor = custom_cursor;
        self
    }

    fn software_cursor(&self) -> bool {
        self.software_cursor
    }

    fn with_software_cursor(mut self, software_cursor: bool) -> Self {
        self.software_cursor = software_cursor;
        self
    }

    fn with_control_flow(mut self, control_flow: AppControlFlow) -> Self {
        self.control_flow = control_flow;
        self
    }

    fn update_rate(&self) -> UpdateRate {
        self.update_rate
    }

    fn with_update_rate(mut self, update_rate: UpdateRate) -> Self {
        self.update_rate = update_rate;
        self
    }

    fn manual_ui_events(&self) -> bool {
        self.manual_ui_events
    }

    fn with_manual_ui_events(mut self, manual_ui_events: bool) -> Self {
        self.manual_ui_events = manual_ui_events;
        self
    }
}

impl HasMut<AppControlFlow> for EventLoopParam {
    fn retrive_mut(&mut self) -> &mut AppControlFlow {
        &mut self.control_flow
    }
}

impl HasMut<AppShortcut> for EventLoopParam {
    fn retrive_mut(&mut self) -> &mut AppShortcut {
        &mut self.shortcut
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppShortcut {
    /// Default: `Control + Shift + F12`
    pub export_profiler: Option<KeyShortcut>,
    /// Default: `F7`. Asks for [`ActionEvent::DebugMenu`], even when the app consumes the key: the engine opens or closes its
    /// debug menu. With `Shift` too (when it isn't in the shortcut): [`ActionEvent::DebugMenuStyle`], its default style or the one
    /// of the app.
    #[cfg_attr(feature = "serde", serde(default = "AppShortcut::default_debug_menu"))]
    pub debug_menu: Option<KeyShortcut>,
    /// Default: `F12` (not with the modifiers of [`Self::export_profiler`]). Asks for [`ActionEvent::Screenshot`], even when the
    /// app consumes the key: the engine takes a screenshot of the next frame.
    #[cfg_attr(feature = "serde", serde(default = "AppShortcut::default_screenshot"))]
    pub screenshot: Option<KeyShortcut>,
    /// Default: `Alt + F4`
    pub exit: Option<KeyShortcut>,
    /// Default: `F5`
    pub reload: Option<KeyShortcut>,
    /// Default: `Control + F5`
    pub hot_reload: Option<KeyShortcut>,
    /// Default: `F11`. Asks for [`WindowEvent::ToggleFullScreen`], even when the app consumes the key: the engine switches
    /// its window.
    pub fullscreen: Option<KeyShortcut>,
    /// Default: `Control + C`
    pub copy: Option<KeyShortcut>,
    /// Default: `Control + V`
    pub paste: Option<KeyShortcut>,
    /// Default: `Control + X`
    pub cut: Option<KeyShortcut>,
    /// Default: `Control + O`
    pub open: Option<KeyShortcut>,
    /// Default: `Control + S`
    pub save: Option<KeyShortcut>,
    /// Default: `Control + Shift + S`
    pub save_as: Option<KeyShortcut>,
    /// Default: `Control + N`
    pub new: Option<KeyShortcut>,
    /// Default: `Control + P`
    pub print: Option<KeyShortcut>,
    /// Default: `Control + F`
    pub search: Option<KeyShortcut>,
    /// Default: `Control + Z`
    pub undo: Option<KeyShortcut>,
    /// Default: `Control + Y`
    pub redo: Option<KeyShortcut>,
}

impl WithAppShortcut for AppShortcut {
    fn export_profiler_shortcut(&self) -> Option<KeyShortcut> {
        self.export_profiler
    }

    fn with_export_profiler_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.export_profiler = shortcut;
        self
    }

    fn debug_menu_shortcut(&self) -> Option<KeyShortcut> {
        self.debug_menu
    }

    fn with_debug_menu_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.debug_menu = shortcut;
        self
    }

    fn screenshot_shortcut(&self) -> Option<KeyShortcut> {
        self.screenshot
    }

    fn with_screenshot_shortcut(mut self, shortcut: Option<KeyShortcut>) -> Self {
        self.screenshot = shortcut;
        self
    }

    fn exit_shortcut(&self) -> Option<KeyShortcut> {
        self.exit
    }

    fn with_exit_shortcut(mut self, exit: Option<KeyShortcut>) -> Self {
        self.exit = exit;
        self
    }

    fn reload_shortcut(&self) -> Option<KeyShortcut> {
        self.reload
    }

    fn with_reload_shortcut(mut self, reload: Option<KeyShortcut>) -> Self {
        self.reload = reload;
        self
    }

    fn hot_reload_shortcut(&self) -> Option<KeyShortcut> {
        self.hot_reload
    }

    fn with_hot_reload_shortcut(mut self, hot_reload: Option<KeyShortcut>) -> Self {
        self.hot_reload = hot_reload;
        self
    }

    fn fullscreen_shortcut(&self) -> Option<KeyShortcut> {
        self.fullscreen
    }

    fn with_fullscreen_shortcut(mut self, fullscreen: Option<KeyShortcut>) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    fn copy_shortcut(&self) -> Option<KeyShortcut> {
        self.copy
    }

    fn with_copy_shortcut(mut self, copy: Option<KeyShortcut>) -> Self {
        self.copy = copy;
        self
    }

    fn paste_shortcut(&self) -> Option<KeyShortcut> {
        self.paste
    }

    fn with_paste_shortcut(mut self, paste: Option<KeyShortcut>) -> Self {
        self.paste = paste;
        self
    }

    fn cut_shortcut(&self) -> Option<KeyShortcut> {
        self.cut
    }

    fn with_cut_shortcut(mut self, cut: Option<KeyShortcut>) -> Self {
        self.cut = cut;
        self
    }

    fn open_shortcut(&self) -> Option<KeyShortcut> {
        self.open
    }

    fn with_open_shortcut(mut self, open: Option<KeyShortcut>) -> Self {
        self.open = open;
        self
    }

    fn save_shortcut(&self) -> Option<KeyShortcut> {
        self.save
    }

    fn with_save_shortcut(mut self, save: Option<KeyShortcut>) -> Self {
        self.save = save;
        self
    }

    fn save_as_shortcut(&self) -> Option<KeyShortcut> {
        self.save_as
    }

    fn with_save_as_shortcut(mut self, save_as: Option<KeyShortcut>) -> Self {
        self.save_as = save_as;
        self
    }

    fn new_shortcut(&self) -> Option<KeyShortcut> {
        self.new
    }

    fn with_new_shortcut(mut self, new: Option<KeyShortcut>) -> Self {
        self.new = new;
        self
    }

    fn print_shortcut(&self) -> Option<KeyShortcut> {
        self.print
    }

    fn with_print_shortcut(mut self, print: Option<KeyShortcut>) -> Self {
        self.print = print;
        self
    }

    fn search_shortcut(&self) -> Option<KeyShortcut> {
        self.search
    }

    fn with_search_shortcut(mut self, search: Option<KeyShortcut>) -> Self {
        self.search = search;
        self
    }

    fn undo_shortcut(&self) -> Option<KeyShortcut> {
        self.undo
    }

    fn with_undo_shortcut(mut self, undo: Option<KeyShortcut>) -> Self {
        self.undo = undo;
        self
    }

    fn redo_shortcut(&self) -> Option<KeyShortcut> {
        self.redo
    }

    fn with_redo_shortcut(mut self, redo: Option<KeyShortcut>) -> Self {
        self.redo = redo;
        self
    }
}

pub trait WithAppShortcut {
    fn export_profiler_shortcut(&self) -> Option<KeyShortcut>;
    fn with_export_profiler_shortcut(self, shortcut: Option<KeyShortcut>) -> Self;

    fn debug_menu_shortcut(&self) -> Option<KeyShortcut>;
    fn with_debug_menu_shortcut(self, shortcut: Option<KeyShortcut>) -> Self;

    fn screenshot_shortcut(&self) -> Option<KeyShortcut>;
    fn with_screenshot_shortcut(self, shortcut: Option<KeyShortcut>) -> Self;

    fn exit_shortcut(&self) -> Option<KeyShortcut>;
    fn with_exit_shortcut(self, exit: Option<KeyShortcut>) -> Self;

    fn reload_shortcut(&self) -> Option<KeyShortcut>;
    fn with_reload_shortcut(self, reload: Option<KeyShortcut>) -> Self;

    fn hot_reload_shortcut(&self) -> Option<KeyShortcut>;
    fn with_hot_reload_shortcut(self, hot_reload: Option<KeyShortcut>) -> Self;

    fn fullscreen_shortcut(&self) -> Option<KeyShortcut>;
    fn with_fullscreen_shortcut(self, fullscreen: Option<KeyShortcut>) -> Self;

    fn copy_shortcut(&self) -> Option<KeyShortcut>;
    fn with_copy_shortcut(self, copy: Option<KeyShortcut>) -> Self;

    fn paste_shortcut(&self) -> Option<KeyShortcut>;
    fn with_paste_shortcut(self, paste: Option<KeyShortcut>) -> Self;

    fn cut_shortcut(&self) -> Option<KeyShortcut>;
    fn with_cut_shortcut(self, cut: Option<KeyShortcut>) -> Self;

    fn open_shortcut(&self) -> Option<KeyShortcut>;
    fn with_open_shortcut(self, open: Option<KeyShortcut>) -> Self;

    fn save_shortcut(&self) -> Option<KeyShortcut>;
    fn with_save_shortcut(self, save: Option<KeyShortcut>) -> Self;

    fn save_as_shortcut(&self) -> Option<KeyShortcut>;
    fn with_save_as_shortcut(self, save_as: Option<KeyShortcut>) -> Self;

    fn new_shortcut(&self) -> Option<KeyShortcut>;
    fn with_new_shortcut(self, new: Option<KeyShortcut>) -> Self;

    fn print_shortcut(&self) -> Option<KeyShortcut>;
    fn with_print_shortcut(self, print: Option<KeyShortcut>) -> Self;

    fn search_shortcut(&self) -> Option<KeyShortcut>;
    fn with_search_shortcut(self, search: Option<KeyShortcut>) -> Self;

    fn undo_shortcut(&self) -> Option<KeyShortcut>;
    fn with_undo_shortcut(self, undo: Option<KeyShortcut>) -> Self;

    fn redo_shortcut(&self) -> Option<KeyShortcut>;
    fn with_redo_shortcut(self, redo: Option<KeyShortcut>) -> Self;
}

/// The shortcuts used by the event loop that runs: see [`AppShortcut::current`].
static CURRENT_SHORTCUT: std::sync::RwLock<Option<AppShortcut>> = std::sync::RwLock::new(None);

impl AppShortcut {
    /// The shortcuts used now: the ones of the [`EventLoopParam`] when the app starts, until [`Self::set_current`] changes them
    /// (ex: remapped by the player, in the debug menu of `hexga_engine`). The default ones before the app starts.
    pub fn current() -> Self {
        CURRENT_SHORTCUT.read().ok().and_then(|current| *current).unwrap_or_default()
    }
    /// Uses these shortcuts from now on.
    pub fn set_current(shortcut: Self) {
        if let Ok(mut current) = CURRENT_SHORTCUT.write() {
            *current = Some(shortcut);
        }
    }

    /// The name of each action and its shortcut: to show them, and to change them.
    pub fn actions_mut(&mut self) -> [(&'static str, &mut Option<KeyShortcut>); 18] {
        [
            ("Debug menu", &mut self.debug_menu),
            ("Screenshot", &mut self.screenshot),
            ("Export profiler", &mut self.export_profiler),
            ("Fullscreen", &mut self.fullscreen),
            ("Exit", &mut self.exit),
            ("Reload", &mut self.reload),
            ("Hot reload", &mut self.hot_reload),
            ("Copy", &mut self.copy),
            ("Paste", &mut self.paste),
            ("Cut", &mut self.cut),
            ("Undo", &mut self.undo),
            ("Redo", &mut self.redo),
            ("New", &mut self.new),
            ("Open", &mut self.open),
            ("Save", &mut self.save),
            ("Save as", &mut self.save_as),
            ("Print", &mut self.print),
            ("Search", &mut self.search),
        ]
    }

    fn default_debug_menu() -> Option<KeyShortcut> {
        Some(KeyShortcut::DEBUG_MENU)
    }
    fn default_screenshot() -> Option<KeyShortcut> {
        Some(KeyShortcut::SCREENSHOT)
    }
}

impl Default for AppShortcut {
    fn default() -> Self {
        Self {
            export_profiler: Some(KeyShortcut::EXPORT_PROFILER),
            debug_menu: Self::default_debug_menu(),
            screenshot: Self::default_screenshot(),
            exit: Some(KeyShortcut::EXIT),
            reload: Some(KeyShortcut::RELOAD),
            hot_reload: Some(KeyShortcut::HOT_RELOAD),
            fullscreen: Some(KeyShortcut::FULLSCREEN),
            copy: Some(KeyShortcut::COPY),
            paste: Some(KeyShortcut::PASTE),
            cut: Some(KeyShortcut::CUT),
            open: Some(KeyShortcut::OPEN),
            save: Some(KeyShortcut::SAVE),
            save_as: Some(KeyShortcut::SAVE_AS),
            new: Some(KeyShortcut::NEW),
            print: Some(KeyShortcut::PRINT),
            search: Some(KeyShortcut::SEARCH),
            undo: Some(KeyShortcut::UNDO),
            redo: Some(KeyShortcut::REDO),
        }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub enum AppControlFlow {
    /// The app is updated at its [`EventLoopParam::update_rate`], even without any event: the thread is only suspended until
    /// the next update. With [`UpdateRate::unlimited`], a new iteration begins immediately.
    #[default]
    Poll,

    /// When the current loop iteration finishes, suspend the thread until another event arrives.
    Wait,
}
impl From<AppControlFlow> for ::winit::event_loop::ControlFlow {
    fn from(value: AppControlFlow) -> Self {
        match value {
            AppControlFlow::Poll => ::winit::event_loop::ControlFlow::Poll,
            AppControlFlow::Wait => ::winit::event_loop::ControlFlow::Wait,
        }
    }
}

/// Run the app from an OS pov, but the user need to manually initialize all the other system like the window, the rendering...
pub trait AppRunRaw<CustomEvent = ()>: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError> + Sized + 'static
where
    CustomEvent: AsyncEvent,
{
    fn run_raw<F>(init: F) -> AppResult
    where
        F: FnOnce(AppProxy<CustomEvent>) -> Self,
    {
        Self::run_raw_with_param(init, ___())
    }

    fn run_raw_with_param<F>(init: F, param: EventLoopParam) -> AppResult
    where
        F: FnOnce(AppProxy<CustomEvent>) -> Self,
    {
        crate::app::init_if_needed();
        AppShortcut::set_current(param.shortcut);

        // Hot reload: connects to `dx serve --hotpatch` (see `how_to_hot_reload_code.md` in hexga_engine).
        #[cfg(all(feature = "hot_reload", not(target_arch = "wasm32")))]
        dioxus_devtools::connect_subsecond();

        let mut builder = WinitEventLoop::with_user_event();
        #[cfg(target_os = "linux")]
        if !param.prefer_system_window_backend && std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty()) {
            use winit::platform::x11::EventLoopBuilderExtX11;
            builder.with_x11();
        }
        #[cfg(target_os = "android")]
        {
            use winit::platform::android::EventLoopBuilderExtAndroid;
            let Some(app) = crate::android::Android.app() else {
                error!("no Android app: `Android.init` must be called first (`#[hexga_engine::main]` does it)");
                return Err(());
            };
            builder.with_android_app(app);
        }
        let event_loop = builder.build().ok_or_void()?;
        event_loop.set_control_flow(param.control_flow.into());
        let proxy = AppProxy::new(event_loop.create_proxy());

        let mut runner = AppRunner {
            event_handler: init(proxy.clone()),
            state: AppState {
                dt: zero(),
                time: Time::since_launch(),
                late: zero(),
                waited: Time::since_launch(),
                waiting: false,
                clipboard: ___(),
                key_modifiers: ___(),
            },
            proxy,
            param,
            gestures: ___(),
            cursor: zero(),
            #[cfg(feature = "gamepad")]
            gamepads: crate::input::InternalGamepads::new(),
            #[cfg(feature = "gamepad")]
            gamepad_events: Vec::new(),
        };

        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            event_loop.run_app(&mut runner).ok_or_void()?;
        }
        // The same loop as `run_app`, one turn at a time.
        #[cfg(target_os = "android")]
        {
            use winit::platform::pump_events::{EventLoopExtPumpEvents, PumpStatus};

            let mut event_loop = event_loop;
            loop {
                match event_loop.pump_app_events(None, &mut runner) {
                    PumpStatus::Continue => crate::android::Android.apply(),
                    PumpStatus::Exit(0) => break,
                    PumpStatus::Exit(_) => return Err(()),
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::EventLoopExtWebSys;

            event_loop.spawn_app(runner);
        }

        Ok(())
    }
}

impl<S, CustomEvent> AppRunRaw<CustomEvent> for S
where
    S: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError> + Sized + 'static,
    CustomEvent: AsyncEvent,
{
}

struct AppRunner<A, CustomEvent>
where
    A: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    event_handler: A,
    state: AppState,
    proxy: AppProxy<CustomEvent>,
    param: EventLoopParam,
    /// Makes the gestures from the touches.
    gestures: crate::input::GestureReader,
    /// Where the mouse is, in pixels: the gestures of a touchpad are there.
    cursor: Vec2,
    /// `None` when gilrs can't start.
    #[cfg(feature = "gamepad")]
    gamepads: Option<crate::input::InternalGamepads>,
    /// Empty between two polls, kept to reuse its allocation.
    #[cfg(feature = "gamepad")]
    gamepad_events: Vec<crate::input::GamepadEvent>,
}

impl<A, CustomEvent> AppSendEvent<AppEventAction> for AppRunner<A, CustomEvent>
where
    A: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    fn send_event(&self, ev: AppEventAction) -> ProxyResult {
        self.proxy.send_event(ev.into())
    }
}

impl<H, CustomEvent> AppRunner<H, CustomEvent>
where
    H: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    fn event(&mut self, active: &WinitEventLoopActive, ev: impl Into<AppEventCustom<CustomEvent>>) {
        let mut ev = ev.into();

        if let AppEventCustom::Event(platform_event) = &mut ev {
            match platform_event {
                AppEventAction::KeyModifiers(modifier) => {
                    self.state.key_modifiers = *modifier;
                }
                AppEventAction::Key(k) => {
                    let down = k.is_down();
                    match k.code {
                        KeyCode::ShiftLeft => {
                            self.state.key_modifiers.set(KeyModifiers::ShiftLeft, down);
                        }
                        KeyCode::ShiftRight => {
                            self.state.key_modifiers.set(KeyModifiers::ShiftRight, down);
                        }

                        KeyCode::ControlLeft => {
                            self.state.key_modifiers.set(KeyModifiers::ControlLeft, down);
                        }
                        KeyCode::ControlRight => {
                            self.state.key_modifiers.set(KeyModifiers::ControlRight, down);
                        }

                        KeyCode::AltLeft => {
                            self.state.key_modifiers.set(KeyModifiers::AltLeft, down);
                        }
                        KeyCode::AltRight => {
                            self.state.key_modifiers.set(KeyModifiers::AltRight, down);
                        }

                        KeyCode::SuperLeft => {
                            self.state.key_modifiers.set(KeyModifiers::SuperLeft, down);
                        }
                        KeyCode::SuperRight => {
                            self.state.key_modifiers.set(KeyModifiers::SuperRight, down);
                        }
                        _ => {}
                    }
                    k.modifiers = self.state.key_modifiers;
                    // Before the app: always available, even when the app consumes the key (the async `main` of the
                    // engine keeps them all).
                    let shortcut = AppShortcut::current();
                    let export_profiler = shortcut.export_profiler.is_requested_in(&*k);
                    if k.is_down() && k.is_not_repeated() && export_profiler {
                        for export in ProfilerEvent::ALL {
                            let _ = self.send_event(AppEventAction::Profiler(export));
                        }
                    }
                    if k.is_down() && k.is_not_repeated() && shortcut.fullscreen.is_requested_in(&*k) {
                        let _ = self.send_event(AppEventAction::Window(WindowEvent::ToggleFullScreen));
                    }
                    if k.is_down() && k.is_not_repeated() && shortcut.debug_menu.is_requested_in(&*k) {
                        // With `Shift` more than its shortcut: only its style.
                        let style = k.modifiers.is_shift() && !shortcut.debug_menu.is_some_and(|shortcut| shortcut.modifiers.is_shift());
                        let _ = self.send_event(AppEventAction::Action(if style { ActionEvent::DebugMenuStyle } else { ActionEvent::DebugMenu }));
                    }
                    // `F12` also matches `Control + Shift + F12`: the export of the profiler takes priority.
                    if k.is_down() && k.is_not_repeated() && !export_profiler && shortcut.screenshot.is_requested_in(&*k) {
                        let _ = self.send_event(AppEventAction::Action(ActionEvent::Screenshot));
                    }
                }
                _ => {}
            }
        }

        let Some(ev) = self.dispatch(active, ev) else {
            return;
        };

        if let AppEventCustom::Event(platform_event) = ev {
            match platform_event {
                AppEventAction::Window(WindowEvent::Close) => {
                    active.exit();
                }
                AppEventAction::Key(k) => {
                    if k.is_down() && k.is_not_repeated() {
                        if AppShortcut::current().exit.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Window(WindowEvent::Close));
                        }
                        if AppShortcut::current().copy.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Clipboard(ClipboardEvent::Copy));
                        }
                        if AppShortcut::current().paste.is_requested_in(&k) {
                            if let Some(txt) = self.state.get_clipboard() {
                                let _ = self.send_event(AppEventAction::Clipboard(ClipboardEvent::Paste(txt)));
                            } else if let Some(image) = hexga_native::Native.get_clipboard_image() {
                                let _ = self.send_event(AppEventAction::Clipboard(ClipboardEvent::PasteImage(image)));
                            }
                        }
                        if AppShortcut::current().cut.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Clipboard(ClipboardEvent::Cut));
                        }
                        // `F5` also matches `Control + F5`: Hot Reload takes priority.
                        if AppShortcut::current().hot_reload.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::HotReload));
                        } else if AppShortcut::current().reload.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::Reload));
                        }
                        if AppShortcut::current().open.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::Open));
                        }
                        // `Control + S` also matches `Control + Shift + S`: Save As takes priority.
                        if AppShortcut::current().save_as.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::SaveAs));
                        } else if AppShortcut::current().save.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::Save));
                        }
                        if AppShortcut::current().new.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::New));
                        }
                        if AppShortcut::current().print.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::Print));
                        }
                        if AppShortcut::current().search.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::Search));
                        }
                        if AppShortcut::current().undo.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::Undo));
                        }
                        if AppShortcut::current().redo.is_requested_in(&k) {
                            let _ = self.send_event(AppEventAction::Action(ActionEvent::Redo));
                        }
                    }
                }
                AppEventAction::Clipboard(ClipboardEvent::Paste(txt)) => {
                    let key_event = KeyEvent {
                        code: KeyCode::Unknow(KeyCodeNative::Unknow),
                        state: KeyState::Down,
                        modifiers: self.state.key_modifiers,
                        repeat: ButtonRepeat::NotRepeated,
                        key: Key::Text(txt.clone().into()),
                        location: KeyLocation::Unknow,
                        text: Some(txt.into()),
                    };
                    let _ = self.send_event(AppEventAction::Key(key_event));
                }
                _ => {}
            }
        }
    }

    /// Send the message to the event handler. Return the message if it was not consumed.
    ///
    /// If the event handler fails, the event loop exits.
    fn dispatch(&mut self, active: &WinitEventLoopActive, message: AppEventCustom<CustomEvent>) -> Option<AppEventCustom<CustomEvent>> {
        // Never two `Wait` in a row: only once something else happened.
        let wait = matches!(message, AppEventCustom::Flow(AppFlow::Wait(_)));
        if wait && self.state.waiting {
            return None;
        }
        self.state.waiting = wait;
        let event_loop = EventLoop::new(active, &self.proxy);
        let handler = &mut self.event_handler;
        let mut param = Some(AppEventLoopPlatform::new(message, event_loop));
        // Hot reload: `subsecond::call` runs the newest patched version of the handler code.
        #[cfg(feature = "hot_reload")]
        let result = subsecond::call(|| handler.handle_event(param.take().expect("the hot reloaded event handler is called once")));
        #[cfg(not(feature = "hot_reload"))]
        let result = handler.handle_event(param.take().unwrap());
        match result {
            Ok(unconsumed) => unconsumed.map(|m| m.event),
            Err(err) => {
                error!("event handler failed: {err:?}, exiting the event loop");
                active.exit();
                None
            }
        }
    }
}
impl<H, CustomEvent> AppRunner<H, CustomEvent>
where
    H: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    /// Updates the app if [`EventLoopParam::update_rate`] says so. `drawing`: right before a frame.
    fn update_if_due(&mut self, active: &WinitEventLoopActive, drawing: bool) {
        let time = Time::since_launch();
        // `dt`: since the last update.
        let dt = time.elapsed_since(self.state.time);
        let elapsed = dt + self.state.late;
        if !self.param.update_rate.is_due(elapsed, drawing) {
            return;
        }
        self.state.late = self.param.update_rate.lateness(elapsed);
        self.state.time = time;
        self.dispatch(active, AppEventCustom::Flow(AppFlow::Update(dt)));
    }

    /// A gesture of a touchpad.
    fn touchpad_gesture(&mut self, active: &WinitEventLoopActive, phase: TouchPhase, kind: GestureKind) {
        self.event(active, AppEventAction::Gesture(GestureEvent { phase, pos: self.cursor, fingers: 0, kind }));
    }

    /// Sends the gamepad events received since the last poll, before the update.
    #[cfg(feature = "gamepad")]
    fn poll_gamepads(&mut self, active: &WinitEventLoopActive) {
        let Some(gamepads) = &mut self.gamepads else {
            return;
        };
        self.gamepad_events.clear();
        gamepads.poll_in(&mut self.gamepad_events);
        // By index: each event is copied out, so `self` isn't borrowed while `self.event` runs.
        for i in 0..self.gamepad_events.len() {
            let event = self.gamepad_events[i];
            self.event(active, AppEventAction::Gamepad(event));
        }
        self.gamepad_events.clear();
    }
}

/// A file of the disk, dragged over a window or dropped on it.
fn dropped_file(path: PathBuf) -> DroppedFile {
    use hexga_io::traits::PathMimeType;
    let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    DroppedFile { mime: path.mime_type().to_owned(), name, path }
}

impl<H, CustomEvent> ::winit::application::ApplicationHandler<AppEventCustom<CustomEvent>> for AppRunner<H, CustomEvent>
where
    H: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    fn new_events(&mut self, active: &WinitEventLoopActive, cause: winit::event::StartCause) {
        if cause == winit::event::StartCause::Init {
            CurrentCursor.set_bundled(self.param.custom_cursor);
            CurrentCursor.set_software(self.param.software_cursor);
        }
    }

    fn resumed(&mut self, active: &WinitEventLoopActive) {
        self.dispatch(active, AppEventCustom::Flow(AppFlow::Resume(zero())));
    }

    fn suspended(&mut self, active: &WinitEventLoopActive) {
        self.dispatch(active, AppEventCustom::Flow(AppFlow::Pause(zero())));
    }

    fn exiting(&mut self, active: &WinitEventLoopActive) {
        self.dispatch(active, AppEventCustom::Flow(AppFlow::Exit(zero())));
    }

    fn about_to_wait(&mut self, active: &WinitEventLoopActive) {
        #[cfg(feature = "gamepad")]
        self.poll_gamepads(active);

        self.update_if_due(active, false);
        let time = Time::since_launch();

        // After the update, so that a cursor set by the app is shown right away. Its animation: since the last wait.
        let cursor_dt = time.elapsed_since(self.state.waited);
        self.state.waited = time;
        let animated_cursor = CurrentCursor.update(active, cursor_dt);
        self.dispatch(active, AppEventCustom::Flow(AppFlow::Wait(cursor_dt)));
        let control_flow = match self.param.control_flow {
            // Sleeps until the next update instead of spinning: nothing would be sent to the app in between, and it takes
            // the time of the frames (on the web, each turn is a task of the browser).
            AppControlFlow::Poll => self.param.update_rate.control_flow(Time::since_launch().elapsed_since(self.state.time) + self.state.late),
            AppControlFlow::Wait => winit::event_loop::ControlFlow::Wait,
        };
        let control_flow = match control_flow {
            // An animated cursor changes without any event.
            winit::event_loop::ControlFlow::Wait if animated_cursor => winit::event_loop::ControlFlow::wait_duration(std::time::Duration::from_millis(16)),
            control_flow => control_flow,
        };
        active.set_control_flow(control_flow);
    }

    fn user_event(&mut self, active: &WinitEventLoopActive, event: AppEventCustom<CustomEvent>) {
        self.event(active, event);
    }

    fn device_event(&mut self, event_loop: &winit::event_loop::ActiveEventLoop, device_id: WinitEvent::DeviceId, event: WinitEvent::DeviceEvent) {}

    fn window_event(&mut self, active: &WinitEventLoopActive, window_id: winit::window::WindowId, event: WinitWindowEvent) {
        super::app::with_source_window(window_id, || {
            match event {
                WinitWindowEvent::Moved(pos) => {
                    self.event(active, AppEventAction::Window(WindowEvent::Move(pos.convert())));
                }
                WinitWindowEvent::Resized(size) => {
                    self.event(active, AppEventAction::Window(WindowEvent::Resize(size.convert())));
                }
                WinitWindowEvent::CloseRequested => {
                    self.event(active, AppEventAction::Window(WindowEvent::Close));
                }
                WinitWindowEvent::Destroyed => {
                    self.event(active, AppEventAction::Window(WindowEvent::Destroy));
                }
                WinitWindowEvent::KeyboardInput {
                    device_id: _,
                    event,
                    is_synthetic: _,
                } => {
                    self.event(active, AppEventAction::Key(event.into()));
                }
                /*
                // TODO: interesting event to handle:
                winit::event::WindowEvent::DroppedFile(path_buf) => todo!(),
                winit::event::WindowEvent::HoveredFile(path_buf) => todo!(),
                winit::event::WindowEvent::HoveredFileCancelled => todo!(),
                winit::event::WindowEvent::Focused(_) => todo!(),
                winit::event::WindowEvent::ScaleFactorChanged { scale_factor, inner_size_writer } => todo!(),
                winit::event::WindowEvent::ThemeChanged(theme) => todo!(),
                winit::event::WindowEvent::Occluded(_) => todo!()
                */
                WinitWindowEvent::RedrawRequested => {
                    self.update_if_due(active, true);
                    self.dispatch(active, AppEventCustom::Flow(AppFlow::Draw(zero())));
                }
                WinitWindowEvent::ActivationTokenDone { serial, token } => {}
                WinitWindowEvent::Resized(physical_size) => {}
                WinitWindowEvent::Moved(physical_position) => {}
                WinitWindowEvent::CloseRequested => {}
                WinitWindowEvent::Destroyed => {}
                // Desktop only: on the web, see `crate::window::web_drop`.
                WinitWindowEvent::DroppedFile(path_buf) => {
                    self.event(active, AppEventAction::File(FileEvent::Drop(dropped_file(path_buf))));
                }
                WinitWindowEvent::HoveredFile(path_buf) => {
                    self.event(active, AppEventAction::File(FileEvent::Hover(dropped_file(path_buf))));
                }
                WinitWindowEvent::HoveredFileCancelled => {
                    self.event(active, AppEventAction::File(FileEvent::HoveredCancel));
                }
                // To the invisible text input of the keyboard on the screen: the app still has the keys.
                #[cfg(target_arch = "wasm32")]
                WinitWindowEvent::Focused(false) if crate::window::web_keyboard::is_open() => {}
                WinitWindowEvent::Focused(focus) => {
                    if focus {
                        CurrentCursor.refresh();
                    }
                    self.event(active, AppEventAction::Window(WindowEvent::Focus(focus)));
                    if !focus {
                        for gesture in self.gestures.cancel() {
                            self.event(active, AppEventAction::Gesture(gesture));
                        }
                    }
                }
                //WinitWindowEvent::ModifiersChanged(modifiers) => { self.event(active, AppEvent::KeyModifiers(modifiers.into())); },
                WinitWindowEvent::Ime(ime) => {}
                WinitWindowEvent::CursorMoved { device_id, position } => {
                    self.cursor = position.convert();
                    self.event(active, AppEventAction::Mouse(MouseEvent::Move(self.cursor)));
                }
                WinitWindowEvent::CursorEntered { device_id } => {
                    self.event(active, AppEventAction::Mouse(MouseEvent::Focus(true)));
                }
                WinitWindowEvent::CursorLeft { device_id } => {
                    self.event(active, AppEventAction::Mouse(MouseEvent::Focus(false)));
                }
                WinitWindowEvent::MouseWheel { device_id, delta, phase } => {
                    self.event(
                        active,
                        AppEventAction::Mouse(MouseEvent::Wheel(MouseWheel {
                            delta: delta.convert(),
                            phase: phase.convert(),
                        })),
                    );
                }
                WinitWindowEvent::MouseInput { device_id, state, button } => {
                    self.event(
                        active,
                        AppEventAction::Mouse(MouseEvent::Click(MouseClick {
                            button: button.convert(),
                            state: state.convert(),
                            repeat: ButtonRepeat::NotRepeated,
                        })),
                    );
                }
                // macOS and iOS specific
                WinitWindowEvent::PinchGesture { device_id, delta, phase } => {
                    if delta.is_finite() {
                        self.touchpad_gesture(active, phase.convert(), GestureKind::Zoom(Vec2::splat(Max::max(1. + delta as float, 0.01))));
                    }
                }
                WinitWindowEvent::PanGesture { device_id, delta, phase } => {}
                WinitWindowEvent::DoubleTapGesture { device_id } => {}
                WinitWindowEvent::RotationGesture { device_id, delta, phase } => {
                    if delta.is_finite() {
                        self.touchpad_gesture(active, phase.convert(), GestureKind::Rotate(Angle::from_degree(delta as float)));
                    }
                }
                WinitWindowEvent::Occluded(_) => {}

                WinitWindowEvent::TouchpadPressure { device_id, pressure, stage } => {}
                WinitWindowEvent::AxisMotion { device_id, axis, value } => {}
                WinitWindowEvent::Touch(touch) => {
                    let touch: TouchEvent = touch.convert();
                    self.event(active, AppEventAction::Touch(touch));
                    self.gestures.param.scale = super::app::scale_factor();
                    for gesture in self.gestures.read(&touch) {
                        self.event(active, AppEventAction::Gesture(gesture));
                    }
                }
                WinitWindowEvent::ScaleFactorChanged {
                    scale_factor,
                    inner_size_writer,
                } => super::app::set_scale_factor(scale_factor as float),
                WinitWindowEvent::ThemeChanged(theme) => {
                    self.event(active, AppEventAction::Theme(theme.convert()));
                }
                WinitWindowEvent::RedrawRequested => {
                    self.update_if_due(active, true);
                    self.event(active, AppFlow::Draw(zero()));
                }
                _ => (),
            }
        });
    }
}

#[cfg(test)]
mod update_rate_tests {
    use super::*;

    #[test]
    fn is_due() {
        let ms = |ms: float| Duration::from_secs(ms / 1000.);
        // 60 per second by default: every 1/60 s, with or without frames.
        let fixed = UpdateRate::default();
        assert!(!fixed.is_due(ms(10.), true));
        assert!(fixed.is_due(ms(17.), false));
        // Before each frame only.
        let frame = UpdateRate::every_frame();
        assert!(frame.is_due(zero(), true));
        assert!(!frame.is_due(ms(1000.), false));
        // Before each frame, at least 5 ms apart, at most 100 ms.
        let range = UpdateRate::range(Some(ms(5.)), Some(ms(100.)));
        assert!(!range.is_due(ms(2.), true));
        assert!(range.is_due(ms(6.), true));
        assert!(!range.is_due(ms(50.), false));
        assert!(range.is_due(ms(100.), false));
        // As often as possible.
        assert!(UpdateRate::unlimited().is_due(zero(), false));

        // A late update doesn't delay the next ones, unless a whole one was missed.
        let fixed = UpdateRate::fixed(ms(10.));
        assert!((fixed.lateness(ms(13.)) - ms(3.)).secs().abs() < 1e-5);
        assert_eq!(fixed.lateness(ms(25.)), zero());
        assert_eq!(range.lateness(ms(110.)), zero());
    }
}
