//! What is drawn over the rest of the ui, at the end of the frame ([`UiDrawer::ui_end_frame`]): the popup open (a list of
//! choices, a menu, a color picker, a calendar), the tooltip, the toasts, the focus and what is dragged.
//!
//! A drawer has no layers: what is drawn last is on top. So the popups opened by an element are kept as data in the memory, and
//! drawn at the end of the frame, in pixels. What was chosen in them is given to the element that opened them at its next frame.
use super::*;

/// An item of a menu, of a context menu, or a choice of a combo box ([`UiDrawer::ui_menu_bar`], [`UiDrawer::ui_context_menu`],
/// [`UiComboBox`]). Made of borrowed texts, to be written in a `const`:
///
/// ```ignore
/// const FILE: &[UiMenuItem] = &[UiMenuItem::new("New").with_shortcut("Ctrl+N"), UiMenuItem::SEPARATOR, UiMenuItem::new("Quit")];
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiMenuItem<'a> {
    pub label: &'a str,
    /// On its right, dimmed: its shortcut (ex: `Ctrl+S`).
    pub shortcut: &'a str,
    /// A check mark before it: `Some(true)` when it is checked.
    pub checked: Option<bool>,
    /// It can be chosen. Else, it is dimmed.
    pub enabled: bool,
    /// A line between the items, instead of an item.
    pub separator: bool,
    /// Its sub menu: it opens on the side when the item is hot.
    pub children: &'a [UiMenuItem<'a>],
}
impl<'a> UiMenuItem<'a> {
    /// A line between the items.
    pub const SEPARATOR: Self = Self { label: "", shortcut: "", checked: None, enabled: false, separator: true, children: &[] };
    pub const fn new(label: &'a str) -> Self {
        Self { label, shortcut: "", checked: None, enabled: true, separator: false, children: &[] }
    }
    pub const fn with_shortcut(self, shortcut: &'a str) -> Self {
        Self { shortcut, ..self }
    }
    /// A check mark before it.
    pub const fn with_checked(self, checked: bool) -> Self {
        Self { checked: Some(checked), ..self }
    }
    pub const fn with_enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
    /// A sub menu.
    pub const fn with_children(self, children: &'a [UiMenuItem<'a>]) -> Self {
        Self { children, ..self }
    }
    /// The item at `path` (an index in each sub menu) in `items`.
    pub fn find(items: &'a [UiMenuItem<'a>], path: &[usize]) -> Option<&'a UiMenuItem<'a>> {
        let (first, rest) = path.split_first()?;
        let item = items.get(*first)?;
        if rest.is_empty() { Some(item) } else { Self::find(item.children, rest) }
    }
}

/// An item of a [`UiOverlayKind::List`]: a [`UiMenuItem`] kept by the memory while its popup is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiOverlayItem {
    pub label: String,
    pub shortcut: String,
    pub checked: Option<bool>,
    pub enabled: bool,
    pub separator: bool,
    pub children: Vec<UiOverlayItem>,
}
impl From<&UiMenuItem<'_>> for UiOverlayItem {
    fn from(item: &UiMenuItem<'_>) -> Self {
        Self {
            label: item.label.to_string(),
            shortcut: item.shortcut.to_string(),
            checked: item.checked,
            enabled: item.enabled,
            separator: item.separator,
            children: item.children.iter().map(Self::from).collect(),
        }
    }
}

/// What a popup over the rest shows.
#[derive(Clone, Debug, PartialEq)]
pub enum UiOverlayKind {
    /// A list of choices: of a combo box, of a menu, of a context menu.
    List {
        items: Vec<UiOverlayItem>,
        /// The choice highlighted: the current one of a combo box.
        selected: Option<usize>,
        /// The sub menus open: an index in each level.
        open: Vec<usize>,
        /// Its smallest width, in pixels: the width of a combo box.
        width: float,
    },
    /// A color picker ([`UiColorPicker`]): of a [`UiColorButton`].
    Color { color: Color, alpha: bool },
    /// A calendar ([`UiCalendar`]): of a [`UiDatePicker`].
    Date { date: Date },
}

/// What was chosen in a popup over the rest, for the element that opened it.
#[derive(Clone, Debug, PartialEq)]
pub enum UiOverlayResult {
    /// The item chosen in a list: its index in each level of the sub menus.
    Item(Vec<usize>),
    Color(Color),
    Date(Date),
}

/// A popup over the rest of the ui, kept by the memory ([`UiMemory::overlay`]) and drawn at the end of each frame. At most one is
/// open.
#[derive(Clone, Debug, PartialEq)]
pub struct UiOverlay {
    /// The element that opened it: it gets the result.
    pub owner: UiID,
    /// The element that opened it, in pixels: the popup is placed next to it.
    pub anchor: Rect2,
    /// Placed under the anchor (a combo box, a menu of a menu bar), else at its bottom right corner (a context menu, at the
    /// cursor).
    pub below: bool,
    pub kind: UiOverlayKind,
    /// What was chosen, for the owner.
    pub result: Option<UiOverlayResult>,
    /// Closed by a choice: drawn no more, kept until the owner takes the result.
    pub closed: bool,
    /// The frame it was opened.
    pub frame: FrameIndex,
}

/// A tooltip of the frame ([`UiDrawer::ui_tooltip`]): drawn at the end of the frame, next to the cursor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiTooltip {
    pub text: String,
    /// The cursor, in pixels.
    pub at: Vec2,
    /// Since when it is shown, in seconds: it fades in.
    pub visible: float,
}

/// A short message shown in a corner, for a moment ([`UiDrawer::ui_toast`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiToast {
    pub text: String,
    /// When it was shown, in seconds.
    pub since: float,
    /// How long it stays, in seconds.
    pub duration: float,
}

impl UiMemory {
    /// The popup is open, and was opened by `owner`.
    pub fn is_overlay_of(&self, owner: UiID) -> bool {
        self.overlay.as_ref().is_some_and(|overlay| overlay.owner == owner && !overlay.closed)
    }
    /// Takes what was chosen in the popup opened by `owner`. A popup closed by the choice is then removed.
    pub fn take_overlay_result(&mut self, owner: UiID) -> Option<UiOverlayResult> {
        let overlay = self.overlay.as_mut().filter(|overlay| overlay.owner == owner)?;
        let result = overlay.result.take();
        if overlay.closed {
            self.overlay = None;
        }
        result
    }
    /// Opens a popup for `owner`, at `anchor` (in pixels): instead of the one open.
    pub fn open_overlay(&mut self, owner: UiID, anchor: Rect2, below: bool, kind: UiOverlayKind) {
        self.overlay = Some(UiOverlay { owner, anchor, below, kind, result: None, closed: false, frame: self.frame });
    }
}

/// The id of an item of a popup list: `path` in the popup of `owner`.
fn item_id(owner: UiID, path: &[usize]) -> UiID {
    path.iter().fold(owner.child_hint(UiID::hash_hint("overlay")), |id, index| id.child(*index as u32))
}

/// The pixels as the world: `y` going down, from the top left corner of the window.
fn pixel_matrix(viewport: Rect2) -> Mat4 {
    let (w, h) = (viewport.size.x.max(1.), viewport.size.y.max(1.));
    let mut matrix = Mat4::IDENTITY;
    matrix[0][0] = 2. / w;
    matrix[1][1] = -2. / h;
    matrix[3][0] = -1. - 2. * viewport.pos.x / w;
    matrix[3][1] = 1. + 2. * viewport.pos.y / h;
    matrix
}

/// `rect` moved to be in `bounds`, if it can.
fn keep_in(rect: Rect2, bounds: Rect2) -> Rect2 {
    let max = bounds.pos + bounds.size - rect.size;
    let pos = vec2(rect.pos.x.min(max.x).max(bounds.pos.x), rect.pos.y.min(max.y).max(bounds.pos.y));
    Rect2::new(pos, rect.size)
}

/// Draws what goes over the rest of the ui at the end of the frame, in pixels. See [`UiDrawer::ui_end_frame`].
pub(crate) fn draw_overlays<D: UiDrawer>(ui: &mut D) {
    let viewport: Rect2 = ui.viewport().rect;
    ui.push_matrix(pixel_matrix(viewport));
    let screen = ui_screen(viewport);
    let previous = ui.with_ui(|ui| std::mem::take(&mut ui.layout.containers));
    {
        let mut root = ui.ui_push_container(UiContainer::new(UiID(UiID::hash_hint("overlays")), viewport, UiAxis::Y, false, screen));
        let style = root.ui_style();

        // The focus.
        if let Some(rect) = root.with_ui(|ui| ui.memory.focus_rect) {
            root.ui_paint(|theme, painter, style| theme.focus(painter, style, rect));
        }

        // What is dragged follows the cursor.
        let (drag, input) = root.with_ui(|ui| (ui.memory.drag, ui.memory.input));
        if let (Some(drag), Some(cursor)) = (drag, input.cursor)
            && drag.moved
        {
            let rect = Rect2::new(cursor - drag.grab, drag.size);
            root.ui_paint(|_, painter, style| {
                painter.paint_rect(rect, style.color.accent.faded(0.25));
                let line = painter.paint_world(style.line);
                painter.paint_outline(rect, line, style.color.accent.faded(0.8));
            });
        }

        // The popup.
        let overlay = root.with_ui(|ui| ui.memory.overlay.take());
        if let Some(mut overlay) = overlay {
            let owner_seen = root.with_ui(|ui| ui.memory.visible_time(overlay.owner) > 0. || overlay.frame == ui.memory.frame);
            if owner_seen && !overlay.closed {
                draw_overlay(&mut *root, &mut overlay, viewport, &style);
            }
            if owner_seen {
                root.with_ui(|ui| {
                    // A popup opened in its place keeps it.
                    if ui.memory.overlay.is_none() {
                        ui.memory.overlay = Some(overlay);
                    }
                });
            }
        }

        // The tooltip, next to the cursor.
        if let Some(tooltip) = root.with_ui(|ui| ui.memory.tooltip.clone()) {
            let size = root.ui_world(&style.text.caption);
            let padding = root.ui_world(&UiVec::splat(style.padding));
            let text = root.text_size(&tooltip.text, size);
            let rect = keep_in(Rect2::new(tooltip.at + vec2(0., size * 1.4), text + padding * 2.), viewport);
            let fade = (tooltip.visible / style.fade_in.max(0.001)).clamp(0., 1.);
            root.ui_paint(|theme, painter, style| {
                theme.tooltip(painter, style, rect, fade);
                painter.paint_text(&tooltip.text, rect.pos + padding, size, style.color.text.faded(fade));
            });
        }

        // The toasts, in the bottom right corner, the last one at the bottom.
        let (toasts, time) = root.with_ui(|ui| (ui.memory.toasts.clone(), ui.memory.time));
        let size = root.ui_world(&style.text.body);
        let padding = root.ui_world(&UiVec::splat(style.padding));
        let mut bottom = viewport.pos.y + viewport.size.y - padding.y;
        for toast in toasts.iter().rev() {
            let text = root.text_size(&toast.text, size);
            let age = time - toast.since;
            let fade = (age / 0.2).min((toast.duration - age) / 0.4).clamp(0., 1.);
            let box_size = text + padding * 2.;
            let rect = Rect2::new(vec2(viewport.pos.x + viewport.size.x - padding.x - box_size.x, bottom - box_size.y + (1. - fade) * box_size.y * 0.5), box_size);
            root.ui_paint(|theme, painter, style| {
                theme.toast(painter, style, rect, fade);
                painter.paint_text(&toast.text, rect.pos + padding, size, style.color.text.faded(fade));
            });
            bottom -= (box_size.y + padding.y) * fade.max(0.3);
        }
    }
    ui.with_ui(|ui| ui.layout.containers = previous);
    ui.pop_matrix();
}

/// Draws the popup open, and reads what is chosen in it.
fn draw_overlay<D: UiDrawer>(ui: &mut D, overlay: &mut UiOverlay, viewport: Rect2, style: &UiStyle) {
    let input = ui.ui_input();
    let padding = ui.ui_world(&UiVec::splat(style.padding));
    let anchor = overlay.anchor;
    // Where a popup of `size` goes: under its anchor, else over it. Or at its bottom right corner.
    let place = |size: Vec2| -> Rect2 {
        let below = if overlay.below { anchor.pos + vec2(0., anchor.size.y) } else { anchor.pos + anchor.size };
        let mut rect = Rect2::new(below, size);
        if rect.pos.y + size.y > viewport.pos.y + viewport.size.y && anchor.pos.y - size.y >= viewport.pos.y {
            rect.pos.y = if overlay.below { anchor.pos.y - size.y } else { anchor.pos.y + anchor.size.y - size.y };
        }
        keep_in(rect, viewport)
    };
    let mut rects: Vec<Rect2> = Vec::new();
    let owner = overlay.owner;
    match &mut overlay.kind {
        UiOverlayKind::List { items, selected, open, width } => {
            let first = place(list_size(ui, items, *width, style));
            let mut level_rect = first;
            let mut level: &[UiOverlayItem] = items;
            let mut path: Vec<usize> = Vec::new();
            let mut depth = 0;
            loop {
                rects.push(level_rect);
                let chosen = draw_list(ui, owner, level, &path, level_rect, if depth == 0 { *selected } else { None }, open.get(depth).copied(), style);
                match chosen {
                    UiListPick::Open(index) => {
                        open.truncate(depth);
                        open.push(index);
                    }
                    UiListPick::Choose(index) => {
                        let mut chosen = path.clone();
                        chosen.push(index);
                        overlay.result = Some(UiOverlayResult::Item(chosen));
                        overlay.closed = true;
                    }
                    UiListPick::None => {}
                }
                let Some(&index) = open.get(depth) else { break };
                let Some(item) = level.get(index).filter(|item| !item.children.is_empty()) else {
                    open.truncate(depth);
                    break;
                };
                // The sub menu, on the side of its item.
                let item_height = ui.ui_world(&style.list.item);
                let top = level_rect.pos.y + padding.y + list_offset(level, index, item_height, ui.ui_world(&style.line));
                let size = list_size(ui, &item.children, 0., style);
                let mut rect = Rect2::new(vec2(level_rect.pos.x + level_rect.size.x, top - padding.y), size);
                if rect.pos.x + size.x > viewport.pos.x + viewport.size.x {
                    rect.pos.x = level_rect.pos.x - size.x;
                }
                level_rect = keep_in(rect, viewport);
                path.push(index);
                level = &item.children;
                depth += 1;
            }
        }
        UiOverlayKind::Color { color, alpha } => {
            let side = ui.ui_world(&style.plot.size.y) * 1.6;
            let size = vec2(side + padding.x * 2., side * 1.45 + padding.y * 2.);
            let rect = place(size);
            rects.push(rect);
            ui.ui_paint(|theme, painter, style| theme.popup(painter, style, rect, None));
            let mut inside = ui.ui_push_container(UiContainer::new(owner.child_hint(UiID::hash_hint("color")), rect.crop_margin_intersect(padding), UiAxis::Y, false, ui_screen(viewport)));
            let picker = UiColorPicker::new(*color).with_alpha(*alpha);
            inside.ui_set_next_size(UiVec::ZERO);
            let output = inside.ui_add(picker);
            if output.value != *color {
                *color = output.value;
                overlay.result = Some(UiOverlayResult::Color(output.value));
            }
        }
        UiOverlayKind::Date { date } => {
            let side = ui.ui_world(&style.list.item) * 8.6;
            let size = vec2(side * 1.05 + padding.x * 2., side + padding.y * 2.);
            let rect = place(size);
            rects.push(rect);
            ui.ui_paint(|theme, painter, style| theme.popup(painter, style, rect, None));
            let mut inside = ui.ui_push_container(UiContainer::new(owner.child_hint(UiID::hash_hint("date")), rect.crop_margin_intersect(padding), UiAxis::Y, false, ui_screen(viewport)));
            inside.ui_set_next_size(UiVec::ZERO);
            let output = inside.ui_add(UiCalendar::new(*date));
            if output.value.changed {
                *date = output.value.date;
                overlay.result = Some(UiOverlayResult::Date(output.value.date));
                overlay.closed = output.value.picked;
            }
        }
    }
    // A press out of it closes it (but not the one that opened it).
    if input.pressed && overlay.frame != ui.with_ui(|ui| ui.memory.frame) {
        let cursor = input.cursor.unwrap_or(Vec2::splat(-1.));
        if !rects.iter().any(|rect| contains(*rect, cursor)) && !contains(anchor, cursor) {
            overlay.closed = true;
        }
    }
}

/// The whole viewport, in pixels.
pub(crate) fn ui_screen(viewport: Rect2) -> Rect2i {
    Rect2i::new(vec2i(viewport.pos.x.floor() as int, viewport.pos.y.floor() as int), vec2i(viewport.size.x.ceil() as int, viewport.size.y.ceil() as int))
}

/// The size of a popup list of `items`, at least `width` wide.
fn list_size<D: UiDrawer>(ui: &mut D, items: &[UiOverlayItem], width: float, style: &UiStyle) -> Vec2 {
    let padding = ui.ui_world(&UiVec::splat(style.padding));
    let item = ui.ui_world(&style.list.item);
    let line = ui.ui_world(&style.line);
    let (body, caption) = (ui.ui_world(&style.text.body), ui.ui_world(&style.text.caption));
    let mut widest: float = 0.;
    for entry in items.iter().filter(|entry| !entry.separator) {
        let label = ui.text_size(&entry.label, body).x;
        let shortcut = if entry.shortcut.is_empty() { 0. } else { ui.text_size(&entry.shortcut, caption).x + item };
        widest = widest.max(label + shortcut);
    }
    // A check mark on the left, an arrow on the right.
    let width = (widest + item * 2. + padding.x * 2.).max(width).max(ui.ui_world(&style.popup.width));
    vec2(width, list_offset(items, items.len(), item, line) + padding.y * 2.)
}
/// From the top of a list to its item `index`.
fn list_offset(items: &[UiOverlayItem], index: usize, item: float, line: float) -> float {
    items.iter().take(index).map(|entry| if entry.separator { line * 5. } else { item }).sum()
}

/// What was done in a popup list.
enum UiListPick {
    None,
    /// The sub menu of this item opens.
    Open(usize),
    /// This item is chosen.
    Choose(usize),
}

/// Draws the items of a popup list in `rect`, in pixels.
#[allow(clippy::too_many_arguments)]
fn draw_list<D: UiDrawer>(ui: &mut D, owner: UiID, items: &[UiOverlayItem], path: &[usize], rect: Rect2, selected: Option<usize>, open: Option<usize>, style: &UiStyle) -> UiListPick {
    let padding = ui.ui_world(&UiVec::splat(style.padding));
    let item_height = ui.ui_world(&style.list.item);
    let line = ui.ui_world(&style.line);
    let (body, caption) = (ui.ui_world(&style.text.body), ui.ui_world(&style.text.caption));
    let clip = ui.ui_current().clip;
    // The clicks don't go through it.
    let block = UiAlloc { id: item_id(owner, path).child_hint(UiID::hash_hint("popup")), outer: rect, rect, clip, align: None };
    ui.ui_interact(&block, UiSense::BLOCK);
    ui.ui_paint(|theme, painter, style| theme.popup(painter, style, rect, None));
    let mut pick = UiListPick::None;
    let mut y = rect.pos.y + padding.y;
    let mut item_path = path.to_vec();
    for (index, entry) in items.iter().enumerate() {
        if entry.separator {
            let bar = Rect2::new(vec2(rect.pos.x + padding.x, y + line * 2.), vec2(rect.size.x - padding.x * 2., line));
            ui.ui_paint(|theme, painter, style| theme.separator(painter, style, bar));
            y += line * 5.;
            continue;
        }
        let row = Rect2::new(vec2(rect.pos.x + padding.x * 0.5, y), vec2(rect.size.x - padding.x, item_height));
        item_path.push(index);
        let id = item_id(owner, &item_path);
        item_path.pop();
        let alloc = UiAlloc { id, outer: row, rect: row, clip, align: None };
        let sense = if entry.enabled { UiSense::CLICK } else { UiSense::BLOCK };
        let interaction = ui.ui_interact(&alloc, sense);
        let look = interaction.look;
        let highlighted = selected == Some(index) || open == Some(index);
        ui.ui_paint(|theme, painter, style| theme.list_item(painter, style, &look, row, highlighted));
        let text_y = y + (item_height - ui.text_size("A", body).y) / 2.;
        if let Some(checked) = entry.checked {
            let side = body * 0.7;
            let mark = Rect2::new(vec2(row.pos.x + (item_height - side) / 2., y + (item_height - side) / 2.), Vec2::splat(side));
            ui.ui_paint(|theme, painter, style| theme.checkbox(painter, style, &look, mark, if checked { 1. } else { 0. }));
        }
        let color = if entry.enabled { style.color.text } else { style.color.text_dim };
        let label_x = row.pos.x + item_height;
        ui.ui_paint(|_, painter, _| painter.paint_text(&entry.label, vec2(label_x, text_y), body, color));
        if !entry.shortcut.is_empty() {
            let width = ui.text_size(&entry.shortcut, caption).x;
            let caption_height = ui.text_size("A", caption).y;
            let right = row.pos.x + row.size.x - item_height * if entry.children.is_empty() { 0.4 } else { 1. } - width;
            ui.ui_paint(|_, painter, style| painter.paint_text(&entry.shortcut, vec2(right, y + (item_height - caption_height) / 2.), caption, style.color.text_dim));
        }
        if !entry.children.is_empty() {
            let (c, h) = (vec2(row.pos.x + row.size.x - item_height * 0.5, y + item_height / 2.), item_height * 0.18);
            ui.ui_paint(|theme, painter, style| theme.arrow(painter, style, &look, [c + vec2(-h, -h * 1.3), c + vec2(-h, h * 1.3), c + vec2(h, 0.)]));
            if (interaction.is_hot() && open != Some(index)) || interaction.is_clicked() {
                pick = UiListPick::Open(index);
            }
        } else if interaction.is_clicked() && entry.enabled {
            pick = UiListPick::Choose(index);
        } else if interaction.is_hot() && open.is_some() && matches!(pick, UiListPick::None) {
            // Over another item: the sub menu open closes.
            pick = UiListPick::Open(usize::MAX);
        }
        y += item_height;
    }
    pick
}
