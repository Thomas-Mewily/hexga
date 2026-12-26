use super::*;

/// How a [`UiScrollList`] places its elements.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiScrollLayout {
    /// One after the other along this axis, scrolled along it.
    Line(UiSeparatorAxis),
    /// In cells, as many in a row as it fits, scrolled by rows.
    Grid,
}
impl Default for UiScrollLayout {
    fn default() -> Self {
        Self::Line(UiSeparatorAxis::Current)
    }
}

/// A scrolled list of the elements of an iterator, all in a slot of the same size: only the visible ones are made and drawn.
/// The others are skipped (with [`Iterator::skip`]), so it can be as long as wanted: `0..1_000_000` skips in no time.
///
/// Each visible element is made by a function, with its index: it draws one element in its slot (the next one is placed there,
/// with its made margin). Its id is made from its index: it is kept while it scrolls.
///
/// The wheel scrolls it while the cursor is over it, a finger too, and a scroll bar can be dragged. Its scroll is kept by the drawer: get and set
/// it with [`UiDrawer::ui_scroll`] and [`UiDrawer::ui_set_scroll`], from the id in its [`UiOutput`].
///
/// ```ignore
/// let list = UiScrollList::new(0..1_000_000, UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.05)));
/// let output = ui.ui_scroll_list(&list, |ui, i, _| ui.ui_button(ui_format!("Item {i}")));
/// for (i, button) in output.value {
///     if button.is_clicked() {
///         selected = i;
///     }
/// }
/// // Back to the first one.
/// let mut scroll = ui.ui_scroll(output.id).unwrap_or_default();
/// ui.ui_set_scroll(output.id, *scroll.scroll_to(UiScrollPos::ZERO));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiScrollList<I> {
    /// Cloned at each draw: ex: a range, an iterator over references.
    pub items: I,
    /// The slot of each element. A side of `0` takes all the side of the list.
    pub item_size: UiVec,
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
    pub layout: UiScrollLayout,
    /// The number of elements: `None` asks the iterator ([`Iterator::size_hint`]).
    pub len: Option<usize>,
    /// How it scrolls. `None`: the one it has (see [`UiDrawer::ui_set_scroll`]), the one of the [`UiScrollStyle`] at first.
    pub param: Option<UiScrollParam>,
    /// The element kept in view when the layout changes (the size of the list, its number of columns, its slots...), if it was
    /// visible: ex: the selected one. Else, the element in the middle of the view stays there.
    pub focus: Option<usize>,
}
impl<I> UiScrollList<I> {
    /// In all the remaining space, along the axis of the current container.
    pub const fn new(items: I, item_size: UiVec) -> Self {
        Self { items, item_size, size: UiVec::ZERO, layout: UiScrollLayout::Line(UiSeparatorAxis::Current), len: None, param: None, focus: None }
    }
    /// The element kept in view when the layout changes, if it was visible: ex: the selected one. See [`Self::focus`].
    pub fn with_focus(self, focus: Option<usize>) -> Self {
        Self { focus, ..self }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
    }
    /// One after the other along `axis`.
    pub fn with_axis(self, axis: UiSeparatorAxis) -> Self {
        Self { layout: UiScrollLayout::Line(axis), ..self }
    }
    /// In cells of `item_size`, as many in a row as it fits, scrolled by rows.
    pub fn grid(self) -> Self {
        Self { layout: UiScrollLayout::Grid, ..self }
    }
    pub fn with_len(self, len: usize) -> Self {
        Self { len: Some(len), ..self }
    }
    pub fn with_param(self, param: UiScrollParam) -> Self {
        Self { param: Some(param), ..self }
    }
}
impl<I: IntoIterator + Clone> UiScrollList<I> {
    /// Draws the list: `item` draws the element of this index in its slot. Gives the outputs of the visible elements, with their
    /// index. See [`UiDrawer::ui_scroll_list`].
    pub fn show<D: UiDrawer, O>(&self, ui: &mut D, mut item: impl FnMut(&mut D, usize, I::Item) -> O) -> UiOutput<Vec<(usize, O)>> {
        let alloc = ui.ui_alloc(self.size);
        let (id, rect) = (alloc.id, alloc.rect);
        let style = ui.ui_style();
        let current = ui.ui_current();
        let y_up = current.y_up;
        let axis = match self.layout {
            UiScrollLayout::Line(axis) => axis.resolve(rect.size, current.axis),
            UiScrollLayout::Grid => UiAxis::Y,
        };
        // The scroll bar is at the end of the other axis: on the right, or at the bottom.
        let bar = ui.ui_world(&UiVec::splat(style.scroll.bar));
        let (content, track) = match axis {
            UiAxis::Y => {
                let bar = bar.x.min(rect.size.x);
                (Rect2::new(rect.pos, vec2(rect.size.x - bar, rect.size.y)), Rect2::new(vec2(rect.pos.x + rect.size.x - bar, rect.pos.y), vec2(bar, rect.size.y)))
            }
            UiAxis::X => {
                let bar = bar.y.min(rect.size.y);
                let bottom = if y_up { rect.pos.y } else { rect.pos.y + rect.size.y - bar };
                let content_y = if y_up { rect.pos.y + bar } else { rect.pos.y };
                (Rect2::new(vec2(rect.pos.x, content_y), vec2(rect.size.x, rect.size.y - bar)), Rect2::new(vec2(rect.pos.x, bottom), vec2(rect.size.x, bar)))
            }
        };

        // The slots.
        let item_size = ui.ui_world(&self.item_size);
        let fill = |wanted: float, available: float| if wanted > 0. { wanted } else { available.max(0.) };
        let cell = vec2(fill(item_size.x, content.size.x), fill(item_size.y, content.size.y));
        let columns = match self.layout {
            UiScrollLayout::Grid if cell.x > 0. => Ord::max((content.size.x / cell.x).floor() as usize, 1),
            _ => 1,
        };
        let step = if axis.of(cell) > 0. { axis.of(cell) } else { 1. };
        let len = self.len.unwrap_or_else(|| {
            let (_, high) = self.items.clone().into_iter().size_hint();
            high.unwrap_or(usize::MAX)
        });
        let lines = len.div_ceil(columns);
        let visible = axis.of(content.size) / step;

        // The scroll.
        let mut scroll = ui.ui_scroll(id).unwrap_or(UiScroll::new(self.param.unwrap_or(style.scroll.param)));
        if let Some(param) = self.param {
            scroll.param = param;
        }
        // The farthest it goes: the last lines fill the view (with Discrete, the last one is shown whole).
        let max = if lines as float <= visible {
            UiScrollPos::ZERO
        } else {
            match scroll.param.continuity {
                Continuity::Discrete => UiScrollPos::at((lines - visible.floor() as usize) * columns),
                Continuity::Continuous => {
                    let whole = visible.ceil();
                    UiScrollPos::new((lines - whole as usize) * columns, whole - visible)
                }
            }
        };
        // The layout changed since the previous frame (the size of the list, its columns...): the anchor stays at its place in the
        // view. The value and the target move together: an animation goes on.
        // A target past the end (ex: `UiScrollPos::at(usize::MAX)`) is the end.
        scroll.clamp(max, columns);
        // It takes the wheel, and the finger that scrolls it.
        let scrolled = max != UiScrollPos::ZERO;
        ui.ui_interact(&alloc, UiSense::SCROLL.with_pan(UiFingerAxes::new(scrolled && axis == UiAxis::X, scrolled && axis == UiAxis::Y)));
        let previous = ui.with_ui(|ui| ui.memory.scroll_anchors.get(&id).copied());
        if let Some(previous) = previous
            && (previous.columns != columns || (previous.visible - visible).abs() > 1e-4)
        {
            let anchor = scroll.value.lines_to(&UiScrollPos::at(previous.item), columns) + 0.5;
            scroll.shift(anchor - previous.place * visible, columns);
        }
        scroll.clamp(max, columns);
        let input = ui.ui_input();
        if ui.with_ui(|ui| ui.memory.scroll_hot == Some(id)) && input.wheel.y != 0. {
            // The wheel turned up: toward the start.
            scroll.target = scroll.target.add_lines(-input.wheel.y * scroll.param.step, columns);
        }
        // The track takes the clicks: the thumb follows the cursor.
        let track_len = axis.of(track.size);
        let thumb_len = if lines > 0 { (track_len * (visible / lines as float).min(1.)).max(axis.of(bar) * 2.).min(track_len) } else { track_len };
        let track_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint("scrollbar")), outer: track, rect: track, clip: ui.ui_clip_of(track, alloc.clip), align: None };
        let bar_interaction = ui.ui_interact(&track_alloc, UiSense::DRAG);
        ui.ui_cursor_drag(&bar_interaction);
        if bar_interaction.is_down() && track_len > thumb_len {
            if let Some(cursor) = input.cursor {
                let cursor = ui.ui_pixel_to_world(cursor);
                let from_start = match axis {
                    UiAxis::X => cursor.x - track.pos.x,
                    UiAxis::Y if y_up => track.pos.y + track.size.y - cursor.y,
                    UiAxis::Y => cursor.y - track.pos.y,
                };
                let progress = ((from_start - thumb_len / 2.) / (track_len - thumb_len)).clamp(0., 1.);
                scroll.scroll_to(UiScrollPos::from_lines(progress * max.to_lines(columns), columns));
            }
        }
        match ui.ui_gesture(id) {
            // The content follows the finger, between the elements too: it goes to a whole one once it is released.
            Some(gesture) => {
                let moved = match axis {
                    UiAxis::X => gesture.scroll.x,
                    UiAxis::Y => if y_up { -gesture.scroll.y } else { gesture.scroll.y },
                };
                let before = scroll.value;
                scroll.jump_to(before.add_lines(-moved / step, columns)).clamp(max, columns);
                if (before.lines_to(&scroll.value, columns) + moved / step).abs() > 0.001 {
                    ui.with_ui(|ui| ui.memory.stop_fling(id, true, true));
                }
            }
            None => scroll.update(ui.ui_dt(), max, columns),
        }
        ui.ui_set_scroll(id, scroll);

        // The element to keep at its place if the layout changes: the focused one if it is visible, else the one in the middle.
        if len > 0 {
            // From the start of the view to the middle of the line of `item`, in lines.
            let place = |item: usize| scroll.value.lines_to(&UiScrollPos::at(item), columns) + 0.5;
            let middle_line = scroll.value.add_lines(visible / 2., columns).line(columns);
            let middle = Ord::min(middle_line.saturating_mul(columns).saturating_add(columns / 2), len - 1);
            let item = self.focus.filter(|&focus| focus < len && place(focus) > 0. && place(focus) < visible).unwrap_or(middle);
            let place = if visible > 0. { place(item) / visible } else { 0.5 };
            ui.with_ui(|ui| ui.memory.scroll_anchors.insert(id, UiScrollAnchor { columns, visible, item, place }));
        }

        // The visible elements: the others are skipped.
        let shown = scroll.shown(columns);
        let offset = shown.fract * step;
        let first = shown.line(columns).saturating_mul(columns);
        let count = ((axis.of(content.size) / step).ceil() as usize + 1) * columns;
        // While the ui is searched, the elements around them too.
        ui.ui_find_area(id, content, Some((axis, step, columns)));
        let around = ui.with_ui(|ui| ui.memory.find.as_ref().is_some_and(UiFind::is_searching)) as usize * UiFind::ELEMENTS.div_ceil(columns) * columns;
        let from = first.saturating_sub(around);
        let clip = ui.ui_clip_of(content, alloc.clip);
        let mut outputs = Vec::with_capacity(Ord::min(count, 1024));
        {
            let mut list = ui.ui_push_container(UiContainer::new(id, content, axis, y_up, clip));
            for (k, element) in self.items.clone().into_iter().skip(from).take(first - from + count + around).enumerate() {
                let index = from + k;
                let along = ((k / columns) as float - ((first - from) / columns) as float) * step - offset;
                let across = (k % columns) as float * cell.x;
                let slot = match axis {
                    UiAxis::Y => Rect2::new(vec2(content.pos.x + across, if y_up { content.pos.y + content.size.y - along - cell.y } else { content.pos.y + along }), cell),
                    UiAxis::X => Rect2::new(vec2(content.pos.x + along, if y_up { content.pos.y + content.size.y - cell.y } else { content.pos.y }), cell),
                };
                list.ui_id(index).ui_set_next_world(Some(slot));
                let output = item(&mut *list, index, element);
                if (first..first + count).contains(&index) {
                    outputs.push((index, output));
                }
            }
        }
        ui.with_ui(|ui| ui.memory.find.as_mut().map(UiFind::end_area));

        // The scroll bar, over them.
        if track_alloc.is_visible() {
            let max = max.to_lines(columns);
            let progress = if max > 0. { (scroll.value.to_lines(columns) / max).clamp(0., 1.) } else { 0. };
            let from_start = (track_len - thumb_len) * progress;
            let thumb = match axis {
                UiAxis::X => Rect2::new(vec2(track.pos.x + from_start, track.pos.y), vec2(thumb_len, track.size.y)),
                UiAxis::Y if y_up => Rect2::new(vec2(track.pos.x, track.pos.y + track.size.y - from_start - thumb_len), vec2(track.size.x, thumb_len)),
                UiAxis::Y => Rect2::new(vec2(track.pos.x, track.pos.y + from_start), vec2(track.size.x, thumb_len)),
            };
            let mut scope = ui.ui_clip(track_alloc.clip);
            scope.ui_paint(|theme, ui, style| theme.scrollbar(ui, style, &bar_interaction.look, track, thumb));
        }
        UiOutput::new(outputs, id, rect)
    }
}
