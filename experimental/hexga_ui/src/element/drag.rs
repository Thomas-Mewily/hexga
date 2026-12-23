use super::*;

/// What is dragged, with the mouse, a finger or a gamepad: from an element ([`UiDrawer::ui_drag`]) to another one. Kept by the
/// memory ([`UiMemory::drag`]) until the button is released.
///
/// - Its ghost follows the cursor, drawn at the end of the frame ([`UiTheme::drag_ghost`]), or drawn by the caller in
///   [`UiDrawer::ui_drag_ghost`]: the element itself, at the cursor.
/// - Where it would go is known while it is dragged, from the start of the frame ([`Self::over`]): the drop zone under the
///   cursor ([`UiDrawer::ui_drop_zone`]), and the place in it. To show a gap ([`UiDrawer::ui_drag_placeholder`]), a text...
/// - Released: [`UiDrawer::ui_dropped`] (anywhere), or [`UiDrawer::ui_drop`] (over a rectangle).
///
/// ```ignore
/// // Columns of tasks: a task goes in any column, at any place.
/// let dragged = ui.ui_dragged();
/// for (lane, column) in columns.iter().enumerate() {
///     ui.ui_drop_zone(lane as u64, column.rect, Some(UiAxis::Y));
///     for (index, task) in column.tasks.iter().enumerate() {
///         if dragged.is_some_and(|drag| drag.is_over(lane as u64, index)) {
///             ui.ui_drag_placeholder();
///         }
///         let card = ui.ui_button(task);
///         ui.ui_drag(&card.value, card.rect, task.id);
///         ui.ui_drop_item(card.rect);
///     }
/// }
/// if let Some(drag) = ui.ui_dropped()
///     && let Some(over) = drag.over
/// {
///     move_task(drag.payload, over.zone, over.index);
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiDrag {
    /// The element it comes from.
    pub source: UiID,
    /// What is dragged: an index, an id...
    pub payload: u64,
    /// Where the cursor holds it, from its corner, in pixels: it follows the cursor from there.
    pub grab: Vec2,
    /// Its size, in pixels.
    pub size: Vec2,
    /// Where it was pressed, in pixels.
    pub start: Vec2,
    /// Where the cursor is, in pixels.
    pub pos: Vec2,
    /// It went far enough from where it was pressed: it is dragged, its release is not a click.
    pub moved: bool,
    /// Where it would be dropped: the drop zone under the cursor, drawn in the previous frame ([`UiDrawer::ui_drop_zone`]).
    pub over: Option<UiDropOver>,
}
impl UiDrag {
    /// How far the cursor goes before it is dragged, in pixels.
    pub const THRESHOLD: float = 6.;

    /// Over the zone `zone`.
    pub fn is_over_zone(&self, zone: u64) -> bool {
        self.over.is_some_and(|over| over.zone == zone)
    }
    /// Would go in the zone `zone`, before its element `index`.
    pub fn is_over(&self, zone: u64, index: usize) -> bool {
        self.over.is_some_and(|over| over.zone == zone && over.index == index)
    }
    /// Over the element `item` of the zone `zone`: to swap them (an inventory).
    pub fn is_over_item(&self, zone: u64, item: usize) -> bool {
        self.over.is_some_and(|over| over.zone == zone && over.item == Some(item))
    }
    /// Where it is, in pixels: its top left corner follows the cursor.
    pub fn rect(&self) -> Rect2 {
        Rect2::new(self.pos - self.grab, self.size)
    }
}

/// Where a [`UiDrag`] would be dropped ([`UiDrag::over`]): in a drop zone ([`UiDrawer::ui_drop_zone`]), between its elements
/// ([`UiDrawer::ui_drop_item`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UiDropOver {
    /// The key of the zone: a list, a column, a slot...
    pub zone: u64,
    /// Where it would be inserted: before the element `index` of the zone (its number of elements: after the last one).
    pub index: usize,
    /// The element of the zone under the cursor: to swap them.
    pub item: Option<usize>,
}

/// A drop zone drawn in a frame, with the range of its elements in [`UiDrops::items`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UiDropZone {
    pub(crate) key: u64,
    /// In pixels, clipped by its container.
    pub(crate) rect: Rect2,
    /// How its elements follow each other: along `x`, `y`, or in rows (`None`, a grid).
    pub(crate) axis: Option<UiAxis>,
    pub(crate) items: (u32, u32),
}

/// The drop zones of a frame and of the previous one: what is dragged is over the ones drawn last.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct UiDrops {
    pub(crate) zones: Vec<UiDropZone>,
    /// The elements of the zones, in pixels.
    pub(crate) items: Vec<Rect2>,
    drawn_zones: Vec<UiDropZone>,
    drawn_items: Vec<Rect2>,
    /// The frame where the caller drew the ghost itself ([`UiDrawer::ui_drag_ghost`]).
    pub(crate) ghost_drawn: Option<FrameIndex>,
}
impl UiDrops {
    pub(crate) const fn new() -> Self {
        Self { zones: Vec::new(), items: Vec::new(), drawn_zones: Vec::new(), drawn_items: Vec::new(), ghost_drawn: None }
    }
    /// The zones drawn in the frame become the ones that are hovered.
    pub(crate) fn begin_frame(&mut self) {
        std::mem::swap(&mut self.zones, &mut self.drawn_zones);
        std::mem::swap(&mut self.items, &mut self.drawn_items);
        self.zones.clear();
        self.items.clear();
    }
    /// A new zone: the next elements are its own.
    pub(crate) fn zone(&mut self, key: u64, rect: Rect2, axis: Option<UiAxis>) {
        let at = self.items.len() as u32;
        self.zones.push(UiDropZone { key, rect, axis, items: (at, at) });
    }
    /// The next element of the last zone.
    pub(crate) fn item(&mut self, rect: Rect2) {
        if let Some(zone) = self.zones.last_mut() {
            self.items.push(rect);
            zone.items.1 = self.items.len() as u32;
        }
    }
    /// Where `cursor` (in pixels) is among the zones drawn last: the last one drawn under it (over the others).
    pub(crate) fn over(&self, cursor: Vec2) -> Option<UiDropOver> {
        let zone = self.drawn_zones.iter().rev().find(|zone| contains(zone.rect, cursor))?;
        let items = &self.drawn_items[zone.items.0 as usize..zone.items.1 as usize];
        // Before the cursor: its center along the axis, or the rows above it then the elements on its left in its row.
        let before = |item: &Rect2| match zone.axis {
            Some(UiAxis::X) => item.center().x < cursor.x,
            Some(UiAxis::Y) => item.center().y < cursor.y,
            None => item.pos.y + item.size.y <= cursor.y || (item.pos.y <= cursor.y && item.center().x < cursor.x),
        };
        Some(UiDropOver { zone: zone.key, index: items.iter().filter(|item| before(item)).count(), item: items.iter().position(|item| contains(*item, cursor)) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_place_in_a_zone_is_between_its_elements() {
        let mut drops = UiDrops::new();
        drops.zone(3, rect2(0., 0., 100., 300.), Some(UiAxis::Y));
        for i in 0..3 {
            drops.item(rect2(0., i as float * 100., 100., 100.));
        }
        drops.begin_frame();
        assert_eq!(drops.over(vec2(50., 40.)), Some(UiDropOver { zone: 3, index: 0, item: Some(0) }));
        assert_eq!(drops.over(vec2(50., 160.)), Some(UiDropOver { zone: 3, index: 2, item: Some(1) }));
        assert_eq!(drops.over(vec2(500., 160.)), None);
        // A grid, in rows of two.
        drops.zone(4, rect2(0., 0., 200., 200.), None);
        for i in 0..4 {
            drops.item(rect2((i % 2) as float * 100., (i / 2) as float * 100., 100., 100.));
        }
        drops.begin_frame();
        assert_eq!(drops.over(vec2(140., 140.)), Some(UiDropOver { zone: 4, index: 3, item: Some(3) }));
        assert_eq!(drops.over(vec2(160., 140.)), Some(UiDropOver { zone: 4, index: 4, item: Some(3) }));
    }
}
