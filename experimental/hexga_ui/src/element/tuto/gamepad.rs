use super::*;

/// The d-pad of a gamepad, with the label of each direction. A part of a [`UiTutoGamepad`], or drawn alone, each label on its side.
///
/// ```ignore
/// // Up, down, left, right.
/// ui.ui_add(UiTutoDpad::new().with_texts(&["Torch", "Potion", "Previous spell", "Next spell"]));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTutoDpad<'a> {
    pub up: UiTutoButton<'a, GamepadButton>,
    pub down: UiTutoButton<'a, GamepadButton>,
    pub left: UiTutoButton<'a, GamepadButton>,
    pub right: UiTutoButton<'a, GamepadButton>,
}
impl Default for UiTutoDpad<'_> {
    fn default() -> Self {
        Self::new()
    }
}
impl<'a> UiTutoDpad<'a> {
    /// The half size of the whole d-pad, in widths of the gamepad.
    const RADIUS: float = 0.114;

    pub const fn new() -> Self {
        Self {
            up: UiTutoButton::new(GamepadButton::DPadUp),
            down: UiTutoButton::new(GamepadButton::DPadDown),
            left: UiTutoButton::new(GamepadButton::DPadLeft),
            right: UiTutoButton::new(GamepadButton::DPadRight),
        }
    }
    /// The text of each direction: up, down, left, right. An empty one isn't shown.
    pub fn with_texts<T: Into<UiTutoText<'a>> + Copy>(mut self, texts: &[T]) -> Self {
        for (part, text) in [&mut self.up, &mut self.down, &mut self.left, &mut self.right].into_iter().zip(texts) {
            part.label.text = Some((*text).into());
        }
        self
    }

    /// Alone, `1` being its width: each direction, its center and its half size.
    fn parts(&self) -> [(&UiTutoButton<'a, GamepadButton>, Vec2, Vec2); 4] {
        let scale = 0.5 / Self::RADIUS;
        let (middle, far) = (Vec2::splat(0.5), 0.074 * scale);
        let (vertical, horizontal) = (vec2(0.038, 0.04) * scale, vec2(0.04, 0.038) * scale);
        [
            (&self.up, middle - vec2(0., far), vertical),
            (&self.down, middle + vec2(0., far), vertical),
            (&self.left, middle - vec2(far, 0.), horizontal),
            (&self.right, middle + vec2(far, 0.), horizontal),
        ]
    }
    fn alone<D: UiDrawer>(&self, ui: &mut D) -> (Vec2, [TutoBeside<'_>; 4]) {
        let height = ui.ui_style().button.size.y;
        let labels = self.parts().map(|(part, center, radius)| TutoBeside { center, radius, named: false, offset: (center - Vec2::splat(0.5)) * 0.9, label: &part.label });
        (Vec2::splat(ui.ui_world(&height) * 2.5), labels)
    }
}
impl<D: UiDrawer> Drawable<D> for UiTutoDpad<'_> {
    /// The direction clicked.
    type Output = UiOutput<Option<GamepadButton>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let (size, labels) = self.alone(ui);
        let (alloc, frame) = DeviceFrame::alloc_alone(ui, size, &labels);
        let parts = self.parts();
        let (clicked, looks) = frame.interact(ui, &alloc, parts.map(|(part, center, radius)| (center, radius, part.pressed)));
        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                let scale = 0.5 / Self::RADIUS;
                // Seen on a panel: not as dark as on a gamepad.
                let color = device_color(style);
                frame.dpad_middle(ui, color, Vec2::splat(0.5), scale);
                for ((_, center, radius), look) in parts.into_iter().zip(&looks) {
                    frame.dpad_arm(ui, style, look, color, center, radius, scale);
                }
            });
            let look = clip.ui_look(&alloc);
            frame.labels_beside(&mut *clip, &look, labels);
        }
        UiOutput::new(clicked.map(|i| parts[i].0.button), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiTutoDpad<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let (size, labels) = self.alone(ui);
        UiFloat::value_vec(TutoBeside::bounds(ui, size, &labels).size * size.x)
    }
}

/// A stick of a gamepad, with its label. A part of a [`UiTutoGamepad`], or drawn alone, its label on its right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTutoStick<'a> {
    /// Pressing it.
    pub button: UiTutoButton<'a, GamepadButton>,
    /// Where it is, from `-1` to `1` on each axis (`y` going up).
    pub value: Vec2,
}
impl<'a> UiTutoStick<'a> {
    pub const fn left() -> Self {
        Self { button: UiTutoButton::new(GamepadButton::LeftThumb), value: Vec2::ZERO }
    }
    pub const fn right() -> Self {
        Self { button: UiTutoButton::new(GamepadButton::RightThumb), value: Vec2::ZERO }
    }
    pub fn with_label(self, label: impl Into<UiTutoLabel<'a>>) -> Self {
        Self { button: self.button.with_label(label), ..self }
    }
    pub fn with_pressed(self, pressed: bool) -> Self {
        Self { button: self.button.with_pressed(pressed), ..self }
    }
    /// See [`Self::value`].
    pub const fn with_value(self, value: Vec2) -> Self {
        Self { value, ..self }
    }

    fn alone<D: UiDrawer>(&self, ui: &mut D) -> (Vec2, [TutoBeside<'_>; 1]) {
        let height = ui.ui_style().button.size.y;
        let radius = Vec2::splat(0.5);
        (Vec2::splat(ui.ui_world(&height) * 2.), [TutoBeside { center: radius, radius, named: true, offset: vec2(0.75, 0.), label: &self.button.label }])
    }
}
impl<D: UiDrawer> Drawable<D> for UiTutoStick<'_> {
    type Output = UiOutput<UiInteraction>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let (size, labels) = self.alone(ui);
        let (alloc, frame) = DeviceFrame::alloc_alone(ui, size, &labels);
        let TutoBeside { center, radius, .. } = labels[0];
        let part = frame.part(ui, &alloc, 0, center, radius);
        let interaction = ui.ui_interact(&part, UiSense::BLOCK);
        if alloc.is_visible() {
            let mut look = interaction.look;
            look.active |= self.button.pressed;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| frame.stick(ui, style, &look, device_color(style), self, center, radius, true));
            let look = clip.ui_look(&alloc);
            frame.labels_beside(&mut *clip, &look, labels);
        }
        UiOutput::new(interaction, alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiTutoStick<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let (size, labels) = self.alone(ui);
        UiFloat::value_vec(TutoBeside::bounds(ui, size, &labels).size * size.x)
    }
}

impl DeviceFrame {
    fn dpad_middle<D: UiDrawer>(&self, ui: &mut D, color: Color, center: Vec2, scale: float) {
        for radius in [vec2(0.049, 0.038), vec2(0.038, 0.049)] {
            DrawWith::new(color, self.shape(center, radius * scale)).draw_in(ui);
        }
    }
    fn dpad_arm<D: UiDrawer>(&self, ui: &mut D, style: &UiStyle, look: &UiLook, color: Color, center: Vec2, radius: Vec2, scale: float) {
        DrawWith::new(part_color(style, look, color), RoundedRect::new(self.shape(center, radius), 0.01 * scale * self.body.size.x)).draw_in(ui);
    }
    /// A stick moved in its `hole`.
    fn stick<D: UiDrawer>(&self, ui: &mut D, style: &UiStyle, look: &UiLook, hole: Color, stick: &UiTutoStick<'_>, center: Vec2, radius: Vec2, named: bool) {
        let (moved, cap) = (center + vec2(stick.value.x, -stick.value.y) * radius * 0.24, radius * 0.72);
        DrawWith::new(hole, RoundedRect::pill(self.shape(center, radius))).draw_in(ui);
        DrawWith::new(part_color(style, look, device_color(style).lerp(style.color.background, 0.5)), RoundedRect::pill(self.shape(moved, cap))).draw_in(ui);
        if named {
            self.name(ui, stick.button.button, moved, cap * 0.65, if look.active { style.color.on_accent } else { style.color.text });
        }
    }
}

/// A gamepad, drawn with its buttons pressed and its sticks: to show the controls, or to choose a button (it gives the button
/// clicked). A text can be written next to each button, and its battery shown.
///
/// The ui doesn't read the gamepads: give their state (ex: from the `Input` of `hexga_engine`).
///
/// ```ignore
/// let pad = UiTutoGamepad::new().with_pressed(&[GamepadButton::South]).with_sticks(left, right).with_battery(UiBatterie::new(0.8));
/// let pad = pad.with_labels(&[(GamepadButton::South, "Jump"), (GamepadButton::West, "Attack")]);
/// // Only `A` and `X` are written on their button.
/// let pad = pad.with_names(UiTutoNames::Used);
/// if let Some(button) = ui.ui_add(pad).value {
///     rebind(button);
/// }
///
/// // Or button by button.
/// let mut pad = UiTutoGamepad::new();
/// pad.south.label = "Jump".into();
/// pad.dpad.up.label = UiTutoLabel::new(UiTutoText::new("Torch").with_color(Color::YELLOW));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTutoGamepad<'a> {
    pub south: UiTutoButton<'a, GamepadButton>,
    pub east: UiTutoButton<'a, GamepadButton>,
    pub north: UiTutoButton<'a, GamepadButton>,
    pub west: UiTutoButton<'a, GamepadButton>,
    pub left_trigger: UiTutoButton<'a, GamepadButton>,
    pub left_trigger2: UiTutoButton<'a, GamepadButton>,
    pub right_trigger: UiTutoButton<'a, GamepadButton>,
    pub right_trigger2: UiTutoButton<'a, GamepadButton>,
    pub select: UiTutoButton<'a, GamepadButton>,
    pub start: UiTutoButton<'a, GamepadButton>,
    pub mode: UiTutoButton<'a, GamepadButton>,
    pub left_stick: UiTutoStick<'a>,
    pub right_stick: UiTutoStick<'a>,
    pub dpad: UiTutoDpad<'a>,
    pub battery: Option<UiBatterie>,
    /// The buttons with their name on them.
    pub names: UiTutoNames,
    /// `None`: as wide as the container, at the ratio of a gamepad.
    pub size: Option<UiVec>,
}
impl Default for UiTutoGamepad<'_> {
    fn default() -> Self {
        Self::new()
    }
}
/// The part of a [`UiTutoGamepad`] of a button, by reference (`&` or `&mut`).
macro_rules! part_of {
    ($pad:ident, $button:ident, $($by:tt)+) => {
        Some(match $button {
            GamepadButton::South => $($by)+ $pad.south,
            GamepadButton::East => $($by)+ $pad.east,
            GamepadButton::North => $($by)+ $pad.north,
            GamepadButton::West => $($by)+ $pad.west,
            GamepadButton::LeftTrigger => $($by)+ $pad.left_trigger,
            GamepadButton::LeftTrigger2 => $($by)+ $pad.left_trigger2,
            GamepadButton::RightTrigger => $($by)+ $pad.right_trigger,
            GamepadButton::RightTrigger2 => $($by)+ $pad.right_trigger2,
            GamepadButton::Select => $($by)+ $pad.select,
            GamepadButton::Start => $($by)+ $pad.start,
            GamepadButton::Mode => $($by)+ $pad.mode,
            GamepadButton::LeftThumb => $($by)+ $pad.left_stick.button,
            GamepadButton::RightThumb => $($by)+ $pad.right_stick.button,
            GamepadButton::DPadUp => $($by)+ $pad.dpad.up,
            GamepadButton::DPadDown => $($by)+ $pad.dpad.down,
            GamepadButton::DPadLeft => $($by)+ $pad.dpad.left,
            GamepadButton::DPadRight => $($by)+ $pad.dpad.right,
            // Not drawn.
            GamepadButton::C | GamepadButton::Z | GamepadButton::Unknown => return None,
        })
    };
}
impl<'t> CollectionIndex<GamepadButton> for UiTutoGamepad<'t> {
    type Output = UiTutoButton<'t, GamepadButton>;
    type Ref<'a>
        = &'a Self::Output
    where
        Self: 'a;
}
impl<'t> CollectionIndexMut<GamepadButton> for UiTutoGamepad<'t> {
    type OutputMut = UiTutoButton<'t, GamepadButton>;
    type RefMut<'a>
        = &'a mut Self::OutputMut
    where
        Self: 'a;
}
impl Get<GamepadButton> for UiTutoGamepad<'_> {
    fn get<'a>(&'a self, button: GamepadButton) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        part_of!(self, button, &)
    }
}
impl GetMut<GamepadButton> for UiTutoGamepad<'_> {
    fn get_mut<'a>(&'a mut self, button: GamepadButton) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        part_of!(self, button, &mut)
    }
}
impl<'a> UiTutoGamepad<'a> {
    const TRIGGER: Vec2 = vec2(0.112, 0.032);
    /// The middle of the d-pad.
    const DPAD: Vec2 = vec2(0.345, 0.441);
    /// Each button: its center, its half size, and how high the line to its label leaves the pad: not through another button
    /// (the ones of the menu go up).
    pub(super) const LAYOUT: [(GamepadButton, Vec2, Vec2, float); 17] = {
        let (dpad, face) = ((0.345, 0.441), (0.792, 0.294));
        let (trigger, bumper, stick, menu, round) = (Self::TRIGGER, vec2(0.136, 0.028), vec2(0.087, 0.087), vec2(0.032, 0.014), vec2(0.057, 0.057));
        [
            (GamepadButton::LeftTrigger2, vec2(0.205, 0.032), trigger, 0.032),
            (GamepadButton::RightTrigger2, vec2(0.795, 0.032), trigger, 0.032),
            (GamepadButton::LeftTrigger, vec2(0.205, 0.098), bumper, 0.098),
            (GamepadButton::RightTrigger, vec2(0.795, 0.098), bumper, 0.098),
            (GamepadButton::Mode, vec2(0.5, 0.206), vec2(0.032, 0.032), 0.),
            (GamepadButton::Select, vec2(0.436, 0.278), menu, 0.),
            (GamepadButton::Start, vec2(0.564, 0.278), menu, 0.),
            (GamepadButton::LeftThumb, vec2(0.182, 0.267), stick, 0.267),
            (GamepadButton::RightThumb, vec2(0.587, 0.441), stick, 0.578),
            (GamepadButton::DPadUp, vec2(dpad.0, dpad.1 - 0.074), vec2(0.038, 0.04), 0.373),
            (GamepadButton::DPadLeft, vec2(dpad.0 - 0.074, dpad.1), vec2(0.04, 0.038), 0.441),
            (GamepadButton::DPadDown, vec2(dpad.0, dpad.1 + 0.074), vec2(0.038, 0.04), 0.509),
            (GamepadButton::DPadRight, vec2(dpad.0 + 0.074, dpad.1), vec2(0.04, 0.038), 0.578),
            (GamepadButton::North, vec2(face.0, face.1 - 0.087), round, 0.206),
            (GamepadButton::East, vec2(face.0 + 0.087, face.1), round, 0.294),
            (GamepadButton::South, vec2(face.0, face.1 + 0.087), round, 0.381),
            (GamepadButton::West, vec2(face.0 - 0.087, face.1), round, 0.468),
        ]
    };

    pub const fn new() -> Self {
        Self {
            south: UiTutoButton::new(GamepadButton::South),
            east: UiTutoButton::new(GamepadButton::East),
            north: UiTutoButton::new(GamepadButton::North),
            west: UiTutoButton::new(GamepadButton::West),
            left_trigger: UiTutoButton::new(GamepadButton::LeftTrigger),
            left_trigger2: UiTutoButton::new(GamepadButton::LeftTrigger2),
            right_trigger: UiTutoButton::new(GamepadButton::RightTrigger),
            right_trigger2: UiTutoButton::new(GamepadButton::RightTrigger2),
            select: UiTutoButton::new(GamepadButton::Select),
            start: UiTutoButton::new(GamepadButton::Start),
            mode: UiTutoButton::new(GamepadButton::Mode),
            left_stick: UiTutoStick::left(),
            right_stick: UiTutoStick::right(),
            dpad: UiTutoDpad::new(),
            battery: None,
            names: UiTutoNames::All,
            size: None,
        }
    }
    /// Shows these buttons pressed, and only them.
    pub fn with_pressed(mut self, pressed: &[GamepadButton]) -> Self {
        for (button, ..) in Self::LAYOUT {
            if let Some(part) = self.get_mut(button) {
                part.pressed = pressed.contains(&button);
            }
        }
        self
    }
    /// The sticks, from `-1` to `1` on each axis (`y` going up).
    pub const fn with_sticks(mut self, left: Vec2, right: Vec2) -> Self {
        self.left_stick.value = left;
        self.right_stick.value = right;
        self
    }
    /// The text of each of these buttons. The others keep theirs.
    pub fn with_labels<T: Into<UiTutoText<'a>> + Copy>(mut self, labels: &[(GamepadButton, T)]) -> Self {
        for (button, text) in labels {
            if let Some(part) = self.get_mut(*button) {
                part.label.text = Some((*text).into());
            }
        }
        self
    }
    /// The text of each button, at its index ([`GamepadButton::index`]). An empty one isn't shown.
    pub fn with_texts<T: Into<UiTutoText<'a>> + Copy>(mut self, texts: &[T]) -> Self {
        for (button, ..) in Self::LAYOUT {
            if let (Some(text), Some(part)) = (texts.get(button.index() as usize), self.get_mut(button)) {
                part.label.text = Some((*text).into());
            }
        }
        self
    }
    pub fn with_battery(self, battery: impl Into<Option<UiBatterie>>) -> Self {
        Self { battery: battery.into(), ..self }
    }
    /// The buttons with their name on them: all of them by default.
    pub const fn with_names(self, names: UiTutoNames) -> Self {
        Self { names, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiTutoGamepad<'_> {
    /// The button clicked.
    type Output = UiOutput<Option<GamepadButton>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let rect = alloc.rect;
        let y_up = ui.ui_current().y_up;
        let buttons = Self::LAYOUT;
        let parts = buttons.map(|(button, ..)| self.get(button).expect("every button of the layout is a part"));
        // In the middle, the labels on its sides, and the ones of the menu above it, in two rows.
        let menu = [&self.select, &self.mode, &self.start];
        let caption = ui.ui_style().text.caption;
        let above = if menu.iter().any(|part| part.label.placed_by_device().is_some()) { ui.ui_world(&caption) * 2.5 } else { 0. };
        let pad = Rect2::new(if y_up { rect.pos } else { rect.pos + vec2(0., above) }, vec2(rect.size.x, rect.size.y - above));
        let has_label = parts.iter().any(|part| part.label.shown().is_some());
        let frame = DeviceFrame::new(pad, 0.699, rect.size.x * if has_label { 0.6 } else { 1. }, y_up);
        let mut areas = [(Vec2::ZERO, Vec2::ZERO, false); 17];
        for (area, ((_, center, radius, _), part)) in areas.iter_mut().zip(buttons.into_iter().zip(parts)) {
            *area = (center, radius, part.pressed);
        }
        let (clicked, looks) = frame.interact(ui, &alloc, areas);
        if alloc.is_visible() {
            let look = ui.ui_look(&alloc);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                let base = device_color(style);
                // The triggers go on behind the bumpers, and the bumpers behind the body, with a gap between them.
                let gap = 0.009 * frame.body.size.x;
                for (i, (_, center, radius, _)) in buttons.into_iter().enumerate().take(4) {
                    let is_right = center.x > 0.5;
                    // As the left one: rounder outside, like the shoulder of the body.
                    let center = if is_right { vec2(1. - center.x, center.y) } else { center };
                    let (outer, below) = if i < 2 { (0.068, 0.057) } else { (0.087, 0.085) };
                    let (min, max, inner) = (center - radius, center + radius + vec2(0., below), 0.031);
                    let mut shape = [max; 18];
                    shape[..8].copy_from_slice(&arc::<8>(min + Vec2::splat(outer), Vec2::splat(outer), 0.5, 0.75));
                    shape[8..16].copy_from_slice(&arc::<8>(vec2(max.x - inner, min.y + inner), Vec2::splat(inner), 0.75, 1.));
                    shape[17].x = min.x;
                    let shape = shape.map(|p| frame.at(if is_right { vec2(1. - p.x, p.y) } else { p }));
                    ui.stroke_path(&shape, true, gap, 1., style.color.background);
                    ui.fill_polygon(&shape, part_color(style, &looks[i], base.lerp(style.color.background, 0.3)));
                }
                // The outline of a side: around the shoulder, then straight to the end of the grip, and around it. The body is what
                // is above `split`, and the grips are below.
                let (shoulder, shoulder_radius, end, end_radius, split) = (vec2(0.231, 0.335), 0.208, vec2(0.061, 0.64), 0.059, 0.589);
                let along: Vec2 = end - shoulder;
                let tau = std::f32::consts::TAU as float;
                // Where the straight parts touch the two circles.
                let (direction, side) = (along.y.atan2(along.x) / tau, ((shoulder_radius - end_radius) / along.length()).acos() / tau);
                let at_split = |angle: float| {
                    let normal = angle.turn().to_vec2(1.);
                    let (from, to) = (shoulder + normal * shoulder_radius, end + normal * end_radius);
                    vec2(from.x + (to.x - from.x) * (split - from.y) / (to.y - from.y), split)
                };
                let (outside, inside) = (direction + side, direction - side);
                let mirror = |p: Vec2| vec2(1. - p.x, p.y);
                let mut left = [at_split(outside); 17];
                left[..16].copy_from_slice(&arc::<16>(shoulder, Vec2::splat(shoulder_radius), 0.75, outside));
                // A corner a bit round, from `from` to `to`.
                let round_corner = |from: Vec2, corner: Vec2, to: Vec2, t: float| from.lerp(corner, t).lerp(corner.lerp(to, t), t);
                // The top is straight, lower in the middle, with a short slope between two round corners.
                let (hill, low) = (vec2(0.33, shoulder.y - shoulder_radius), shoulder.y - shoulder_radius + 0.027);
                let valley = vec2(0.408, low);
                let slope: Vec2 = valley - hill;
                let slope = slope * (0.03 / slope.length());
                let top: [Vec2; 15] = std::array::from_fn(|i| match i {
                    0..7 => round_corner(hill - vec2(0.03, 0.), hill, hill + slope, i as float / 6.),
                    7..14 => round_corner(valley - slope, valley, valley + vec2(0.03, 0.), (i - 7) as float / 6.),
                    _ => vec2(0.5, low),
                });
                let outline: [Vec2; 64] = std::array::from_fn(|i| {
                    frame.at(match i {
                        0..17 => left[i],
                        17..34 => mirror(left[33 - i]),
                        34..49 => mirror(top[i - 34]),
                        _ => top[63 - i],
                    })
                });
                let mut grip = [at_split(outside); 18];
                grip[1..17].copy_from_slice(&arc::<16>(end, Vec2::splat(end_radius), outside, inside));
                grip[17] = at_split(inside);
                ui.stroke_path(&outline, true, gap, 1., style.color.background);
                // It isn't convex: the sides, what is between them under the top, and the slices from there to the top.
                ui.fill_polygon(&[vec2(shoulder.x, low), vec2(1. - shoulder.x, low), vec2(1. - shoulder.x, split), vec2(shoulder.x, split)].map(|p| frame.at(p)), base);
                let mut side = [vec2(shoulder.x, split); 18];
                side[..17].copy_from_slice(&left);
                // The corner between the bottom and a grip is a bit round.
                let (corner, curve) = (grip[17], 0.035);
                let along_grip: Vec2 = grip[16] - corner;
                let (from, to) = (corner + vec2(curve, 0.), corner + along_grip * (curve / along_grip.length()));
                let bottom: [Vec2; 13] = std::array::from_fn(|i| {
                    let t = i as float / 12.;
                    round_corner(from, corner, to, t)
                });
                for flip in [false, true] {
                    let at = |p: Vec2| frame.at(if flip { mirror(p) } else { p });
                    ui.fill_polygon(&side.map(at), base);
                    ui.fill_polygon(&grip.map(at), base);
                    for slice in bottom.windows(2) {
                        ui.fill_polygon(&[corner, slice[0], slice[1]].map(at), base);
                    }
                    let mut from = left[0];
                    for to in top {
                        ui.fill_polygon(&[from, to, vec2(to.x, low), vec2(from.x, low)].map(at), base);
                        from = to;
                    }
                }
            });
            clip.ui_paint(|_, ui, style| {
                frame.dpad_middle(ui, style.color.background, Self::DPAD, 1.);
                for (((button, center, radius, _), look), part) in buttons.into_iter().zip(&looks).zip(parts) {
                    let named = self.names.is_shown(&part.label);
                    let text = if look.active { style.color.on_accent } else { style.color.text };
                    match button {
                        // Drawn behind the body.
                        GamepadButton::LeftTrigger | GamepadButton::LeftTrigger2 | GamepadButton::RightTrigger | GamepadButton::RightTrigger2 => {
                            if named {
                                frame.name(ui, button, center, radius, text);
                            }
                        }
                        GamepadButton::LeftThumb => frame.stick(ui, style, look, style.color.background, &self.left_stick, center, radius, named),
                        GamepadButton::RightThumb => frame.stick(ui, style, look, style.color.background, &self.right_stick, center, radius, named),
                        GamepadButton::DPadUp | GamepadButton::DPadDown | GamepadButton::DPadLeft | GamepadButton::DPadRight => frame.dpad_arm(ui, style, look, style.color.background, center, radius, 1.),
                        _ => {
                            DrawWith::new(part_color(style, look, style.color.background), RoundedRect::pill(frame.shape(center, radius))).draw_in(ui);
                            // The face buttons: their letter in their color. The others are too small for their name.
                            if named && let Some(letter) = UiInputButton::Gamepad(button).color() {
                                frame.name(ui, button, center, radius * 0.95, if look.active { text } else { letter.lerp(style.color.text, 0.25) });
                            }
                        }
                    }
                }
                if let Some(battery) = &self.battery {
                    // Higher with its percentage, which is under it: next to the right stick, not over it.
                    let center = vec2(0.5, if battery.percent { 0.318 } else { 0.343 });
                    battery.with_percent(false).paint(ui, style, frame.shape(center, vec2(0.038, 0.018)), alloc.clip, y_up);
                    if battery.percent {
                        let text = battery.percent_text(ui);
                        ui.with_ui_str(text, |ui, text| {
                            let size = 0.042 * frame.body.size.x;
                            let middle = frame.at(vec2(0.5, 0.357));
                            let pos = vec2(middle.x - ui.text_size(text, size).x / 2., text_top(&*ui, middle.y, size, y_up));
                            DrawWith::new(style.color.text, DrawTextUpright::new(text, pos, size)).draw_in(ui);
                        });
                    }
                }
            });
            // To the middle of a button, or to the edge of the ones with a name.
            let is_menu = |button: GamepadButton| matches!(button, GamepadButton::Select | GamepadButton::Mode | GamepadButton::Start);
            let is_dpad = |button: GamepadButton| matches!(button, GamepadButton::DPadUp | GamepadButton::DPadDown | GamepadButton::DPadLeft | GamepadButton::DPadRight);
            let is_named = |button: GamepadButton, part: &UiTutoButton<'_, GamepadButton>| !is_menu(button) && !is_dpad(button) && self.names.is_shown(&part.label);
            let mut anchors = [TutoAnchor { from: Vec2::ZERO, line: 0., label: &UiTutoLabel::EMPTY }; 17];
            for (anchor, ((button, center, radius, line), part)) in anchors.iter_mut().zip(buttons.into_iter().zip(parts)) {
                if is_menu(button) {
                    continue;
                }
                let outside = if center.x > 0.5 { 1. } else { -1. };
                let turns = matches!(button, GamepadButton::West | GamepadButton::RightThumb | GamepadButton::DPadRight);
                let from = match button {
                    _ if !is_named(button, part) => if turns { center } else { vec2(center.x, line) },
                    // The same for a trigger and its bumper, after their round corner.
                    GamepadButton::LeftTrigger | GamepadButton::LeftTrigger2 | GamepadButton::RightTrigger | GamepadButton::RightTrigger2 => vec2(center.x + (Self::TRIGGER.x - 0.035) * outside, line),
                    _ if turns => center + vec2(0., radius.y),
                    _ => vec2(center.x + radius.x * outside, line),
                };
                *anchor = TutoAnchor { from, line, label: &part.label };
            }
            let scale = frame.labels(&mut *clip, &look, anchors);
            // As large as the other ones.
            frame.labels_above(&mut *clip, &look, scale, menu.map(|part| {
                let center = buttons.iter().find(|(button, ..)| *button == part.button).map_or(Vec2::ZERO, |(_, center, ..)| *center);
                (center, &part.label)
            }));
            let beside = buttons.into_iter().zip(parts).filter(|(_, part)| part.label.offset.is_some());
            frame.labels_beside(&mut *clip, &look, beside.map(|((button, center, radius, _), part)| TutoBeside { center, radius, named: is_named(button, part), offset: Vec2::ZERO, label: &part.label }));
        }
        UiOutput::new(clicked.map(|i| buttons[i].0), alloc.id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiTutoGamepad<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| ui.ui_style().plot.size)
    }
}

impl DeviceFrame {
    /// The labels of 3 buttons side by side, above the device, `scale` times their size, each with a vertical line to its button:
    /// the one in the middle over the two others, which stay on their side of its line.
    fn labels_above<D: UiDrawer>(&self, ui: &mut D, look: &UiLook, scale: float, anchors: [(Vec2, &UiTutoLabel<'_>); 3]) {
        let caption = ui.ui_style().text.caption;
        let unit = ui.ui_world(&caption) * scale / self.body.size.x;
        let middle = self.at(anchors[1].0).x;
        for (i, (from, label)) in anchors.into_iter().enumerate() {
            let Some(text) = label.placed_by_device() else { continue };
            let size = text.world_size(ui) * scale;
            let line = vec2(from.x, if i == 1 { -1.35 * unit } else { -0.15 * unit });
            let center = self.at(line - vec2(0., 0.55 * unit));
            let width = ui.text_size(text.text, size).x;
            let gap = size * 0.3;
            let x = center.x - width / 2.;
            let x = match i {
                0 => x.min(middle - gap - width),
                1 => x,
                _ => x.max(middle + gap),
            };
            let pos = vec2(x, text_top(&*ui, center.y, size, self.y_up));
            self.label_line(ui, label, [from, line, line]);
            text.paint(ui, look, pos, size);
        }
    }
}
