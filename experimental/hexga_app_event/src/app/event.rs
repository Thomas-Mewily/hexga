use super::*;

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum AppEventAction {
    Key(KeyEvent),
    KeyModifiers(KeyModifiersFlags),
    Mouse(MouseEvent),
    Touch(TouchEvent),
    /// The fingers scroll, zoom or rotate: after the [`Self::Touch`] that makes it.
    Gesture(GestureEvent),
    /// A gamepad was connected or disconnected, or one of its buttons or axes changed (feature `gamepad`).
    #[cfg(feature = "gamepad")]
    Gamepad(GamepadEvent),

    Theme(AppTheme),
    /// The user asks the app to do something, ex: with a shortcut.
    Action(ActionEvent),
    /// Asks to export what a profiler recorded, ex: with the export shortcut.
    Profiler(ProfilerEvent),
    Clipboard(ClipboardEvent),
    File(FileEvent),
    Window(WindowEvent),
}


/// Something the user asks the app to do, ex: with a shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionEvent {
    /// User want to undo
    Undo,
    /// User want to redo
    Redo,
    /// User want to print
    Print,
    /// User want to open a new empty/default instance
    New,
    /// User want to open/load a new instance
    Open,
    /// User want to save the current instance
    Save,
    /// User want to save the current instance in a new file/path.
    SaveAs,
    /// Search text ?
    Search,
    /// Hot reload everythings ?
    Reload,
    /// Hot reload the assets
    HotReload,
    /// Opens or closes the debug menu of the engine (`DebugMenu` of `hexga_engine`).
    DebugMenu,
    /// Shows the debug menu of the engine with the style of the app, or with the default one: ex: when the one of the app is
    /// broken.
    DebugMenuStyle,
    /// Takes a screenshot of the next frame, in the diagnostics of the app (`PathDiagnostics::screenshot_dir` of `hexga_io`).
    Screenshot,

    // Todo: SaveAs(Path) ??? should take a path ?
    // GetPath : Get the current item path ? Absolute ? Relative ?
}

/// Asks to export what a profiler recorded, in the diagnostics directory of the app (`PathDiagnostics` of `hexga_io`): all of
/// it, or only a part. Done by the engine before the app gets the event.
///
/// The export shortcut sends [`Self::ALL`]: each profiler, fully.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ProfilerEvent {
    /// The timeline of the profiler (its zones, separators and logs), only between `begin` and `end`, in seconds since the app
    /// started (`None`: no limit). The recorded times are the `time_range` of `ProfilerExport` (`hexga_profiler`).
    Timeline { begin: Option<Duration>, end: Option<Duration> },
    /// The counts of the allocations: of the memory (`Memory` of `hexga`) and of the gpu (`GpuMemory` of `hexga_wgpu`), and
    /// what was sent to the gpu.
    Allocations,
    /// What the file system has under `dir` (`None`: its current directory), and the content of the small files.
    FileSystem { dir: Option<PathBuf> },
    /// The textures on the gpu and how they are packed: only the page `page` (`None`: all of them). The valid ones are the
    /// `page_ids` of the `TexturePacker` (`hexga_graphics`).
    ///
    /// `outlines`: also the image of each page with an outline around each texture in it.
    TexturePacker { page: Option<u64>, outlines: bool },
}

impl ProfilerEvent {
    /// Each profiler, fully.
    pub const ALL: [Self; 4] = [
        Self::Timeline { begin: None, end: None },
        Self::Allocations,
        Self::FileSystem { dir: None },
        Self::TexturePacker { page: None, outlines: false },
    ];
}

// The comment was taken from the notan codebase
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClipboardEvent {
    /// Text cut to the clipboard
    Cut,
    /// Text pasted from the clipboard
    Paste(String),
    /// Image pasted from the clipboard, when it has no text: ex: a screenshot, or a picture copied in another app
    PasteImage(Image),
    /// Need to copy the text/image/selection to the clipboard
    Copy,
}

/// A file dragged over the window, or dropped on it: one event for each file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FileEvent {
    /// The file is dropped on the window: it can be read at its [`DroppedFile::path`].
    Drop(DroppedFile),
    /// The file is dragged over the window. On the web, only its [`DroppedFile::mime`] is known (the browser gives the rest on the
    /// drop).
    Hover(DroppedFile),
    /// The files dragged over the window left it, or their drag was cancelled.
    HoveredCancel,
}

/// A file dragged over the window, or dropped on it (see [`FileEvent`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct DroppedFile {
    /// Where to read it, with the file system of the app (`Fs`): its own path on desktop. On the web, the browser gives its content,
    /// copied in `.dropped/<name>` before the drop event (replacing the file dropped before with the same name).
    ///
    /// Empty while it is dragged over the web page.
    pub path: PathBuf,
    /// Its name, with its extension. Empty while it is dragged over the web page.
    pub name: String,
    /// Its [media type](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types/Common_types) (`image/png`...): from
    /// its extension on desktop, given by the browser on the web, where it is empty when the browser doesn't know it.
    pub mime: String,
}
impl DroppedFile {
    /// On the web, where the dropped files are copied: in the file system in memory (`Fs`).
    pub const WEB_DIR_NAME: &str = ".dropped";
}

impl From<KeyEvent> for AppEventAction {
    fn from(event: KeyEvent) -> Self {
        Self::Key(event)
    }
}
impl From<MouseEvent> for AppEventAction {
    fn from(event: MouseEvent) -> Self {
        Self::Mouse(event)
    }
}
impl From<TouchEvent> for AppEventAction {
    fn from(event: TouchEvent) -> Self {
        Self::Touch(event)
    }
}
impl From<GestureEvent> for AppEventAction {
    fn from(event: GestureEvent) -> Self {
        Self::Gesture(event)
    }
}
#[cfg(feature = "gamepad")]
impl From<GamepadEvent> for AppEventAction {
    fn from(event: GamepadEvent) -> Self {
        Self::Gamepad(event)
    }
}
impl From<ActionEvent> for AppEventAction {
    fn from(event: ActionEvent) -> Self {
        Self::Action(event)
    }
}
impl From<ProfilerEvent> for AppEventAction {
    fn from(event: ProfilerEvent) -> Self {
        Self::Profiler(event)
    }
}
impl From<ClipboardEvent> for AppEventAction {
    fn from(event: ClipboardEvent) -> Self {
        Self::Clipboard(event)
    }
}
impl From<FileEvent> for AppEventAction {
    fn from(event: FileEvent) -> Self {
        Self::File(event)
    }
}
impl From<WindowEvent> for AppEventAction {
    fn from(event: WindowEvent) -> Self {
        Self::Window(event)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum AppEventCustom<Ev = ()> {
    Event(AppEventAction),
    Flow(AppFlow),
    Custom(Ev),
}



pub type AppTime = Duration;

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum AppFlow<Ctx=Duration> {
    Update(Ctx),
    Draw(Ctx),
    /// The event loop is about to wait for new events: after the others, never twice in a row.
    Wait(Ctx),
    Resume(Ctx),
    Pause(Ctx),
    Exit(Ctx),
}

/*
impl<Ev> PlatformMessage<Ev>
{
    pub fn as_platform(&self) -> Option<&PlatformEvent>
    {
        match self
        {
            PlatformMessage::Platform(platform_event) => Some(platform_event),
            _ => None,
        }
    }
    pub fn as_platform_mut(&mut self) -> Option<&mut PlatformEvent>
    {
        match self
        {
            PlatformMessage::Platform(platform_event) => Some(platform_event),
            _ => None,
        }
    }

    pub fn as_custom(&self) -> Option<&Ev>
    {
        match self
        {
            PlatformMessage::Custom(custom_event) => Some(custom_event),
            _ => None,
        }
    }
    pub fn as_custom_mut(&mut self) -> Option<&mut Ev>
    {
        match self
        {
            PlatformMessage::Custom(custom_event) => Some(custom_event),
            _ => None,
        }
    }
}
*/

impl<Ev> AppEventCustom<Ev> {
    pub fn replace_custom_event_from_fn<Ev2, F>(self, init: F) -> (AppEventCustom<Ev2>, Option<Ev>)
    where
        F: FnOnce() -> Ev2,
    {
        match self {
            AppEventCustom::Event(v) => (AppEventCustom::Event(v), None),
            AppEventCustom::Flow(v) => (AppEventCustom::Flow(v), None),
            AppEventCustom::Custom(c) => (AppEventCustom::Custom(init()), Some(c)),
        }
    }

    pub fn remove_custom<Ev2>(self) -> Option<AppEventCustom<Ev2>> {
        match self {
            AppEventCustom::Event(ev) => Some(AppEventCustom::Event(ev)),
            AppEventCustom::Flow(flow) => Some(AppEventCustom::Flow(flow)),
            AppEventCustom::Custom(_) => None,
        }
    }
}

impl<Ev> From<AppEventAction> for AppEventCustom<Ev> {
    fn from(event: AppEventAction) -> Self {
        Self::Event(event)
    }
}
impl<Ev> From<AppFlow> for AppEventCustom<Ev> {
    fn from(flow: AppFlow) -> Self {
        Self::Flow(flow)
    }
}


#[derive(Clone, PartialEq, Debug)]
pub enum AppEvent<E=AppEventAction> {
    Event(E),
    Flow(AppFlow),
}
impl<E> From<E> for AppEvent<E> {
    fn from(event: E) -> Self {
        Self::Event(event)
    }
}
