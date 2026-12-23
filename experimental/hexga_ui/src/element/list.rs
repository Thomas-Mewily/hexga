use super::*;

/// What a [`UiList`] gives.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiListed<O> {
    /// The outputs of the elements drawn.
    pub outputs: Vec<O>,
    /// An element was dragged on another one ([`UiList::draggable`]): their indexes, to swap them (or to move the first one
    /// there). The list doesn't change anything itself.
    pub swap: Option<(usize, usize)>,
    /// While an element is dragged ([`UiList::draggable`]): its index.
    pub dragged: Option<usize>,
    /// While an element is dragged over another one: the index of this other one, the one it would be swapped with. To show
    /// what would happen.
    pub over: Option<usize>,
    /// The page shown, changed by its arrows ([`UiList::per_page`]).
    pub page: usize,
    /// The number of pages.
    pub pages: usize,
}

/// The elements of an iterator, one after the other along `axis`, each with its own size, in a container of `size`: until it
/// is full. In a grid with [`Self::with_cells`].
///
/// - [`Self::draggable`]: an element can be dragged on another one: the list gives the indexes to swap
///   ([`UiListed::swap`]): an inventory, a list to reorder. While it is dragged, it follows the cursor (its place is dimmed),
///   and the element under it is highlighted ([`UiTheme::drop_target`]): the list gives both ([`UiListed::dragged`],
///   [`UiListed::over`]).
/// - [`Self::per_page`]: only the elements of a page, with arrows to change it at the end ([`UiListed::page`]).
///
/// To scroll a very long list, see [`UiScrollList`].
///
/// ```ignore
/// let bars = [0.2, 0.5, 0.9].map(UiProgressBar::new);
/// ui.ui_add(UiList::new(bars.iter()));
/// // Side by side.
/// ui.ui_add(UiList::new(["A", "B", "C"].map(UiButton::new)).with_axis(UiSeparatorAxis::X));
/// // An inventory: the slots can be swapped.
/// let output = ui.ui_add(UiList::new(slots.iter().map(slot_view)).with_cells(cell).with_draggable(true));
/// if let Some((a, b)) = output.value.swap {
///     slots.swap(a, b);
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiList<I> {
    /// Cloned at each draw: ex: an iterator over references.
    pub items: I,
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
    /// The axis along which its elements follow each other.
    pub axis: UiSeparatorAxis,
    /// The size of the cells of a grid, instead of the axis: as many in a row as it fits.
    pub cells: Option<UiVec>,
    /// An element can be dragged on another one: [`UiListed::swap`].
    pub draggable: bool,
    /// The number of elements in a page: `0` for all of them.
    pub per_page: usize,
    /// The page shown, when there are pages.
    pub page: usize,
}
impl<I> UiList<I> {
    /// In all the remaining space, along the axis of the current container.
    pub const fn new(items: I) -> Self {
        Self { items, size: UiVec::ZERO, axis: UiSeparatorAxis::Current, cells: None, draggable: false, per_page: 0, page: 0 }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
    }
    pub fn with_axis(self, axis: UiSeparatorAxis) -> Self {
        Self { axis, ..self }
    }
    /// A grid of cells of `cell`, one row after the other, from the top left.
    pub fn with_cells(self, cell: UiVec) -> Self {
        Self { cells: Some(cell), ..self }
    }
    /// An element can be dragged on another one: [`UiListed::swap`].
    pub fn with_draggable(self, draggable: bool) -> Self {
        Self { draggable, ..self }
    }
    /// The page `page` of `per_page` elements, with arrows to change it.
    pub fn with_page(self, page: usize, per_page: usize) -> Self {
        Self { page, per_page, ..self }
    }
}
impl<D, I> Drawable<D> for UiList<I>
where
    D: UiDrawer,
    I: IntoIterator + Clone,
    I::Item: UiElement<D>,
{
    type Output = UiOutput<UiListed<<I::Item as Drawable<D>>::Output>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let mut list = match self.cells {
            Some(cell) => ui.ui_grid(self.size, cell),
            None => ui.ui_container(self.size, self.axis),
        };
        let (id, rect) = (list.id(), list.rect());
        let mut listed = UiListed { outputs: Vec::new(), swap: None, dragged: None, over: None, page: 0, pages: 1 };
        // The element of this list dragged, known from the start of the frame.
        let source = |drag: &UiDrag| drag.source == id.child_hint(UiID::hash_hint(&("drag", drag.payload as usize)));
        let dragged = if self.draggable { list.ui_dragged().filter(source) } else { None };
        listed.dragged = dragged.map(|drag| drag.payload as usize);
        // The arrows of the pages take the end.
        let skip = if self.per_page > 0 {
            let count = self.items.clone().into_iter().count();
            listed.pages = Ord::max(count.div_ceil(self.per_page), 1);
            listed.page = Ord::min(self.page, listed.pages - 1);
            let height = list.ui_style().button.size.y;
            list.ui_at_end().ui_set_margin_coef(0.);
            let mut bar = list.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
            // A button fills the row: they are square.
            bar.ui_id("previous").ui_set_next_size(UiVec::new(height, height));
            if bar.ui_enable(listed.page > 0, UiButton::new(UiText::new("<"))).is_some_and(|button| button.is_clicked()) {
                listed.page -= 1;
            }
            bar.ui_id("next").ui_at_end().ui_set_next_size(UiVec::new(height, height));
            if bar.ui_enable(listed.page + 1 < listed.pages, UiButton::new(UiText::new(">"))).is_some_and(|button| button.is_clicked()) {
                listed.page += 1;
            }
            bar.ui_align(UiAlign::CENTER).ui_text(ui_format!("{} / {}", listed.page + 1, listed.pages));
            drop(bar);
            listed.page * self.per_page
        } else {
            0
        };
        let take = if self.per_page > 0 { self.per_page } else { usize::MAX };
        for (index, item) in self.items.clone().into_iter().enumerate().skip(skip).take(take) {
            if list.ui_is_full() {
                break;
            }
            if !self.draggable {
                listed.outputs.push(item.draw_in(&mut *list));
                continue;
            }
            // A draggable row owns the pointer; its content is drawn before the drag hit region.
            let size = item.ui_size(&mut *list);
            list.ui_id(("drag", index));
            let alloc = list.ui_alloc(size);
            list.ui_place_next(alloc.rect);
            listed.outputs.push(item.draw_in(&mut *list));
            let interaction = list.ui_interact(&alloc, UiSense::BLOCK);
            let is_dragged = list.ui_drag(&interaction, alloc.rect, index as u64);
            let over = list.ui_drag_over(alloc.rect).filter(source).filter(|drag| drag.payload as usize != index);
            if over.is_some()
                && let Some(drag) = list.ui_drop(alloc.rect).filter(source)
            {
                listed.swap = Some((drag.payload as usize, index));
            }
            listed.over = listed.over.or(over.map(|_| index));
            // Its place is dimmed while it is dragged, the one under it highlighted.
            if alloc.is_visible() && (is_dragged || over.is_some()) {
                let rect = alloc.rect;
                let mut clip = list.ui_clip(alloc.clip);
                clip.ui_paint(|theme, painter, style| match is_dragged {
                    true => theme.dim(painter, style, rect, 0.6),
                    false => theme.drop_target(painter, style, rect),
                });
            }
        }
        // The element dragged follows the cursor.
        if let Some(drag) = dragged
            && let Some(item) = self.items.clone().into_iter().nth(drag.payload as usize)
            && let Some(mut ghost) = list.ui_drag_ghost()
        {
            item.draw_in(&mut *ghost);
        }
        drop(list);
        UiOutput::new(listed, id, rect)
    }
}
impl<D, I> UiElement<D> for UiList<I>
where
    D: UiDrawer,
    I: IntoIterator + Clone,
    I::Item: UiElement<D>,
{
    fn ui_size(&self, _: &mut D) -> UiVec {
        self.size
    }
}
