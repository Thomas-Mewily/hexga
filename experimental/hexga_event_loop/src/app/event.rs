use super::*;

pub trait AsyncEvent: Async {}
impl<E> AsyncEvent for E where E: Async {}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum AppEventAction {
    Key(KeyEvent),
    KeyModifiers(KeyModifiersFlags),
    Mouse(MouseEvent),
    Touch(TouchEvent),
    /// A gamepad was connected or disconnected, or one of its buttons or axes changed (feature `gamepad`).
    #[cfg(feature = "gamepad")]
    Gamepad(GamepadEvent),

    Theme(AppTheme),
    /// The user asks the app to do something, ex: with a shortcut.
    Action(ActionEvent),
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
    /// Export the current profiler histories to the app's diagnostics directory.
    ExportProfiler,
    /// Export the allocations (their counts, and their history when recorded) to the app's diagnostics directory.
    ExportAllocations,

    // Todo: SaveAs(Path) ??? should take a path ?
    // GetPath : Get the current item path ? Absolute ? Relative ?
}

// The comment was taken from the notan codebase
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClipboardEvent {
    /// Text cut to the clipboard
    Cut,
    /// Text pasted from the clipboard
    Paste(String),
    /// Need to copy the text/image/selection to the clipboard
    Copy,
}

/// A file dragged over the window.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FileEvent {
    Drop(PathBuf),
    Hover(PathBuf),
    HoveredCancel,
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
