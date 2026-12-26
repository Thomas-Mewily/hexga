//! Cards on a map: moved, zoomed and turned with the fingers.
use hexga_engine::prelude::*;

/// Where a card is on the map, or the map on the screen.
#[derive(Clone, Copy)]
struct Placed {
    pos: Vec2,
    zoom: float,
    angle: Angle,
}
impl Placed {
    const fn new(pos: Vec2) -> Self {
        Self { pos, zoom: 1., angle: Angle::ZERO }
    }

    fn matrix(&self) -> Mat4 {
        Mat4::from_translation(vec4(self.pos.x, self.pos.y, 0., 0.)) * Mat4::from_rotation_z(self.angle) * Mat4::from_scale(vec4(self.zoom, self.zoom, 1., 1.))
    }
    /// A point of the world around it, in it.
    fn to_local(&self, point: Vec2) -> Vec2 {
        rotated(point - self.pos, -self.angle) / self.zoom
    }

    /// The fingers are `at`, after they moved by `scroll`: what was under them stays under them.
    fn apply(&mut self, at: Vec2, scroll: Vec2, zoom: float, rotate: Angle, zooms: (float, float)) {
        let under = self.to_local(at - scroll);
        self.zoom = (self.zoom * zoom).clamp(zooms.0, zooms.1);
        self.angle += rotate;
        self.pos = at - rotated(under * self.zoom, self.angle);
    }
}

fn rotated(v: Vec2, angle: Angle) -> Vec2 {
    let (cos, sin) = angle.cos_sin();
    vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
}

struct Card {
    placed: Placed,
    name: &'static str,
    color: Color,
}
impl Card {
    const RECT: Rect2 = rect2(-0.32, -0.22, 0.64, 0.44);
}

/// What the fingers hold, from the first one down to the last one up.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Card,
    Map,
}

pub struct GesturePage {
    map: Placed,
    /// The last one is on top.
    cards: Vec<Card>,
    held: Option<Held>,
}
impl Default for GesturePage {
    fn default() -> Self {
        let card = |x, y, name, color| Card { placed: Placed::new(vec2(x, y)), name, color };
        Self {
            map: Placed::new(Vec2::ZERO),
            cards: vec![
                card(-0.4, 0.55, "Drag", Color::rgb(0.75, 0.2, 0.2)),
                card(0.4, 0.1, "Zoom", Color::rgb(0.15, 0.5, 0.25)),
                card(-0.3, -0.4, "Rotate", Color::rgb(0.15, 0.35, 0.75)),
            ],
            held: None,
        }
    }
}

impl GesturePage {
    /// Moves what is under the fingers, then draws everything in `area` (in pixels, `y` going down).
    pub fn show(&mut self, area: Rect2) {
        // From -1 to 1 on the smallest side.
        let focus = Draw.focus_in(Viewport { rect: area, ..Draw.viewport() }, Rect2::new_centered(Vec2::ZERO, Vec2::splat(2.)));
        self.handle_fingers(area);

        Draw.push_mul(self.map.matrix());
        for (x, y) in (-8..8).flat_map(|x| (-8..8).map(move |y| (x, y))) {
            let color = if (x + y) % 2 == 0 { Color::rgb(0.05, 0.09, 0.14) } else { Color::rgb(0.08, 0.14, 0.2) };
            rect2(x as float * 0.5, y as float * 0.5, 0.5, 0.5).with_color(color).draw();
        }
        for (i, card) in self.cards.iter().enumerate() {
            let is_held = self.held == Some(Held::Card) && i + 1 == self.cards.len();
            Draw.push_mul(card.placed.matrix());
            RoundedRect::new(Card::RECT, 0.06).with_color(card.color).draw();
            if is_held {
                DrawOutline::new(RoundedRect::new(Card::RECT, 0.06)).with_thickness(0.02).with_color(Color::WHITE).draw();
            }
            DrawText::new(card.name, vec2(-0.25, 0.02), 0.13).with_color(Color::WHITE).draw();
            DrawText::new(format!("x{:.2}  {:.0} deg", card.placed.zoom, card.placed.angle.degree()), vec2(-0.25, -0.13), 0.07).with_color(Color::WHITE).draw();
            Draw.pop_matrix();
        }
        Draw.pop_matrix();

        // The fingers, and their center.
        let gestures = Input.gestures();
        for (_, touch) in Input.touchs().down() {
            if touch.touch_origin == TouchOrigin::Finger {
                DrawCircle::new(touch.pos_world(), 0.12).with_color(Color::WHITE.with_a(0.35)).draw();
            }
        }
        if gestures.is_active() {
            DrawCircle::new(gestures.pos_world(), 0.025).with_color(Color::YELLOW).draw();
        }

        // What the fingers do now, at the top.
        let (left, bottom, top) = (focus.got.pos.x + 0.05, focus.got.pos.y, focus.got.pos.y + focus.got.size.y);
        for (i, (name, active)) in [("scroll", gestures.is_scrolling), ("zoom", gestures.is_zooming), ("rotate", gestures.is_rotating)].into_iter().enumerate() {
            DrawText::new(name, vec2(left + 0.45 * i as float, top - 0.14), 0.11).with_color(if active { Color::YELLOW } else { Color::GRAY }).draw();
        }
        DrawText::new("1 finger: drag. 2 fingers: zoom and rotate.", vec2(left, bottom + 0.15), 0.075).with_color(Color::GRAY).draw();
        DrawText::new("On a card, or on the map.", vec2(left, bottom + 0.06), 0.075).with_color(Color::GRAY).draw();
    }

    fn handle_fingers(&mut self, area: Rect2) {
        // Holds what is under the first finger, or under the mouse on desktop.
        let is_mouse = Input.is_down(MouseButton::Left) || Input.is_down(MouseButton::Right);
        if Input.touchs().is_empty() && !is_mouse {
            self.held = None;
        }
        let pressed = Input.touchs().pressed().next().map(|(_, touch)| (touch.pos, touch.pos_world()));
        let pressed = pressed.or_else(|| Input.is_pressed(MouseButton::Right).then(|| (Input.mouse_pos(), Input.mouse_pos_world())));
        if let Some((pixel, at)) = pressed
            && self.held.is_none()
            && area.is_inside(pixel)
        {
            self.held = Some(self.hold(at));
        }

        let gestures = Input.gestures();
        self.apply(gestures.pos_world(), gestures.scroll_world(), gestures.zoom.y, gestures.rotate);

        // On desktop: the left button drags, the right one rotates, the wheel zooms.
        let mouse = Input.mouse_pos_world();
        if Input.is_down(MouseButton::Left) && !Input.is_pressed(MouseButton::Left) {
            self.apply(mouse, Input.mouse_delta_world(), 1., Angle::ZERO);
        }
        if Input.is_down(MouseButton::Right) {
            self.apply(mouse, Vec2::ZERO, 1., (Input.mouse_delta().x * 0.5).degree());
        }
        let wheel = Input.mouse_wheel().y;
        if wheel != 0. && area.is_inside(Input.mouse_pos()) {
            let held = self.held;
            self.held = Some(held.unwrap_or_else(|| self.hold(mouse)));
            self.apply(mouse, Vec2::ZERO, (wheel * 0.1).exp(), Angle::ZERO);
            self.held = held;
        }
    }

    /// The card at this place goes on top. No card there: the map.
    fn hold(&mut self, at: Vec2) -> Held {
        let on_map = self.map.to_local(at);
        match self.cards.iter().rposition(|card| Card::RECT.is_inside(card.placed.to_local(on_map))) {
            Some(i) => {
                let card = self.cards.remove(i);
                self.cards.push(card);
                Held::Card
            }
            None => Held::Map,
        }
    }

    fn apply(&mut self, at: Vec2, scroll: Vec2, zoom: float, rotate: Angle) {
        match (self.held, self.cards.last_mut()) {
            (Some(Held::Map), _) => self.map.apply(at, scroll, zoom, rotate, (0.3, 5.)),
            // The card is on the map: the same move, seen from it.
            (Some(Held::Card), Some(card)) => {
                let (from, to) = (self.map.to_local(at - scroll), self.map.to_local(at));
                card.placed.apply(to, to - from, zoom, rotate, (0.3, 5.));
            }
            _ => {}
        }
    }
}
