use super::*;

/// A button that shows the chosen value, and opens the list of the choices under it to choose another one. Gives the index
/// chosen.
///
/// While it is open: the arrows move in the list, `Enter` chooses and `Escape` closes it. Typing a text keeps only the choices that
/// contain it.
///
/// ```ignore
/// quality = ui.ui_add(UiComboBox::new(quality, &["Low", "Medium", "High"])).value;
/// // The same:
/// ui.ui_combo_box(&mut quality, &["Low", "Medium", "High"]);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiComboBox<'a, T> {
    /// The index of the chosen value in [`Self::choices`].
    pub selected: usize,
    pub choices: &'a [T],
    /// `None`: the one of a [`UiFieldStyle`] (all the width).
    pub size: Option<UiVec>,
}
impl<'a, T> UiComboBox<'a, T> {
    pub const fn new(selected: usize, choices: &'a [T]) -> Self {
        Self { selected, choices, size: None }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<D: UiDrawer, T: std::fmt::Display> Drawable<D> for UiComboBox<'_, T> {
    type Output = UiOutput<usize>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let text = match self.choices.get(self.selected) {
            Some(choice) => ui.ui_str(choice),
            None => UiStrID::EMPTY,
        };
        let output = combo_button(ui, size, text, |ui| {
            let items = self.choices.iter().map(|choice| {
                let label = ui.ui_str(choice);
                let label = ui.with_ui(|ui| ui.get_ui_str(&label).to_string());
                UiOverlayItem { label, enabled: true, ..Default::default() }
            });
            (items.collect(), Some(self.selected))
        });
        output.map(|chosen| chosen.unwrap_or(self.selected))
    }
}

/// A button with `text` and an arrow, that opens a list of `items` under it (and the index highlighted). Gives the one chosen.
pub(crate) fn combo_button<D: UiDrawer>(ui: &mut D, size: UiVec, text: UiStrID, items: impl FnOnce(&mut D) -> (Vec<UiOverlayItem>, Option<usize>)) -> UiOutput<Option<usize>> {
    let alloc = ui.ui_alloc(size);
    let (id, rect) = (alloc.id, alloc.rect);
    let interaction = ui.ui_interact(&alloc, UiSense::CLICK);
    ui.ui_cursor_over(&interaction, UiCursor::Pointer);
    let chosen = match ui.with_ui(|ui| ui.memory.take_overlay_result(id)) {
        Some(UiOverlayResult::Item(path)) => path.first().copied(),
        _ => None,
    };
    if interaction.is_clicked() {
        let open = ui.with_ui(|ui| ui.memory.is_overlay_of(id));
        if open {
            ui.with_ui(|ui| ui.memory.overlay = None);
        } else {
            let (items, selected) = items(ui);
            let anchor = ui.ui_rect_to_pixel(rect);
            let kind = UiOverlayKind::List { items, selected, open: Vec::new(), width: anchor.size.x, nav: UiListNav::search(selected) };
            ui.with_ui(|ui| ui.memory.open_overlay(id, anchor, true, kind));
        }
    }
    if alloc.is_visible() {
        let style = ui.ui_style();
        let look = interaction.look;
        let y_up = ui.ui_current().y_up;
        let padding = ui.ui_world(&style.field.padding);
        let text_size = ui.ui_world(&style.text.body);
        let mut clip = ui.ui_clip(alloc.clip);
        clip.ui_paint(|theme, ui, style| theme.button(ui, style, &look, rect));
        clip.with_ui_str(text, |clip, text| {
            // Not under the arrow.
            let room = Rect2::new(rect.pos, vec2((rect.size.x - padding.x - text_size).max(0.), rect.size.y));
            let room = clip.ui_clip_of(room, alloc.clip);
            let pos = vec2(rect.pos.x + padding.x, text_top(&*clip, rect.center().y, text_size, y_up));
            let mut clip = clip.ui_clip(room);
            clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Body, text, pos, text_size));
        });
        // The arrow down.
        let (c, h) = (vec2(rect.pos.x + rect.size.x - padding.x - text_size * 0.4, rect.center().y), text_size * 0.22);
        let down = if y_up { -h } else { h };
        clip.ui_paint(|theme, ui, style| theme.arrow(ui, style, &look, [c + vec2(-h * 1.4, -down), c + vec2(h * 1.4, -down), c + vec2(0., down)]));
    }
    UiOutput::new(chosen, id, rect)
}
impl<D: UiDrawer, T: std::fmt::Display> UiElement<D> for UiComboBox<'_, T> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or(ui.ui_style().field.size)
    }
}

/// Which side of its source a [`UiPopup`] is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum UiSide {
    #[default]
    Bottom,
    Top,
    Right,
    Left,
}

/// A floating container next to an element (its source), while it is open: a popover. Its arrow points to its source, and it
/// goes on the side asked if it fits on the screen, else on another one. A click out of it, or `Escape` (or `East` on a
/// gamepad), closes it ([`Self::sticky`]: only `Escape`, or the code).
///
/// Draw it last, after the rest of the ui: it is on top.
///
/// ```ignore
/// let button = ui.ui_button("Share");
/// if button.is_clicked() {
///     share_open = !share_open;
/// }
/// // ... the rest of the ui ...
/// if let Some(mut popup) = UiPopup::new(button.rect).show(ui, &mut share_open) {
///     popup.ui_button("Copy the link");
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiPopup {
    /// The rectangle of its source, in the world (ex: the [`UiOutput::rect`] of a button).
    pub source: Rect2,
    /// The size of its content. `None`: [`UiPopupStyle::width`], as high as it is wide.
    pub size: Option<UiVec>,
    /// The side it goes on, if it fits.
    pub side: UiSide,
    /// An arrow that points to its source.
    pub arrow: bool,
    /// Only `Escape` or the code closes it: not a click out of it.
    pub sticky: bool,
}
impl UiPopup {
    pub const fn new(source: Rect2) -> Self {
        Self { source, size: None, side: UiSide::Bottom, arrow: true, sticky: false }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    pub const fn with_side(self, side: UiSide) -> Self {
        Self { side, ..self }
    }
    pub const fn with_arrow(self, arrow: bool) -> Self {
        Self { arrow, ..self }
    }
    pub const fn with_sticky(self, sticky: bool) -> Self {
        Self { sticky, ..self }
    }

    /// Draws it while `open`: the next elements go in it until the scope is dropped. Closes it (`open` becomes `false`) when it
    /// is dismissed.
    pub fn show<'a, D: UiDrawer>(&self, ui: &'a mut D, open: &mut bool) -> Option<UiScope<'a, D>> {
        if !*open {
            return None;
        }
        let style = ui.ui_style();
        let size = match self.size {
            Some(size) => ui.ui_world(&size),
            None => Vec2::splat(ui.ui_world(&style.popup.width)),
        };
        let padding = ui.ui_world(&UiVec::splat(style.padding));
        let arrow = if self.arrow { ui.ui_world(&style.popup.arrow) } else { 0. };
        // Placed in pixels (`y` going down), then back in the world.
        let viewport: Rect2 = ui.viewport().rect;
        let source = ui.ui_rect_to_pixel(self.source);
        let size = ui.ui_rect_to_pixel(Rect2::new(self.source.pos, size + padding * 2.)).size;
        let arrow_px = ui.ui_rect_to_pixel(Rect2::new(self.source.pos, Vec2::splat(arrow))).size.y;
        let fits = |side: UiSide| match side {
            UiSide::Bottom => source.pos.y + source.size.y + arrow_px + size.y <= viewport.pos.y + viewport.size.y,
            UiSide::Top => source.pos.y - arrow_px - size.y >= viewport.pos.y,
            UiSide::Right => source.pos.x + source.size.x + arrow_px + size.x <= viewport.pos.x + viewport.size.x,
            UiSide::Left => source.pos.x - arrow_px - size.x >= viewport.pos.x,
        };
        let opposite = match self.side {
            UiSide::Bottom => UiSide::Top,
            UiSide::Top => UiSide::Bottom,
            UiSide::Right => UiSide::Left,
            UiSide::Left => UiSide::Right,
        };
        let side = [self.side, opposite, UiSide::Bottom, UiSide::Top, UiSide::Right, UiSide::Left].into_iter().find(|side| fits(*side)).unwrap_or(self.side);
        let center = source.center();
        let pos = match side {
            UiSide::Bottom => vec2(center.x - size.x / 2., source.pos.y + source.size.y + arrow_px),
            UiSide::Top => vec2(center.x - size.x / 2., source.pos.y - arrow_px - size.y),
            UiSide::Right => vec2(source.pos.x + source.size.x + arrow_px, center.y - size.y / 2.),
            UiSide::Left => vec2(source.pos.x - arrow_px - size.x, center.y - size.y / 2.),
        };
        let max = viewport.pos + viewport.size - size;
        let pixel = Rect2::new(vec2(pos.x.min(max.x).max(viewport.pos.x), pos.y.min(max.y).max(viewport.pos.y)), size);
        // The arrow, from the side of the popup to its source.
        let tip = match side {
            UiSide::Bottom => vec2(center.x, source.pos.y + source.size.y),
            UiSide::Top => vec2(center.x, source.pos.y),
            UiSide::Right => vec2(source.pos.x + source.size.x, center.y),
            UiSide::Left => vec2(source.pos.x, center.y),
        };
        let (base_a, base_b) = match side {
            UiSide::Bottom | UiSide::Top => {
                let y = if side == UiSide::Bottom { pixel.pos.y } else { pixel.pos.y + pixel.size.y };
                let x = tip.x.clamp(pixel.pos.x + arrow_px, pixel.pos.x + pixel.size.x - arrow_px);
                (vec2(x - arrow_px, y), vec2(x + arrow_px, y))
            }
            UiSide::Right | UiSide::Left => {
                let x = if side == UiSide::Right { pixel.pos.x } else { pixel.pos.x + pixel.size.x };
                let y = tip.y.clamp(pixel.pos.y + arrow_px, pixel.pos.y + pixel.size.y - arrow_px);
                (vec2(x, y - arrow_px), vec2(x, y + arrow_px))
            }
        };
        let world = |point: Vec2| ui.ui_pixel_to_world(point);
        let rect = Rect2::from_corners(world(pixel.pos), world(pixel.pos + pixel.size));
        let points = [world(base_a), world(tip), world(base_b)];
        let screen = Rect2::from_corners(world(viewport.pos), world(viewport.pos + viewport.size));

        // Dismissed.
        let input = ui.ui_input();
        let id = ui.ui_next_id();
        let opened = ui.ui_visible_time(id) <= 0.;
        if !opened
            && ((input.pressed && !self.sticky && input.cursor.is_some_and(|cursor| !contains(pixel, cursor) && !contains(source, cursor))) || input.cancel)
        {
            *open = false;
            ui.ui_set_next_world(Some(rect));
            ui.ui_alloc(UiVec::ZERO);
            return None;
        }
        let clip = ui.ui_clip_of(screen, ui_screen(viewport));
        ui.ui_set_next_world(Some(rect));
        let alloc = ui.ui_alloc(UiVec::ZERO);
        let alloc = UiAlloc { clip: ui.ui_clip_of(rect, clip), ..alloc };
        ui.ui_interact(&alloc, UiSense::BLOCK);
        {
            let mut whole = ui.ui_clip(clip);
            whole.ui_paint(|theme, ui, style| theme.popup(ui, style, rect, self.arrow.then_some(points)));
        }
        let inner = rect.crop_margin_intersect(padding);
        let inner_clip = ui.ui_clip_of(inner, clip);
        Some(ui.ui_container_in(&UiAlloc { rect: inner, clip: inner_clip, ..alloc }, UiSeparatorAxis::Y))
    }
}

/// Toggles the list popup of `owner` (in `rect`, of the world) with `items`, under it (`below`) or at its bottom right corner.
pub(crate) fn toggle_menu<D: UiDrawer>(ui: &mut D, owner: UiID, anchor: Rect2, below: bool, items: &[UiMenuItem<'_>]) {
    if ui.with_ui(|ui| ui.memory.is_overlay_of(owner)) {
        ui.with_ui(|ui| ui.memory.overlay = None);
    } else {
        let items = items.iter().map(UiOverlayItem::from).collect();
        let kind = UiOverlayKind::List { items, selected: None, open: Vec::new(), width: 0., nav: UiListNav::default() };
        ui.with_ui(|ui| ui.memory.open_overlay(owner, anchor, below, kind));
    }
}

/// The menu item chosen in the popup of `owner`.
pub(crate) fn chosen_item<'a, D: UiDrawer>(ui: &mut D, owner: UiID, items: &'a [UiMenuItem<'a>]) -> Option<&'a UiMenuItem<'a>> {
    match ui.with_ui(|ui| ui.memory.take_overlay_result(owner)) {
        Some(UiOverlayResult::Item(path)) => UiMenuItem::find(items, &path).filter(|item| item.enabled && !item.separator),
        _ => None,
    }
}

/// A bar of menus (`File`, `Edit`...) in the current container: each one opens its [`UiMenuItem`]s in a popup under it. While
/// one is open, the others open when hot. Gives the item chosen.
/// See [`UiDrawer::ui_menu_bar`]. `menu`: the name and the items of each menu, and if it is enabled.
pub(crate) fn menu_bar<'a, D: UiDrawer>(ui: &mut D, count: usize, menu: impl Fn(usize) -> (&'a str, &'a [UiMenuItem<'a>], bool)) -> UiOutput<UiMenuBar<'a>> {
    let style = ui.ui_style();
    let height = style.button.size.y;
    let alloc = ui.ui_alloc(UiVec::new(UiFloat::ZERO, height));
    ui.ui_interact(&alloc, UiSense::BLOCK);
    if alloc.is_visible() {
        let mut clip = ui.ui_clip(alloc.clip);
        clip.ui_paint(|theme, ui, style| theme.panel(ui, style, alloc.rect));
    }
    let y_up = ui.ui_current().y_up;
    let mut row = ui.ui_push_container(UiContainer::new(alloc.id, alloc.rect, UiAxis::X, y_up, alloc.clip));
    let text_size = row.ui_world(&style.text.body);
    let padding = row.ui_world(&style.button.padding);
    let open_menu = row.with_ui(|ui| ui.memory.overlay.as_ref().filter(|overlay| !overlay.closed).map(|overlay| overlay.owner));
    let mut output = UiMenuBar { chosen: None, clicked: None };
    for i in 0..count {
        let (name, items, enabled) = menu(i);
        let width = row.text_size(name, text_size).x + padding.x * 2.;
        row.ui_id(("menu", i)).ui_set_margin_coef(0.);
        let entry = row.ui_alloc(UiVec::new(UiFloat::value(width), UiFloat::ZERO));
        let interaction = row.ui_interact(&entry, UiSense::CLICK);
        let is_open = open_menu == Some(entry.id);
        let anchor = row.ui_rect_to_pixel(entry.rect);
        let other_open = open_menu.is_some_and(|owner| owner != entry.id && (0..count).any(|j| alloc.id.child_hint(UiID::hash_hint(&("menu", j))) == owner));
        if items.is_empty() {
            // Not a menu: an action.
            if interaction.is_clicked() {
                output.clicked = enabled.then_some(i);
            }
        } else if interaction.is_clicked() || (interaction.is_hot() && other_open) {
            if other_open {
                row.with_ui(|ui| ui.memory.overlay = None);
            }
            toggle_menu(&mut *row, entry.id, anchor, true, items);
        }
        output.chosen = output.chosen.or(chosen_item(&mut *row, entry.id, items));
        if entry.is_visible() {
            let look = if enabled { interaction.look } else { UiLook { hover: 0., active: false, ..interaction.look } };
            let mut clip = row.ui_clip(entry.clip);
            let top = text_top(&*clip, entry.rect.center().y, text_size, y_up);
            clip.ui_paint(|theme, ui, style| {
                theme.list_item(ui, style, &look, entry.rect, is_open);
                let pos = vec2(entry.rect.pos.x + padding.x, top);
                if enabled {
                    theme.text(ui, style, &look, UiTextKind::Body, name, pos, text_size);
                } else {
                    theme.hint_text(ui, style, &look, name, pos, text_size);
                }
            });
        }
    }
    drop(row);
    UiOutput::new(output, alloc.id, alloc.rect)
}

/// What a [`menu_bar`] gives.
pub(crate) struct UiMenuBar<'a> {
    /// The item chosen in a menu.
    pub chosen: Option<&'a UiMenuItem<'a>>,
    /// The menu without items clicked.
    pub clicked: Option<usize>,
}

/// The [`UiMenuItem`]s in a popup at the cursor, opened when the element of `interaction` is clicked with the other button (the
/// right button, or a long touch). Gives the item chosen.
pub(crate) fn context_menu<'a, D: UiDrawer>(ui: &mut D, interaction: &UiInteraction, items: &'a [UiMenuItem<'a>]) -> Option<&'a UiMenuItem<'a>> {
    if interaction.secondary_clicked {
        let cursor = ui.ui_input().cursor.unwrap_or_default();
        ui.with_ui(|ui| ui.memory.overlay = None);
        toggle_menu(ui, interaction.id, Rect2::new(cursor, Vec2::ZERO), false, items);
    }
    chosen_item(ui, interaction.id, items)
}
