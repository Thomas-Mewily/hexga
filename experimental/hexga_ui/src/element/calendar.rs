use super::*;

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// What a [`UiCalendar`] or a [`UiDatePicker`] did in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiDatePicked {
    /// The date selected.
    pub date: Date,
    /// [`Self::date`] changed.
    pub changed: bool,
    /// A day was clicked, or a date was typed then `Enter` (not only the month shown changed): its popup closes.
    pub picked: bool,
}

/// The days of a month, to pick one, and the date to type: `2026-12-25`, also with `/`, `.` or a space instead of `-`, or without
/// them (`20261225`). `Enter` picks it. Under it: its name with arrows to the previous and the next month, the days of the week, and 6 weeks.
/// The selected date is highlighted. The days of the months around it are dimmed, and can be picked too.
///
/// [`UiDatePicker`] is a button that opens it in a popup.
///
/// ```ignore
/// date = ui.ui_add(UiCalendar::new(date)).value.date;
/// // A button that opens it:
/// ui.ui_date(&mut date);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiCalendar {
    pub date: Date,
    /// `None`: a cell of [`UiListStyle::item`] for each day. A side of `0` takes all the remaining space.
    pub size: Option<UiVec>,
}
impl UiCalendar {
    pub const fn new(date: Date) -> Self {
        Self { date, size: None }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }

    /// The height of the date to type, with the space under it.
    pub(crate) fn field_height<D: UiDrawer>(ui: &mut D) -> float {
        let style = ui.ui_style();
        ui.ui_world(&style.field.size.y) + ui.ui_world(&style.margin).y
    }
    /// The date typed, in the field `rect`. `focus`: it takes the keys, and what is typed replaces the date.
    fn show_field<D: UiDrawer>(&self, ui: &mut D, id: UiID, rect: Rect2, focus: bool) -> UiDatePicked {
        let mut picked = UiDatePicked { date: self.date, changed: false, picked: false };
        let field = ui.ui_id(("date", id)).ui_next_id();
        // While it is typed, its text is kept: it may not be a date yet.
        let mut text = ui.with_ui(|ui| ui.memory.texts.remove(&field)).unwrap_or_else(|| self.date.to_string());
        if focus {
            let mut edit = UiTextEdit::new(field, &text);
            edit.select_all(&text);
            ui.ui_set_focus(Some(field)).with_ui(|ui| ui.memory.edit = Some(edit));
        }
        ui.ui_id(("date", id)).ui_set_next_world(Some(rect)).ui_set_margin_coef(0.);
        let filter: fn(char) -> bool = |c| c.is_ascii_digit() || matches!(c, '-' | '/' | '.' | ' ');
        let edited = UiTextInput::new().with_placeholder("yyyy-mm-dd").with_filter(filter).with_max_chars(10).show(ui, &mut text).value;
        if edited.focused {
            if (edited.changed || edited.submitted)
                && let Some(date) = parse_date(&text)
            {
                picked = UiDatePicked { date, changed: date != self.date, picked: edited.submitted };
            }
            ui.with_ui(|ui| ui.memory.texts.insert(field, text));
        }
        picked
    }
}

/// A date typed: the year (4 digits), the month and the day, with `-`, `/`, `.` or a space between them, or without them.
fn parse_date(text: &str) -> Option<Date> {
    let text = text.trim();
    if text.len() == 8 && text.bytes().all(|b| b.is_ascii_digit()) {
        return format!("{}-{}-{}", &text[..4], &text[4..6], &text[6..]).parse().ok();
    }
    text.replace(['-', '/', '.', ' '], "-").parse().ok()
}

/// The year and the month (`1` to `12`) of a month counted from the year `0`.
const fn month_of(index: i32) -> (i32, u8) {
    (index.div_euclid(12), (index.rem_euclid(12) + 1) as u8)
}

impl<D: UiDrawer> Drawable<D> for UiCalendar {
    type Output = UiOutput<UiDatePicked>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        self.show(ui, false)
    }
}
impl UiCalendar {
    /// `focus`: the date to type takes the keys (it was just opened).
    pub(crate) fn show<D: UiDrawer>(&self, ui: &mut D, focus: bool) -> UiOutput<UiDatePicked> {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, whole) = (alloc.id, alloc.rect);
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;

        // From the top: the date to type, then the month.
        let field = ui.ui_world(&style.field.size.y).min(whole.size.y * 0.2);
        let under = (whole.size.y - Self::field_height(ui).min(whole.size.y * 0.25)).max(0.);
        let field_rect = Rect2::new(vec2(whole.pos.x, if y_up { whole.pos.y + whole.size.y - field } else { whole.pos.y }), vec2(whole.size.x, field));
        let rect = Rect2::new(vec2(whole.pos.x, if y_up { whole.pos.y } else { whole.pos.y + whole.size.y - under }), vec2(whole.size.x, under));
        let mut picked = self.show_field(ui, id, field_rect, focus);

        // The month shown is kept: the arrows change it, not the date.
        let month_id = id.child_hint(UiID::hash_hint("month"));
        let selected = self.date.year * 12 + self.date.month as i32 - 1;
        let mut shown = ui.with_ui(|ui| ui.memory.numbers.get(&month_id).map(|month| *month as i32)).unwrap_or(selected);
        if picked.changed {
            shown = picked.date.year * 12 + picked.date.month as i32 - 1;
        }
        // What is shown, kept too: the days of the month (`0`), the months of its year (`1`), or 12 years around it (`2`). A click
        // on the title goes from one to the next, a click on a year or on a month goes back.
        let view_id = id.child_hint(UiID::hash_hint("view"));
        let mut view = ui.with_ui(|ui| ui.memory.numbers.get(&view_id).map(|view| Ord::min(*view as u8, 2))).unwrap_or(0);

        // From the top: the month, the days of the week, the 6 weeks.
        let header = rect.size.y / 8.5;
        let week = (rect.size.y - header * 2.5) / 6.;
        let row = |top: float, height: float| Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y + rect.size.y - top - height } else { rect.pos.y + top }), vec2(rect.size.x, height));
        let title = row(0., header);
        let text_size = (header * 0.8).min(ui.ui_world(&style.text.body));
        let centered = |ui: &mut D, text: &str, center: Vec2, size: float| {
            let width = ui.text_size(text, size).x;
            vec2(center.x - width / 2., text_top(&*ui, center.y, size, y_up))
        };

        // The arrows.
        for (index, (side, delta)) in [(0., -1), (1., 1)].into_iter().enumerate() {
            let button = Rect2::new(vec2(title.pos.x + side * (title.size.x - header), title.pos.y), Vec2::splat(header));
            let button_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint(&("arrow", index))), outer: button, rect: button, clip: ui.ui_clip_of(button, alloc.clip), align: None };
            let interaction = ui.ui_interact(&button_alloc, UiSense::CLICK);
            ui.ui_cursor_over(&interaction, UiCursor::Pointer);
            if interaction.is_clicked() {
                // A month, a year, or 12 years.
                shown += delta * [1, 12, 144][view as usize];
            }
            if button_alloc.is_visible() {
                let look = interaction.look;
                let (c, h) = (button.center(), header * 0.16);
                let d = delta as float;
                let mut clip = ui.ui_clip(button_alloc.clip);
                clip.ui_paint(|theme, ui, style| {
                    theme.list_item(ui, style, &look, button.crop_margin_intersect(Vec2::splat(header * 0.1)), false);
                    theme.arrow(ui, style, &look, [c + vec2(-h * d, -h * 1.4), c + vec2(-h * d, h * 1.4), c + vec2(h * d, 0.)]);
                });
            }
        }
        // The title, between the arrows: to choose a month, then a year.
        let name_rect = Rect2::new(vec2(title.pos.x + header, title.pos.y), vec2((title.size.x - header * 2.).max(0.), header));
        let name_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint("title")), outer: name_rect, rect: name_rect, clip: ui.ui_clip_of(name_rect, alloc.clip), align: None };
        let name_interaction = ui.ui_interact(&name_alloc, UiSense::CLICK);
        if view < 2 {
            ui.ui_cursor_over(&name_interaction, UiCursor::Pointer);
            if name_interaction.is_clicked() {
                view += 1;
            }
        }
        let (year, month) = month_of(shown);
        let page = year.div_euclid(12) * 12;

        // The months or the years: 3 columns, 4 rows, under the title.
        let drawn = view;
        let tile = vec2(rect.size.x / 3., (rect.size.y - header * 1.25) / 4.);
        let mut tiles = [(0i32, false, UiLook::default(), Rect2::ZERO); 12];
        if drawn > 0 {
            for (k, slot) in tiles.iter_mut().enumerate() {
                let line = row(header * 1.25 + (k / 3) as float * tile.y, tile.y);
                let tile_rect = Rect2::new(vec2(rect.pos.x + (k % 3) as float * tile.x, line.pos.y), tile);
                let tile_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint(&("tile", k))), outer: tile_rect, rect: tile_rect, clip: ui.ui_clip_of(tile_rect, alloc.clip), align: None };
                let interaction = ui.ui_interact(&tile_alloc, UiSense::CLICK);
                ui.ui_cursor_over(&interaction, UiCursor::Pointer);
                let (value, selected) = if drawn == 1 { (k as i32, year == self.date.year && k as i32 + 1 == self.date.month as i32) } else { (page + k as i32, page + k as i32 == self.date.year) };
                if interaction.is_clicked() {
                    // A month: its days. A year: its months.
                    (shown, view) = if drawn == 1 { (year * 12 + value, 0) } else { (value * 12 + month as i32 - 1, 1) };
                }
                *slot = (value, selected, interaction.look, tile_rect);
            }
        }

        // The days.
        let first = Date::new(year, month, 1).map_or(0, |date| date.weekday() as i32);
        let days = days_in_month(year, month) as i32;
        let (previous_year, previous_month) = month_of(shown - 1);
        let (next_year, next_month) = month_of(shown + 1);
        let previous_days = days_in_month(previous_year, previous_month) as i32;
        let cell = vec2(rect.size.x / 7., week);
        let mut cells = [(Date::default(), false, UiLook::default(), Rect2::ZERO); 42];
        // Only in the view of the days: else they are not drawn, and not clicked.
        for (k, slot) in cells.iter_mut().enumerate().filter(|_| drawn == 0) {
            let n = k as i32 - first + 1;
            let (date, inside) = if n < 1 {
                (Date { year: previous_year, month: previous_month, day: (previous_days + n) as u8 }, false)
            } else if n > days {
                (Date { year: next_year, month: next_month, day: (n - days) as u8 }, false)
            } else {
                (Date { year, month, day: n as u8 }, true)
            };
            let line = row(header * 2.5 + (k / 7) as float * week, week);
            let day_rect = Rect2::new(vec2(rect.pos.x + (k % 7) as float * cell.x, line.pos.y), cell);
            let day_alloc = UiAlloc { id: id.child(k as u32), outer: day_rect, rect: day_rect, clip: ui.ui_clip_of(day_rect, alloc.clip), align: None };
            let interaction = ui.ui_interact(&day_alloc, UiSense::CLICK);
            ui.ui_cursor_over(&interaction, UiCursor::Pointer);
            if interaction.is_clicked() {
                picked = UiDatePicked { date, changed: date != self.date, picked: true };
                if !inside {
                    shown = date.year * 12 + date.month as i32 - 1;
                }
            }
            *slot = (date, inside, interaction.look, day_rect);
        }
        ui.with_ui(|ui| ui.memory.numbers.insert(month_id, shown as float));
        ui.with_ui(|ui| ui.memory.numbers.insert(view_id, view as float));

        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            let look = clip.ui_look(&alloc);
            if drawn < 2 {
                let (name_look, inset) = (name_interaction.look, name_rect.crop_margin_intersect(Vec2::splat(header * 0.1)));
                clip.ui_paint(|theme, ui, style| theme.list_item(ui, style, &name_look, inset, false));
            }
            let name = match drawn {
                0 => clip.ui_str(ui_format!("{} {}", MONTHS[(month - 1) as usize], year)),
                1 => clip.ui_str(year),
                _ => clip.ui_str(ui_format!("{} - {}", page, page + 11)),
            };
            clip.with_ui_str(name, |clip, name| {
                let pos = centered(clip, name, title.center(), text_size);
                clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Body, name, pos, text_size));
            });
            for (value, selected, look, tile_rect) in tiles.into_iter().filter(|_| drawn > 0) {
                let inset = tile_rect.crop_margin_intersect(Vec2::splat(tile.x.min(tile.y) * 0.06));
                clip.ui_paint(|theme, ui, style| theme.list_item(ui, style, &look, inset, selected));
                let label = if drawn == 1 { clip.ui_str(&MONTHS[value as usize][..3]) } else { clip.ui_str(value) };
                clip.with_ui_str(label, |clip, label| {
                    let pos = centered(clip, label, tile_rect.center(), text_size);
                    clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Body, label, pos, text_size));
                });
            }
            let weekdays = row(header, header * 1.5);
            for (i, weekday) in WEEKDAYS.iter().enumerate().filter(|_| drawn == 0) {
                let center = vec2(rect.pos.x + (i as float + 0.5) * cell.x, weekdays.center().y);
                let pos = centered(&mut *clip, weekday, center, text_size * 0.85);
                clip.ui_paint(|theme, ui, style| theme.hint_text(ui, style, &look, weekday, pos, text_size * 0.85));
            }
            for (date, inside, look, day_rect) in cells.into_iter().filter(|_| drawn == 0) {
                let selected = date == picked.date;
                let inset = day_rect.crop_margin_intersect(Vec2::splat(cell.x.min(cell.y) * 0.06));
                clip.ui_paint(|theme, ui, style| theme.list_item(ui, style, &look, inset, selected));
                let number = clip.ui_str(date.day);
                clip.with_ui_str(number, |clip, number| {
                    let pos = centered(clip, number, day_rect.center(), text_size);
                    clip.ui_paint(|theme, ui, style| {
                        if inside {
                            theme.text(ui, style, &look, UiTextKind::Body, number, pos, text_size);
                        } else {
                            theme.hint_text(ui, style, &look, number, pos, text_size);
                        }
                    });
                });
            }
        }
        UiOutput::new(picked, id, whole)
    }
}
impl<D: UiDrawer> UiElement<D> for UiCalendar {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        if let Some(size) = self.size {
            return size;
        }
        let item = ui.ui_style().list.item;
        let item = ui.ui_world(&item);
        UiFloat::value_vec(vec2(item * 7. * 1.2, item * 8.5 + Self::field_height(ui)))
    }
}

/// A button of a date: a click opens a [`UiCalendar`] in a popup under it, closed when a day is picked. The
/// date can be typed as soon as it is open, then `Enter`. Gives the new date.
///
/// ```ignore
/// date = ui.ui_add(UiDatePicker::new(date)).value.date;
/// // The same:
/// ui.ui_date(&mut date);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiDatePicker {
    pub date: Date,
}
impl UiDatePicker {
    pub const fn new(date: Date) -> Self {
        Self { date }
    }
}
impl<D: UiDrawer> Drawable<D> for UiDatePicker {
    type Output = UiOutput<UiDatePicked>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let text = ui.ui_str(self.date);
        let button = ui.ui_add(UiButton::new(UiText::new(text)));
        let mut picked = UiDatePicked { date: self.date, changed: false, picked: false };
        if let Some(UiOverlayResult::Date(date)) = ui.with_ui(|ui| ui.memory.take_overlay_result(button.id)) {
            // While it is typed, its popup stays open.
            let picked_now = !ui.with_ui(|ui| ui.memory.is_overlay_of(button.id));
            picked = UiDatePicked { date, changed: date != self.date, picked: picked_now };
        }
        if button.is_clicked() {
            let anchor = ui.ui_rect_to_pixel(button.rect);
            let date = picked.date;
            ui.with_ui(|ui| {
                if ui.memory.is_overlay_of(button.id) {
                    ui.memory.overlay = None;
                } else {
                    ui.memory.open_overlay(button.id, anchor, true, UiOverlayKind::Date { date });
                }
            });
        }
        button.map(|_| picked)
    }
}
impl<D: UiDrawer> UiElement<D> for UiDatePicker {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let text = ui.ui_str(self.date);
        UiButton::new(UiText::new(text)).ui_size(ui)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_typed_in_several_ways() {
        let date = Date::new(2027, 1, 31);
        for text in ["2027-01-31", "2027-1-31", "2027/01/31", "2027.1.31", "2027 01 31", "20270131", " 2027-01-31 "] {
            assert_eq!(parse_date(text), date, "{text}");
        }
        for text in ["", "2027", "2027-01", "2027-02-30", "31/01/2027", "20271301", "27-01-31"] {
            assert_eq!(parse_date(text), None, "{text}");
        }
    }
}
