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
    /// A [`UiStyle`], or an `Rc<UiStyle>` kept to share it without cloning it.
    pub fn set_style(&mut self, style: impl Into<Rc<UiStyle>>) {
        self.style = Some(style.into());
    }

    /// The cursor of the mouse the elements asked for in this frame ([`UiDrawer::ui_set_cursor`]): the drawer shows it on the
    /// window, after the frame. [`UiCursor::Default`]: the cursor of the app.
    pub fn cursor(&self) -> UiCursor {
        self.memory.cursor
    }

    /// The text to put in the clipboard of the platform, copied from a text input: the drawer puts it there.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.memory.clipboard.take()
    }
    /// The focused text asks for the text of the clipboard of the platform (`Ctrl + V`): the drawer reads it, and gives it with
    /// [`Self::paste`] before the next frame.
    pub fn take_paste_request(&mut self) -> bool {
        std::mem::take(&mut self.memory.paste)
    }
    /// Types `text` in the focused text at the next frame: the text of the clipboard, pasted.
    pub fn paste(&mut self, text: &str) {
        self.memory.type_key(UiKeyPress::text(text));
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

/// Accepts the app's full event stream. Input uses the hit regions from the previous frame; flow events are returned
/// unchanged. Frame setup and drawing remain the caller's responsibility.
impl EventHandler<AppEvent> for UiState {
    type Error = ();
    fn handle_event(&mut self, event: AppEvent) -> EventResult<AppEvent, Self::Error> {
        match event {
            AppEvent::Event(action) => self.handle_event(action).map(|event| event.map(AppEvent::Event)),
            event => Ok(Some(event)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_utils::button::prelude::*;

    fn click(state: ButtonState) -> AppEvent {
        AppEvent::Event(AppEventAction::Mouse(MouseEvent::Click(MouseClick {
            button: MouseButton::Left,
            state,
            repeat: ButtonRepeat::NotRepeated,
        })))
    }

    #[test]
    fn full_events_use_the_drawn_hit_regions_and_preserve_unhandled_events() {
        let mut ui = UiState::new();
        let id = UiID(7);
        let rect = rect2(10., 10., 20., 20.);
        let move_inside = AppEvent::Event(AppEventAction::Mouse(MouseEvent::Move(vec2(15., 15.))));
        assert_eq!(ui.handle_event(move_inside.clone()), Ok(Some(move_inside)));
        ui.begin_frame(0.);
        ui.memory.interact(id, rect, UiSense::CLICK, 0.);

        assert_eq!(ui.handle_event(click(ButtonState::Down)), Ok(None));
        ui.begin_frame(0.1);
        assert!(ui.memory.interact(id, rect, UiSense::CLICK, 0.).pressed);
        assert_eq!(ui.handle_event(click(ButtonState::Up)), Ok(None));
        ui.begin_frame(0.2);
        assert!(ui.memory.interact(id, rect, UiSense::CLICK, 0.).clicked);

        let move_outside = AppEvent::Event(AppEventAction::Mouse(MouseEvent::Move(vec2(100., 100.))));
        assert_eq!(ui.handle_event(move_outside.clone()), Ok(Some(move_outside)));
        let outside_click = click(ButtonState::Down);
        assert_eq!(ui.handle_event(outside_click.clone()), Ok(Some(outside_click)));
    }

    #[test]
    fn flow_events_pass_through_without_resetting_the_ui_frame() {
        let mut ui = UiState::new();
        ui.begin_frame(1.);
        let frame = ui.memory.frame;
        for flow in [AppFlow::Draw(Default::default()), AppFlow::Update(Default::default())] {
            let event = AppEvent::Flow(flow);
            assert_eq!(ui.handle_event(event.clone()), Ok(Some(event)));
            assert_eq!(ui.memory.frame, frame);
        }
    }
}
