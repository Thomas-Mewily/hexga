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
            Draw.quad().centered(portal, vec2(24., 18.)).color(ground);
            for y in -9..9 {
                for x in -12..12 {
                    if (x + y) % 2 == 0 {
                        Draw.quad().pos(portal + vec2(x as float, y as float)).size(Vec2::ONE).color(tile);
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
                Draw.quad().centered(rock, size).color(rgb(0.18, 0.2, 0.23));
                Draw.quad().centered(rock + size * vec2(-0.1, 0.22), size * vec2(0.65, 0.25))
                    .color(rgb(0.3, 0.33, 0.36));
            }
            Draw.circle().center(portal).radius(0.85 + 0.05 * (time * 3.).sin()).color(accent);
            Draw.circle().center(portal).radius(0.65).color(ground);
            Draw.quad().centered(portal, vec2(0.55, 0.55)).color(accent);
            let label = if area == 0 { "MOSS GARDEN" } else { "AMBER QUARRY" };
            Draw.text(label).pos(portal + vec2(-2., 2.)).size(0.4).color(accent);
        }
        Draw.quad().centered(player + vec2(0.08, -0.1), vec2(0.55, 0.55)).color(Color::BLACK);
        Draw.quad().centered(player, vec2(0.5, 0.5)).color(Color::WHITE);
    });
}
