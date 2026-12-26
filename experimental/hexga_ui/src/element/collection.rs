use super::*;

/// Items with the same fields. The code draws a field of an item, a [`UiCollectionLook`] says how they are put together: a table
/// with a header, rows, or cards.
///
/// ```ignore
/// let output = UiCollection::new(&["Name", "Size"], files.len()).with_selected(selected).show(ui, |ui, item, field| {
///     match field {
///         0 => ui.ui_text(&files[order[item]].name),
///         _ => ui.ui_text(files[order[item]].size),
///     };
/// });
/// selected = output.value.clicked.or(selected);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiCollection<'a> {
    /// The fields, in a table with this size, the number of items, the selected one...
    pub table: UiTable<'a>,
    /// `None`: the one of the style ([`UiLooks::collection`]).
    pub look: Option<UiCollectionLook>,
}
impl<'a> UiCollection<'a> {
    pub const fn new(fields: &'a [&'a str], items: usize) -> Self {
        Self { table: UiTable::new(fields, items), look: None }
    }
    pub const fn with_selected(self, selected: Option<usize>) -> Self {
        Self { table: self.table.with_selected(selected), ..self }
    }
    /// The share of the width of each field, in a row.
    pub const fn with_widths(self, widths: &'a [float]) -> Self {
        Self { table: self.table.with_widths(widths), ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { table: self.table.with_size(size), ..self }
    }
    pub const fn with_look(self, look: UiCollectionLook) -> Self {
        Self { look: Some(look), ..self }
    }

    /// Draws it: `field` draws the field of an item (only for the visible items). The order chosen in the table is kept when the
    /// look changes.
    pub fn show<D: UiDrawer>(&self, ui: &mut D, field: impl FnMut(&mut D, usize, usize)) -> UiOutput<UiTabled> {
        match ui.ui_look_of(self.look) {
            UiCollectionLook::Table => self.table.show(ui, field),
            UiCollectionLook::Rows => self.table.with_header(false).show(ui, field),
            UiCollectionLook::Cards => self.cards(ui, field),
        }
    }

    fn cards<D: UiDrawer>(&self, ui: &mut D, mut field: impl FnMut(&mut D, usize, usize)) -> UiOutput<UiTabled> {
        let fields = self.table.columns;
        let id = ui.ui_next_id();
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let mut area = ui.ui_scroll_area(self.table.size);
        let mut output = UiTabled { sort: UiTable::kept_sort(&mut *area, id), ..Default::default() };
        let room = area.ui_current().rect;
        let (item, padding, gap) = (area.ui_world(&style.list.item), area.ui_world(&style.padding), area.ui_world(&style.margin.x) * 2.);
        let height = item * fields.len() as float + padding * 2.;
        // As many side by side as it fits.
        let columns = Ord::max(((room.size.x + gap) / (item * 7. + gap)).floor() as usize, 1);
        let width = (room.size.x - gap * (columns - 1) as float) / columns as float;
        let lines = self.table.rows.div_ceil(columns);
        area.ui_set_margin_coef(0.);
        let all = area.ui_alloc(UiVec::new(UiFloat::ZERO, UiFloat::value((lines as float * (height + gap)).max(0.0001))));
        for index in 0..self.table.rows {
            let (column, line) = (index % columns, index / columns);
            let down = line as float * (height + gap);
            let top = if y_up { all.rect.pos.y + all.rect.size.y - down - height } else { all.rect.pos.y + down };
            let rect = Rect2::new(vec2(all.rect.pos.x + column as float * (width + gap), top), vec2(width, height));
            let card = UiAlloc { id: id.child_hint(UiID::hash_hint(&("row", index))), outer: rect, rect, clip: area.ui_clip_of(rect, all.clip), align: None };
            if !card.is_visible() {
                continue;
            }
            let interaction = area.ui_interact(&card, UiSense::CLICK);
            if interaction.is_clicked() {
                output.clicked = Some(index);
            }
            if interaction.double_clicked {
                output.opened = Some(index);
            }
            let (look, selected) = (interaction.look, self.table.selected == Some(index));
            {
                let mut clip = area.ui_clip(card.clip);
                clip.ui_paint(|theme, ui, style| {
                    theme.button(ui, style, &UiLook { hover: 0., active: false, ..look }, rect);
                    theme.list_item(ui, style, &look, rect, selected);
                });
            }
            let inner = rect.crop_margin_intersect(Vec2::splat(padding));
            for (at, name) in fields.iter().enumerate() {
                let down = at as float * item;
                let row = Rect2::new(vec2(inner.pos.x, if y_up { inner.pos.y + inner.size.y - down - item } else { inner.pos.y + down }), vec2(inner.size.x, item));
                // The first field is the name of the item: its own name would say nothing.
                let label = if at == 0 { 0. } else { row.size.x * 0.4 };
                if at > 0 {
                    let label = Rect2::new(row.pos, vec2(label, item));
                    draw_content(&mut *area, card.id, label, card.clip, UiAlign::LEFT, &UiText::caption(*name));
                }
                let value = Rect2::new(vec2(row.pos.x + label, row.pos.y), vec2(row.size.x - label, item));
                let clip = area.ui_clip_of(value, card.clip);
                let mut scope = area.ui_push_container(UiContainer::new(card.id.child(at as u32), value, UiAxis::X, y_up, clip));
                scope.ui_set_margin_coef(0.);
                field(&mut *scope, index, at);
            }
        }
        let rect = area.rect();
        drop(area);
        UiOutput::new(output, id, rect)
    }
}
