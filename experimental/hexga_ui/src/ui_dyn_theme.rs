//! Runtime theme painters alongside the serializable theme model.
use super::*;
use std::rc::Rc;

/// A runtime painter. A static `&dyn UiTheme<D>` can be borrowed, or a stateful
/// painter can be shared with `Rc`. Serde is implemented deliberately as an error:
/// code and references cannot be restored from a layout file.
pub enum UiDynTheme<D: UiDrawer> {
    Borrowed(&'static dyn UiTheme<D>),
    Shared(Rc<dyn UiTheme<D>>),
}
impl<D: UiDrawer> UiDynTheme<D> {
    pub fn borrowed(theme: &'static dyn UiTheme<D>) -> Self {
        Self::Borrowed(theme)
    }
    pub fn shared(theme: Rc<dyn UiTheme<D>>) -> Self {
        Self::Shared(theme)
    }
    pub fn as_theme(&self) -> &dyn UiTheme<D> {
        match self {
            Self::Borrowed(theme) => *theme,
            Self::Shared(theme) => theme.as_ref(),
        }
    }
}
impl<D: UiDrawer> Clone for UiDynTheme<D> {
    fn clone(&self) -> Self {
        match self {
            Self::Borrowed(theme) => Self::Borrowed(*theme),
            Self::Shared(theme) => Self::Shared(theme.clone()),
        }
    }
}
impl<D: UiDrawer> std::fmt::Debug for UiDynTheme<D> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("UiDynTheme(runtime painter)")
    }
}
impl<D: UiDrawer> Default for UiDynTheme<D> {
    fn default() -> Self {
        Self::Borrowed(&UiFlatTheme)
    }
}
#[cfg(feature = "serde")]
impl<D: UiDrawer> serde::Serialize for UiDynTheme<D> {
    fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("a dynamic UI theme is runtime code; save a data theme instead"))
    }
}
#[cfg(feature = "serde")]
impl<'de, D: UiDrawer> serde::Deserialize<'de> for UiDynTheme<D> {
    fn deserialize<S: serde::Deserializer<'de>>(_: S) -> Result<Self, S::Error> {
        Err(serde::de::Error::custom(
            "a dynamic UI theme cannot be deserialized; install its painter in code",
        ))
    }
}

/// The elements of a [`UiTheme`] drawn by the theme of `as_theme`: all but the texts.
macro_rules! theme_of {
    () => {
        fn panel(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
            self.as_theme().panel(ui, style, rect);
        }
        fn button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
            self.as_theme().button(ui, style, look, rect);
        }
        fn checkbox(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
            self.as_theme().checkbox(ui, style, look, rect, checked);
        }
        fn radio(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, selected: float) {
            self.as_theme().radio(ui, style, look, rect, selected);
        }
        fn switch(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
            self.as_theme().switch(ui, style, look, rect, value);
        }
        fn progress_bar(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
            self.as_theme().progress_bar(ui, style, look, rect, value);
        }
        fn separator(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
            self.as_theme().separator(ui, style, rect);
        }
        fn scrollbar(&self, ui: &mut D, style: &UiStyle, look: &UiLook, track: Rect2, thumb: Rect2) {
            self.as_theme().scrollbar(ui, style, look, track, thumb);
        }
        fn window(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, title_bar: Rect2) {
            self.as_theme().window(ui, style, look, rect, title_bar);
        }
        fn resize_handle(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
            self.as_theme().resize_handle(ui, style, look, rect);
        }
        fn splitter(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
            self.as_theme().splitter(ui, style, look, rect);
        }
        fn dock_target(&self, ui: &mut D, style: &UiStyle, rect: Rect2, part: Rect2, hot: bool) {
            self.as_theme().dock_target(ui, style, rect, part, hot);
        }
        fn dock_preview(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
            self.as_theme().dock_preview(ui, style, rect);
        }
        fn text_block(&self, ui: &mut D, style: &UiStyle, look: &UiLook, block: UiTextBlock, rect: Rect2) {
            self.as_theme().text_block(ui, style, look, block, rect);
        }
        fn focus(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
            self.as_theme().focus(ui, style, rect);
        }
        fn field(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, focused: bool) {
            self.as_theme().field(ui, style, look, rect, focused);
        }
        fn text_selection(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
            self.as_theme().text_selection(ui, style, rect);
        }
        fn text_cursor(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
            self.as_theme().text_cursor(ui, style, rect);
        }
        fn slider(&self, ui: &mut D, style: &UiStyle, look: &UiLook, track: Rect2, fill: Rect2) {
            self.as_theme().slider(ui, style, look, track, fill);
        }
        fn slider_thumb(&self, ui: &mut D, style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2) {
            self.as_theme().slider_thumb(ui, style, look, center, radius);
        }
        fn popup(&self, ui: &mut D, style: &UiStyle, rect: Rect2, arrow: Option<[Vec2; 3]>) {
            self.as_theme().popup(ui, style, rect, arrow);
        }
        fn list_item(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, selected: bool) {
            self.as_theme().list_item(ui, style, look, rect, selected);
        }
        fn tooltip(&self, ui: &mut D, style: &UiStyle, rect: Rect2, fade: float) {
            self.as_theme().tooltip(ui, style, rect, fade);
        }
        fn toast(&self, ui: &mut D, style: &UiStyle, rect: Rect2, fade: float) {
            self.as_theme().toast(ui, style, rect, fade);
        }
        fn close_button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
            self.as_theme().close_button(ui, style, look, rect);
        }
        fn window_button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, button: UiWindowButton, rect: Rect2, y_up: bool) {
            self.as_theme().window_button(ui, style, look, button, rect, y_up);
        }
        fn toast_time(&self, ui: &mut D, style: &UiStyle, bar: Rect2, fade: float) {
            self.as_theme().toast_time(ui, style, bar, fade);
        }
        fn toggle_button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
            self.as_theme().toggle_button(ui, style, look, rect, checked);
        }
        fn tab(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, underline: Rect2, selected: float) {
            self.as_theme().tab(ui, style, look, rect, underline, selected);
        }
        fn chip(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
            self.as_theme().chip(ui, style, look, rect, checked);
        }
        fn arrow(&self, ui: &mut D, style: &UiStyle, look: &UiLook, points: [Vec2; 3]) {
            self.as_theme().arrow(ui, style, look, points);
        }
        fn group_box(&self, ui: &mut D, style: &UiStyle, rect: Rect2, title: Rect2) {
            self.as_theme().group_box(ui, style, rect, title);
        }
        fn badge(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
            self.as_theme().badge(ui, style, rect);
        }
        fn drag_ghost(&self, ui: &mut D, style: &UiStyle, rect: Rect2, content: bool) {
            self.as_theme().drag_ghost(ui, style, rect, content);
        }
        fn drop_target(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
            self.as_theme().drop_target(ui, style, rect);
        }
        fn dim(&self, ui: &mut D, _style: &UiStyle, rect: Rect2, amount: float) {
            self.as_theme().dim(ui, _style, rect, amount);
        }
        fn progress_ring(&self, ui: &mut D, style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2, inner: float, start: float, end: float) {
            self.as_theme().progress_ring(ui, style, look, center, radius, inner, start, end);
        }
        fn input_icon(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, round: bool, color: Option<Color>) {
            self.as_theme().input_icon(ui, style, look, rect, round, color);
        }
        fn find_match(&self, ui: &mut D, style: &UiStyle, rect: Rect2, current: bool) {
            self.as_theme().find_match(ui, style, rect, current);
        }
    };
}

impl<D: UiDrawer> UiTheme<D> for UiDynTheme<D> {
    theme_of!();
    fn text(&self, ui: &mut D, style: &UiStyle, look: &UiLook, kind: UiTextKind, text: &str, pos: Vec2, size: float) {
        self.as_theme().text(ui, style, look, kind, text, pos, size);
    }
    fn text_span(&self, ui: &mut D, style: &UiStyle, look: &UiLook, kind: UiTextKind, span: &UiTextSpan) {
        self.as_theme().text_span(ui, style, look, kind, span);
    }
    fn hint_text(&self, ui: &mut D, style: &UiStyle, look: &UiLook, text: &str, pos: Vec2, size: float) {
        self.as_theme().hint_text(ui, style, look, text, pos, size);
    }
}

/// The theme while the ui is searched ([`UiFind`]): the same one, and its texts are found.
pub(crate) struct UiFindTheme<'a, D: UiDrawer>(pub(crate) &'a dyn UiTheme<D>);
impl<D: UiDrawer> UiFindTheme<'_, D> {
    fn as_theme(&self) -> &dyn UiTheme<D> {
        self.0
    }
}
impl<D: UiDrawer> UiTheme<D> for UiFindTheme<'_, D> {
    theme_of!();
    fn text(&self, ui: &mut D, style: &UiStyle, look: &UiLook, kind: UiTextKind, text: &str, pos: Vec2, size: float) {
        ui.ui_find_text(text, pos, size);
        self.0.text(ui, style, look, kind, text, pos, size);
    }
    fn text_span(&self, ui: &mut D, style: &UiStyle, look: &UiLook, kind: UiTextKind, span: &UiTextSpan) {
        // Over the background of a code.
        let over = span.format.is_code() || span.format.is_highlight();
        if !over {
            ui.ui_find_text(span.text, span.pos, span.size);
        }
        self.0.text_span(ui, style, look, kind, span);
        if over {
            ui.ui_find_text(span.text, span.pos, span.size);
        }
    }
    fn hint_text(&self, ui: &mut D, style: &UiStyle, look: &UiLook, text: &str, pos: Vec2, size: float) {
        ui.ui_find_text(text, pos, size);
        self.0.hint_text(ui, style, look, text, pos, size);
    }
}

/// Restores the previous dynamic painter, including when a scope unwinds.
pub struct UiDynThemeScope<'a, D: UiDrawer> {
    pub(crate) drawer: &'a mut D,
    pub(crate) previous: Option<Rc<dyn std::any::Any>>,
}
impl<D: UiDrawer> std::ops::Deref for UiDynThemeScope<'_, D> {
    type Target = D;
    fn deref(&self) -> &D {
        self.drawer
    }
}
impl<D: UiDrawer> std::ops::DerefMut for UiDynThemeScope<'_, D> {
    fn deref_mut(&mut self) -> &mut D {
        self.drawer
    }
}
impl<D: UiDrawer> Drop for UiDynThemeScope<'_, D> {
    fn drop(&mut self) {
        let previous = self.previous.take();
        self.drawer.with_ui(|ui| ui.dynamic_theme = previous);
    }
}
