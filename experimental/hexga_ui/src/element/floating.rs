use super::*;

/// A content over the rest while it is open, with a title. A [`UiFloatingLook`] says how: a window, a popup, a side panel...
/// Draw it last: it is on top.
///
/// ```ignore
/// if ui.ui_button("Options").is_clicked() {
///     open = true;
/// }
/// // Shown like the style says.
/// if let Some(mut options) = ui.ui_floating("Options", &mut open) {
///     options.ui_checkbox(&mut sound, "Sound");
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiFloating<T = &'static str> {
    pub title: T,
    /// What opened it (a rectangle of the world): a popup is next to it.
    pub source: Option<Rect2>,
    /// The size of a window or of a popup. `None`: the one of the style.
    pub size: Option<UiVec>,
    /// The side a side panel comes from, or the side of its source a popup is on.
    pub side: Option<UiSide>,
    /// `None`: the one of the style ([`UiLooks::floating`]).
    pub look: Option<UiFloatingLook>,
}
impl<T> UiFloating<T> {
    pub const fn new(title: T) -> Self {
        Self { title, source: None, size: None, side: None, look: None }
    }
    pub fn with_source(self, source: Rect2) -> Self {
        Self { source: Some(source), ..self }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    pub fn with_side(self, side: UiSide) -> Self {
        Self { side: Some(side), ..self }
    }
    pub fn with_look(self, look: UiFloatingLook) -> Self {
        Self { look: Some(look), ..self }
    }

    /// Draws it while `open`: the next elements go in it until the scope is dropped. Closing it sets `open` to `false`.
    pub fn show<'a, D: UiDrawer>(&self, ui: &'a mut D, open: &mut bool) -> Option<UiScope<'a, D>>
    where
        T: UiFormat,
    {
        let look = ui.ui_look_of(self.look);
        // Its size and its id are for it, open or not.
        let title = ui.with_ui(|ui| self.title.format_in(&mut ui.text));
        match look {
            UiFloatingLook::Popup if let Some(source) = self.source => {
                let popup = UiPopup { size: self.size, side: self.side.unwrap_or_default(), ..UiPopup::new(source) };
                let mut scope = popup.show(ui, open)?;
                scope.ui_add(UiText::caption(title));
                Some(scope)
            }
            UiFloatingLook::Window | UiFloatingLook::Popup => self.window(title).show(ui, open),
            UiFloatingLook::Modal => {
                if *open {
                    ui.ui_dim(0.6);
                }
                self.window(title).show(ui, open)
            }
            UiFloatingLook::Side => {
                let side = self.side.unwrap_or(UiSide::Right);
                let size = self.size.unwrap_or(ui.ui_style().window.size);
                let size = if matches!(side, UiSide::Left | UiSide::Right) { size.x } else { size.y };
                let mut scope = side_panel(ui, side, size, open)?;
                scope.ui_set_axis(UiSeparatorAxis::Y);
                title_bar(&mut *scope, title, open);
                Some(scope)
            }
            UiFloatingLook::Full => {
                if *open && ui.ui_input().cancel {
                    *open = false;
                }
                if !*open {
                    return None;
                }
                let rect = ui.ui_current().rect;
                ui.ui_place_next(rect);
                let mut scope = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
                title_bar(&mut *scope, title, open);
                Some(scope)
            }
        }
    }

    fn window(&self, title: UiStrID) -> UiWindow<UiText<UiStrID>> {
        UiWindow { size: self.size, ..UiWindow::new(UiText::title(title)) }
    }
}

/// The title of a panel, and a button at its end to close it.
fn title_bar<D: UiDrawer>(ui: &mut D, title: UiStrID, open: &mut bool) {
    let height = ui.ui_style().window.title;
    ui.ui_id("title").ui_set_margin_coef(0.);
    let row = ui.ui_alloc(UiVec::new(UiFloat::ZERO, height));
    let side = row.rect.size.y;
    let label = Rect2::new(row.rect.pos, vec2((row.rect.size.x - side).max(0.), side));
    draw_content(ui, row.id, label, row.clip, UiAlign::LEFT, &UiText::title(title));
    let y_up = ui.ui_current().y_up;
    let mut end = actions_container(ui, &row, side, y_up);
    end.ui_set_margin_coef(0.).ui_set_next_size(UiVec::ZERO);
    if end.ui_button("x").is_clicked() {
        *open = false;
    }
}
