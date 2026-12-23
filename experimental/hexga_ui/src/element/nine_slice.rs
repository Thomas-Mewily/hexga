use super::*;
use std::marker::PhantomData;
use std::rc::Rc;

/// A [`NineSlice`] drawn by a [`UiSliceTheme`]: its corners are [`Self::corner`] big on the screen, and it is tinted by the
/// state of the element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiSlice<T> {
    pub slice: NineSlice<T>,
    /// The size of its corners.
    pub corner: UiFloat,
    /// The tint when nothing happens: `WHITE` keeps the colors of the slice.
    pub color: Color,
    /// The tint under the cursor.
    pub hot: Color,
    /// The tint while it is held down, or checked.
    pub active: Color,
}
impl<T> UiSlice<T> {
    /// Slightly darker when nothing happens, as it is under the cursor, and darker held down.
    pub const fn new(slice: NineSlice<T>, corner: UiFloat) -> Self {
        Self { slice, corner, color: Color::rgba(0.88, 0.88, 0.88, 1.), hot: Color::WHITE, active: Color::rgba(0.7, 0.7, 0.7, 1.) }
    }
    /// The same tint whatever happens: for the panels, the windows, the popups...
    pub fn with_color(self, color: Color) -> Self {
        Self { color, hot: color, active: color, ..self }
    }
    pub fn with_hot(self, hot: Color) -> Self {
        Self { hot, ..self }
    }
    pub fn with_active(self, active: Color) -> Self {
        Self { active, ..self }
    }
    /// The tint for the state of an element: `checked` goes from `0` to `1`, like the one of a toggle button.
    pub fn tint(&self, look: &UiLook, checked: float) -> Color {
        let tint = if look.active { self.active } else { self.color.lerp(self.hot, look.hover) };
        tint.lerp(self.active, checked.clamp(0., 1.))
    }
}

/// A theme that draws some elements with a [`UiSlice`]: the panels, the windows and their title bar, the buttons, the fields,
/// the popups (the menus, the lists of choices...) and the tooltips. A frame of pixel art, a texture of wood, a gif... anything
/// drawn in a rectangle for the drawer `D` (see [`DrawableInRect`]).
///
/// The elements without a slice, and all the other ones, are drawn by [`Self::base`]: the texts too. A slice is only drawn with
/// the drawer `D` (`Draw` in `hexga_engine`): with another one, `base` draws it.
///
/// ```ignore
/// let frame = UiSlice::new(NineSlice::uniform(texture.clone_handle(), 4. / 16.), m(0.012));
/// let theme = UiSliceTheme::<Draw, _>::new(Rc::new(UiDefaultTheme)).with_window(frame.with_color(Color::WHITE)).with_button(frame);
/// Draw.ui_set_theme(Rc::new(theme));
/// ```
pub struct UiSliceTheme<D, T> {
    pub base: Rc<dyn UiTheme>,
    pub panel: Option<UiSlice<T>>,
    pub window: Option<UiSlice<T>>,
    /// Over [`Self::window`], on its title bar.
    pub title_bar: Option<UiSlice<T>>,
    /// The buttons, and the toggle buttons (tinted with [`UiSlice::active`] when they are checked).
    pub button: Option<UiSlice<T>>,
    pub field: Option<UiSlice<T>>,
    pub popup: Option<UiSlice<T>>,
    pub tooltip: Option<UiSlice<T>>,
    drawer: PhantomData<fn(&mut D)>,
}
impl<D, T> UiSliceTheme<D, T> {
    /// Without any slice: everything is drawn by `base`.
    pub fn new(base: Rc<dyn UiTheme>) -> Self {
        Self { base, panel: None, window: None, title_bar: None, button: None, field: None, popup: None, tooltip: None, drawer: PhantomData }
    }
    pub fn with_panel(self, panel: UiSlice<T>) -> Self {
        Self { panel: Some(panel), ..self }
    }
    pub fn with_window(self, window: UiSlice<T>) -> Self {
        Self { window: Some(window), ..self }
    }
    pub fn with_title_bar(self, title_bar: UiSlice<T>) -> Self {
        Self { title_bar: Some(title_bar), ..self }
    }
    pub fn with_button(self, button: UiSlice<T>) -> Self {
        Self { button: Some(button), ..self }
    }
    pub fn with_field(self, field: UiSlice<T>) -> Self {
        Self { field: Some(field), ..self }
    }
    pub fn with_popup(self, popup: UiSlice<T>) -> Self {
        Self { popup: Some(popup), ..self }
    }
    pub fn with_tooltip(self, tooltip: UiSlice<T>) -> Self {
        Self { tooltip: Some(tooltip), ..self }
    }
}
impl<D: Drawer + 'static, T: DrawableInRect<D>> UiSliceTheme<D, T> {
    /// Draws `slice` on `rect` in `color`: `false` without a slice, or with another drawer than `D`.
    fn paint(slice: &Option<UiSlice<T>>, painter: &mut dyn UiPainter, rect: Rect2, color: Color) -> bool {
        let Some(slice) = slice else { return false };
        let corner = painter.paint_world(slice.corner);
        let Some(drawer) = painter.as_any_mut().downcast_mut::<D>() else { return false };
        // In a mirrored world (`y` going down, like the pixels of the popups), the slice is mirrored back: its top stays at the top.
        let matrix = drawer.matrix();
        let rect = if matrix[0][0] * matrix[1][1] - matrix[1][0] * matrix[0][1] < 0. { Rect2::new(vec2(rect.pos.x, rect.pos.y + rect.size.y), vec2(rect.size.x, -rect.size.y)) } else { rect };
        drawer.push_color(color);
        slice.slice.as_ref().with_corner(Vec2::splat(corner)).draw_in_rect_in(rect, drawer);
        drawer.pop_color();
        true
    }
}

/// The methods drawn by `base`.
macro_rules! forward {
    ($($name:ident($($arg:ident: $ty:ty),*);)*) => {
        $(fn $name(&self, painter: &mut dyn UiPainter, $($arg: $ty),*) {
            self.base.$name(painter, $($arg),*)
        })*
    };
}

impl<D: Drawer + 'static, T: DrawableInRect<D>> UiTheme for UiSliceTheme<D, T> {
    fn panel(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        let color = self.panel.as_ref().map_or(Color::WHITE, |slice| slice.color);
        if !Self::paint(&self.panel, painter, rect, color) {
            self.base.panel(painter, style, rect);
        }
    }
    fn button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let color = self.button.as_ref().map_or(Color::WHITE, |slice| slice.tint(look, 0.).faded(look.fade(style.fade_in)));
        if !Self::paint(&self.button, painter, rect, color) {
            self.base.button(painter, style, look, rect);
        }
    }
    fn toggle_button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let color = self.button.as_ref().map_or(Color::WHITE, |slice| slice.tint(look, checked).faded(look.fade(style.fade_in)));
        if !Self::paint(&self.button, painter, rect, color) {
            self.base.toggle_button(painter, style, look, rect, checked);
        }
    }
    fn window(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, title_bar: Rect2) {
        let fade = look.fade(style.fade_in);
        let color = self.window.as_ref().map_or(Color::WHITE, |slice| slice.color.faded(fade));
        if !Self::paint(&self.window, painter, rect, color) {
            self.base.window(painter, style, look, rect, title_bar);
            return;
        }
        let color = self.title_bar.as_ref().map_or(Color::WHITE, |slice| slice.tint(look, 0.).faded(fade));
        Self::paint(&self.title_bar, painter, title_bar, color);
    }
    fn field(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, focused: bool) {
        let color = self.field.as_ref().map_or(Color::WHITE, |slice| slice.tint(look, if focused { 1. } else { 0. }));
        if !Self::paint(&self.field, painter, rect, color) {
            self.base.field(painter, style, look, rect, focused);
        }
    }
    fn popup(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2, arrow: Option<[Vec2; 3]>) {
        let color = self.popup.as_ref().map_or(Color::WHITE, |slice| slice.color);
        if !Self::paint(&self.popup, painter, rect, color) {
            self.base.popup(painter, style, rect, arrow);
        }
    }
    fn tooltip(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2, fade: float) {
        let color = self.tooltip.as_ref().map_or(Color::WHITE, |slice| slice.color.faded(fade));
        if !Self::paint(&self.tooltip, painter, rect, color) {
            self.base.tooltip(painter, style, rect, fade);
        }
    }
    forward! {
        checkbox(style: &UiStyle, look: &UiLook, rect: Rect2, checked: float);
        radio(style: &UiStyle, look: &UiLook, rect: Rect2, selected: float);
        switch(style: &UiStyle, look: &UiLook, rect: Rect2, value: float);
        progress_bar(style: &UiStyle, look: &UiLook, rect: Rect2, value: float);
        separator(style: &UiStyle, rect: Rect2);
        scrollbar(style: &UiStyle, look: &UiLook, track: Rect2, thumb: Rect2);
        resize_handle(style: &UiStyle, look: &UiLook, rect: Rect2);
        splitter(style: &UiStyle, look: &UiLook, rect: Rect2);
        dock_target(style: &UiStyle, rect: Rect2, part: Rect2, hot: bool);
        dock_preview(style: &UiStyle, rect: Rect2);
        text(style: &UiStyle, look: &UiLook, kind: UiTextKind, text: &str, pos: Vec2, size: float);
        text_span(style: &UiStyle, look: &UiLook, kind: UiTextKind, span: &UiTextSpan);
        text_block(style: &UiStyle, look: &UiLook, block: UiTextBlock, rect: Rect2);
        focus(style: &UiStyle, rect: Rect2);
        text_selection(style: &UiStyle, rect: Rect2);
        text_cursor(style: &UiStyle, rect: Rect2);
        hint_text(style: &UiStyle, look: &UiLook, text: &str, pos: Vec2, size: float);
        slider(style: &UiStyle, look: &UiLook, track: Rect2, fill: Rect2);
        slider_thumb(style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2);
        list_item(style: &UiStyle, look: &UiLook, rect: Rect2, selected: bool);
        toast(style: &UiStyle, rect: Rect2, fade: float);
        tab(style: &UiStyle, look: &UiLook, rect: Rect2, underline: Rect2, selected: float);
        chip(style: &UiStyle, look: &UiLook, rect: Rect2, checked: float);
        arrow(style: &UiStyle, look: &UiLook, points: [Vec2; 3]);
        group_box(style: &UiStyle, rect: Rect2, title: Rect2);
        badge(style: &UiStyle, rect: Rect2);
        drag_ghost(style: &UiStyle, rect: Rect2, content: bool);
        drop_target(style: &UiStyle, rect: Rect2);
        dim(style: &UiStyle, rect: Rect2, amount: float);
        progress_ring(style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2, inner: float, start: float, end: float);
        input_icon(style: &UiStyle, look: &UiLook, rect: Rect2, round: bool, color: Option<Color>);
    }
}
