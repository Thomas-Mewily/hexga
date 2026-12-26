use super::*;

/// Actions to choose from: the same [`UiMenuItem`]s for every [`UiActionsLook`]: a toolbar, a list, a menu bar, a `...` button, a
/// radial menu. Gives the one chosen.
///
/// An item with children opens them in a menu. To open the items with a right click on an element:
/// [`UiDrawer::ui_context_menu`].
///
/// ```ignore
/// const FILE: &[UiMenuItem] = &[UiMenuItem::new("Open").with_shortcut("Ctrl+O"), UiMenuItem::new("Save")];
/// // Shown like the style says.
/// match ui.ui_actions(FILE).map(|item| item.label) {
///     Some("Open") => open(),
///     _ => {}
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiActions<'a> {
    pub items: &'a [UiMenuItem<'a>],
    /// `None`: the one of the style ([`UiLooks::actions`]).
    pub look: Option<UiActionsLook>,
}
impl<'a> UiActions<'a> {
    pub const fn new(items: &'a [UiMenuItem<'a>]) -> Self {
        Self { items, look: None }
    }
    pub const fn with_look(self, look: UiActionsLook) -> Self {
        Self { look: Some(look), ..self }
    }

    fn button_size<D: UiDrawer>(ui: &mut D, label: UiVec) -> UiVec {
        let style = ui.ui_style();
        padded_size(ui, label, style.button.padding, UiVec::new(UiFloat::value(0.0001), style.button.size.y))
    }

    /// The item `index` was clicked: chosen, or its children open under `rect`.
    fn click<D: UiDrawer>(&self, ui: &mut D, index: usize, id: UiID, rect: Rect2) -> Option<&'a UiMenuItem<'a>> {
        let item = &self.items[index];
        if !item.enabled || item.separator {
            return None;
        }
        if item.children.is_empty() {
            return Some(item);
        }
        let anchor = ui.ui_rect_to_pixel(rect);
        toggle_menu(ui, id, anchor, true, item.children);
        None
    }

    /// The size of the buttons side by side, with their margins.
    fn line_size<D: UiDrawer>(&self, ui: &mut D) -> Vec2 {
        let style = ui.ui_style();
        let margin = ui.ui_world(&style.margin) * style.margin_coef * 2.;
        let mut size = vec2(0., ui.ui_world(&style.button.size.y));
        for item in self.items {
            if item.separator {
                size.x += ui.ui_world(&style.line) * 3.;
                continue;
            }
            let label = UiText::new(item.label).ui_size(ui);
            let button = Self::button_size(ui, label);
            let button = ui.ui_world(&button);
            size = vec2(size.x + button.x + margin.x, size.y.max(button.y));
        }
        size + vec2(0., margin.y)
    }

    /// Side by side on a line, or under each other: also when the line is too long for the container.
    fn items<D: UiDrawer>(&self, ui: &mut D, list: bool) -> UiOutput<Option<&'a UiMenuItem<'a>>> {
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let buttons = if list { Vec2::ZERO } else { self.line_size(ui) };
        let list = list || buttons.x > ui.ui_remaining().size.x;
        let height = if list { style.list.item } else { style.button.size.y };
        let line = ui.ui_world(&style.line) * 3.;
        let world = ui.ui_world(&height);
        let separators = self.items.iter().filter(|item| item.separator).count();
        let length = if list { (self.items.len() - separators) as float * world + separators as float * line } else { buttons.y };
        ui.ui_set_margin_coef(if list { style.margin_coef } else { 0. });
        let mut container = ui.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::value(length.max(0.0001))), if list { UiSeparatorAxis::Y } else { UiSeparatorAxis::X });
        let (id, rect) = (container.id(), container.rect());
        let mut chosen = None;
        for (index, item) in self.items.iter().enumerate() {
            container.ui_id(index);
            if item.separator {
                let size = if list { vec2(0., line) } else { vec2(line, 0.) };
                container.ui_set_margin_coef(0.);
                let alloc = container.ui_alloc_world(size);
                let part = if list { Rect2::new_centered(alloc.rect.center(), vec2(alloc.rect.size.x, line / 3.)) } else { Rect2::new_centered(alloc.rect.center(), vec2(line / 3., alloc.rect.size.y * 0.6)) };
                container.ui_paint(|theme, ui, style| theme.separator(ui, style, part));
                continue;
            }
            let label = UiText::new(item.label);
            let size = if list {
                container.ui_set_margin_coef(0.);
                UiVec::new(UiFloat::ZERO, height)
            } else {
                let label = label.ui_size(&mut *container);
                Self::button_size(&mut *container, label)
            };
            let alloc = container.ui_alloc(size);
            let interaction = container.ui_interact(&alloc, UiSense::CLICK);
            if item.enabled {
                container.ui_cursor_over(&interaction, UiCursor::Pointer);
            }
            if interaction.is_clicked() {
                chosen = chosen.or(self.click(&mut *container, index, alloc.id, alloc.rect));
            }
            chosen = chosen.or(chosen_item(&mut *container, alloc.id, item.children));
            if !alloc.is_visible() {
                continue;
            }
            let look = if item.enabled { interaction.look } else { UiLook { hover: 0., active: false, ..interaction.look } };
            let padding = container.ui_world(&style.button.padding.x);
            let text_size = container.ui_world(&style.text.body);
            let checked = item.checked == Some(true);
            let mut clip = container.ui_clip(alloc.clip);
            let top = text_top(&*clip, alloc.rect.center().y, text_size, y_up);
            clip.ui_paint(|theme, ui, style| {
                if list {
                    theme.list_item(ui, style, &look, alloc.rect, checked);
                } else {
                    theme.toggle_button(ui, style, &look, alloc.rect, checked as u8 as float);
                }
                let pos = vec2(alloc.rect.pos.x + padding, top);
                if item.enabled {
                    theme.text(ui, style, &look, UiTextKind::Body, item.label, pos, text_size);
                } else {
                    theme.hint_text(ui, style, &look, item.label, pos, text_size);
                }
                let right = alloc.rect.pos.x + alloc.rect.size.x - padding;
                if list && !item.children.is_empty() {
                    let (c, h) = (vec2(right - text_size * 0.2, alloc.rect.center().y), text_size * 0.2);
                    theme.arrow(ui, style, &look, [c + vec2(-h, -h * 1.4), c + vec2(-h, h * 1.4), c + vec2(h, 0.)]);
                } else if list && !item.shortcut.is_empty() {
                    let width = ui.text_size(item.shortcut, text_size).x;
                    theme.hint_text(ui, style, &look, item.shortcut, vec2(right - width, top), text_size);
                }
            });
        }
        drop(container);
        UiOutput::new(chosen, id, rect)
    }
}
impl<'a, D: UiDrawer> Drawable<D> for UiActions<'a> {
    type Output = UiOutput<Option<&'a UiMenuItem<'a>>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        match ui.ui_look_of(self.look) {
            UiActionsLook::Buttons => self.items(ui, false),
            UiActionsLook::List => self.items(ui, true),
            UiActionsLook::Bar => {
                // The actions without children are clicked in the bar.
                let output = menu_bar(ui, self.items.len(), |index| {
                    let item = &self.items[index];
                    (item.label, item.children, item.enabled)
                });
                output.map(|bar| bar.chosen.or(bar.clicked.map(|index| &self.items[index]).filter(|item| !item.separator)))
            }
            UiActionsLook::Menu => {
                let size = ui.ui_style().button.size.y;
                ui.ui_set_next_size(UiVec::splat(size));
                let button = ui.ui_add(UiButton::new(UiIcon::MORE));
                if button.is_clicked() {
                    let anchor = ui.ui_rect_to_pixel(button.rect);
                    toggle_menu(ui, button.id, anchor, true, self.items);
                }
                let chosen = chosen_item(ui, button.id, self.items);
                button.map(|_| chosen)
            }
            UiActionsLook::Radial => {
                let output = ui.ui_add(UiRadialMenu::new(self.items));
                let mut chosen = None;
                if let Some(index) = output.value.chosen {
                    let cursor = ui.ui_input().cursor.map(|cursor| ui.ui_pixel_to_world(cursor)).unwrap_or(output.rect.center());
                    chosen = self.click(ui, index, output.id, Rect2::new(cursor, Vec2::ZERO));
                }
                // The children open are the ones of an item of this circle.
                if chosen.is_none()
                    && let Some(UiOverlayResult::Item(path)) = ui.with_ui(|ui| ui.memory.take_overlay_result(output.id))
                {
                    let label_id = output.id.child_hint(UiID::hash_hint("open"));
                    let index = ui.with_ui(|ui| ui.memory.numbers.get(&label_id).copied()).unwrap_or(0.) as usize;
                    chosen = self.items.get(index).and_then(|item| UiMenuItem::find(item.children, &path)).filter(|item| item.enabled && !item.separator);
                }
                if let Some(index) = output.value.chosen {
                    let label_id = output.id.child_hint(UiID::hash_hint("open"));
                    ui.with_ui(|ui| ui.memory.numbers.insert(label_id, index as float));
                }
                output.map(|_| chosen)
            }
        }
    }
}
impl<D: UiDrawer> UiElement<D> for UiActions<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let style = ui.ui_style();
        match ui.ui_look_of(self.look) {
            UiActionsLook::Buttons | UiActionsLook::Bar => UiVec::new(UiFloat::ZERO, style.button.size.y),
            UiActionsLook::List => UiVec::new(UiFloat::ZERO, style.list.item * self.items.iter().filter(|item| !item.separator).count() as float),
            UiActionsLook::Menu => UiVec::splat(style.button.size.y),
            UiActionsLook::Radial => UiRadialMenu::new(self.items).ui_size(ui),
        }
    }
}
/// Its label.
impl std::fmt::Display for UiMenuItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label)
    }
}
