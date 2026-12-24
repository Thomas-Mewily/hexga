//! Nine slices ([`NineSlice`]): something cut in 9 cells, so that its corners keep their size whatever the size of the rectangle.
//! What is inside is generic: anything drawn in a rectangle ([`DrawableInRect`]).
//!
//! - "Stretched or sliced": the same texture of 16 x 16 pixels, stretched on the left, sliced on the right: its corners and its
//!   border stay crisp at any size. Then `9slice.png` (48 x 48 pixels), the same way.
//! - "Anything inside": a gif (its frames chosen by the time), and shapes drawn in a rectangle, cut by the scissor.
//! - "A theme": the panel, the window, the buttons, the fields and the tooltips drawn with nine slices (the [`UiSlices`] of
//!   the theme), the rest by the default theme. Hover the button for its tooltip.
//!
//! Run with `cargo run -p hexga_ui --example nine_slice`
use hexga_engine::prelude::*;
use std::rc::Rc;

/// A texture with its own sampler, as a region of it: the whole of it.
type Pixels = TextureRegion<TextureSampled>;

/// An image of `size` pixels, drawn crisp (its own sampler is the nearest one): `pixel` gives the color of each one, `(0, 0)` being the top left one.
fn pixel_art(size: int, pixel: impl Fn(int, int) -> ColorU8) -> Pixels {
    let image = Image::from_fn(vec2i(size, size), |p: Vec2i| pixel(p.x, size - 1 - p.y));
    TextureRegion::whole(Sampled::new(Texture::from(&image), Sampler::NEAREST))
}

/// The distance of a pixel to the edge of an image of `size` pixels, and if it is on its top or left side (lit) rather than its
/// bottom or right side (in the shadow).
fn ring(size: int, x: int, y: int) -> (int, bool) {
    let ring = Ord::min(Ord::min(x, y), Ord::min(size - 1 - x, size - 1 - y));
    (ring, Ord::min(x, y) == ring)
}

/// `9slice.png`: 48 x 48 pixels, 3 x 3 cells of 16 (a border of a third), drawn crisp. In the binary: it works on the web too.
fn checker() -> Pixels {
    let texture = Texture::load_from_bytes(include_bytes!("9slice.png")).expect("failed to read 9slice.png");
    TextureRegion::whole(Sampled::new(texture, Sampler::NEAREST))
}

/// A frame of stone with gold corners: 16 pixels, a border of 5.
fn stone() -> Pixels {
    pixel_art(16, |x, y| {
        let (ring, lit) = ring(16, x, y);
        let corner = (x < 5 || x > 10) && (y < 5 || y > 10);
        match ring {
            // Round corners.
            0 if corner && (x == 0 || x == 15) && (y == 0 || y == 15) => ColorU8::rgba(0, 0, 0, 0),
            0 => ColorU8::rgba(20, 16, 28, 255),
            1 if lit => ColorU8::rgba(178, 168, 150, 255),
            1 => ColorU8::rgba(70, 62, 66, 255),
            // Rivets of gold in the corners.
            2 | 3 if corner && (x == 2 || x == 13) && (y == 2 || y == 13) => ColorU8::rgba(250, 210, 90, 255),
            2 | 3 => ColorU8::rgba(122, 112, 104, 255),
            4 => ColorU8::rgba(30, 26, 36, 255),
            _ => ColorU8::rgba(46, 44, 62, 255),
        }
    })
}

/// A button of wood: 12 pixels, a border of 4.
fn wood() -> Pixels {
    pixel_art(12, |x, y| {
        let (ring, lit) = ring(12, x, y);
        match ring {
            0 if (x == 0 || x == 11) && (y == 0 || y == 11) => ColorU8::rgba(0, 0, 0, 0),
            0 => ColorU8::rgba(36, 20, 14, 255),
            1 if lit => ColorU8::rgba(232, 168, 100, 255),
            1 => ColorU8::rgba(120, 66, 38, 255),
            // The grain of the wood.
            _ if (x + y * 3) % 7 == 0 => ColorU8::rgba(160, 96, 56, 255),
            _ => ColorU8::rgba(186, 116, 66, 255),
        }
    })
}

/// A field, sunk in the panel: 12 pixels, a border of 4.
fn field() -> Pixels {
    pixel_art(12, |x, y| {
        let (ring, lit) = ring(12, x, y);
        match ring {
            0 => ColorU8::rgba(20, 16, 28, 255),
            // The shadow is on the top: it is sunk.
            1 if lit => ColorU8::rgba(12, 10, 18, 255),
            1 => ColorU8::rgba(110, 104, 120, 255),
            _ => ColorU8::rgba(24, 22, 34, 255),
        }
    })
}

/// A gif: a frame where a light runs around the border, one of 8 frames each tenth of a second. Only its current frame is
/// drawn: a texture, so only its parts are drawn, nothing is cut.
struct Gif {
    frames: [Pixels; 8],
}
impl Gif {
    fn new() -> Self {
        Self {
            frames: std::array::from_fn(|frame| {
                pixel_art(12, move |x, y| {
                    let (ring, _) = ring(12, x, y);
                    // Where the pixel is around the border, from 0 to 44.
                    let around = if y == ring { x } else if 11 - x == ring { 11 + y } else if 11 - y == ring { 33 - x } else { 44 - y };
                    match ring {
                        0 | 1 if (around + 44 - frame as int * 5) % 22 < 6 => ColorU8::rgba(130, 240, 255, 255),
                        0 | 1 => ColorU8::rgba(40, 70, 120, 255),
                        _ => ColorU8::rgba(14, 22, 40, 255),
                    }
                })
            }),
        }
    }
    fn frame(&self) -> &Pixels {
        &self.frames[(Time::since_launch().secs() * 10.) as usize % self.frames.len()]
    }
}
impl DrawableInRect<Draw> for Gif {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut Draw) {
        self.frame().draw_in_rect_in(rect, drawer);
    }
    fn draw_part_in_rect_in(&self, part: Rect2, rect: Rect2, drawer: &mut Draw) {
        self.frame().draw_part_in_rect_in(part, rect, drawer);
    }
}

/// Shapes drawn in a rectangle: a background, a disc in each corner and stripes. It only says how to draw all of it: a nine
/// slice cuts it with the scissor, so the discs stay round.
struct Shapes;
impl DrawableInRect<Draw> for Shapes {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut Draw) {
        rect.with_color(Color::rgba(0.16, 0.05, 0.22, 1.)).draw_in(drawer);
        // In the parts of the rectangle: whole in each corner of the nine slice (its border is 0.3), round in a square one.
        let radius = rect.size * 0.12;
        for i in 1..8 {
            let x = rect.pos.x + rect.size.x * i as float / 8.;
            DrawLine::new(vec2(x, rect.pos.y + rect.size.y * 0.3), vec2(x, rect.pos.y + rect.size.y * 0.7)).with(Color::rgba(0.4, 0.15, 0.5, 1.)).draw_in(drawer);
        }
        for corner in [vec2(0.15, 0.15), vec2(0.85, 0.15), vec2(0.15, 0.85), vec2(0.85, 0.85)] {
            DrawEllipse::new(rect.pos + rect.size * corner, radius).with(Color::rgba(1., 0.55, 0.8, 1.)).draw_in(drawer);
        }
    }
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: nine slices".to_string());
    let m = UiFloat::monitor_min;
    let (stone, wood, field, gif, checker) = (stone(), wood(), field(), Gif::new(), checker());
    // The images of the theme of `Draw` (`UiThemeImage`): textures, or frosted glass.
    let sliced = |pixels: &Pixels, border: float| NineSlice::uniform(UiThemeImage::from(pixels.clone_handle()), border);
    let slices = UiSlices::new()
        .with_panel(UiSlice::new(sliced(&stone, 5. / 16.), m(0.03)).with_color(Color::WHITE))
        .with_window(UiSlice::new(sliced(&stone, 5. / 16.), m(0.03)).with_color(Color::WHITE))
        .with_title_bar(UiSlice::new(sliced(&wood, 4. / 12.), m(0.02)))
        .with_button(UiSlice::new(sliced(&wood, 4. / 12.), m(0.02)))
        .with_field(UiSlice::new(sliced(&field, 4. / 12.), m(0.02)).with_active(Color::rgba(0.8, 0.95, 1., 1.)))
        .with_tooltip(UiSlice::new(sliced(&wood, 4. / 12.), m(0.015)).with_color(Color::WHITE));
    let theme = Rc::new(UiDrawTheme::new().with_slices(slices));
    let (mut clicks, mut name, mut sound, mut window_open) = (0, "Ferris".to_string(), true, true);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.02, 0.022, 0.028, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let corner = columns.ui_world(&m(0.03));

        // The same texture, stretched or sliced, at three sizes.
        {
            let mut panel = columns.ui_panel(UiVec::new(m(0.55), UiFloat::ZERO), UiSeparatorAxis::Y);
            panel.ui_title("Stretched or sliced");
            panel.ui_add(UiText::caption("The same texture of 16 x 16 pixels"));
            let sliced = NineSlice::uniform(&stone, 5. / 16.).with_corner(Vec2::splat(corner));
            for size in [UiVec::splat(m(0.1)), UiVec::new(m(0.24), m(0.07)), UiVec::new(m(0.08), m(0.2))] {
                let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, size.y), UiSeparatorAxis::X);
                row.ui_add(UiImage::new(&stone, size));
                row.ui_add(UiImage::new(sliced, size));
            }
            panel.ui_add(UiText::caption("9slice.png: 48 x 48 pixels, cells of 16"));
            let sliced = NineSlice::uniform(&checker, 1. / 3.).with_corner(Vec2::splat(corner * 1.5));
            let size = UiVec::new(m(0.24), m(0.1));
            let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, size.y), UiSeparatorAxis::X);
            row.ui_add(UiImage::new(&checker, size));
            row.ui_add(UiImage::new(sliced, size));
        }

        // What is sliced is generic.
        {
            let mut panel = columns.ui_panel(UiVec::new(m(0.45), UiFloat::ZERO), UiSeparatorAxis::Y);
            panel.ui_title("Anything inside");
            panel.ui_add(UiText::caption("A gif: only its frames are drawn"));
            panel.ui_add(UiImage::new(NineSlice::uniform(&gif, 4. / 12.).with_corner(Vec2::splat(corner * 0.8)), UiVec::new(UiFloat::ZERO, m(0.14))));
            panel.ui_add(UiText::caption("Shapes, cut by the scissor"));
            panel.ui_add(UiImage::new(NineSlice::uniform(Shapes, 0.3).with_corner(Vec2::splat(corner * 1.6)), UiVec::new(UiFloat::ZERO, m(0.14))));
            panel.ui_add(UiImage::new(NineSlice::uniform(Shapes, 0.3).with_corner(Vec2::splat(corner * 1.6)), UiVec::new(m(0.16), m(0.3))));
        }

        // A whole theme.
        {
            let mut themed = columns.ui_scope_theme(theme.clone_handle());
            // The texts and the elements inside the borders of stone.
            let mut themed = themed.ui_scope_style_mut(|style| style.padding = m(0.035));
            let mut panel = themed.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            panel.ui_title("A theme");
            panel.ui_add(UiText::caption("Sliced: the panel, the buttons, the fields"));
            let button = panel.ui_button(ui_format!("Clicked {clicks} times"));
            if button.is_clicked() {
                clicks += 1;
            }
            panel.ui_tooltip(button.id, "A tooltip of wood");
            panel.ui_property("Name").ui_text_input(&mut name);
            panel.ui_checkbox(&mut sound, "Sound");
            if panel.ui_button("Open the window").is_clicked() {
                window_open = true;
            }
            drop(panel);
            let window = UiWindow::new(UiText::title("A window of stone")).with_align(UiAlign(vec2(0.97, 0.06))).with_size(UiVec::new(m(0.42), m(0.2)));
            if let Some(mut window) = themed.ui_window(&window, &mut window_open) {
                window.ui_text("Its title bar is of wood.");
                window.ui_button("A button");
            }
        }
    }
}
