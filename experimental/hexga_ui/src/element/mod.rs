//! The elements of the ui: each one is a [`UiElement`], drawn with a [`UiDrawer`].
//!
//! They only hold their back end: what to show (a text, if it is checked...). Their look comes from the [`UiStyle`] and the
//! [`UiTheme`] of the drawer.
use super::*;

mod pressable;
pub use pressable::*;

mod text;
pub use text::*;

mod image;
pub use image::*;

mod button;
pub use button::*;

mod checkbox;
pub use checkbox::*;

mod radio;
pub use radio::*;

mod switch;
pub use switch::*;

mod progress_bar;
pub use progress_bar::*;

mod separator;
pub use separator::*;

mod margin;
pub use margin::*;

mod list;
pub use list::*;

mod scroll_list;
pub use scroll_list::*;

mod area;
pub use area::*;

mod window;
pub use window::*;

/// The size of `content` with `padding` on each side, at least `min` (a side of `0` in `min` takes all the remaining space), as a
/// size of the world.
pub(crate) fn padded_size<D: UiDrawer>(ui: &mut D, content: UiVec, padding: UiVec, min: UiVec) -> UiVec {
    let (content, padding, min) = (ui.ui_world(&content), ui.ui_world(&padding), ui.ui_world(&min));
    let side = |content: float, padding: float, min: float| if min == 0. { 0. } else { (content + padding * 2.).max(min) };
    UiFloat::value_vec(vec2(side(content.x, padding.x, min.x), side(content.y, padding.y, min.y)))
}

/// The bigger side of `a` and `b`, as a size of the world.
pub(crate) fn max_size<D: UiDrawer>(ui: &mut D, a: UiVec, b: UiVec) -> UiVec {
    let (a, b) = (ui.ui_world(&a), ui.ui_world(&b));
    UiFloat::value_vec(vec2(a.x.max(b.x), a.y.max(b.y)))
}

/// Draws `content` exactly in `rect` (without its made margin), placed with `align`: the content of the element `id` (its id is
/// made from it). Clipped to `clip`.
pub(crate) fn draw_content<D: UiDrawer, C: Drawable<D> + ?Sized>(ui: &mut D, id: UiID, rect: Rect2, clip: Rect2i, align: UiAlign, content: &C) -> C::Output {
    let current = ui.ui_current();
    let clip = ui.ui_clip_of(rect, clip);
    let mut inside = ui.ui_push_container(UiContainer::new(id, rect, current.axis, current.y_up, clip));
    inside.ui_place_next(rect).ui_align(align);
    content.draw_in(&mut *inside)
}

/// Where the next element would be seen, in pixels: `rect` (in the world) clipped by the current container.
pub(crate) fn current_clip<D: UiDrawer>(ui: &mut D, rect: Rect2) -> Rect2i {
    let parent = ui.ui_current().clip;
    ui.ui_clip_of(rect, parent)
}
