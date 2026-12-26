use super::*;

/// What a [`UiTable`] gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiTabled {
    /// The column the rows are sorted by, and if it is from the smallest (a click on its header changes it). The table doesn't
    /// sort the rows: sort them by it.
    pub sort: Option<(usize, bool)>,
    /// The row clicked in this frame.
    pub clicked: Option<usize>,
    /// The row double clicked in this frame (ex: to open a file).
    pub opened: Option<usize>,
}

/// Rows and columns with a header: a click on the header of a column sorts by it, the bars between the headers resize the
/// columns. The rows scroll with the wheel, a finger and the bar on the right, and only the visible ones are drawn: `cell` draws the cell
/// of a row and a column, in its own container.
///
/// ```ignore
/// let table = UiTable::new(&["Name", "Size", "Date"], files.len()).with_selected(selected);
/// let output = table.show(ui, |ui, row, column| {
///     let file = &files[order[row]];
///     match column {
///         0 => ui.ui_text(&file.name),
///         1 => ui.ui_text(file.size),
///         _ => ui.ui_text(file.date),
///     };
/// });
/// selected = output.value.clicked.or(selected);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTable<'a> {
    /// The name of each column, in its header.
    pub columns: &'a [&'a str],
    /// The number of rows.
    pub rows: usize,
    /// The row highlighted.
    pub selected: Option<usize>,
    /// The share of the width of each column at first (they are then resized). Empty: the same for all.
    pub widths: &'a [float],
    /// The height of a row. `None`: [`UiListStyle::item`].
    pub row_height: Option<UiFloat>,
    /// The names of the columns, to sort by them and to resize them.
    pub header: bool,
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
}
impl<'a> UiTable<'a> {
    pub const fn new(columns: &'a [&'a str], rows: usize) -> Self {
        Self { columns, rows, selected: None, widths: &[], row_height: None, header: true, size: UiVec::ZERO }
    }
    pub const fn with_selected(self, selected: Option<usize>) -> Self {
        Self { selected, ..self }
    }
    pub const fn with_widths(self, widths: &'a [float]) -> Self {
        Self { widths, ..self }
    }
    pub const fn with_row_height(self, row_height: UiFloat) -> Self {
        Self { row_height: Some(row_height), ..self }
    }
    pub const fn with_header(self, header: bool) -> Self {
        Self { header, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
    }

    fn sort_id(id: UiID) -> UiID {
        id.child_hint(UiID::hash_hint("sort"))
    }
    /// The column the table `id` is sorted by, kept from its previous frames.
    pub(crate) fn kept_sort<D: UiDrawer>(ui: &mut D, id: UiID) -> Option<(usize, bool)> {
        ui.with_ui(|ui| ui.memory.numbers.get(&Self::sort_id(id)).copied()).map(|sort| (sort.abs() as usize - 1, sort > 0.))
    }

    /// Draws it: `cell` draws the cell of a row and a column (only for the visible rows).
    pub fn show<D: UiDrawer>(&self, ui: &mut D, mut cell: impl FnMut(&mut D, usize, usize)) -> UiOutput<UiTabled> {
        let alloc = ui.ui_alloc(self.size);
        let (id, rect) = (alloc.id, alloc.rect);
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let row_height = ui.ui_world(&self.row_height.unwrap_or(style.list.item)).max(0.0001);
        let bar = ui.ui_world(&style.scroll.bar);
        let text_size = ui.ui_world(&style.text.body).min(row_height * 0.8);
        let columns = Ord::max(self.columns.len(), 1);
        let mut output = UiTabled::default();

        // The sort, and the widths of the columns (their shares), are kept.
        let sort_id = Self::sort_id(id);
        output.sort = Self::kept_sort(ui, id);
        let width_id = |column: usize| id.child_hint(UiID::hash_hint(&("width", column)));
        let mut shares: Vec<float> = (0..columns).map(|c| ui.with_ui(|ui| ui.memory.numbers.get(&width_id(c)).copied()).unwrap_or_else(|| self.widths.get(c).copied().unwrap_or(1.))).collect();
        let total: float = shares.iter().sum::<float>().max(0.0001);
        shares.iter_mut().for_each(|share| *share /= total);

        let top = |offset: float, height: float| Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y + rect.size.y - offset - height } else { rect.pos.y + offset }), vec2(rect.size.x, height));
        let header_height = if self.header { row_height } else { 0. };
        let body_height = (rect.size.y - header_height).max(0.);
        let content = self.rows as float * row_height;
        let scrolled = content > body_height;
        ui.ui_interact(&alloc, UiSense::SCROLL.with_pan(UiFingerAxes::new(false, scrolled)));
        let width = rect.size.x - if scrolled { bar } else { 0. };
        let column_x = |shares: &[float], column: usize| rect.pos.x + shares[..column].iter().sum::<float>() * width;

        // The header: a click sorts, a bar between two columns resizes them.
        let header = top(0., row_height);
        let input = ui.ui_input();
        let cursor = input.cursor.map(|cursor| ui.ui_pixel_to_world(cursor));
        for column in 0..if self.header { self.columns.len() } else { 0 } {
            let x = column_x(&shares, column);
            let cell_rect = Rect2::new(vec2(x, header.pos.y), vec2(shares[column] * width, row_height));
            let cell_alloc = UiAlloc { id: id.child(column as u32), outer: cell_rect, rect: cell_rect, clip: ui.ui_clip_of(cell_rect, alloc.clip), align: None };
            let interaction = ui.ui_interact(&cell_alloc, UiSense::CLICK);
            ui.ui_cursor_over(&interaction, UiCursor::Pointer);
            if interaction.is_clicked() {
                output.sort = match output.sort {
                    Some((sorted, true)) if sorted == column => Some((column, false)),
                    Some((sorted, false)) if sorted == column => None,
                    _ => Some((column, true)),
                };
            }
            if cell_alloc.is_visible() {
                let look = interaction.look;
                let name = self.columns[column];
                let mut clip = ui.ui_clip(cell_alloc.clip);
                let arrow = match output.sort {
                    Some((sorted, ascending)) if sorted == column => Some(ascending),
                    _ => None,
                };
                let top = text_top(&*clip, cell_rect.center().y, text_size, y_up);
                clip.ui_paint(|theme, ui, style| {
                    theme.list_item(ui, style, &look, cell_rect, arrow.is_some());
                    let pos = vec2(cell_rect.pos.x + text_size * 0.4, top);
                    theme.text(ui, style, &look, UiTextKind::Body, name, pos, text_size);
                    if let Some(ascending) = arrow {
                        let (c, h) = (vec2(cell_rect.pos.x + cell_rect.size.x - text_size * 0.6, cell_rect.center().y), text_size * 0.2);
                        let up = if ascending == y_up { h } else { -h };
                        theme.arrow(ui, style, &look, [c + vec2(-h * 1.4, -up), c + vec2(h * 1.4, -up), c + vec2(0., up)]);
                    }
                });
            }
            // The bar on its right.
            if column + 1 < self.columns.len() {
                let handle = Rect2::new(vec2(x + shares[column] * width - text_size * 0.2, header.pos.y), vec2(text_size * 0.4, row_height));
                let handle_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint(&("resize", column))), outer: handle, rect: handle, clip: ui.ui_clip_of(handle, alloc.clip), align: None };
                let interaction = ui.ui_interact(&handle_alloc, UiSense::DRAG);
                ui.ui_cursor_over(&interaction, UiCursor::ColResize);
                if interaction.is_down()
                    && let Some(cursor) = cursor
                {
                    let pair = shares[column] + shares[column + 1];
                    let first = ((cursor.x - x) / width.max(0.0001)).clamp(pair * 0.1, pair * 0.9);
                    shares[column] = first;
                    shares[column + 1] = pair - first;
                }
                if handle_alloc.is_visible() {
                    let look = interaction.look;
                    let mut clip = ui.ui_clip(handle_alloc.clip);
                    clip.ui_paint(|theme, ui, style| {
                        let line = ui.ui_world(&style.line);
                        theme.separator(ui, style, Rect2::new(vec2(handle.center().x - line / 2., handle.pos.y), vec2(line * (1. + look.hover), handle.size.y)));
                    });
                }
            }
        }
        ui.with_ui(|ui| {
            for (column, share) in shares.iter().enumerate() {
                ui.memory.numbers.insert(width_id(column), *share);
            }
            match output.sort {
                Some((column, ascending)) => ui.memory.numbers.insert(sort_id, (column + 1) as float * if ascending { 1. } else { -1. }),
                None => ui.memory.numbers.remove(&sort_id),
            };
        });

        // The rows: scrolled by the wheel, and by the bar.
        let max = (content - body_height).max(0.);
        let mut offset = ui.with_ui(|ui| ui.memory.positions.get(&id).map(|offset| offset.y)).unwrap_or(0.);
        if ui.with_ui(|ui| ui.memory.scroll_hot == Some(id)) {
            offset -= input.wheel.y * row_height * 3.;
        }
        if let Some(UiGesture { scroll, .. }) = ui.ui_gesture(id) {
            offset -= if y_up { -scroll.y } else { scroll.y };
            ui.with_ui(|ui| ui.memory.stop_fling(id, true, offset <= 0. || offset >= max));
        }
        let body = top(header_height, body_height);
        if scrolled {
            let track = Rect2::new(vec2(rect.pos.x + width, body.pos.y), vec2(bar, body.size.y));
            let thumb_length = (track.size.y * body_height / content).max(bar).min(track.size.y);
            let track_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint("bar")), outer: track, rect: track, clip: ui.ui_clip_of(track, alloc.clip), align: None };
            let interaction = ui.ui_interact(&track_alloc, UiSense::DRAG);
            ui.ui_cursor_drag(&interaction);
            if interaction.is_down()
                && let Some(cursor) = cursor
            {
                let along = if y_up { track.pos.y + track.size.y - cursor.y } else { cursor.y - track.pos.y };
                offset = ((along - thumb_length / 2.) / (track.size.y - thumb_length).max(0.0001)) * max;
            }
            offset = offset.clamp(0., max);
            let start = if max > 0. { offset / max * (track.size.y - thumb_length) } else { 0. };
            let thumb = Rect2::new(vec2(track.pos.x, if y_up { track.pos.y + track.size.y - start - thumb_length } else { track.pos.y + start }), vec2(bar, thumb_length));
            if track_alloc.is_visible() {
                let look = interaction.look;
                let mut clip = ui.ui_clip(track_alloc.clip);
                clip.ui_paint(|theme, ui, style| theme.scrollbar(ui, style, &look, track, thumb));
            }
        }
        let offset = offset.clamp(0., max);
        ui.with_ui(|ui| ui.memory.positions.insert(id, vec2(0., offset)));
        // While the ui is searched, the rows around the visible ones are drawn too.
        let view = Rect2::new(body.pos, vec2(width, body.size.y));
        ui.ui_find_area(id, view, None);
        let around = if ui.with_ui(|ui| ui.memory.find.as_ref().is_some_and(UiFind::is_searching)) { UiFind::ELEMENTS } else { 0 };
        let body_clip = ui.ui_clip_of(view, alloc.clip);
        let first = (offset / row_height).floor() as usize;
        let visible = (body_height / row_height).ceil() as usize + 1;
        for row in first.saturating_sub(around)..Ord::min(self.rows, first + visible + around) {
            let row_rect = Rect2::new(vec2(rect.pos.x, if y_up { body.pos.y + body.size.y - (row as float * row_height - offset) - row_height } else { body.pos.y + row as float * row_height - offset }), vec2(width, row_height));
            let row_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint(&("row", row))), outer: row_rect, rect: row_rect, clip: ui.ui_clip_of(row_rect, body_clip), align: None };
            let interaction = ui.ui_interact(&row_alloc, UiSense::CLICK);
            if interaction.is_clicked() {
                output.clicked = Some(row);
            }
            if interaction.double_clicked {
                output.opened = Some(row);
            }
            if row_alloc.is_visible() {
                let look = interaction.look;
                let selected = self.selected == Some(row);
                let mut clip = ui.ui_clip(row_alloc.clip);
                clip.ui_paint(|theme, ui, style| theme.list_item(ui, style, &look, row_rect, selected));
            }
            for column in 0..self.columns.len() {
                let cell_rect = Rect2::new(vec2(column_x(&shares, column) + text_size * 0.4, row_rect.pos.y), vec2((shares[column] * width - text_size * 0.4).max(0.), row_height));
                let clip = ui.ui_clip_of(cell_rect, row_alloc.clip);
                let mut scope = ui.ui_push_container(UiContainer::new(row_alloc.id.child(column as u32), cell_rect, UiAxis::X, y_up, clip));
                scope.ui_set_margin_coef(0.);
                cell(&mut *scope, row, column);
            }
        }
        ui.with_ui(|ui| ui.memory.find.as_mut().map(UiFind::end_area));
        UiOutput::new(output, id, rect)
    }
}
