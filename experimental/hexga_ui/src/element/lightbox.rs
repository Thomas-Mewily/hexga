use super::*;

/// An image over the whole screen, opened by a click on a small one: dragged to move, zoomed with the wheel, two fingers or its
/// buttons. A double click switches between the whole image and its real size. `Escape`, its close button or a click next to the
/// image closes it.
///
/// It only keeps if it is open and where it looks. Draw it last: it is over the rest.
///
/// ```ignore
/// let mut lightbox = UiLightbox::new();
/// // Each frame:
/// let size = texture.size().to_float();
/// if ui.ui_add(UiButton::new(UiImage::new(&texture, small).with_aspect(size))).is_clicked() {
///     lightbox.open();
/// }
/// lightbox.show(ui, size, |ui, rect| { Draw.quad().rect(rect).texture(&texture); });
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiLightbox {
    pub open: bool,
    /// Where it looks: the center of the image is at zero, and a zoom of `1` shows a pixel of the image in a pixel of the screen.
    pub camera: UiCamera,
    /// The whole image is shown, as big as it fits, even if the window is resized: until it is moved or zoomed.
    pub fit: bool,
    /// Where it was pressed, in pixels: a click that moved is a drag.
    #[cfg_attr(feature = "serde", serde(skip))]
    pressed: Option<Vec2>,
}
impl UiLightbox {
    /// Closed.
    pub const fn new() -> Self {
        Self { open: false, camera: UiCamera::new(), fit: true, pressed: None }
    }
    /// Opens it, with the whole image shown.
    pub fn open(&mut self) -> &mut Self {
        *self = Self { open: true, ..Self::new() };
        self
    }

    /// Draws it while it is open, over the whole viewport. `size`: the one of the image, in its pixels. `content` draws the image in
    /// the rectangle given.
    ///
    /// Gives what it did with the input, ex: for its menu ([`UiDrawer::ui_context_menu`]). `None` when it is closed.
    pub fn show<D: UiDrawer>(&mut self, ui: &mut D, size: Vec2, content: impl FnOnce(&mut D, Rect2)) -> Option<UiInteraction> {
        if !self.open {
            return None;
        }
        let root = ui.ui_root();
        let y_up = ui.ui_current().y_up;
        let viewport = ui.viewport().rect;
        // Over the rest: clipped by the screen only.
        let clip = Rect2i::new(viewport.pos.floor().to_int(), viewport.size.ceil().to_int());
        let id = ui.ui_id("lightbox").ui_next_id();
        ui.ui_place_next(root);
        let alloc = UiAlloc { id, clip, ..ui.ui_alloc(UiVec::ZERO) };

        // The size of the image in the world, at a zoom of 1.
        let size = size.max(Vec2::ONE) / ui.ui_resolution().pixel_per_unit.abs();
        let whole = (root.size.x / size.x).min(root.size.y / size.y) * 0.88;
        if self.fit {
            self.camera = UiCamera { pos: Vec2::ZERO, zoom: whole, ..self.camera };
        }
        let camera = self.camera;
        let interaction = {
            let (interaction, mut world) = viewport_in(ui, &alloc, &mut self.camera);
            content(&mut *world, Rect2::new_centered(Vec2::ZERO, size));
            interaction
        };
        if self.camera != camera {
            self.fit = false;
        }

        let input = ui.ui_input();
        if interaction.pressed {
            self.pressed = input.cursor;
        }
        if interaction.double_clicked {
            // The whole image, or its real size.
            self.fit = !self.fit;
            self.camera = UiCamera { pos: Vec2::ZERO, zoom: 1., ..self.camera };
            // Its release doesn't close it.
            self.pressed = None;
        }
        if interaction.clicked
            && let (Some(from), Some(to)) = (self.pressed.take(), input.cursor)
            && (to - from).length() < CLICK_MOVE
        {
            // Next to the image (never turned).
            let at = (ui.ui_pixel_to_world(to) - root.center()) / self.camera.zoom + self.camera.pos;
            self.open = contains(Rect2::new_centered(Vec2::ZERO, size), at);
        }

        // Its buttons, in a bar at the top.
        let style = ui.ui_style();
        let button = ui.ui_world(&style.button.size);
        let height = button.y * 1.6;
        let bar = Rect2::new(vec2(root.pos.x, if y_up { root.pos.y + root.size.y - height } else { root.pos.y }), vec2(root.size.x, height));
        {
            let mut bar = ui.ui_push_container(UiContainer::new(id.child_hint(UiID::hash_hint("bar")), bar, UiAxis::X, y_up, clip));
            // As big as their text.
            let mut clicked = |label: &str| {
                let text = UiText::new(label).ui_size(&mut *bar);
                // At least a square: a button can be as wide as its container.
                let width = (bar.ui_world(&text.x) + bar.ui_world(&style.button.padding.x) * 2.).max(button.y);
                bar.ui_set_next_size(UiVec::new(UiFloat::value(width), UiFloat::ZERO));
                bar.ui_button(label).is_clicked()
            };
            let (more, less) = (clicked("+"), clicked("-"));
            let zoom = if more {
                1.25
            } else if less {
                0.8
            } else {
                1.
            };
            if zoom != 1. {
                self.fit = false;
                self.camera.zoom = (self.camera.zoom * zoom).clamp(0.01, 100.);
            }
            if clicked("Fit") {
                self.fit = true;
            }
            if clicked("1:1") {
                self.fit = false;
                self.camera.zoom = 1.;
            }
            bar.ui_text(ui_format!("{:.0} %", self.camera.zoom * 100.));
        }
        let close = Rect2::new(vec2(root.pos.x + root.size.x - height, bar.pos.y), Vec2::splat(height));
        let closed = {
            let mut corner = ui.ui_push_container(UiContainer::new(id.child_hint(UiID::hash_hint("close")), close, UiAxis::X, y_up, clip));
            corner.ui_place_next(close);
            close_button(&mut *corner)
        };
        if closed || input.cancel {
            self.open = false;
        }
        Some(interaction)
    }
}

/// A click that moved more than this many pixels is a drag.
const CLICK_MOVE: float = 6.;
