use super::*;

/// A [`NineSlice`] drawn by a [`UiDefaultTheme`] (from its [`UiSlices`]): its corners are [`Self::corner`] big on the screen, and
/// it is tinted by the state of the element.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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

impl<T> UiSlice<T> {
    /// Draws it on `rect`, tinted with `color`. In a mirrored world (`y` going down, like the pixels of the popups), it is
    /// mirrored back: its top stays at the top.
    pub fn draw_in_rect<D: UiDrawer>(&self, ui: &mut D, rect: Rect2, color: Color)
    where
        T: DrawableInRect<D>,
    {
        let corner = ui.ui_world(&self.corner);
        let matrix = ui.matrix();
        let rect = if matrix[0][0] * matrix[1][1] - matrix[1][0] * matrix[0][1] < 0. { Rect2::new(vec2(rect.pos.x, rect.pos.y + rect.size.y), vec2(rect.size.x, -rect.size.y)) } else { rect };
        ui.push_color(color);
        self.slice.as_ref().with_corner(Vec2::splat(corner)).draw_in_rect_in(rect, ui);
        ui.pop_color();
    }
}

/// The elements a [`UiDefaultTheme`] draws with a [`UiSlice`]: the panels, the windows and their title bar, the buttons, the
/// fields, the popups (the menus, the lists of choices...) and the tooltips. `None`: drawn with the shape of the theme.
///
/// ```ignore
/// let frame = UiSlice::new(NineSlice::uniform(texture.clone_handle(), 4. / 16.), m(0.012));
/// let slices = UiSlices::new().with_window(frame.clone().with_color(Color::WHITE)).with_button(frame);
/// Draw.ui_set_theme(UiDefaultTheme::new().with_slices(slices));
/// ```
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSlices<T> {
    pub panel: Option<UiSlice<T>>,
    pub window: Option<UiSlice<T>>,
    /// Over [`Self::window`], on its title bar.
    pub title_bar: Option<UiSlice<T>>,
    /// The buttons, and the toggle buttons (tinted with [`UiSlice::active`] when they are checked).
    pub button: Option<UiSlice<T>>,
    pub field: Option<UiSlice<T>>,
    pub popup: Option<UiSlice<T>>,
    pub tooltip: Option<UiSlice<T>>,
}
impl<T> Default for UiSlices<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> UiSlices<T> {
    /// Without any slice.
    pub const fn new() -> Self {
        Self { panel: None, window: None, title_bar: None, button: None, field: None, popup: None, tooltip: None }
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
