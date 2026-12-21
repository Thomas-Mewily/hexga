use super::*;

/// The elements of an iterator, one after the other, each with its own size, in a container of `size` (along the current axis):
/// until it is full.
///
/// Gives the outputs of the elements drawn.
///
/// ```ignore
/// let bars = [0.2, 0.5, 0.9].map(UiProgressBar::new);
/// UiList::new(bars.iter()).draw_in(ui);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiList<I> {
    /// Cloned at each draw: ex: an iterator over references.
    pub items: I,
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
}
impl<I> UiList<I> {
    /// In all the remaining space.
    pub const fn new(items: I) -> Self {
        Self { items, size: UiVec::ZERO }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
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
        let mut list = ui.ui_container(self.size, UiSeparatorAxis::Current);
        let mut outputs = Vec::new();
        for item in self.items.clone() {
            if list.ui_is_full() {
                break;
            }
            outputs.push(item.draw_in(&mut *list));
        }
        UiOutput::new(outputs, list.rect())
    }
}
impl<D, I> UiElement<D> for UiList<I>
where
    D: UiDrawer,
    I: IntoIterator + Clone,
    I::Item: Drawable<D>,
{
    fn ui_size_hint(&self) -> UiVec {
        self.size
    }
}

/// The elements of an iterator, all of the same `item_size`, from the one at `first`, in a container of `size`: only the ones
/// that fit are drawn, the others are skipped without being drawn, so it can be very long (scroll it with `first`).
///
/// Gives the outputs of the elements drawn: the first one is the element at `first`.
///
/// ```ignore
/// let row = UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.03));
/// let clicked = UiFixedList::new((0..10_000).map(|_| UiButton::new()), row).with_first(scroll).draw_in(ui);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiFixedList<I> {
    /// Cloned at each draw: ex: an iterator over references.
    pub items: I,
    /// The size of each element. A side of `0` takes all the space of the list on this side.
    pub item_size: UiVec,
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
    /// The index of the first element drawn.
    pub first: usize,
}
impl<I> UiFixedList<I> {
    /// In all the remaining space, from the first element.
    pub const fn new(items: I, item_size: UiVec) -> Self {
        Self { items, item_size, size: UiVec::ZERO, first: 0 }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
    }
    pub fn with_first(self, first: usize) -> Self {
        Self { first, ..self }
    }
}
impl<D, I> Drawable<D> for UiFixedList<I>
where
    D: UiDrawer,
    I: IntoIterator + Clone,
    I::Item: Drawable<D>,
{
    type Output = UiOutput<Vec<<I::Item as Drawable<D>>::Output>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let mut list = ui.ui_container(self.size, UiSeparatorAxis::Current);
        let container = list.ui_current();
        let item_size = list.ui_world(&self.item_size);
        let step = container.axis.of(item_size) + container.spacing;
        let length = container.axis.of(container.rect.size) + container.spacing;
        let count = if step > 0. { (length / step) as usize } else { 1 };
        let outputs = self
            .items
            .clone()
            .into_iter()
            .skip(self.first)
            .take(count)
            .map(|item| {
                let rect = list.ui_alloc_world(item_size);
                list.ui_set_next_world(Some(rect));
                let output = item.draw_in(&mut *list);
                list.ui_set_next_world(None);
                output
            })
            .collect();
        UiOutput::new(outputs, list.rect())
    }
}
impl<D, I> UiElement<D> for UiFixedList<I>
where
    D: UiDrawer,
    I: IntoIterator + Clone,
    I::Item: Drawable<D>,
{
    fn ui_size_hint(&self) -> UiVec {
        self.size
    }
}
