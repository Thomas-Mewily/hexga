//! Animations of any value (positions, colors, sizes, your own types), and the ways to combine them.
//!
//! - Top: the same keyframes (the grey dots) with each interpolation, from top to bottom: step, linear, quad in out,
//!   bounce out, bezier. The value is a `Dot`, a type of this example: a position and a color.
//! - Bottom left: a crossfade between two animations of colors. `C` changes of animation.
//! - Bottom middle: a stack of animations: `Space` (or a click) interrupts the pulse with a pop, then the pulse continues.
//! - Bottom right: a queue of moves: each press of an arrow (or `WASD`) queues a move, played when the previous ones are over.
//! - `P` toggles ping-pong on the top rows: forward, then backward.
//!
//! The coordinates go from `-1` to `1` on each axis, `(0, 0)` at the center of the window.
//!
//! Run with `cargo run -p hexga_animation --example values`
// The gpu types (wgpu) are deep: checking that they are `Sync` goes past the default recursion limit (128).
#![recursion_limit = "256"]
use hexga_engine::prelude::*;

/// Any value that can be interpolated ([`Lerp`]) can be animated with an [`Interpolation`]. With [`Step`], any value at
/// all (only cloned).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Dot {
    pos: Vec2,
    color: Color,
}

impl Lerp<float> for Dot {
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, coef: float) -> Self {
        Self 
        { 
            pos: self.pos.lerp_unclamped(dest.pos, coef), 
            color: self.color.lerp_unclamped(dest.color, coef) 
        }
    }
}

/// The colors of the keyframes.
const COLORS: [Color; 5] = [Color::RED, Color::ORANGE, Color::YELLOW, Color::GREEN, Color::CYAN];

/// The keyframes of a row: a zigzag from left to right, then back to the first one (the animation repeats).
fn keyframes(y: float) -> [Dot; 5] {
    std::array::from_fn(|i| Dot { pos: vec2(-0.8 + 0.4 * i as float, y + if i % 2 == 0 { 0.06 } else { -0.06 }), color: COLORS[i] })
}

type ColorAnimation = Animation<AnimationModel<Color, Interpolation>>;
type SizeAnimation = Animation<AnimationModel<float, Interpolation>>;
type MoveAnimation = Animation<AnimationModel<Vec2, Interpolation>>;

/// Colors going from one to the next, again and again.
fn colors(colors: [Color; 3]) -> ColorAnimation {
    Animation::new(AnimationModel::from_values(colors, 0.4.secs()).with_interpolation(Interpolation::LINEAR))
}

/// A move from `from` to `to`, played once.
fn move_to(from: Vec2, to: Vec2) -> MoveAnimation {
    let mut model = AnimationModel::new().with_interpolation(Interpolation::lerp(Easing::CubicInOut)).with_repeat(false);
    // A keyframe goes to the next one during its duration: the last one is where it stays.
    model.push_value(from, 0.25.secs()).push_value(to, Duration::ZERO);
    Animation::new(model)
}

#[hexga_engine::main]
async fn main() {
    let interpolations = [
        Interpolation::STEP,
        Interpolation::LINEAR,
        Interpolation::lerp(Easing::QuadInOut),
        Interpolation::lerp(Easing::BounceOut),
        Interpolation::BEZIER,
    ];
    let mut rows: Vec<(Animation<AnimationModel<Dot, Interpolation>>, [Dot; 5])> = interpolations
        .into_iter()
        .enumerate()
        .map(|(i, interpolation)| {
            let keyframes = keyframes(0.8 - 0.22 * i as float);
            let model = AnimationModel::from_values(keyframes, 0.6.secs()).with_interpolation(interpolation);
            (Animation::new(model), keyframes)
        })
        .collect();

    // The crossfade blends the previous animation into the new one.
    let warm = [Color::RED, Color::ORANGE, Color::YELLOW];
    let cold = [Color::BLUE, Color::CYAN, Color::MAGENTA];
    let mut ping_pong = false;
    let title = |ping_pong: bool| {
        let state = if ping_pong { "on" } else { "off" };
        format!("Values : P ping-pong ({state}) | C crossfade | Space or click: pop | arrows/WASD: queue a move")
    };
    CurrentWindow.set_title(title(ping_pong));
    let mut is_warm = true;
    let mut crossfade = Crossfade::new(colors(warm)).with_easing(Easing::SineInOut);

    // The last animation pushed plays: popped when it finishes.
    let pulse: SizeAnimation = Animation::new(AnimationModel::from_values([0.08, 0.1], 0.4.secs()).with_interpolation(Interpolation::lerp(Easing::SineInOut)));
    let pop = || -> SizeAnimation {
        let model = AnimationModel::from_values([0.09, 0.2, 0.05, 0.12, 0.09], 0.08.secs()).with_interpolation(Interpolation::BEZIER);
        Animation::new(model.with_repeat(false))
    };
    let mut stack = NonEmptyStack::new(pulse);

    // The front plays: popped when it finishes, if another one waits.
    let mut target = vec2(0.6, -0.6);
    let mut queue = NonEmptyVecDeque::new(move_to(target, target));
    // The arrows and `WASD`. Requested when a key goes down, not while it is held: a move for each press.
    let mut directions = DpadActions::default();
    for keys in [&mut directions.up, &mut directions.down, &mut directions.left, &mut directions.right] {
        for key in keys {
            key.toggle = ButtonToggle::Toggle;
        }
    }

    loop {
        let frame = AppLoop.next_frame().await;

        if Input.is_pressed(KeyCode::P) {
            ping_pong = !ping_pong;
            CurrentWindow.set_title(title(ping_pong));
            for (animation, _) in &mut rows {
                animation.model.set_ping_pong(ping_pong);
            }
        }
        if Input.is_pressed(KeyCode::C) {
            is_warm = !is_warm;
            crossfade.transition_to(colors(if is_warm { warm } else { cold }), 1.secs());
        }
        if Input.is_pressed(KeyCode::Space) || Input.is_pressed(MouseButton::Left) {
            stack.push(pop());
        }
        // `x` to the right, `y` up.
        let direction = directions.direction_int(Input);
        if direction != Vec2i::ZERO {
            let next = target + direction.to_float() * 0.1;
            let next = vec2(next.x.clamp(0.35, 0.85), next.y.clamp(-0.85, -0.35));
            queue.push(move_to(target, next));
            target = next;
        }

        // Update every animation with the time of the frame, then draw their values.
        for (animation, _) in &mut rows {
            animation.update(frame.dt);
        }
        crossfade.update(frame.dt);
        stack.update(frame.dt);
        queue.update(frame.dt);

        for (animation, keyframes) in &rows {
            for keyframe in keyframes {
                Draw.circle(DrawCircle::new(keyframe.pos, 0.012, Color::rgb(0.4, 0.4, 0.4)));
            }
            if let Some(dot) = animation.value() {
                Draw.circle(DrawCircle::new(dot.pos, 0.035, dot.color));
            }
        }

        if let Some(color) = crossfade.value() {
            Draw.quad(DrawQuad::new(Rect2::new(vec2(-0.8, -0.8), vec2(0.4, 0.4)), color));
        }

        if let Some(radius) = stack.value() {
            let color = if stack.len() > 1 { Color::ORANGE } else { Color::WHITE };
            Draw.circle(DrawCircle::new(vec2(0., -0.6), radius, color));
        }

        // Where the queued moves go, then the square.
        for animation in queue.iter() {
            if let Some(end) = animation.model.frames().last() {
                Draw.circle(DrawCircle::new(end.value, 0.01, Color::rgb(0.4, 0.4, 0.4)));
            }
        }
        if let Some(pos) = queue.value() {
            Draw.quad(DrawQuad::new(Rect2::new(pos - vec2(0.04, 0.04), vec2(0.08, 0.08)), Color::GREEN));
        }
    }
}
