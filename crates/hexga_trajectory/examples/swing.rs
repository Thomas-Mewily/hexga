//! The white trail behind the blade of a sword, made of the triangles of a [`DrawAlong`] ([`DrawAlong::triangles_in`]).
//!
//! - Each attack is a [`Trajectory`]: where the tip of the blade goes. The trail is the part of it the blade went along just before.
//! - Its triangles are the ones of a texture bent along it (see the `pipe` example), changed before they are drawn: thinner and more
//!   transparent toward its end.
//! - The same triangles know what they hit: a target is hit when it is in one of them.
//! - Click to attack toward the mouse: each click is the next attack of the combo. Without a click, it attacks alone.
//!
//! Run with `cargo run -p hexga_trajectory --example swing`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// The trail is what the tip went along during this time, in seconds.
const TRAIL_TIME: float = 0.13;
/// How wide the trail is at the blade.
const TRAIL_WIDTH: float = 0.3;
/// The time between two attacks when nobody clicks, in seconds.
const PAUSE: float = 0.35;
const TARGET_RADIUS: float = 0.07;
const TARGETS: [Vec2; 5] = [vec2(0.62, 0.), vec2(0.35, 0.5), vec2(-0.3, 0.55), vec2(-0.58, -0.2), vec2(0.2, -0.58)];

/// The attacks of the combo, one after the other.
#[derive(Clone, Copy)]
enum Attack {
    /// From its left to its right.
    Down,
    /// Back, from its right to its left.
    Up,
    /// All around.
    Spin,
    /// Straight ahead.
    Thrust,
}
impl Attack {
    const COMBO: [Self; 4] = [Self::Down, Self::Up, Self::Spin, Self::Thrust];

    /// Where the tip of the blade goes, around the origin, toward `direction`.
    fn path(self, direction: Vec2) -> Trajectory {
        // An arc, longer in front than on its sides.
        let arc = |from: float, to: float| {
            let count = 12;
            let point = move |i: usize| {
                let (sin, cos) = from.lerp(to, i as float / count as float).degree().sin_cos();
                vec2(cos * 0.75, sin * 0.65)
            };
            (0..=count).map(point).collect::<Vec<_>>()
        };
        let points = match self {
            Self::Down => arc(120., -100.),
            Self::Up => arc(-100., 120.),
            Self::Spin => arc(120., -270.),
            Self::Thrust => vec![vec2(0.15, 0.), vec2(0.95, 0.)],
        };
        Trajectory::from_points(points.into_iter().map(|p| direction * p.x + vec2(-direction.y, direction.x) * p.y)).with_interpolation(TrajectoryInterpolation::CatmullRom)
    }
    /// How long the blade takes, in seconds.
    fn duration(self) -> float {
        match self {
            Self::Down | Self::Up => 0.3,
            Self::Spin => 0.5,
            Self::Thrust => 0.2,
        }
    }
    /// On which side of the path the trail is ([`DrawAlong::align`]): inside of the arc, like the blade.
    fn align(self) -> float {
        match self {
            Self::Down | Self::Spin => -1.,
            Self::Up => 1.,
            Self::Thrust => 0.,
        }
    }
}

struct Swing {
    attack: Attack,
    path: Trajectory,
    /// Since its start, in seconds.
    time: float,
}
impl Swing {
    fn new(attack: Attack, direction: Vec2) -> Self {
        Self { attack, path: attack.path(direction), time: 0. }
    }
    /// How far the tip is along the path at `time`: slow, then fast, then slow.
    fn distance(&self, time: float) -> float {
        Easing::CubicInOut.eval(time / self.attack.duration()) * self.path.lap_length()
    }
    /// The blade arrived, and its trail joined it.
    fn is_finished(&self) -> bool {
        self.time >= self.attack.duration() + TRAIL_TIME
    }
    /// Behind the tip. `None` when the blade doesn't move.
    fn trail(&self) -> Option<DrawAlong<&Trajectory>> {
        let (from, to) = (self.distance(self.time - TRAIL_TIME), self.distance(self.time));
        let width = if let Attack::Thrust = self.attack { TRAIL_WIDTH * 0.4 } else { TRAIL_WIDTH };
        // Enough cuts for its curve and its color. Not more: there is no texture to stretch.
        (to - from > 1e-3).then(|| DrawAlong::new(&self.path, (from + to) / 2., vec2(to - from, width)).with_align(self.attack.align()).with_splits(16..=32))
    }
}

/// The triangles of the trail, thinner toward its end: `part` of its width at the blade.
fn trail_triangles(trail: DrawAlong<&Trajectory>, part: float) -> impl Iterator<Item = Triangle<AlongPoint>> {
    trail.triangles_in(&Draw).map(move |triangle| triangle.map(|point| point.with_offset(point.offset * part * point.coef.x.sqrt())))
}

#[hexga_engine::main]
async fn main() {
    let mut swing = Swing::new(Attack::COMBO[0], vec2(1., 0.));
    let mut combo = 0;
    // The attack asked while the previous one isn't finished.
    let mut next: Option<Vec2> = None;
    // Since the last click, and since each target was hit, in seconds.
    let mut alone: float = 10.;
    let mut hits = TARGETS.map(|_| float::MAX);
    let (mut triangles, mut slow) = (false, false);

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs() * if slow { 0.1 } else { 1. };
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        alone += frame.dt.secs();
        if Input.is_pressed(MouseButton::Left) && !Draw.with_ui(|ui| ui.memory.is_hovered()) {
            alone = 0.;
            next = Some(Input.mouse_pos_world());
        }
        swing.time += dt;
        if swing.is_finished() {
            if next.is_none() && alone > 2. && swing.time >= swing.attack.duration() + TRAIL_TIME + PAUSE {
                // The next target.
                next = Some(TARGETS[(combo + 1) % TARGETS.len()]);
            }
            if let Some(target) = next.take()
                && target != Vec2::ZERO
            {
                combo += 1;
                swing = Swing::new(Attack::COMBO[combo % Attack::COMBO.len()], target.normalized_euclid());
            }
        }

        // The targets in a triangle of the trail are hit.
        let trail = swing.trail();
        for (target, hit) in TARGETS.iter().zip(&mut hits) {
            *hit += dt;
            if trail.is_some_and(|trail| trail_triangles(trail, 1.).any(|triangle| triangle.map_into(|point| point.pos()).is_inside(*target))) {
                *hit = 0.;
            }
            let shown = (1. - *hit / 0.3).max(0.);
            DrawCircle::new(*target, TARGET_RADIUS * (1. + shown * 0.35)).with_color(Color::rgb(0.5, 0.25, 0.3).lerp(Color::rgb(1., 0.75, 0.3), shown)).draw();
        }

        if let Some(trail) = trail {
            // A blue glow, then a thinner white one over it, on the edge of the blade.
            for (part, color) in [(1., Color::rgba(0.45, 0.7, 1., 0.55)), (0.55, Color::WHITE)] {
                for triangle in trail_triangles(trail, part) {
                    // Transparent toward its end, and toward the hand.
                    let fade = |point: &AlongPoint| point.coef.x * point.coef.x * (1. - (point.offset / (TRAIL_WIDTH * part)).abs() * 0.85);
                    triangle.map_into(|point| point.vertex(color.faded(fade(&point)))).draw();
                }
            }
            if triangles {
                let shown: Vec<_> = trail_triangles(trail, 1.).map(|triangle| triangle.map_into(|point| point.vertex(Color::WHITE))).collect();
                DrawWireframe::new(shown).with_triangles(true).draw();
            }
        }

        // The sword, from the hand to the tip, and who has it.
        let tip = swing.path.pos_at(swing.distance(swing.time));
        let direction = tip.normalized_euclid();
        let side = vec2(-direction.y, direction.x);
        let guard = tip - direction * 0.45;
        DrawLine::new(guard - direction * 0.1, guard).with_thickness(0.025).with_color(Color::rgb(0.45, 0.3, 0.2)).draw();
        Triangle::new(guard - side * 0.025, tip, guard + side * 0.025).with_color(Color::rgb(0.8, 0.85, 0.9)).draw();
        DrawLine::new(guard - side * 0.06, guard + side * 0.06).with_thickness(0.02).with_color(Color::rgb(0.9, 0.7, 0.3)).draw();
        DrawCircle::new(Vec2::ZERO, 0.11).with_color(Color::rgb(0.35, 0.6, 0.45)).draw();

        // On the right, at the top.
        {
            let ui = &mut Draw;
            ui.ui_place_next(Rect2::new(vec2(WORLD.pos.x + WORLD.size.x - 0.95, 0.8), vec2(0.9, 0.18)));
            let mut options = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            options.ui_checkbox(&mut triangles, "Triangles");
            options.ui_checkbox(&mut slow, "Slow motion");
        }
        DrawText::new("click to attack toward the mouse", vec2(WORLD.pos.x + 0.08, 0.9), 0.045).with_color(Color::GRAY).draw();
    }
}
