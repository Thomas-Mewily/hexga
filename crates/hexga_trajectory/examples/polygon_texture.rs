//! Polygons filled with seamless textures, with a texture repeated along their edge: floating islands.
//!
//! - The rock is repeated in the world ([`DrawPolygon::with_tile`]), not stretched on each island: move one with the mouse, the rock
//!   stays in place, and it continues from an island to another one.
//! - A second seamless texture (some moss, made here) is drawn over it, at another scale.
//! - The edge is a texture bent all along the island ([`DrawAlong::whole`]), repeated a whole number of times
//!   ([`DrawAlong::with_texture_every`]): some grass, or a pipe (its two ends join).
//!
//! Run with `cargo run -p hexga_trajectory --example polygon_texture`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// The ui, on the right.
const PANEL: Rect2 = rect2(16. / 9. - 1., -0.97, 0.97, 1.94);

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    None,
    Grass,
    Pipe,
}

/// Patches of moss, transparent between them. It is made of waves with a whole number of periods: its sides join.
fn moss() -> Image {
    const SIDE: int = 128;
    Image::from_fn(vec2i(SIDE, SIDE), |p: Vec2i| {
        let (x, y) = (p.x as float / SIDE as float, p.y as float / SIDE as float);
        let wave = |i: float, j: float, phase: float| ((x * i + y * j) * std::f64::consts::TAU as float + phase).sin();
        let patch = wave(1., 2., 0.3) + wave(-2., 1., 1.7) + wave(3., 1., 4.) * 0.6 + wave(1., -4., 2.) * 0.5 + wave(5., 6., 0.) * 0.3;
        let grain = wave(23., 9., 0.) * wave(-7., 19., 1.);
        let alpha = float::clamp((patch - 0.4) * 2., 0., 1.) * 230.;
        ColorU8::rgba((70. + grain * 20.) as u8, (125. + grain * 35.) as u8, 45, alpha as u8)
    })
}

/// Blades of grass over some earth: its left side joins its right one. The outside is at the top.
fn grass() -> Image {
    const SIZE: Vec2i = vec2i(32, 16);
    const HEIGHTS: [int; 16] = [9, 13, 10, 15, 11, 9, 14, 12, 9, 12, 16, 10, 13, 9, 11, 14];
    const ROOTS: [int; 16] = [4, 3, 5, 4, 2, 4, 5, 3, 4, 2, 3, 5, 4, 3, 5, 3];
    Image::from_fn(SIZE, |p: Vec2i| {
        let i = (p.x / 2) as usize;
        if p.y >= HEIGHTS[i] || p.y < ROOTS[i] {
            return ColorU8::rgba(60, 140, 50, 0);
        }
        let light = (p.y * 6 + (i as int % 3) * 14) as u8;
        ColorU8::rgba(45 + light / 2, 110 + light, 40 + light / 3, 255)
    })
}

/// Whether `pos` is in the polygon: a line going right from it crosses its edges an odd number of times.
fn is_inside(points: &[TrajectoryPoint], pos: Vec2) -> bool {
    let edges = points.iter().zip(points.iter().cycle().skip(1));
    let crossed = |a: Vec2, b: Vec2| (a.y > pos.y) != (b.y > pos.y) && pos.x < a.x + (b.x - a.x) * (pos.y - a.y) / (b.y - a.y);
    edges.filter(|(a, b)| crossed(a.pos, b.pos)).count() % 2 == 1
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let pipe = Texture::load("experimental/hexga_engine/asset/pipe").expect("failed to read the pipe");
    let (moss, grass) = (Texture::from(&moss()), Texture::from(&grass()));

    let mut islands = [
        Trajectory::polygon([vec2(-1.6, 0.35), vec2(-1.3, 0.75), vec2(-0.8, 0.62), vec2(-0.45, 0.8), vec2(-0.1, 0.4), vec2(-0.55, 0.3), vec2(-0.9, 0.05)]),
        Trajectory::polygon([vec2(-1.55, -0.25), vec2(-1.0, -0.2), vec2(-1.0, -0.5), vec2(-0.6, -0.5), vec2(-0.6, -0.85), vec2(-1.55, -0.85)]),
        // One of its corners stays sharp.
        Trajectory::polygon([TrajectoryPoint::new(vec2(0.1, 0.1)), TrajectoryPoint::new(vec2(0.65, 0.2)), TrajectoryPoint::new(vec2(0.6, -0.7)), TrajectoryPoint::new(vec2(0.25, -0.8)).with_corner(TrajectoryCorner::Sharp), TrajectoryPoint::new(vec2(-0.2, -0.3))]),
    ];
    let mut dragged: Option<usize> = None;
    let mut mouse = Vec2::ZERO;
    let (mut rock_tile, mut moss_tile, mut moss_alpha): (float, float, float) = (0.7, 0.45, 0.8);
    let mut edge = Edge::Grass;
    let (mut edge_height, mut corner): (float, float) = (0.1, 0.12);

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.35, 0.55, 0.75));
        let _focus = Draw.focus(WORLD);

        let moved = Input.mouse_pos_world() - mouse;
        mouse += moved;
        if Input.is_pressed(MouseButton::Left) && !Draw.with_ui(|ui| ui.memory.is_hovered()) {
            dragged = islands.iter().position(|island| is_inside(island.points(), mouse));
        }
        if !Input.is_down(MouseButton::Left) {
            dragged = None;
        }
        if let Some(i) = dragged {
            for point in islands[i].points_mut() {
                point.pos += moved;
            }
        }

        let repeat = SamplerAddress::Repeat;
        for island in &mut islands {
            island.set_corner(TrajectoryCorner::Round(corner));
            let fill = DrawPolygon::new(&*island);
            fill.with_tile(Vec2::splat(rock_tile)).with_texture(&rock).with(Sampler::LINEAR.with_address(repeat)).draw();
            fill.with_tile(Vec2::splat(moss_tile)).with_texture(&moss).with_color(Color::rgba(1., 1., 1., moss_alpha)).with(Sampler::LINEAR.with_address(repeat)).draw();

            let along = DrawAlong::whole(&*island, edge_height);
            match edge {
                Edge::None => DrawOutline::new(&*island).with_thickness(0.01).with_color(Color::rgb(0.1, 0.1, 0.12)).draw(),
                // The image is twice as long as high.
                Edge::Grass => along.with_texture_every(edge_height * 2., &grass).with(Sampler::NEAREST.with_address(repeat)).draw(),
                // The image has 3 square parts: the start, the middle and the end.
                Edge::Pipe => along.with_texture_every(edge_height * 3., &pipe).with(Sampler::NEAREST.with_address(repeat)).draw(),
            }
        }

        let ui = &mut Draw;
        ui.ui_place_next(PANEL);
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Inside");
        panel.ui_text("Size of the rock");
        panel.ui_slider(&mut rock_tile, 0.1..=2.);
        panel.ui_text("Size of the moss");
        panel.ui_slider(&mut moss_tile, 0.1..=2.);
        panel.ui_text("Moss");
        panel.ui_slider(&mut moss_alpha, 0. ..=1.);
        panel.ui_title("Edge");
        panel.ui_radios(&mut edge, &[(Edge::None, "Line"), (Edge::Grass, "Grass"), (Edge::Pipe, "Pipe")], UiChoiceLook::Button);
        panel.ui_text("Height");
        panel.ui_slider(&mut edge_height, 0.02..=0.25);
        panel.ui_text("Radius of the corners");
        panel.ui_slider(&mut corner, 0. ..=0.4);
    }
}
