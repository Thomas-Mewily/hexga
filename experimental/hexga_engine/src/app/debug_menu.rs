//! The debug menu of the engine: see [`DebugMenu`].
use super::*;
use crate::ui::tools::{before_path_buttons, button_row, open_folder, path_buttons, path_row};
use hexga::allocation::{AllocationStats, Memory};
use hexga::asset::{AssetInfo, Assets};
use hexga::io::{FileSystemFreePath, FileSystemRead, FileSystemWrite, Fs, Path, PathBuf, PathConfig, PathDiagnostics};
use hexga_graphics::gpu::{Gpu, GpuMemory};
use hexga::log::{Log, LogLevel};
use hexga_graphics::texture::{TexturePacker, TexturePackerExt, TexturePage};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Mutex;

/// The debug menu of the engine, over the app: opened and closed with the shortcut of [`AppShortcut::debug_menu`] (`F7` by
/// default, remapped in the menu), or with a small button in a corner of the window. Configured by the [`DebugMenuParam`] of
/// the [`AppParam`].
///
/// Each [`DebugPanel`] shows a part of the diagnostics: the frames per second, the time of the last frames, the memory, what
/// is drawn, the pages of the texture packer, the loaded assets, the log, the shortcuts (to remap them), the wireframe and the
/// screenshots. A pinned panel is still shown once the menu is closed, ex: the frames per second over the game. The pinned ones are
/// in a window with splits ([`UiDock`]): drag the title of one out of it to put it in another window, or on another one to merge them.
/// A detached one is in its own window, ex: the log on another screen.
///
/// ```ignore
/// // The frames per second, always shown.
/// DebugMenu.set_pinned(DebugPanel::Frame, true);
/// // The edges of the triangles drawn by the app.
/// DebugMenu.set_wireframe(Some(Wireframe::default()));
/// // In `diagnostics/<launch>/screenshots`, at the next frame.
/// DebugMenu.take_screenshot();
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DebugMenu;

/// The state of the [`DebugMenu`]. Only used by the thread of the event loop: the mutex makes it a static.
static DEBUG_MENU: Mutex<DebugMenuState> = Mutex::new(DebugMenuState::NEW);

/// The debug tools use a compact, stable style independent of the app being edited.
const COMPACT: float = 0.75;

/// The assets shown are read again after this long: reading them asks the file system for the size of each file.
const ASSETS_REFRESH: Duration = Duration::from_secs(0.5);

/// The most messages shown in the log: the older ones are forgotten.
const LOG_LINES: usize = 500;

/// The messages logged since the log was last shown, by any thread.
static LOGGED: Mutex<LogLines> = Mutex::new(LogLines(VecDeque::new()));

/// The colors of the timeline, for each part of a frame.
const TIMELINE_COLORS: [(&str, Color); 4] = [
    ("draw", Color::rgba(0.30, 0.62, 1.00, 1.)),
    ("update", Color::rgba(0.36, 0.84, 0.45, 1.)),
    ("event", Color::rgba(1.00, 0.66, 0.25, 1.)),
    ("engine", Color::rgba(0.74, 0.46, 0.96, 1.)),
];
/// The color of the timeline behind a frame, until the next one.
const TIMELINE_WAIT: Color = Color::rgba(0.05, 0.055, 0.07, 1.);

impl DebugMenu {
    /// Its parameters now: changed by the player in the menu, or by [`Self::set_param`].
    pub fn param(self) -> DebugMenuParam {
        Self::with(|state| state.param)
    }
    pub fn set_param(self, param: DebugMenuParam) -> Self {
        Self::with(|state| state.param = param);
        self
    }

    /// If it is open. Never when it is not [`DebugMenuParam::enabled`].
    pub fn is_open(self) -> bool {
        Self::with(|state| state.param.enabled && state.param.open)
    }
    pub fn set_open(self, open: bool) -> Self {
        Self::with(|state| state.param.open = open);
        self
    }
    /// Opens it when it is closed, and closes it when it is open, like its shortcut.
    pub fn toggle(self) -> Self {
        Self::with(|state| state.param.open = !state.param.open);
        self
    }

    /// If the panel is still shown once the menu is closed.
    pub fn is_pinned(self, panel: DebugPanel) -> bool {
        Self::with(|state| state.param.pinned.contains(panel))
    }
    pub fn set_pinned(self, panel: DebugPanel, pinned: bool) -> Self {
        Self::with(|state| {
            state.param.pinned.set(panel, pinned);
        });
        self
    }

    /// If the panel is in its own window.
    pub fn is_detached(self, panel: DebugPanel) -> bool {
        Self::with(|state| state.param.detached.contains(panel))
    }
    /// Puts the panel in its own window, or back in the menu.
    pub fn set_detached(self, panel: DebugPanel, detached: bool) -> Self {
        Self::with(|state| {
            state.param.detached.set(panel, detached);
        });
        self
    }

    /// The edges of the triangles drawn by the app, over them. `None`: no wireframe.
    pub fn wireframe(self) -> Option<Wireframe> {
        Self::with(|state| state.param.wireframe)
    }
    pub fn set_wireframe(self, wireframe: Option<Wireframe>) -> Self {
        Self::with(|state| state.param.wireframe = wireframe);
        self
    }

    /// Takes a screenshot of the next frame, without the debug menu, in [`PathDiagnostics::screenshot_dir`]. Like the shortcut of
    /// [`AppShortcut::screenshot`] (`F12` by default).
    pub fn take_screenshot(self) -> Self {
        Self::with(|state| state.screenshot = ScreenshotState::Asked);
        self
    }

    fn with<R>(f: impl FnOnce(&mut DebugMenuState) -> R) -> R {
        let mut state = DEBUG_MENU.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        f(&mut state)
    }

    /// When the app starts: its parameters, and the shortcuts of the app. Gives the shortcuts to use: the ones remapped by the
    /// player before (in [`PathConfig::shortcut_path`]), else the ones of the app.
    pub(crate) fn init(param: DebugMenuParam, app_shortcut: AppShortcut) -> AppShortcut {
        Self::with(|state| {
            state.param = param;
            state.app_shortcut = Some(app_shortcut);
        });
        load_shortcut().unwrap_or(app_shortcut)
    }

    /// A message is logged: kept for [`DebugPanel::Log`]. From any thread, even while the menu is drawn.
    pub(crate) fn log(level: LogLevel, target: &str, message: &str) {
        let line = LogLine { level, target: target.to_owned(), message: message.to_owned(), time: Time::since_launch(), count: 1 };
        LOGGED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).push(line);
    }

    /// Before the app, the ui and `Input` get the event. `true` if the menu takes it: a key remapped.
    pub(crate) fn event(event: &AppEventAction) -> bool {
        let mut shortcut = AppShortcut::current();
        let before = shortcut;
        let taken = Self::with(|state| state.event(event, &mut shortcut));
        if shortcut != before {
            AppShortcut::set_current(shortcut);
            save_shortcut(Some(&shortcut));
        }
        taken
    }

    /// When a frame begins: `true` if it must be captured for a screenshot (the surface is made readable for it).
    pub(crate) fn capture_frame() -> bool {
        Self::with(|state| {
            if state.screenshot != ScreenshotState::Asked {
                return false;
            }
            let readable = WINDOW.try_get_mut().ok().is_some_and(|mut window| match window.replace_surface(None) {
                Some(mut surface) => {
                    let readable = surface.set_readable(true);
                    window.replace_surface(Some(surface));
                    readable
                }
                None => false,
            });
            if readable {
                state.screenshot = ScreenshotState::Capturing;
            } else {
                state.screenshot = ScreenshotState::Idle;
                warn!("can't take a screenshot: the surface can't be read back");
                state.toast = Some("Can't take a screenshot: the window can't be read back".to_owned());
            }
            readable
        })
    }

    /// After the app drew its frame, before the popups of the ui: the wireframe, then the menu and its pinned panels (not on a
    /// screenshot). `button`: its button can be shown.
    pub(crate) fn draw(button: bool) {
        let mut state = Self::with(|state| std::mem::replace(state, DebugMenuState::NEW));
        if let Some(wireframe) = state.param.wireframe
            && let Ok(mut graphics) = GRAPHICS.try_get_mut()
        {
            graphics.draw_wireframe_since(0, wireframe);
        }
        if state.screenshot != ScreenshotState::Capturing {
            state.show(button);
        }
        Self::with(|current| {
            // Asked during the frame, by the app.
            let asked = current.screenshot;
            *current = state;
            if asked == ScreenshotState::Asked {
                current.screenshot = asked;
            }
        });
    }

    /// Once the frame is presented: saves the screenshot of `frame`, captured if [`Self::capture_frame`] asked for it.
    pub(crate) fn end_frame(frame: Option<EncodeResult<Image>>) {
        let capturing = Self::with(|state| {
            state.swallow_actions = false;
            let capturing = state.screenshot == ScreenshotState::Capturing;
            if capturing {
                state.screenshot = ScreenshotState::Idle;
            }
            capturing
        });
        if !capturing {
            return;
        }
        let frame = frame.unwrap_or_else(|| Err(EncodeError::custom("the frame was not presented")));
        let saved = frame.and_then(|frame| {
            let path = Fs.free_path_now_at(Path::screenshot_dir(), "png").map_err(|error| EncodeError::custom(format!("{error:?}")))?;
            frame.save_to_fs(&path).map_err(|error| EncodeError::custom(format!("{error:?}")))?;
            Ok(path)
        });
        let toast = match saved {
            Ok(path) => {
                info!("screenshot saved to {}", path.display());
                let toast = format!("Screenshot saved to {}", path.display());
                Self::with(|state| state.last_screenshot = Some(path));
                toast
            }
            Err(error) => {
                error!("can't take the screenshot: {error:?}");
                format!("Can't take the screenshot: {error:?}")
            }
        };
        Self::with(|state| state.toast = Some(toast));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ScreenshotState {
    #[default]
    Idle,
    /// Taken at the next frame.
    Asked,
    /// The frame drawn now is captured.
    Capturing,
}

/// A message logged.
#[derive(Clone, Debug, PartialEq)]
struct LogLine {
    level: LogLevel,
    target: String,
    message: String,
    /// The last time it was logged.
    time: Time,
    /// How many times it was logged in a row.
    count: usize,
}

/// The last messages logged, the oldest first: [`LOG_LINES`] at most.
#[derive(Debug, Default, PartialEq)]
struct LogLines(VecDeque<LogLine>);
impl LogLines {
    /// The same message again is only counted: a warning at each frame doesn't hide the other ones.
    fn push(&mut self, line: LogLine) {
        match self.0.back_mut() {
            Some(last) if (last.level, &last.target, &last.message) == (line.level, &line.target, &line.message) => {
                last.count += line.count;
                last.time = line.time;
            }
            _ => {
                if self.0.len() >= LOG_LINES {
                    self.0.pop_front();
                }
                self.0.push_back(line);
            }
        }
    }
}

struct DebugMenuState {
    param: DebugMenuParam,
    /// The shortcuts of the app, before the ones of the player: what the reset gives back.
    app_shortcut: Option<AppShortcut>,
    screenshot: ScreenshotState,
    /// The action being remapped, its index in [`AppShortcut::actions_mut`]: the next key is its shortcut.
    remapping: Option<usize>,
    /// A key was just remapped: the actions of its old shortcut, sent by the event loop after it, are not done.
    swallow_actions: bool,
    /// The loaded assets and the short names of their types, read again after [`ASSETS_REFRESH`].
    assets: Vec<(AssetInfo, String)>,
    assets_read: Option<Time>,
    /// The column of the assets they are sorted by, and if it is from the smallest.
    asset_sort: Option<(usize, bool)>,
    /// The type and the file of the asset selected.
    asset_selected: Option<(&'static str, Option<PathBuf>)>,
    /// The index of the page of the texture packer shown.
    texture_page: usize,
    /// The windows of the pinned panels, split and merged by the player: there is no docked part. See [`Self::arrange_pinned`].
    pinned: UiDock<DebugPanel>,
    /// The page of the texture packer over the whole window, and the native window it was opened in, if it is one.
    lightbox: UiLightbox,
    lightbox_window: Option<UiID>,
    /// Also export (and copy) the outline of each texture of a page.
    texture_outlines: bool,
    /// The page of the texture packer was under the cursor at the last frame: the shortcut copies it.
    texture_hot: bool,
    copy_texture: bool,
    logs: LogLines,
    /// The most verbose level shown in the log, and the text the messages shown have.
    log_level: LogLevel,
    log_filter: String,
    /// The log stays scrolled to its last message.
    log_follow: bool,
    /// Where the texture packer, the profiler and the screenshot were last exported.
    texture_export: Option<PathBuf>,
    profiler_export: Option<PathBuf>,
    last_screenshot: Option<PathBuf>,
    /// Shown in a toast at the next frame.
    toast: Option<String>,
}

impl DebugMenuState {
    const NEW: Self = Self {
        param: DebugMenuParam::NONE,
        app_shortcut: None,
        screenshot: ScreenshotState::Idle,
        remapping: None,
        swallow_actions: false,
        assets: Vec::new(),
        assets_read: None,
        asset_sort: None,
        asset_selected: None,
        texture_page: 0,
        pinned: UiDock { root: UiDockNode::Tabs { tabs: Vec::new(), active: 0 }, windows: Vec::new(), mode: UiWindowMode::Ui },
        lightbox: UiLightbox::new(),
        lightbox_window: None,
        texture_outlines: false,
        texture_hot: false,
        copy_texture: false,
        logs: LogLines(VecDeque::new()),
        log_level: LogLevel::Trace,
        log_filter: String::new(),
        log_follow: true,
        texture_export: None,
        profiler_export: None,
        last_screenshot: None,
        toast: None,
    };

    /// `true` if the menu takes the event. A key remapped changes `shortcut`.
    fn event(&mut self, event: &AppEventAction, shortcut: &mut AppShortcut) -> bool {
        if let Some(index) = self.remapping
            && let AppEventAction::Key(key) = event
        {
            if key.is_down() && key.is_not_repeated() && !is_modifier(key.code) {
                self.remapping = None;
                self.swallow_actions = true;
                let remapped = match key.code {
                    KeyCode::Escape => return true,
                    KeyCode::Delete | KeyCode::Backspace => None,
                    code => Some(KeyShortcut { code, modifiers: composite_modifiers(key.modifiers) }),
                };
                if let Some((_, action)) = shortcut.actions_mut().into_iter().nth(index) {
                    *action = remapped;
                }
            }
            // The releases too: the key is only for the remap.
            return true;
        }
        match event {
            AppEventAction::Action(ActionEvent::DebugMenu | ActionEvent::DebugMenuStyle | ActionEvent::Screenshot) | AppEventAction::Window(WindowEvent::ToggleFullScreen) | AppEventAction::Profiler(_)
                if self.swallow_actions =>
            {
                true
            }
            AppEventAction::Action(ActionEvent::DebugMenu) => {
                if self.param.enabled {
                    self.param.open = !self.param.open;
                }
                false
            }
            AppEventAction::Action(ActionEvent::DebugMenuStyle) => {
                if self.param.enabled {
                    // Closed: opened with the default style, to be sure to read it.
                    self.param.app_style = self.param.open && !self.param.app_style;
                    self.param.open = true;
                }
                false
            }
            AppEventAction::Action(ActionEvent::Screenshot) => {
                self.screenshot = ScreenshotState::Asked;
                false
            }
            AppEventAction::Clipboard(ClipboardEvent::Copy) if self.texture_hot => {
                self.copy_texture = true;
                true
            }
            _ => false,
        }
    }

    /// Draws what is shown, over the whole window, in pixels.
    fn show(&mut self, button: bool) {
        let menu = self.param.enabled && self.param.open;
        let button = button && self.param.enabled && self.param.button && !menu;
        self.texture_hot = false;
        if !menu && !button && self.param.pinned.is_empty() && self.param.detached.is_empty() && self.toast.is_none() {
            self.lightbox.open = false;
            return;
        }
        let window = CurrentWindow.size();
        if window.x <= 0 || window.y <= 0 {
            return;
        }

        // The whole window like at the beginning of the frame, whatever the app left: the menu is drawn in pixels.
        let (param, color, mix, render_state) = (Draw.draw_param(), Draw.color(), Draw.color_mix(), Draw.render_state());
        let viewport = Viewport { rect: window.to_float().to_rect().into(), ..Viewport::default() };
        Draw.set_draw_param(DrawParam { viewport, scissor: window.to_rect(), ..DrawParam::default() });
        Draw.set_render_state(RenderState { depth_test: DepthTest::Disabled, cull_mode: CullMode::None, ..Draw.render_state() });
        Draw.set_color(Color::WHITE).set_color_mix(ColorMix::IDENTITY);
        let focus = Draw.focus(Rect2::new(Vec2::ZERO, window.to_float()));
        // The containers of the app are in its world: the menu has its own.
        let containers = Draw.with_ui(|ui| std::mem::take(&mut ui.layout.containers));
        if let Some(toast) = self.toast.take() {
            Draw.ui_toast(toast);
        }
        // Like the app, to see its design everywhere. Or the default one: a broken design must not hide what fixes it.
        let (style, theme) = if self.param.app_style { app_design() } else { Default::default() };
        let mut painter = Draw;
        let painter = (!self.param.app_style).then(|| painter.ui_scope_dynamic_theme(None));
        let mut draw = Draw;
        let mut scope = draw.ui_scope_style_theme(style.scaled(COMPACT), theme);
        let ui = &mut *scope;

        if menu {
            self.menu(ui);
        } else {
            if self.param.pinned.iter().any(|panel| !self.param.detached.contains(panel)) {
                self.pinned(ui);
            }
            if button {
                // As high as a button, its width doesn't depend on its text.
                let height = UiButton::new(UiText::new("Debug")).ui_size(ui).y;
                let size = vec2(ui.ui_world(&m(0.05)), ui.ui_world(&height));
                let margin = ui.ui_world(&m(0.006));
                ui.ui_id("hexga_debug_menu_button").ui_place_next(Rect2::new(vec2(window.x as float - size.x - margin, margin), size));
                let output = ui.ui_button("Debug");
                ui.ui_tooltip(output.id, ui_format!("The debug menu ({})", shortcut_text(AppShortcut::current().debug_menu)));
                if output.is_clicked() {
                    self.param.open = true;
                }
            }
        }
        self.detached(ui);
        if self.lightbox_window.is_none() {
            self.show_lightbox(ui);
        }
        self.copy_texture = false;

        drop(scope);
        drop(painter);
        Draw.with_ui(|ui| ui.layout.containers = containers);
        drop(focus);
        Draw.set_draw_param(param).set_color(color).set_color_mix(mix).set_render_state(render_state);
    }

    /// The window of the menu, on the right: every panel, open or not.
    fn menu(&mut self, ui: &mut Draw) {
        let window = UiWindow::new(UiText::title("Debug / tools")).with_align(UiAlign::TOP_RIGHT).with_size(UiVec::new(UiFloat::window_min(0.65), UiFloat::window_min(0.94))).with_minimizable(true).with_maximizable(true).with_switchable(true);
        let mut open = true;
        if let Some(mut window) = ui.ui_id("hexga_debug_menu").ui_window(&window, &mut open) {
            let shortcut = AppShortcut::current().debug_menu;
            match style_shortcut(shortcut) {
                Some(style) => window.ui_add(UiText::caption(ui_format!("{}: open or close it, {}: style of the app or default one", shortcut_text(shortcut), shortcut_text(Some(style))))),
                None => window.ui_add(UiText::caption(ui_format!("{}: open or close it", shortcut_text(shortcut)))),
            };
            {
                let mut row = button_row(&mut window);
                row.ui_checkbox(&mut self.param.app_style, "Style of the app");
                row.ui_checkbox(&mut self.param.button, "Button when closed");
            }
            {
                let looks: [_; UiSectionsLook::ALL.len()] = std::array::from_fn(|i| (UiSectionsLook::ALL[i], UiSectionsLook::ALL[i].name()));
                let mut row = window.ui_property("Sections");
                UiChoice::new(&looks).with_look(UiChoiceLook::Combo).show(&mut *row, &mut self.param.look);
            }
            window.ui_separator();
            let panels = DebugPanel::ALL.map(|panel| (panel, panel.name()));
            // The categories, before their first panel.
            let mut groups = panels.map(|_| (0, ""));
            let mut count = 0;
            for (index, (panel, _)) in panels.iter().enumerate() {
                if count == 0 || groups[count - 1].1 != panel.category() {
                    groups[count] = (index, panel.category());
                    count += 1;
                }
            }
            let sections = UiSections::new(&panels).with_groups(&groups[..count]).with_look(self.param.look).with_actions(2).with_scroll(true);
            let mut open = self.param.panels;
            #[cfg(feature = "serde")]
            let mut window = window.ui_named("debug_menu_sections");
            sections.show_with(&mut *window, &mut open, |ui, panel, part| match part {
                UiSectionPart::Content if self.param.detached.contains(*panel) => {
                    ui.ui_add(UiText::caption("In its own window"));
                    if ui.ui_button("Put it back here").is_clicked() {
                        self.param.detached.set(*panel, false);
                    }
                }
                UiSectionPart::Content => self.panel(ui, *panel, false),
                UiSectionPart::Actions => {
                    let pinned = self.param.pinned.contains(*panel);
                    let side = UiVec::new(ui.ui_style().list.item, UiFloat::ZERO);
                    let detached = self.param.detached.contains(*panel);
                    ui.ui_set_margin_coef(0.).ui_set_next_size(side);
                    let detach = ui.ui_id("detach").ui_add(UiCheckbox::new(detached).with_label(UiIcon::DETACH.with_on(detached)).with_look(UiToggleLook::Icon));
                    ui.ui_tooltip(detach.id, if detached { "Put it back in the menu" } else { "Detach it: in its own window" });
                    self.param.detached.set(*panel, detach.value.checked);
                    ui.ui_set_margin_coef(0.).ui_set_next_size(UiVec::ZERO);
                    let pin = ui.ui_add(UiCheckbox::new(pinned).with_label(UiIcon::PIN.with_on(pinned)).with_look(UiToggleLook::Icon));
                    ui.ui_tooltip(pin.id, if pinned { "Unpin it" } else { "Pin it: shown when the menu is closed" });
                    self.param.pinned.set(*panel, pin.value.checked);
                }
            });
            self.param.panels = open;
        }
        if !open {
            self.param.open = false;
        }
    }

    /// The detached panels, each in its own window. A closed one goes back in the menu.
    fn detached(&mut self, ui: &mut Draw) {
        for panel in self.param.detached.iter() {
            let window = UiWindow::new(UiText::title(panel.name())).with_mode(UiWindowMode::Native).with_switchable(true).with_minimizable(true).with_maximizable(true).with_size(UiVec::splat(m(0.5)));
            let mut open = true;
            if let Some(mut window) = ui.ui_id(("hexga_debug_detached", panel.name())).ui_window(&window, &mut open) {
                self.whole_panel(&mut window, panel);
            }
            if !open {
                self.param.detached.set(panel, false);
            }
        }
    }

    /// The pinned panels while the menu is closed, in windows. A closed one isn't pinned anymore.
    fn pinned(&mut self, ui: &mut Draw) {
        self.arrange_pinned(ui);
        let mut dock = std::mem::take(&mut self.pinned);
        for closed in dock.show_windows(ui.ui_id("hexga_debug_pinned"), |ui, panel| self.whole_panel(ui, *panel)) {
            self.param.pinned.set(closed, false);
        }
        self.pinned = dock;
    }

    /// Puts the panels pinned since the last time in the first window of the pinned ones, under the others: in a new one on the left
    /// if there is none. Removes the ones that aren't pinned anymore.
    fn arrange_pinned(&mut self, ui: &mut Draw) {
        let mut under: Option<(UiDockNode<DebugPanel>, float)> = None;
        for panel in DebugPanel::ALL {
            let shown = self.param.pinned.contains(panel) && !self.param.detached.contains(panel);
            if !shown {
                self.pinned.remove(&panel);
            } else if !self.pinned.contains(&panel) {
                let (node, height) = (UiDockNode::tab(panel), pinned_height(panel));
                under = Some(match under {
                    None => (node, height),
                    Some((above, used)) => (UiDockNode::split_y(used / (used + height), above, node), used + height),
                });
            }
        }
        let Some((node, height)) = under else {
            return;
        };
        if let Some(window) = self.pinned.windows.first_mut() {
            let used: float = DebugPanel::ALL.into_iter().filter(|panel| window.node.contains(panel)).map(pinned_height).sum();
            window.node = UiDockNode::split_y(used / (used + height), std::mem::take(&mut window.node), node);
            return;
        }
        let title = ui.ui_style().window.title;
        let most = ui.ui_root().size * 0.95;
        // The design of the ui has a list beside its fields.
        let width = if node.contains(&DebugPanel::UiDesign) { 0.55 } else { 0.44 };
        let size = vec2(ui.ui_world(&m(width)), ui.ui_world(&m(height)) + ui.ui_world(&title)).min(most);
        // In the top left corner.
        self.pinned.windows.push(UiDockWindow { id: 0, node, size: UiFloat::value_vec(size), home: 0, at: Some(Vec2::ZERO) });
    }

    /// The panel in all the room of its window: scrolled if it is too small.
    fn whole_panel(&mut self, ui: &mut Draw, panel: DebugPanel) {
        if matches!(panel, DebugPanel::Log | DebugPanel::UiDesign) {
            self.panel(ui, panel, true);
        } else {
            let mut content = ui.ui_scroll_area(UiVec::ZERO);
            self.panel(&mut content, panel, true);
        }
        if panel == DebugPanel::Textures && self.lightbox_window.is_some() && self.lightbox_window == crate::ui::native::current() {
            self.show_lightbox(ui);
        }
    }

    /// `alone`: in its own window, it can take all of it.
    fn panel(&mut self, ui: &mut Draw, panel: DebugPanel, alone: bool) {
        match panel {
            DebugPanel::Frame => frame_panel(ui),
            DebugPanel::Timeline => timeline_panel(ui),
            DebugPanel::Memory => memory_panel(ui),
            DebugPanel::Draw => draw_panel(ui),
            DebugPanel::Textures => self.textures_panel(ui),
            DebugPanel::Assets => self.assets_panel(ui),
            DebugPanel::Log => self.log_panel(ui, alone),
            DebugPanel::Shortcuts => self.shortcuts_panel(ui),
            DebugPanel::Render => self.render_panel(ui),
            DebugPanel::UiDesign => {
                #[cfg(feature = "serde")]
                UiDesign.editor(ui);
                #[cfg(not(feature = "serde"))]
                ui.ui_text("Enable the serde feature to edit UI designs.");
            }
        }
    }

    fn textures_panel(&mut self, ui: &mut Draw) {
        let snapshot = TexturePacker.snapshot();
        let pages = &snapshot.pages;
        let gpu: u64 = pages.iter().map(|page| page.gpu_bytes()).sum();
        ui.ui_text(ui_format!("{} page{}, {} on the gpu", pages.len(), if pages.len() == 1 { "" } else { "s" }, Bytes(gpu)));
        if pages.is_empty() {
            return;
        }
        self.texture_page = Ord::min(self.texture_page, pages.len() - 1);
        {
            let mut row = button_row(ui);
            row.ui_set_next_size(UiVec::new(m(0.025), UiFloat::ZERO));
            if row.ui_button("<").is_clicked() {
                self.texture_page = (self.texture_page + pages.len() - 1) % pages.len();
            }
            row.ui_set_next_size(UiVec::new(m(0.025), UiFloat::ZERO));
            if row.ui_button(">").is_clicked() {
                self.texture_page = (self.texture_page + 1) % pages.len();
            }
            row.ui_text(ui_format!("Page {} of {}", self.texture_page + 1, pages.len()));
        }
        let page = &pages[self.texture_page];
        let size = page.size();
        let kind = if page.atlased { "atlas" } else { "own texture" };
        ui.ui_add(UiText::caption(ui_format!("Page {}, {kind}: {} x {}, {:?}", page.id, size.x, size.y, page.format)));
        ui.ui_add(UiText::caption(ui_format!("{} textures, {:.0}% used, {}", page.textures.len(), page.used_coef() * 100., Bytes(page.gpu_bytes()))));
        // As big as it fits, without stretching it. A click shows it over the whole window.
        let style = ui.ui_style();
        let width = (ui.ui_remaining().size.x - ui.ui_world(&style.margin.x) * style.margin_coef * 2.).max(0.0001);
        let most = ui.ui_world(&m(0.3));
        let scale = Min::min(width / Ord::max(size.x, 1) as float, most / Ord::max(size.y, 1) as float);
        let alloc = ui.ui_alloc(UiVec::new(UiFloat::value(size.x as float * scale), UiFloat::value(size.y as float * scale)));
        if alloc.is_visible() {
            let _clip = ui.ui_clip(alloc.clip);
            draw_texture_page(page, alloc.rect, Max::max(scale, 1.));
        }
        let interaction = ui.ui_interact(&alloc, UiSense::CLICK);
        ui.ui_cursor_over(&interaction, UiCursor::Pointer);
        ui.ui_tooltip(interaction.id, ui_format!("Click: over the whole window. {}: copy it", shortcut_text(AppShortcut::current().copy)));
        self.texture_actions(ui, &interaction, page);
        if interaction.is_clicked() {
            self.lightbox.open();
            self.lightbox_window = crate::ui::native::current();
        }
        let outlines = ui.ui_checkbox(&mut self.texture_outlines, "With the outlines");
        ui.ui_tooltip(outlines.id, "Also export an image of each page with an outline around each texture. The copied page has them too");
        let (clicked, message) = export_row(ui, "Export the textures", None, self.texture_export.as_deref().unwrap_or(Path::texture_packer_dir()));
        self.toast = message.or(self.toast.take());
        if clicked {
            let (message, path) = exported(&ProfilerEvent::TexturePacker { page: None, outlines: self.texture_outlines });
            self.toast = Some(message);
            self.texture_export = path.or(self.texture_export.take());
        }
        if let Some(path) = &self.texture_export {
            ui.ui_add(UiText::caption(ui_format!("{}", path.display())));
        }
    }

    /// The page of the texture packer over the whole window, while it is open: moved and zoomed.
    fn show_lightbox(&mut self, ui: &mut Draw) {
        if !self.lightbox.open {
            return;
        }
        let snapshot = TexturePacker.snapshot();
        let Some(page) = snapshot.pages.get(self.texture_page) else {
            self.lightbox.open = false;
            return;
        };
        // As thick on the screen at any zoom.
        let line = 1.5 / self.lightbox.camera.zoom.max(0.0001);
        let mut lightbox = self.lightbox;
        if let Some(interaction) = lightbox.show(ui, page.size().to_float(), |_, rect| draw_texture_page(page, rect, line)) {
            self.texture_actions(ui, &interaction, page);
        }
        self.lightbox = lightbox;
    }

    /// The menu of the image of a page of the texture packer, with the other button: to copy it. With the shortcut too, over it.
    fn texture_actions(&mut self, ui: &mut Draw, interaction: &UiInteraction, page: &TexturePage) {
        self.texture_hot |= interaction.is_hot();
        let shortcut = shortcut_text(AppShortcut::current().copy);
        let chosen = ui.ui_context_menu(interaction, &[UiMenuItem::new("Copy").with_shortcut(&shortcut)]).is_some();
        if !chosen && !std::mem::take(&mut self.copy_texture) {
            return;
        }
        let outlines = if self.texture_outlines { page.textures.clone() } else { Vec::new() };
        let copy = move |image: EncodeResult<Image>| {
            let copied = image.map_err(|error| format!("{error:?}")).and_then(|mut image| {
                diagnostics::draw_texture_outlines(&mut image, &outlines);
                Native.set_clipboard_image(&image).map_err(|error| error.to_string())
            });
            match copied {
                Ok(()) => "Image copied".to_owned(),
                Err(error) => {
                    warn!("can't copy the page of the texture packer: {error}");
                    format!("Can't copy the image: {error}")
                }
            }
        };
        // A browser can't wait for the gpu.
        #[cfg(target_arch = "wasm32")]
        page.read_back_then(move |image| {
            let message = copy(image);
            DebugMenu::with(|state| state.toast = Some(message));
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.toast = Some(copy(page.to_image()));
        }
    }

    fn assets_panel(&mut self, ui: &mut Draw) {
        let now = Time::since_launch();
        if self.assets_read.is_none_or(|read| now - read > ASSETS_REFRESH) {
            self.assets = Assets.infos().into_iter().map(|info| {
                let name = info.short_type_name();
                (info, name)
            }).collect();
            self.assets_read = Some(now);
        }
        let assets = &self.assets;
        let files: u64 = assets.iter().filter_map(|(info, _)| info.file_size).sum();
        ui.ui_text(ui_format!("{} assets, {} of files", assets.len(), Bytes(files)));

        let mut order: Vec<usize> = (0..assets.len()).collect();
        if let Some((column, ascending)) = self.asset_sort {
            order.sort_by(|&a, &b| {
                let ((a, a_name), (b, b_name)) = (&assets[a], &assets[b]);
                let ordering = match column {
                    0 => a_name.cmp(b_name),
                    1 => a.path.cmp(&b.path),
                    2 => a.file_size.cmp(&b.file_size),
                    3 => a.loaded.secs().total_cmp(&b.loaded.secs()),
                    _ => a.handles.cmp(&b.handles),
                };
                if ascending { ordering } else { ordering.reverse() }
            });
        }
        let selected = self.asset_selected.as_ref().and_then(|(type_name, path)| order.iter().position(|&i| assets[i].0.type_name == *type_name && assets[i].0.path == *path));
        // Up to 10 rows, then it scrolls.
        let rows = Ord::min(Ord::max(assets.len(), 1), 10);
        let table = UiCollection::new(&["Type", "File", "Size", "Loaded", "Refs"], assets.len())
            .with_widths(&[1., 1.6, 0.9, 0.9, 0.6])
            .with_selected(selected)
            .with_size(UiVec::new(UiFloat::ZERO, ui.ui_style().list.item * (rows + 1) as float));
        let output = table.show(ui, |ui, row, column| {
            let (info, name) = &assets[order[row]];
            match column {
                0 => ui.ui_text(name.as_str()),
                1 => match info.path.as_ref().and_then(|path| path.file_name()) {
                    Some(file) => ui.ui_text(ui_format!("{}", file.display())),
                    None => ui.ui_text("-"),
                },
                2 => match info.file_size {
                    Some(size) => ui.ui_text(ui_format!("{}", Bytes(size))),
                    None => ui.ui_text("-"),
                },
                3 => ui.ui_text(ui_format!("{:.1} s", info.loaded.secs())),
                _ => ui.ui_text(ui_format!("{}", info.handles)),
            };
        });
        self.asset_sort = output.value.sort;
        if let Some(row) = output.value.clicked.or(output.value.opened) {
            let info = &assets[order[row]].0;
            self.asset_selected = Some((info.type_name, info.path.clone()));
        }
        let path = |row: Option<usize>| row.and_then(|row| assets[order[row]].0.path.clone());
        if let Some(path) = path(output.value.opened) {
            self.toast = native_result(Native.open(&path), "open", &path);
        }

        let selected = path(selected);
        match &selected {
            Some(path) => ui.ui_add(UiText::caption(ui_format!("{}", path.display()))),
            None => ui.ui_add(UiText::caption("Double click: open it")),
        };
        let of_file = |label| UiMenuItem::new(label).with_enabled(selected.is_some());
        let actions = [of_file("Open"), of_file("Show in its folder"), UiMenuItem::new("Reload")];
        match (ui.ui_actions(&actions).map(|action| action.label), &selected) {
            (Some("Open"), Some(path)) => self.toast = native_result(Native.open(path), "open", path),
            (Some("Show in its folder"), Some(path)) => self.toast = native_result(Native.reveal(path), "show", path),
            (Some("Reload"), _) => {
                use hexga::asset::HotReload;
                self.toast = Some(match Assets.try_hot_reload() {
                    Ok(()) => "The assets are reloaded".to_owned(),
                    Err(errors) => format!("{} assets can't be reloaded", errors.len()),
                });
                self.assets_read = None;
            }
            _ => {}
        }
    }

    fn log_panel(&mut self, ui: &mut Draw, alone: bool) {
        const LEVELS: [(LogLevel, &str); 5] =
            [(LogLevel::Error, "Errors"), (LogLevel::Warn, "Warnings"), (LogLevel::Info, "Info"), (LogLevel::Debug, "Debug"), (LogLevel::Trace, "All")];
        let new = std::mem::take(&mut LOGGED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).0);
        let added = !new.is_empty();
        for line in new {
            self.logs.push(line);
        }
        let mut copy = false;
        {
            let mut row = button_row(ui);
            row.ui_set_next_size(UiVec::new(m(0.13), UiFloat::ZERO));
            UiChoice::new(&LEVELS).with_look(UiChoiceLook::Combo).show(&mut *row, &mut self.log_level);
            row.ui_set_next_size(UiVec::new(m(0.07), UiFloat::ZERO));
            copy |= row.ui_button("Copy").is_clicked();
            row.ui_set_next_size(UiVec::new(m(0.07), UiFloat::ZERO));
            if row.ui_button("Clear").is_clicked() {
                self.logs.0.clear();
            }
        }
        ui.ui_id("log_filter");
        UiTextInput::search().with_placeholder("Filter").show(ui, &mut self.log_filter);
        {
            let mut row = button_row(ui);
            row.ui_checkbox(&mut self.log_follow, "Follow");
            if let Some(path) = Log.file_path() {
                let size = before_path_buttons(&mut row);
                row.ui_set_next_size(size);
                if row.ui_button("Open the file").is_clicked() {
                    self.toast = native_result(Native.open(&path), "open", &path);
                }
                self.toast = path_buttons(&mut row, &path).or(self.toast.take());
            }
        }

        let filter = self.log_filter.to_lowercase();
        let has = |text: &str| str::contains(&text.to_lowercase(), filter.as_str());
        let shown: Vec<&LogLine> = self.logs.0.iter().filter(|line| line.level <= self.log_level && (filter.is_empty() || has(&line.message) || has(&line.target))).collect();
        ui.ui_add(UiText::caption(ui_format!("{} of {} messages", shown.len(), self.logs.0.len())));
        if copy {
            let lines: Vec<String> = shown.iter().map(|line| line.to_string()).collect();
            ui.ui_set_clipboard(lines.join("\n"));
        }
        // Each level has its color, readable whatever the style.
        let style = ui.ui_style();
        let colored = |color: Color| {
            let mut style = (*style).clone();
            style.color.text = style.color.readable(color);
            Rc::new(style)
        };
        let [error, warn, info] = [style.color.danger, style.color.warning, style.color.info].map(colored);
        ui.ui_id("log_lines");
        let area = ui.ui_next_id();
        if self.log_follow && added {
            ui.with_ui(|ui| ui.memory.positions.insert(area, vec2(0., float::MAX)));
        }
        let mut lines = ui.ui_scroll_area(UiVec::new(UiFloat::ZERO, if alone { UiFloat::ZERO } else { m(0.3) }));
        for line in shown {
            lines.ui_set_margin_coef(0.3);
            // Its color gives its level, and its target is only in the copied text: more room for the message.
            let (secs, message) = (line.time.secs(), line.message.as_str());
            let text = if line.count > 1 { ui_format!("{secs:.2} {message} (x{})", line.count) } else { ui_format!("{secs:.2} {message}") };
            match line.level {
                LogLevel::Error => lines.ui_scope_style(error.clone_handle()).ui_text(text),
                LogLevel::Warn => lines.ui_scope_style(warn.clone_handle()).ui_text(text),
                LogLevel::Info => lines.ui_scope_style(info.clone_handle()).ui_text(text),
                _ => {
                    lines.ui_add(UiText::caption(text));
                    continue;
                }
            };
        }
    }

    fn shortcuts_panel(&mut self, ui: &mut Draw) {
        ui.ui_add(UiText::caption("Click one, then press its keys"));
        ui.ui_add(UiText::caption("Escape: cancel, Delete: none"));
        let mut current = AppShortcut::current();
        for (index, (name, shortcut)) in current.actions_mut().into_iter().enumerate() {
            // As high as a button: the row of a property is as high as a field, it would cut its text.
            let mut row = button_row(ui.ui_id(name));
            let label = row.ui_size().x * 0.45;
            row.ui_set_next_size(UiVec::new(UiFloat::value(label), UiFloat::ZERO));
            row.ui_text(name);
            row.ui_set_next_size(UiVec::ZERO);
            let clicked = if self.remapping == Some(index) {
                row.ui_button("Press the keys...").is_clicked()
            } else {
                row.ui_button(shortcut_text(*shortcut)).is_clicked()
            };
            if clicked {
                self.remapping = if self.remapping == Some(index) { None } else { Some(index) };
            }
        }
        if ui.ui_button("Reset").is_clicked() {
            self.remapping = None;
            AppShortcut::set_current(self.app_shortcut.unwrap_or_default());
            save_shortcut(None);
        }
        ui.ui_add(UiText::caption("Saved in"));
        self.toast = path_row(ui, Path::shortcut_path()).or(self.toast.take());
    }

    fn render_panel(&mut self, ui: &mut Draw) {
        let mut shown = self.param.wireframe.is_some();
        if ui.ui_checkbox(&mut shown, "Wireframe").value {
            self.param.wireframe = shown.then(Wireframe::default);
        }
        if let Some(wireframe) = &mut self.param.wireframe {
            ui.ui_property("Color").ui_color(&mut wireframe.color);
            ui.ui_property("Thickness").ui_slider(&mut wireframe.thickness, 0.5..=6.);
            ui.ui_property("Faces").ui_slider(&mut wireframe.fill, 0.0..=1.);
            ui.ui_property("Hidden lines").ui_slider(&mut wireframe.hidden, 0.0..=1.);
        }
        let shortcut = AppShortcut::current();
        let (clicked, message) = export_row(ui, "Take a screenshot", shortcut.screenshot, self.last_screenshot.as_deref().unwrap_or(Path::screenshot_dir()));
        self.toast = message.or(self.toast.take());
        if clicked {
            self.screenshot = ScreenshotState::Asked;
        }
        if ui.ui_button("Open the screenshots").is_clicked() {
            self.toast = open_folder(Path::screenshot_dir()).or(self.toast.take());
        }
        let (clicked, message) = export_row(ui, "Export the profiler", shortcut.export_profiler, self.profiler_export.as_deref().unwrap_or(Path::run_dir()));
        self.toast = message.or(self.toast.take());
        if clicked {
            let (messages, paths): (Vec<String>, Vec<Option<PathBuf>>) = ProfilerEvent::ALL.iter().map(exported).unzip();
            self.toast = Some(messages.join("\n"));
            // Each one is in its own directory, in the one of the run.
            if paths.iter().any(Option::is_some) {
                self.profiler_export = Some(Path::run_dir().to_path_buf());
            }
        }
        ui.ui_add(UiText::caption("The diagnostics of this run"));
        self.toast = path_row(ui, Path::run_dir()).or(self.toast.take());
    }
}

/// The style and the theme of the app: the ones of its [`UiDesign`], else of the ui.
fn app_design() -> (UiStyle, UiDrawTheme) {
    #[cfg(feature = "serde")]
    if let Some(theme) = UiDesign.theme() {
        return (theme.style, theme.theme);
    }
    ((*Draw.ui_style()).clone(), (*Draw.ui_theme()).clone())
}

/// The shortcut that changes the style of the menu: the one of the menu, with `Shift`. `None` when it already has it.
fn style_shortcut(menu: Option<KeyShortcut>) -> Option<KeyShortcut> {
    menu.filter(|menu| !menu.modifiers.is_shift()).map(|menu| KeyShortcut { modifiers: menu.modifiers | KeyModifiersFlags::Shift, ..menu })
}

/// The frames per second, the updates per second, and the time of a frame.
fn frame_panel(ui: &mut Draw) {
    let stats = diagnostics::frame_stats();
    let ms = |time: Duration| time.secs() * 1000.;
    ui.ui_property("FPS").ui_text(ui_format!("{}, draw {:.2} ms", stats.fps, ms(stats.draw)));
    ui.ui_property("UPS").ui_text(ui_format!("{}, update {:.2} ms", stats.ups, ms(stats.update)));
    ui.ui_property("Frame").ui_text(ui_format!("{:.2} / {:.2} ms, {:.0}%", ms(stats.total), ms(stats.budget), stats.used_coef().value * 100.));
    if stats.is_missing_frames() {
        ui.ui_property("Missed").ui_text(ui_format!("a frame every {:.2} ms", ms(stats.interval)));
    }
}

/// The time of the last frames, stacked by part, with the budget of a frame.
fn timeline_panel(ui: &mut Draw) {
    let history = FrameHistory::get();
    let budget = diagnostics::frame_budget().secs();
    let alloc = ui.ui_alloc(UiVec::new(UiFloat::ZERO, m(0.07)));
    if alloc.is_visible() {
        let rect = alloc.rect;
        let y_up = ui.ui_current().y_up;
        let _clip = ui.ui_clip(alloc.clip);
        Draw.quad().rect(rect).color(Color::rgba(0., 0., 0., 0.35));
        // Up to 2.5 times the budget: a long frame (a load, the start) goes past the top, without flattening the others.
        let scale = rect.size.y / (budget * 2.5).max(1e-6);
        let width = rect.size.x / FRAME_HISTORY as float;
        // From the bottom, `offset` up.
        let bar = |x: float, offset: float, height: float| {
            let y = if y_up { rect.pos.y + offset } else { rect.pos.y + rect.size.y - offset - height };
            Rect2::new(vec2(x, y), vec2(width, height))
        };
        // The last frame on the right.
        for (index, frame) in history.iter().enumerate() {
            let x = rect.pos.x + rect.size.x - (history.len() - index) as float * width;
            // The wait for the next frame, behind.
            Draw.quad().rect(bar(x, 0., frame.interval.secs() * scale)).color(TIMELINE_WAIT);
            let mut offset = 0.;
            for (time, (_, color)) in [frame.draw, frame.update, frame.event, frame.engine].into_iter().zip(TIMELINE_COLORS) {
                let height = time.secs() * scale;
                Draw.quad().rect(bar(x, offset, height)).color(color);
                offset += height;
            }
        }
        let line = Rect2::new(bar(rect.pos.x, budget * scale, 0.).pos - vec2(0., 0.5), vec2(rect.size.x, 1.));
        Draw.quad().rect(line).color(Color::rgba(1., 0.3, 0.3, 0.9));
    }
    // The legend: a square of each color, and its name.
    {
        let style = ui.ui_style();
        let mut row = ui.ui_container(UiVec::new(UiFloat::ZERO, style.list.item), UiSeparatorAxis::X);
        let side = row.ui_world(&(style.text.caption * 0.5));
        for (name, color) in TIMELINE_COLORS.into_iter().chain([("wait", TIMELINE_WAIT)]) {
            let alloc = row.ui_alloc(UiVec::new(UiFloat::value(side), UiFloat::ZERO));
            if alloc.is_visible() {
                let _clip = row.ui_clip(alloc.clip);
                Draw.quad().centered(alloc.rect.center(), Vec2::splat(side)).color(color);
            }
            row.ui_add(UiText::caption(name));
        }
    }
    ui.ui_add(UiText::caption(ui_format!("{} frames. The red line: {:.2} ms", history.len(), budget * 1000.)));
}

/// The memory of the cpu and of the gpu in use, and what the frames allocate.
fn memory_panel(ui: &mut Draw) {
    let stats = diagnostics::frame_stats();
    let cpu = Memory.allocation_stats();
    let tracked = cpu != AllocationStats::default();
    let in_use = [("CPU", cpu), ("GPU", Gpu.allocation_stats()), ("  buffers", GpuMemory::Buffers.allocation_stats()), ("  textures", GpuMemory::Textures.allocation_stats())];
    small_table(ui, &["In use", "Bytes", "Allocations", "Peak"], &[1.2, 1., 1., 1.], in_use.len()).show(ui, |ui, row, column| {
        let (name, alloc) = &in_use[row];
        match column {
            0 => ui.ui_text(*name),
            // Everything is `0` when the allocations of the cpu are not tracked.
            _ if row == 0 && !tracked => ui.ui_text("-"),
            1 => ui.ui_text(ui_format!("{}", Bytes(alloc.active_bytes as u64))),
            2 => ui.ui_text(ui_format!("{}", alloc.active_allocations)),
            _ => ui.ui_text(ui_format!("{}", Bytes(alloc.peak_active_bytes as u64))),
        };
    });
    // Over the last second, divided by its frames.
    let fps = Ord::max(stats.fps, 1) as u64;
    let transfers = stats.gpu_transfers;
    let per_frame: [(&str, u64, u64); 4] = [
        ("CPU", stats.memory.cumulative_allocations as u64, stats.memory.cumulative_bytes as u64),
        ("GPU", stats.gpu.cumulative_allocations as u64, stats.gpu.cumulative_bytes as u64),
        ("Sent to the GPU", transfers.cumulative_uploads as u64, transfers.cumulative_uploaded_bytes as u64),
        ("Read back", transfers.cumulative_downloads as u64, transfers.cumulative_downloaded_bytes as u64),
    ];
    small_table(ui, &["Per frame", "Count", "Bytes"], &[1.4, 1., 1.], per_frame.len()).show(ui, |ui, row, column| {
        let (name, count, bytes) = per_frame[row];
        match column {
            0 => ui.ui_text(name),
            _ if row == 0 && !tracked => ui.ui_text("-"),
            1 => ui.ui_text(ui_format!("{}", count.div_ceil(fps))),
            _ => ui.ui_text(ui_format!("{}", Bytes(bytes.div_ceil(fps)))),
        };
    });
    if !tracked {
        ui.ui_add(UiText::caption("The CPU: with the feature cpu_track_alloc"));
    }
}

/// A table of `rows`, without scrolling: as high as them.
fn small_table<'a>(ui: &mut Draw, columns: &'a [&'a str], widths: &'a [float], rows: usize) -> UiTable<'a> {
    let item = ui.ui_style().list.item;
    UiTable::new(columns, rows).with_widths(widths).with_size(UiVec::new(UiFloat::ZERO, item * (rows + 1) as float + m(0.002)))
}

/// What the last frame drew, and the busiest frame of the last second.
fn draw_panel(ui: &mut Draw) {
    let (frame, max) = (diagnostics::last_frame_draw_stats(), diagnostics::frame_stats().draw_stats);
    let rows: [(&str, usize, usize); 8] = [
        ("Draw calls", frame.draw_calls, max.draw_calls),
        ("Meshes", frame.mesh_draws, max.mesh_draws),
        ("Vertices", frame.vertices + frame.mesh_vertices, max.vertices + max.mesh_vertices),
        ("Indices", frame.indices + frame.mesh_indices, max.indices + max.mesh_indices),
        ("Shaders", frame.shaders, max.shaders),
        ("Shader changes", frame.shader_changes, max.shader_changes),
        ("Textures", frame.textures, max.textures),
        ("Texture changes", frame.texture_changes, max.texture_changes),
    ];
    small_table(ui, &["Drawn", "Last frame", "Busiest (1 s)"], &[1.2, 1., 1.], rows.len()).show(ui, |ui, row, column| {
        let (name, frame, max) = rows[row];
        match column {
            0 => ui.ui_text(name),
            1 => ui.ui_text(ui_format!("{frame}")),
            _ => ui.ui_text(ui_format!("{max}")),
        };
    });
}

/// Exports the profiler: the message to show, and where it is.
fn exported(event: &ProfilerEvent) -> (String, Option<PathBuf>) {
    match diagnostics::export_profiler(event) {
        Ok(path) => {
            info!("{event:?} exported to {}", path.display());
            (format!("Exported to {}", path.display()), Some(path))
        }
        Err(error) => {
            error!("failed to export {event:?}: {error}");
            (format!("Can't export: {error}"), None)
        }
    }
}

/// The message to show when `Native` can't `action` the file. `None` when it did.
fn native_result(result: hexga::io::IoResult, action: &str, path: &Path) -> Option<String> {
    result.err().map(|error| {
        warn!("can't {action} {}: {error}", path.display());
        format!("Can't {action} {}: {error}", path.display())
    })
}

/// A button that exports something to `path` (or in it), with the buttons to open its folder and to copy its path. Gives if it is
/// clicked, and the message to show. `path`: the last export, else the folder where it would be. `shortcut`: does the same, shown in
/// its tooltip.
fn export_row(ui: &mut Draw, label: &str, shortcut: Option<KeyShortcut>, path: &Path) -> (bool, Option<String>) {
    let mut row = button_row(ui);
    let size = before_path_buttons(&mut row);
    row.ui_set_next_size(size);
    let button = row.ui_button(label);
    if shortcut.is_some() {
        row.ui_tooltip(button.id, shortcut_text(shortcut));
    }
    (button.is_clicked(), path_buttons(&mut row, path))
}

/// A page of the texture packer in `rect`: its empty part on a background, each texture in a frame of this thickness.
fn draw_texture_page(page: &TexturePage, rect: Rect2, line: float) {
    let scale = rect.size.x / Ord::max(page.size().x, 1) as float;
    Draw.quad().rect(rect).color(Color::rgba(0.05, 0.05, 0.06, 1.));
    Draw.quad().rect(rect).texture(&page.texture());
    for texture in &page.textures {
        // `y` goes up in the page, like in the world of the menu.
        let place = Rect2::new(rect.pos + texture.pos.to_float() * scale, texture.size.to_float() * scale);
        for side in [
            Rect2::new(place.pos, vec2(place.size.x, line)),
            Rect2::new(place.pos + vec2(0., place.size.y - line), vec2(place.size.x, line)),
            Rect2::new(place.pos, vec2(line, place.size.y)),
            Rect2::new(place.pos + vec2(place.size.x - line, 0.), vec2(line, place.size.y)),
        ] {
            Draw.quad().rect(side).color(diagnostics::TEXTURE_OUTLINE);
        }
    }
}

/// The height a pinned panel has at first, in parts of the smallest side of the monitor: about its content.
fn pinned_height(panel: DebugPanel) -> float {
    match panel {
        DebugPanel::Frame => 0.2,
        DebugPanel::Timeline | DebugPanel::Memory | DebugPanel::Draw => 0.24,
        DebugPanel::Render => 0.3,
        DebugPanel::Textures | DebugPanel::Assets | DebugPanel::Log | DebugPanel::Shortcuts => 0.45,
        DebugPanel::UiDesign => 0.8,
    }
}

/// Only this part of the smallest side of the monitor.
fn m(part: float) -> UiFloat {
    UiFloat::monitor_min(part)
}

/// Shown like `Ctrl+Shift+F12`, or `None`.
fn shortcut_text(shortcut: Option<KeyShortcut>) -> String {
    let Some(shortcut) = shortcut else {
        return "None".to_owned();
    };
    let mut text = String::new();
    for (modifier, name) in [(KeyModifiersFlags::Control, "Ctrl"), (KeyModifiersFlags::Shift, "Shift"), (KeyModifiersFlags::Alt, "Alt"), (KeyModifiersFlags::Super, "Super")] {
        if shortcut.modifiers.intersects(modifier) {
            text.push_str(name);
            text.push('+');
        }
    }
    text.push_str(&UiInputButton::Key(shortcut.code).name());
    text
}

/// The key is only a modifier: a shortcut waits for its other key.
fn is_modifier(code: KeyCode) -> bool {
    matches!(
        code,
        KeyCode::ShiftLeft | KeyCode::ShiftRight | KeyCode::ControlLeft | KeyCode::ControlRight | KeyCode::AltLeft | KeyCode::AltRight | KeyCode::SuperLeft | KeyCode::SuperRight
    )
}

/// Either side of a modifier, like the default shortcuts: `Ctrl` is the left one or the right one.
fn composite_modifiers(modifiers: KeyModifiersFlags) -> KeyModifiersFlags {
    let mut composite = KeyModifiersFlags::EMPTY;
    for modifier in [KeyModifiersFlags::Shift, KeyModifiersFlags::Control, KeyModifiersFlags::Alt, KeyModifiersFlags::Super] {
        if modifiers.intersects(modifier) {
            composite |= modifier;
        }
    }
    composite
}

/// The shortcuts remapped by the player, in [`PathConfig::shortcut_path`]. `None` if there are none, or if they can't be read.
fn load_shortcut() -> Option<AppShortcut> {
    #[cfg(feature = "serde")]
    {
        let path = Path::shortcut_path();
        let bytes = Fs.read_bytes_at(path).ok()?;
        match std::str::from_utf8(&bytes).map_err(|error| EncodeError::custom(error.to_string())).and_then(AppShortcut::from_ron) {
            Ok(shortcut) => return Some(shortcut),
            Err(error) => warn!("can't read the shortcuts of {}: {error:?}", path.display()),
        }
    }
    None
}

/// Keeps the shortcuts remapped by the player for the next launches. `None`: back to the ones of the app.
fn save_shortcut(shortcut: Option<&AppShortcut>) {
    #[cfg(feature = "serde")]
    {
        let path = Path::shortcut_path();
        let saved = match shortcut {
            Some(shortcut) => shortcut.to_ron().map_err(|error| format!("{error:?}")).and_then(|ron| Fs.write_bytes_at(path, ron.into_bytes()).map_err(|error| error.to_string())),
            None => match Fs.remove_at(path) {
                Err(error) if error.kind() != hexga::io::IoErrorKind::NotFound => Err(error.to_string()),
                _ => Ok(()),
            },
        };
        if let Err(error) = saved {
            warn!("can't save the shortcuts in {}: {error}", path.display());
        }
    }
}

/// Displayed like `12.34 Warn my_game: the message (x3)`: the seconds since the launch, its level, where it was logged.
impl std::fmt::Display for LogLine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.2} {:?} {}: {}", self.time.secs(), self.level, self.target, self.message)?;
        if self.count > 1 { write!(f, " (x{})", self.count) } else { Ok(()) }
    }
}

/// Displayed like `512 B`, `1.5 kB` or `25.1 MB`.
struct Bytes(u64);
impl std::fmt::Display for Bytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bytes = self.0 as f64;
        match self.0 {
            0..1_000 => write!(f, "{} B", self.0),
            1_000..1_000_000 => write!(f, "{:.1} kB", bytes / 1e3),
            1_000_000..1_000_000_000 => write!(f, "{:.1} MB", bytes / 1e6),
            _ => write!(f, "{:.1} GB", bytes / 1e9),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remapped_shortcuts_use_either_side() {
        let left = KeyModifiersFlags::ControlLeft | KeyModifiersFlags::ShiftRight;
        assert_eq!(composite_modifiers(left), KeyModifiersFlags::Control | KeyModifiersFlags::Shift);
        let shortcut = KeyShortcut { code: KeyCode::F12, modifiers: composite_modifiers(left) };
        assert_eq!(shortcut_text(Some(shortcut)), "Ctrl+Shift+F12");
        assert_eq!(shortcut_text(None), "None");
    }

    fn key(code: KeyCode, modifiers: KeyModifiersFlags, state: KeyState) -> AppEventAction {
        AppEventAction::Key(KeyEvent { code, state, modifiers, repeat: ButtonRepeat::NotRepeated, key: Key::Text("".into()), location: KeyLocation::Standard, text: None })
    }

    #[test]
    fn the_next_keys_remap_a_shortcut() {
        let mut state = DebugMenuState { param: DebugMenuParam::DEBUG, ..DebugMenuState::NEW };
        let mut shortcut = AppShortcut::default();
        // The screenshot, the second action.
        state.remapping = Some(1);
        // A modifier alone waits for the other key.
        assert!(state.event(&key(KeyCode::ControlLeft, KeyModifiersFlags::ControlLeft, KeyState::Down), &mut shortcut));
        assert_eq!(state.remapping, Some(1));
        assert!(state.event(&key(KeyCode::F9, KeyModifiersFlags::ControlLeft, KeyState::Down), &mut shortcut));
        assert_eq!(shortcut.screenshot, Some(KeyShortcut { code: KeyCode::F9, modifiers: KeyModifiersFlags::Control }));
        assert_eq!(state.remapping, None);
        // The actions of its old shortcut, sent after the key, are not done.
        assert!(state.event(&AppEventAction::Action(ActionEvent::Screenshot), &mut shortcut));
        assert_eq!(state.screenshot, ScreenshotState::Idle);

        // Escape cancels, Delete removes it.
        state.swallow_actions = false;
        state.remapping = Some(0);
        assert!(state.event(&key(KeyCode::Escape, KeyModifiersFlags::EMPTY, KeyState::Down), &mut shortcut));
        assert_eq!(shortcut.debug_menu, AppShortcut::default().debug_menu);
        state.remapping = Some(0);
        assert!(state.event(&key(KeyCode::Delete, KeyModifiersFlags::EMPTY, KeyState::Down), &mut shortcut));
        assert_eq!(shortcut.debug_menu, None);

        // Without a remap, its shortcut opens it, and the key goes on to the app.
        state.swallow_actions = false;
        assert!(!state.event(&key(KeyCode::F7, KeyModifiersFlags::EMPTY, KeyState::Down), &mut shortcut));
        assert!(!state.event(&AppEventAction::Action(ActionEvent::DebugMenu), &mut shortcut));
        assert!(state.param.open);
        assert!(!state.event(&AppEventAction::Action(ActionEvent::Screenshot), &mut shortcut));
        assert_eq!(state.screenshot, ScreenshotState::Asked);
    }

    #[test]
    fn the_same_messages_are_counted_and_the_old_ones_forgotten() {
        let line = |message: &str| LogLine { level: LogLevel::Warn, target: "game".into(), message: message.into(), time: Time::since_launch(), count: 1 };
        let mut logs = LogLines::default();
        for message in ["a", "b", "b", "b", "a"] {
            logs.push(line(message));
        }
        assert_eq!(logs.0.iter().map(|line| (line.message.as_str(), line.count)).collect::<Vec<_>>(), [("a", 1), ("b", 3), ("a", 1)]);
        assert!(logs.0[1].to_string().ends_with("Warn game: b (x3)"));
        for i in 0..LOG_LINES {
            logs.push(line(&i.to_string()));
        }
        assert_eq!((logs.0.len(), logs.0[0].message.as_str()), (LOG_LINES, "0"));
    }

    #[test]
    fn shift_and_its_shortcut_change_its_style() {
        let mut state = DebugMenuState { param: DebugMenuParam::DEBUG, ..DebugMenuState::NEW };
        let mut shortcut = AppShortcut::default();
        let style = AppEventAction::Action(ActionEvent::DebugMenuStyle);
        // Closed: opened, readable.
        state.event(&style, &mut shortcut);
        assert!(state.param.open && !state.param.app_style);
        state.event(&style, &mut shortcut);
        assert!(state.param.open && state.param.app_style);
        state.event(&style, &mut shortcut);
        assert!(state.param.open && !state.param.app_style);
        // It follows the remapped one.
        let menu = KeyShortcut { code: KeyCode::F2, modifiers: KeyModifiersFlags::Control };
        assert_eq!(shortcut_text(style_shortcut(Some(menu))), "Ctrl+Shift+F2");
        assert_eq!(style_shortcut(Some(KeyShortcut { modifiers: KeyModifiersFlags::Shift, ..menu })), None);
    }
}
