use super::*;

/// A panel between a minimum and a maximum size, that can be resized with a handle in its corner: a container for the next
/// elements, while its scope lives. Its size is kept by the drawer, from one frame to the next.
///
/// ```ignore
/// let min = UiVec::splat(UiFloat::monitor_min(0.2));
/// let mut area = ui.ui_area(UiArea::new(min).with_max(min * 2.).resizable());
/// area.ui_text("Resize me");
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiArea {
    /// Its size at first, and its smallest size. A side of `0` takes all the remaining space of the container on this side (it
    /// can't be resized on it).
    pub min: UiVec,
    /// Its largest size. A side of `0`: as big as wanted on this side.
    pub max: Option<UiVec>,
    /// It has a handle to resize it.
    pub resizable: bool,
    /// The axis along which its elements follow each other.
    pub axis: UiSeparatorAxis,
}
impl UiArea {
    pub const fn new(min: UiVec) -> Self {
        Self { min, max: None, resizable: false, axis: UiSeparatorAxis::Current }
    }
    pub const fn with_max(self, max: UiVec) -> Self {
        Self { max: Some(max), ..self }
    }
    pub const fn resizable(self) -> Self {
        Self { resizable: true, ..self }
    }
    pub const fn with_axis(self, axis: UiSeparatorAxis) -> Self {
        Self { axis, ..self }
    }

    /// Draws it: the next elements go in it until the scope is dropped. See [`UiDrawer::ui_area`].
    pub fn show<'a, D: UiDrawer>(&self, ui: &'a mut D) -> UiScope<'a, D> {
        let id = ui.ui_next_id();
        let style = ui.ui_style();
        let (min, max) = (ui.ui_world(&self.min), self.max.map(|max| ui.ui_world(&max)));
        let pixel_per_unit = ui.ui_resolution().pixel_per_unit;
        let to_world = |pixel: float, per_unit: float| if per_unit == 0. { 0. } else { pixel / per_unit };
        let clamp = |size: Vec2| {
            let side = |size: float, min: float, max: Option<float>| {
                if min == 0. {
                    return 0.;
                }
                let size = size.max(min);
                match max {
                    Some(max) if max > 0. => size.min(max.max(min)),
                    _ => size,
                }
            };
            vec2(side(size.x, min.x, max.map(|max| max.x)), side(size.y, min.y, max.map(|max| max.y)))
        };
        let mut size = match ui.with_ui(|ui| ui.memory.sizes.get(&id).copied()) {
            Some(pixel) => clamp(vec2(to_world(pixel.x, pixel_per_unit.x), to_world(pixel.y, pixel_per_unit.y))),
            None => clamp(min),
        };
        // Its handle is dragged: it is resized before it is placed, to follow the cursor in this frame.
        let y_up = ui.ui_current().y_up;
        let handle_id = id.child_hint(UiID::hash_hint("resize"));
        let resized = self.resizable && ui.ui_active() == Some(handle_id);
        if resized {
            let input = ui.ui_input();
            if let Some(cursor) = input.cursor {
                let delta = ui.ui_pixel_to_world(cursor) - ui.ui_pixel_to_world(cursor - input.delta);
                // Toward the bottom right.
                size = clamp(size + vec2(delta.x, if y_up { -delta.y } else { delta.y }));
            }
        }
        let alloc = ui.ui_alloc(UiFloat::value_vec(size));
        let rect = alloc.rect;
        if resized {
            // The size it got: smaller than the one asked when there is no room for it.
            ui.with_ui(|ui| ui.memory.sizes.insert(id, rect.size * pixel_per_unit));
        }
        ui.ui_interact(&alloc, UiSense::BLOCK);
        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, painter, style| theme.panel(painter, style, rect));
        }

        if self.resizable {
            let handle = ui.ui_world(&UiVec::splat(style.area.handle));
            let corner = Rect2::new(vec2(rect.pos.x + rect.size.x - handle.x, if y_up { rect.pos.y } else { rect.pos.y + rect.size.y - handle.y }), handle);
            let handle = UiAlloc { id: handle_id, outer: corner, rect: corner, clip: ui.ui_clip_of(corner, alloc.clip), align: None };
            let interaction = ui.ui_interact(&handle, UiSense::BLOCK);
            // Toward the bottom right.
            ui.ui_cursor_over(&interaction, UiCursor::NwseResize);
            if handle.is_visible() {
                let mut clip = ui.ui_clip(handle.clip);
                clip.ui_paint(|theme, painter, style| theme.resize_handle(painter, style, &interaction.look, corner));
            }
        }

        let padding = ui.ui_world(&UiVec::splat(style.padding));
        let inner = rect.crop_margin_intersect(padding);
        let clip = ui.ui_clip_of(inner, alloc.clip);
        ui.ui_container_in(&UiAlloc { rect: inner, clip, ..alloc }, self.axis)
    }
}
