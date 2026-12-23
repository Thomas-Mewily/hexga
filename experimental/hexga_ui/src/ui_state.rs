//! [`UiState`]: everything a [`UiDrawer`] keeps for its ui.
use super::*;
use std::rc::Rc;

/// Everything a [`UiDrawer`] keeps for its ui: its front end (the [`UiStyle`] and the [`UiTheme`]), the layout and the texts
/// of the frame, and what it remembers from one frame to the next ([`UiMemory`]).
///
/// It takes the events of the app ([`EventHandler<AppEventAction>`]): the mouse and the touches are its input, and it consumes
/// the ones over the ui drawn last. Start each frame with [`Self::begin_frame`].
#[derive(Clone, Default)]
pub struct UiState {
    style: Option<Rc<UiStyle>>,
    theme: Option<Rc<dyn UiTheme>>,
    pub layout: UiLayout,
    pub memory: UiMemory,
    /// The texts formatted in the frame.
    pub text: UiTextBuffer,
}
impl std::fmt::Debug for UiState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UiState").field("style", &self.style).field("layout", &self.layout).field("memory", &self.memory).finish_non_exhaustive()
    }
}

impl UiState {
    /// With [`UiStyle::DEFAULT`] and [`UiDefaultTheme`].
    pub const fn new() -> Self {
        Self { style: None, theme: None, layout: UiLayout::new(), memory: UiMemory::new(), text: UiTextBuffer::new() }
    }

    /// Starts a frame at `time`, in seconds: the layout (the first container is the whole screen again) and the texts are cleared, and the
    /// input of the frame is made from the events received since the previous one. The style, the theme and the memory are kept.
    pub fn begin_frame(&mut self, time: float) {
        self.layout.clear();
        self.text.clear();
        self.memory.begin_frame(time);
    }

    /// A text of the frame. Empty if it is expired.
    pub fn get_ui_str<'a>(&'a self, id: &'a UiStrID) -> &'a str {
        self.text.get(id)
    }
    /// A text of the frame. `None` if it is expired.
    pub fn try_get_ui_str<'a>(&'a self, id: &'a UiStrID) -> Option<&'a str> {
        self.text.try_get(id)
    }

    /// The style: shared, cheap to clone.
    pub fn style(&mut self) -> Rc<UiStyle> {
        self.style.get_or_insert_with(|| Rc::new(UiStyle::DEFAULT)).clone_handle()
    }
    pub fn style_mut(&mut self) -> &mut UiStyle {
        Rc::make_mut(self.style.get_or_insert_with(|| Rc::new(UiStyle::DEFAULT)))
    }
    pub fn set_style(&mut self, style: UiStyle) {
        self.style = Some(Rc::new(style));
    }

    /// The text to put in the clipboard of the platform, copied from a text input: the drawer puts it there.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.memory.clipboard.take()
    }

    /// The theme: shared, cheap to clone.
    pub fn theme(&mut self) -> Rc<dyn UiTheme> {
        self.theme.get_or_insert_with(|| Rc::new(UiDefaultTheme)).clone_handle()
    }
    pub fn set_theme(&mut self, theme: Rc<dyn UiTheme>) {
        self.theme = Some(theme);
    }
}

/// The mouse and the touches are the input of the ui. An event over the ui drawn last is consumed (see [`UiMemory::consumes`]):
/// a click on a button isn't for the game behind it.
impl EventHandler<AppEventAction> for UiState {
    type Error = ();
    fn handle_event(&mut self, event: AppEventAction) -> EventResult<AppEventAction, Self::Error> {
        Ok(if self.memory.consumes(&event) { None } else { Some(event) })
    }
}
