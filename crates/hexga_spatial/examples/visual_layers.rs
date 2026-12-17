//! Several spatials seen as one: [`SpatialLayers`]. Each layer has its own acceleration structure, and stays usable on its own.
//!
//! - 1, 2, 3: choose a layer. Arrow keys or WASD: move everything inside it.
//! - Space: shows / hides the chosen layer. It leaves the queries: it isn't in the layers anymore.
//! - Mouse: the entities under the square, then the nearest ones, whatever their layer: one query for every layer.
//!
//! `cargo run -p hexga_spatial --example visual_layers`
use hexga_engine::prelude::*;
use hexga_engine::random::RngDummy64;

const WIDTH: float = 32.;
const HEIGHT: float = 18.;
/// The number of nearest entities linked to the cursor.
const NEAREST: usize = 6;
/// How fast a layer is moved, in units per second.
const SPEED: float = 8.;

#[derive(Clone, Copy, Debug)]
struct Entity {
    /// Moves by itself.
    velocity: Vec2,
}

type LayerId = hexga_engine::generational::gen_id::GenID<Spatial2<Entity>>;

struct LayerInfo {
    name: &'static str,
    color: Color,
    /// Where the layer is. `None` when it is hidden.
    id: Option<LayerId>,
    /// The layer while it is hidden.
    hidden: Option<Spatial2<Entity>>,
}

/// Random entities, the same ones every run.
fn random_layer(seed: u64, count: usize, min_size: float, max_size: float, speed: float) -> Spatial2<Entity> {
    let mut rng = RngDummy64::from_seed(seed);
    let mut random = |min: float, max: float| rng.random_inside::<float, _>(&(min..max));
    (0..count)
        .map(|_| {
            let size = vec2(random(min_size, max_size) * 1.6, random(min_size, max_size));
            let pos = vec2(random(0., WIDTH - size.x), random(0., HEIGHT - size.y));
            (Rect2::new(pos, size), Entity { velocity: vec2(random(-1., 1.), random(-0.3, 0.3)) * speed })
        })
        .collect()
}

#[hexga_engine::main]
async fn main() {
    let mut layers = SpatialLayers::default();
    let mut add = |name, color, spatial| LayerInfo { name, color, id: Some(layers.push(spatial)), hidden: None };
    let mut infos = [
        add("clouds", Color::rgb(0.03, 0.04, 0.08), random_layer(1, 14, 1.5, 3., 0.6)),
        add("platforms", Color::rgb(0.04, 0.2, 0.09), random_layer(2, 24, 0.5, 1., 0.)),
        add("birds", Color::rgb(0.9, 0.3, 0.05), random_layer(3, 40, 0.2, 0.4, 3.)),
    ];
    let mut chosen = 1;

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs().min(0.05);

        for (index, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].into_iter().enumerate() {
            if Input.is_pressed(key) {
                chosen = index;
            }
        }
        let info = &mut infos[chosen];
        if Input.is_pressed(KeyCode::Space) {
            match info.id.take() {
                Some(id) => info.hidden = layers.remove(id),
                None => info.id = info.hidden.take().map(|spatial| layers.push(spatial)),
            }
        }

        // Only one layer.
        let delta = (Input.direction_float(DpadAction::arrows()) + Input.direction_float(DpadAction::wasd())) * SPEED * dt;
        if let Some(id) = info.id
            && delta != Vec2::ZERO
        {
            layers[id].view_move().for_each_move(|mut entity| {
                entity.move_by(delta);
            });
        }
        // Every layer at once.
        layers.view_move().for_each_move(|mut entity| {
            let delta = entity.value().velocity * dt;
            if delta != Vec2::ZERO {
                // Comes back on the other side.
                let rect = entity.bounding_box().moved_by(delta);
                let wrap = |pos: float, size: float, max: float| (pos + size).rem_euclid(max + size) - size;
                entity.set_pos(vec2(wrap(rect.pos.x, rect.size.x, WIDTH), wrap(rect.pos.y, rect.size.y, HEIGHT)));
            }
        });

        let focused = Draw.focus(rect2(0., 0., WIDTH, HEIGHT));
        let cursor = focused.pixel_to_world(Input.mouse_pos());
        Draw.set_thickness(UiNumber::pixel(2.).to_world());
        (Color::rgb(0.005, 0.006, 0.012), focused.got).draw();

        // In the order of the infos: a layer hidden then shown again has another id.
        for info in &infos {
            let Some(id) = info.id else { continue };
            for entity in &layers[id].view() {
                (info.color, entity.bounding_box()).draw();
            }
        }
        if let Some(id) = infos[chosen].id {
            for entity in &layers[id].view() {
                DrawOutline::new(entity.bounding_box()).with_color(Color::WHITE).draw();
            }
        }

        // One query for every layer.
        let area = Rect2::new_centered(cursor, Vec2::splat(4.));
        let view = layers.view();
        let under = view.view().cropped(area);
        DrawOutline::new(area).with_color(Color::GRAY).draw();
        for entity in &under {
            DrawOutline::new(entity.bounding_box()).with_color(Color::YELLOW).draw();
        }
        let mut nb_by_layer = [0; 3];
        for entity in view.iter_nearest(cursor).take(NEAREST) {
            let layer = infos.iter().position(|info| info.id == Some(entity.key().layer)).unwrap();
            nb_by_layer[layer] += 1;
            let line = Segment2::new(cursor, entity.bounding_box().center());
            DashedLine::new(line).with_dash(0.25, 0.15).moving(DashDirection::Forward, 1.).with_color(Color::MAGENTA).draw();
        }

        let nearest: Vec<_> = infos.iter().zip(nb_by_layer).map(|(info, nb)| format!("{nb} {}", info.name)).collect();
        let hidden = if infos[chosen].id.is_none() { " (hidden)" } else { "" };
        CurrentWindow.set_title(format!(
            "SpatialLayers | layer {}: {}{hidden} | {} entities in {} layers | in the square: {} | nearest: {}",
            chosen + 1,
            infos[chosen].name,
            view.iter().count(),
            layers.len(),
            under.iter().count(),
            nearest.join(", "),
        ));
    }
}
