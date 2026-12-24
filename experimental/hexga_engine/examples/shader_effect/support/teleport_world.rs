//! Shared world for the single and overlapping teleport transition examples.
use hexga_engine::prelude::*;

pub const PORTALS: [Vec2; 2] = [vec2(0., 0.), vec2(40., 0.)];
pub const DURATION: float = 1.25;
pub const REACH: float = 1.1;

pub fn render_world(target: &RenderTarget, camera: Vec2, player: Vec2, time: float) {
    Draw.with_render_target(target.clone_handle(), |pen| {
        pen.clear_target(rgb(0.018, 0.025, 0.04));
        let _camera = Draw.focus(Rect2::new_centered(camera, vec2(20., 12.)));
        for (area, portal) in PORTALS.into_iter().enumerate() {
            let (ground, tile, accent) = if area == 0 {
                (rgb(0.035, 0.12, 0.11), rgb(0.05, 0.16, 0.14), rgb(0.1, 0.85, 0.8))
            } else {
                (rgb(0.16, 0.06, 0.035), rgb(0.21, 0.09, 0.045), rgb(1., 0.48, 0.1))
            };
            Rect2::new_centered(portal, vec2(24., 18.)).with_color(ground).draw();
            for y in -9..9 {
                for x in -12..12 {
                    if (x + y) % 2 == 0 {
                        Rect2::new(portal + vec2(x as float, y as float), Vec2::ONE).with_color(tile).draw();
                    }
                }
            }
            // Small scattered garden stones versus large quarry slabs. Positions
            // and sizes differ so the camera reveal changes silhouettes as well as color.
            // These are decorative; the space around each pad stays clear.
            let rocks = if area == 0 {
                [
                    (vec2(-5., 3.), vec2(1.3, 0.85)),
                    (vec2(-3.5, 3.6), vec2(0.65, 0.5)),
                    (vec2(4.5, 1.), vec2(1., 1.4)),
                    (vec2(-3., -3.5), vec2(1.8, 0.65)),
                    (vec2(5.5, -3.), vec2(0.75, 0.9)),
                ]
            } else {
                [
                    (vec2(-6., 0.5), vec2(2., 4.5)),
                    (vec2(3.5, 3.5), vec2(5., 1.2)),
                    (vec2(6., -1.), vec2(1.4, 2.8)),
                    (vec2(1.5, -3.5), vec2(3.8, 1.5)),
                    (vec2(-4., -4.), vec2(1.6, 1.2)),
                ]
            };
            for (offset, size) in rocks {
                let rock = portal + offset;
                Rect2::new_centered(rock, size).with_color(rgb(0.18, 0.2, 0.23)).draw();
                Rect2::new_centered(rock + size * vec2(-0.1, 0.22), size * vec2(0.65, 0.25))
                    .with_color(rgb(0.3, 0.33, 0.36))
                    .draw();
            }
            DrawCircle::new(portal, 0.85 + 0.05 * (time * 3.).sin()).with_color(accent).draw();
            DrawCircle::new(portal, 0.65).with_color(ground).draw();
            Rect2::new_centered(portal, vec2(0.55, 0.55)).with_color(accent).draw();
            let label = if area == 0 { "MOSS GARDEN" } else { "AMBER QUARRY" };
            DrawText::new(label, portal + vec2(-2., 2.), 0.4).with_color(accent).draw();
        }
        Rect2::new_centered(player + vec2(0.08, -0.1), vec2(0.55, 0.55)).with_color(Color::BLACK).draw();
        Rect2::new_centered(player, vec2(0.5, 0.5)).with_color(Color::WHITE).draw();
    });
}
