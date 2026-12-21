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
/// The wheel scrolls it while the cursor is over it, and a scroll bar can be dragged. Its scroll is kept by the drawer: get and set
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
/// ui.ui_set_scroll(output.id, *scroll.scroll_to(Vec2::ZERO));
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
}
impl<I> UiScrollList<I> {
    /// In all the remaining space, along the axis of the current container.
    pub const fn new(items: I, item_size: UiVec) -> Self {
        Self { items, item_size, size: UiVec::ZERO, layout: UiScrollLayout::Line(UiSeparatorAxis::Current), len: None, param: None }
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
        // It takes the wheel.
        ui.ui_interact(&alloc, UiSense::SCROLL);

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
        let lines = len.div_ceil(columns) as float;
        let visible = axis.of(content.size) / step;

        // The scroll.
        let mut scroll = ui.ui_scroll(id).unwrap_or(UiScroll::new(self.param.unwrap_or(style.scroll.param)));
        if let Some(param) = self.param {
            scroll.param = param;
        }
        let max = match scroll.param.continuity {
            Continuity::Discrete => (lines - visible).ceil(),
            Continuity::Continuous => lines - visible,
        }
        .max(0.);
        let input = ui.ui_input();
        if ui.with_ui(|ui| ui.memory.scroll_hot == Some(id)) && input.wheel.y != 0. {
            // The wheel turned up: toward the start.
            scroll.target -= axis.vector(input.wheel.y * scroll.param.step, 0.);
        }
        // The track takes the clicks: the thumb follows the cursor.
        let track_len = axis.of(track.size);
        let thumb_len = if lines > 0. { (track_len * (visible / lines).min(1.)).max(axis.of(bar) * 2.).min(track_len) } else { track_len };
        let track_alloc = UiAlloc { id: id.child_hint(UiId::hash_hint("scrollbar")), outer: track, rect: track, clip: ui.ui_clip_of(track, alloc.clip), align: None };
        let bar_interaction = ui.ui_interact(&track_alloc, UiSense::CLICK);
        if bar_interaction.is_down() && track_len > thumb_len {
            if let Some(cursor) = input.cursor {
                let cursor = ui.ui_pixel_to_world(cursor);
                let from_start = match axis {
                    UiAxis::X => cursor.x - track.pos.x,
                    UiAxis::Y if y_up => track.pos.y + track.size.y - cursor.y,
                    UiAxis::Y => cursor.y - track.pos.y,
                };
                let progress = ((from_start - thumb_len / 2.) / (track_len - thumb_len)).clamp(0., 1.);
                let along = axis.of(scroll.target);
                scroll.scroll_to(scroll.target + axis.vector(progress * max - along, 0.));
            }
        }
        scroll.update(ui.ui_dt(), axis.vector(max, 0.));
        ui.ui_set_scroll(id, scroll);

        // The visible elements: the others are skipped.
        let shown = axis.of(scroll.shown()).max(0.);
        let first_line = shown.floor() as usize;
        let offset = (shown - first_line as float) * step;
        let first = first_line.saturating_mul(columns);
        let count = ((axis.of(content.size) / step).ceil() as usize + 1) * columns;
        let clip = ui.ui_clip_of(content, alloc.clip);
        let mut outputs = Vec::with_capacity(Ord::min(count, 1024));
        {
            let mut list = ui.ui_push_container(UiContainer::new(id, content, axis, y_up, clip));
            for (k, element) in self.items.clone().into_iter().skip(first).take(count).enumerate() {
                let index = first + k;
                let along = (k / columns) as float * step - offset;
                let across = (k % columns) as float * cell.x;
                let slot = match axis {
                    UiAxis::Y => Rect2::new(vec2(content.pos.x + across, if y_up { content.pos.y + content.size.y - along - cell.y } else { content.pos.y + along }), cell),
                    UiAxis::X => Rect2::new(vec2(content.pos.x + along, if y_up { content.pos.y + content.size.y - cell.y } else { content.pos.y }), cell),
                };
                list.ui_id(index).ui_set_next_world(Some(slot));
                outputs.push((index, item(&mut *list, index, element)));
            }
        }

        // The scroll bar, over them.
        if track_alloc.is_visible() {
            let progress = if max > 0. { (axis.of(scroll.value) / max).clamp(0., 1.) } else { 0. };
            let from_start = (track_len - thumb_len) * progress;
            let thumb = match axis {
                UiAxis::X => Rect2::new(vec2(track.pos.x + from_start, track.pos.y), vec2(thumb_len, track.size.y)),
                UiAxis::Y if y_up => Rect2::new(vec2(track.pos.x, track.pos.y + track.size.y - from_start - thumb_len), vec2(track.size.x, thumb_len)),
                UiAxis::Y => Rect2::new(vec2(track.pos.x, track.pos.y + from_start), vec2(track.size.x, thumb_len)),
            };
            let mut scope = ui.ui_clip(track_alloc.clip);
            scope.ui_paint(|theme, painter, style| theme.scrollbar(painter, style, &bar_interaction.look, track, thumb));
        }
        UiOutput::new(outputs, id, rect)
    }
}
