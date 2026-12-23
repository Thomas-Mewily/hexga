//! A network of trajectories ([`TrajectoryNetwork`]): curves joined at their ends, branching at junctions. Movers go to the
//! mouse along it, by the shortest way ([`NetworkDistances`], [`NetworkCursor::move_toward`]).
//!
//! - The target is the closest point of the network to the mouse (the white ring). Without the mouse, it goes around by itself.
//! - Two curves cross in the middle without a junction: the movers can't turn there.
//! - The curve with arrows is one way: the movers only go along it the way of its arrows.
//! - The orange train goes along the network by itself: at a junction, along its switch (the yellow dot), else along the
//!   first other way. Click near a junction to change its switch.
//!
//! Run with `cargo run -p hexga_trajectory --example network_movers`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
const COLORS: [Color; 8] = [Color::RED, Color::GREEN, Color::CYAN, Color::MAGENTA, Color::YELLOW, Color::BLUE, Color::WHITE, Color::ORANGE];

/// The network: loops, dead ends, a crossing without a junction, a one way.
fn network() -> (TrajectoryNetwork, EdgeId) {
    let mut network = TrajectoryNetwork::new();
    let nodes = [
        vec2(-1.55, 0.6),
        vec2(-0.9, 0.3),
        vec2(-0.2, 0.7),
        vec2(0.6, 0.65),
        vec2(1.4, 0.4),
        vec2(1.45, -0.5),
        vec2(0.5, -0.25),
        vec2(-0.3, -0.35),
        vec2(-1.2, -0.6),
        vec2(-1.6, -0.1),
        vec2(0.3, -0.85),
    ]
    .map(|pos| network.add_node(pos));
    let curve = TrajectoryInterpolation::CatmullRom;
    let mut connect = |a: usize, b: usize, via: &[Vec2]| network.connect_through(nodes[a], nodes[b], via.iter().copied(), curve);
    connect(0, 1, &[]);
    connect(1, 2, &[vec2(-0.6, 0.6)]);
    connect(2, 3, &[vec2(0.2, 0.9)]);
    connect(3, 4, &[vec2(1.0, 0.75)]);
    connect(4, 5, &[vec2(1.7, 0.0)]);
    connect(5, 6, &[vec2(1.0, -0.6)]);
    connect(6, 7, &[vec2(0.1, -0.15)]);
    connect(7, 8, &[vec2(-0.8, -0.7)]);
    connect(8, 1, &[vec2(-1.25, -0.1)]);
    connect(8, 9, &[]);
    connect(7, 10, &[vec2(-0.05, -0.75)]);
    // These two cross without a junction.
    connect(2, 6, &[vec2(0.05, 0.25)]);
    connect(1, 6, &[vec2(-0.3, 0.15), vec2(0.25, 0.15)]);
    let one_way = connect(3, 6, &[vec2(0.9, 0.2)]);
    network.set_one_way(one_way, true);
    (network, one_way)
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
    let (mut network, one_way) = network();
    let edge_count = network.edges().len();
    let mut movers: [NetworkCursor; 8] = std::array::from_fn(|i| {
        let edge = EdgeId(i * 5 % edge_count);
        NetworkCursor::new(NetworkPos::new(edge, network.length(edge) / 2.), true)
    });
    let mut distances = NetworkDistances::new();
    let mut train = NetworkCursor::new(NetworkPos::new(EdgeId(3), 0.), true);
    let mut wanderer = NetworkCursor::new(NetworkPos::new(EdgeId(6), 0.), true);
    let arrow = Triangle::from_array([vec2(0.035, 0.), vec2(-0.025, 0.025), vec2(-0.025, -0.025)]);
    let mut time: float = 0.;
    // When the mouse moved last.
    let mut mouse_time: float = -10.;

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs();
        time += dt;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);
        let mouse = Input.mouse_pos_world();
        if Input.mouse_delta() != Vec2::ZERO {
            mouse_time = time;
        }

        // A click near a junction: its next switch.
        if Input.is_pressed(MouseButton::Left)
            && let Some(node) = network.node_ids().find(|&node| (network.node(node).pos - mouse).length() < 0.1)
        {
            let next = match network.switch(node, None) {
                Some(edge) => network.ways_from(node).skip_while(|way| way.edge != edge).nth(1).or_else(|| network.ways_from(node).next()),
                None => network.ways_from(node).next(),
            };
            if let Some(way) = next {
                network.set_switch(node, None, way.edge);
            }
        }

        // The target, and the shortest ways to it.
        let target = match time - mouse_time < 2. {
            true => network.nearest(mouse).map(|nearest| nearest.pos).unwrap_or(wanderer.pos),
            false => {
                wanderer.advance_with(&network, 0.25 * dt, |node, arrived| wander(&network, node, arrived));
                wanderer.pos
            }
        };
        distances.update(&network, target);
        for (i, mover) in movers.iter_mut().enumerate() {
            mover.move_toward(&network, &distances, (0.25 + i as float * 0.06) * dt);
        }
        train.advance_with(&network, 0.4 * dt, |node, arrived| wander(&network, node, arrived));

        // The network.
        for (i, edge) in network.edges().iter().enumerate() {
            let color = if EdgeId(i) == one_way { Color::rgb(0.5, 0.4, 0.8) } else { Color::rgb(0.3, 0.4, 0.6) };
            DrawOutline::new(Curve::new(&edge.trajectory)).with_thickness(0.014).with_color(color).draw();
            if EdgeId(i) == one_way {
                DrawOn::new(&edge.trajectory, arrow).with_every(0.2).with_offset(0.1).with_color(color).draw();
            }
        }
        for node in network.node_ids() {
            let pos = network.node(node).pos;
            let edges = network.edges().iter().filter(|edge| edge.from == node || edge.to == node).count();
            DrawCircle::new(pos, if edges > 2 { 0.03 } else { 0.018 }).with_color(Color::rgb(0.5, 0.6, 0.8)).draw();
            // Its switch: a dot on the edge it sends to.
            if let Some(edge) = network.switch(node, None) {
                let length = network.length(edge);
                let along = if network.edge(edge).from == node { 0.09 } else { length - 0.09 };
                DrawCircle::new(network.sample(NetworkPos::new(edge, along)).pos, 0.018).with_color(Color::YELLOW).draw();
            }
        }

        let target_pos = network.sample(target).pos;
        if time - mouse_time < 2. {
            DrawLine::new(mouse, target_pos).with_thickness(0.004).with_color(Color::GRAY).draw();
        }
        DrawOutline::new(Circle::new(target_pos, 0.045)).with_thickness(0.01).with_color(Color::WHITE).draw();
        for (i, mover) in movers.iter().enumerate() {
            DrawCircle::new(mover.pos_in(&network), 0.025).with_color(COLORS[i]).draw();
        }
        let sample = train.sample(&network);
        DrawLine::new(sample.pos, sample.pos + sample.tangent * 0.1).with_thickness(0.012).with_color(Color::ORANGE).draw();
        DrawCircle::new(sample.pos, 0.04).with_color(Color::ORANGE).draw();

        DrawText::new("the movers go to the mouse / click near a junction to change its switch (yellow)", vec2(WORLD.pos.x + 0.08, -0.93), 0.04).with_color(Color::GRAY).draw();
    }
}
