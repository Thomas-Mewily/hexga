//! Textures on a network of trajectories ([`TrajectoryNetwork`]): pipes on connected curves, crossing ones, and a train of
//! rocks bent along them across the junctions.
//!
//! - Each edge is a pipe (`asset/pipe.png`, see the `pipe` example): its end drawn only at a dead end, its middle elsewhere.
//! - The pipes merge at the junctions: near them, the colors of the pipes are drawn one after the other, from their rim to their
//!   middle, with a round joint at the junction. Each point has the color of the pipe it is the most inside of.
//! - The two diagonals cross without a junction: one pipe goes over the other.
//! - The train follows the ways its engine went along ([`NetworkPath`]: several edges as one trajectory), so each rock is bent
//!   across the junctions too ([`DrawAlong`]). At a junction, the engine goes along its switch, else the first other way.
//!
//! Run with `cargo run -p hexga_trajectory --example network_texture`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// The height of a pipe: each part is as long as high (its pixels are square).
const THICKNESS: float = 0.13;
/// How many parts of a pipe merge with the others, from a junction.
const NEAR: usize = 3;
/// The length and the height of a rock of the train.
const WAGON: Vec2 = vec2(0.2, 0.1);
const WAGONS: usize = 5;
const SPEED: float = 0.35;

/// A rail yard: a loop with dead ends, and two diagonals crossing in the middle.
fn network() -> TrajectoryNetwork {
    let mut network = TrajectoryNetwork::new();
    let nodes = [vec2(-1.6, 0.55), vec2(-0.9, 0.55), vec2(0.0, 0.8), vec2(0.9, 0.55), vec2(1.6, 0.55), vec2(-0.9, -0.45), vec2(0.9, -0.45), vec2(-1.6, -0.45)].map(|pos| network.add_node(pos));
    let curve = TrajectoryInterpolation::CatmullRom;
    let mut connect = |a: usize, b: usize, via: &[Vec2]| network.connect_through(nodes[a], nodes[b], via.iter().copied(), curve);
    connect(0, 1, &[]);
    connect(1, 2, &[vec2(-0.5, 0.75)]);
    connect(2, 3, &[vec2(0.5, 0.75)]);
    connect(3, 4, &[]);
    let left = connect(1, 5, &[vec2(-1.2, 0.05)]);
    connect(3, 6, &[vec2(1.25, 0.05)]);
    let bottom = connect(5, 6, &[vec2(0.0, -0.85)]);
    connect(7, 5, &[]);
    // Crossing in the middle, without a junction.
    connect(1, 6, &[vec2(-0.2, 0.15), vec2(0.4, -0.25)]);
    connect(3, 5, &[vec2(0.2, 0.15), vec2(-0.4, -0.25)]);
    // Down the left side, it goes on along the bottom.
    network.set_switch(nodes[5], Some(left), bottom);
    network
}

/// At a junction: its switch, else the first other way, else back (a dead end).
fn wander(network: &TrajectoryNetwork, node: NodeId, arrived: NetworkWay) -> Option<NetworkWay> {
    network
        .next_way(node, Some(arrived.edge))
        .or_else(|| network.ways_from(node).find(|way| way.edge != arrived.edge))
        .or_else(|| network.can_go(arrived.reversed()).then_some(arrived.reversed()))
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let pipe = Texture::load("experimental/hexga_engine/asset/pipe").expect("failed to read the pipe");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let part = |i: float| TextureRegion::new(pipe.clone_handle(), Rect2::new(vec2(i * 32., 0.), vec2(32., 32.)));
    let parts = [part(0.), part(1.), part(2.)];
    // The colors across the middle part of a pipe (32 pixels high), from its rim to its middle: how far from its middle each one
    // goes, in its pixels, and one of its pixels of this color (to draw with it: the same color).
    let pixel = |y: float| TextureRegion::new(pipe.clone_handle(), Rect2::new(vec2(48., y), vec2(1., 1.)));
    let bands = [(15., pixel(1.)), (14., pixel(2.)), (12., pixel(4.)), (9., pixel(7.)), (4., pixel(12.))];
    let network = network();

    // The engine of the train, and the ways it went along (the last one: where it is).
    let mut engine = NetworkCursor::new(NetworkPos::new(EdgeId(0), 0.), true);
    let mut ways: Vec<NetworkWay> = Vec::with_capacity(16);
    ways.push(engine.way());
    // Its rocks behind it from the start.
    engine.advance_with(&network, WAGON.x * WAGONS as float, |node, arrived| {
        let next = wander(&network, node, arrived);
        ways.extend(next);
        next
    });

    loop {
        let frame = AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        let dead_end = |node: NodeId| network.edges().iter().filter(|edge| edge.from == node || edge.to == node).count() == 1;
        // How many parts a pipe of this length has, and how long each is.
        let split = |length: float| {
            let count = Ord::max((length / THICKNESS).round() as usize, 1);
            (count, length / count as float)
        };
        // The parts of a pipe near a junction: where two pipes meeting with a small angle still are one over the other.
        let near = |from: NodeId, to: NodeId, i: usize, count: usize| (i < NEAR && !dead_end(from)) || (i + NEAR >= count && !dead_end(to));

        // The pipes, except near the junctions: the end of a pipe only at a dead end.
        for edge in network.edges() {
            let (count, each) = split(edge.trajectory.lap_length());
            for i in 0..count {
                if near(edge.from, edge.to, i, count) {
                    continue;
                }
                let region = match i {
                    0 if dead_end(edge.from) => &parts[0],
                    i if i + 1 == count && dead_end(edge.to) => &parts[2],
                    _ => &parts[1],
                };
                DrawAlong::new(&edge.trajectory, each * (i as float + 0.5), vec2(each, THICKNESS)).with_texture(region).with(Sampler::NEAREST).draw();
            }
        }
        // Near the junctions, the pipes merge. Their colors one after the other, from their rim to their middle: a band of each
        // color along the pipes, and a disc at the junction (a round joint, it fills the outside of the bends). Each one over all the
        // bands and discs of the colors before it, so each point has the color of the pipe (or joint) it is the most inside of.
        for (radius, color) in &bands {
            for node in network.node_ids() {
                if !dead_end(node) {
                    DrawCircle::new(network.node(node).pos, THICKNESS * radius / 32.).with_texture(color).with(Sampler::NEAREST).draw();
                }
            }
            for edge in network.edges() {
                let (count, each) = split(edge.trajectory.lap_length());
                for i in (0..count).filter(|&i| near(edge.from, edge.to, i, count)) {
                    DrawAlong::new(&edge.trajectory, each * (i as float + 0.5), vec2(each, THICKNESS * radius * 2. / 32.)).with_texture(color).with(Sampler::NEAREST).draw();
                }
            }
        }

        // The train: the engine moves, the ways behind it that no rock is on are forgotten.
        engine.advance_with(&network, SPEED * frame.dt.secs(), |node, arrived| {
            let next = wander(&network, node, arrived);
            ways.extend(next);
            next
        });
        let behind = |ways: &[NetworkWay]| ways[..ways.len() - 1].iter().map(|way| network.length(way.edge)).sum::<float>();
        while ways.len() > 1 && behind(&ways) - network.length(ways[0].edge) > WAGON.x * WAGONS as float {
            ways.remove(0);
        }
        let along = if engine.forward { engine.pos.distance } else { network.length(engine.pos.edge) - engine.pos.distance };
        let head = behind(&ways) + along;
        let path = NetworkPath::new(&network, &ways);
        for i in 0..WAGONS {
            DrawAlong::new(path, head - WAGON.x * (i as float + 0.5), vec2(WAGON.x * 0.92, WAGON.y)).with_texture(&rock).draw();
        }

        DrawText::new("pipes on connected and crossing curves / a train of rocks bent across the junctions", vec2(WORLD.pos.x + 0.08, -0.93), 0.04).with_color(Color::GRAY).draw();
    }
}
