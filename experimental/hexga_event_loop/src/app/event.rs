use super::*;

pub trait AsyncEvent: Async {}
impl<E> AsyncEvent for E where E: Async {}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum AppEventAction {
    Key(KeyEvent),
    KeyModifiers(KeyModifiersFlags),

    MouseMove(Vec2),
    MouseFocus(bool),
    MouseWheel(MouseWheel),
    MouseClick(MouseClick),

    Theme(AppTheme),

    Touch(Touch),

    /// A gamepad was connected or disconnected, or one of its buttons or axes changed (feature `engine_controller`).
    #[cfg(feature = "engine_controller")]
    Gamepad(GamepadEvent),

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

    // The comment was taken from the notan codebase
    /// Text cut to the clipboard
    ClipboardCut,
    /// Text pasted from the clipboard
    ClipboardPaste(String),
    /// Need to copy the text/image/selection to the clipboard
    ClipboardCopy,

    FileDrop(PathBuf),
    FileHover(PathBuf),
    FileHoveredCancel,

    // Window:
    /// The window was resized
    WindowResize(Vec2i),
    /// The window was moved
    WindowMove(Vec2i),
    /// The window is open
    WindowOpen,
    /// The window will be closed
    WindowClose,
    /// The window has been destroyed
    WindowDestroy,
    /// Toggle the window fullscreen
    WindowToggleFullScreen,
    /// The window gain/lose focus
    WindowFocus(bool),
    //MouseClick(MouseClick),
    //Custom(Ev),
}

impl From<KeyEvent> for AppEventAction {
    fn from(key: KeyEvent) -> Self {
        Self::Key(key)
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