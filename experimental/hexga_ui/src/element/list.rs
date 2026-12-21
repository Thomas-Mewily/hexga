use super::*;

/// The elements of an iterator, one after the other along `axis`, each with its own size, in a container of `size`: until it
/// is full. In a grid with [`Self::with_cells`].
///
/// Gives the outputs of the elements drawn. To scroll a very long list, see [`UiScrollList`].
///
/// ```ignore
/// let bars = [0.2, 0.5, 0.9].map(UiProgressBar::new);
/// ui.ui_add(UiList::new(bars.iter()));
/// // Side by side.
/// ui.ui_add(UiList::new(["A", "B", "C"].map(UiButton::new)).with_axis(UiSeparatorAxis::X));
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
}
impl<I> UiList<I> {
    /// In all the remaining space, along the axis of the current container.
    pub const fn new(items: I) -> Self {
        Self { items, size: UiVec::ZERO, axis: UiSeparatorAxis::Current, cells: None }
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
}
impl<D, I> Drawable<D> for UiList<I>
where
    D: UiDrawer,
    I: IntoIterator + Clone,
    I::Item: Drawable<D>,
{
    type Output = UiOutput<Vec<<I::Item as Drawable<D>>::Output>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let mut list = match self.cells {
            Some(cell) => ui.ui_grid(self.size, cell),
            None => ui.ui_container(self.size, self.axis),
        };
        let mut outputs = Vec::new();
        for item in self.items.clone() {
            if list.ui_is_full() {
                break;
            }
            outputs.push(item.draw_in(&mut *list));
        }
        UiOutput::new(outputs, list.id(), list.rect())
    }
}
impl<D, I> UiElement<D> for UiList<I>
where
    D: UiDrawer,
    I: IntoIterator + Clone,
    I::Item: Drawable<D>,
{
    fn ui_size(&self, _: &mut D) -> UiVec {
        self.size
    }
}
