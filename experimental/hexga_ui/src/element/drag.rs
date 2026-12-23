use super::*;

/// What is dragged, with the mouse, a finger or a gamepad: from an element ([`UiDrawer::ui_drag`]) to another one
/// ([`UiDrawer::ui_drop`]). Its ghost follows the cursor, drawn at the end of the frame. Kept by the memory ([`UiMemory::drag`])
/// until the button is released.
///
/// ```ignore
/// for (i, item) in items.iter().enumerate() {
///     let button = ui.ui_button(item);
///     ui.ui_drag(&button.value, button.rect, i as u64);
///     if let Some(drag) = ui.ui_drop(button.rect) {
///         items.swap(drag.payload as usize, i);
///     }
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
    /// It went far enough from where it was pressed: it is dragged, its release is not a click.
    pub moved: bool,
}
impl UiDrag {
    /// How far the cursor goes before it is dragged, in pixels.
    pub const THRESHOLD: float = 6.;
}
