//! What each button of a device does: a drawn [`UiTutoGamepad`], [`UiTutoKeyboard`] or [`UiTutoMouse`], and what they are made of, which can also be
//! drawn alone ([`UiTutoButton`], [`UiTutoDpad`]...).
use super::*;

mod mouse;
pub use mouse::*;

mod keyboard;
pub use keyboard::*;

#[cfg(feature = "gamepad")]
mod gamepad;
#[cfg(feature = "gamepad")]
pub use gamepad::*;

/// The buttons of a device ([`UiTutoGamepad`], [`UiTutoKeyboard`]) whose name (`A`, `LB`...) is written on them. The ones too small
/// for it (the d-pad, the menu) never have it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiTutoNames {
    #[default]
    All,
    None,
    /// Only the ones with a label.
    Used,
}
impl UiTutoNames {
    fn is_shown(self, label: &UiTutoLabel<'_>) -> bool {
        match self {
            Self::All => true,
            Self::None => false,
            Self::Used => label.shown().is_some(),
        }
    }
}

/// The text of a [`UiTutoLabel`], with its color and its size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiTutoText<'a> {
    /// Empty: nothing is shown, not even the line.
    pub text: &'a str,
    /// `None`: the one of a caption.
    pub color: Option<Color>,
    /// The height of its line. `None`: the one of a caption. The labels on the sides of a device are smaller when they don't fit.
    pub size: Option<UiFloat>,
}
impl<'a> UiTutoText<'a> {
    pub const fn new(text: &'a str) -> Self {
        Self { text, color: None, size: None }
    }
    pub const fn with_color(self, color: Color) -> Self {
        Self { color: Some(color), ..self }
    }
    pub const fn with_size(self, size: UiFloat) -> Self {
        Self { size: Some(size), ..self }
    }

    fn world_size<D: UiDrawer>(&self, ui: &mut D) -> float {
        let size = self.size.unwrap_or(ui.ui_style().text.caption);
        ui.ui_world(&size)
    }
    fn paint<D: UiDrawer>(&self, ui: &mut D, look: &UiLook, pos: Vec2, size: float) {
        ui.ui_paint(|theme, ui, style| match self.color {
            Some(color) => {
                DrawWith::new(color.faded(look.fade(style.fade_in)), DrawTextUpright::new(self.text, pos, size)).draw_in(ui);
            }
            None => theme.text(ui, style, look, UiTextKind::Caption, self.text, pos, size),
        });
    }
}
impl<'a> From<&'a str> for UiTutoText<'a> {
    fn from(text: &'a str) -> Self {
        Self::new(text)
    }
}

/// The line between a button and its [`UiTutoLabel`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiTutoLine {
    /// `None`: half of the one of the lines of the style.
    pub thickness: Option<UiFloat>,
    /// `None`: the one of a caption.
    pub color: Option<Color>,
    pub dashed: bool,
    /// Goes at 45° when it has to turn, instead of at a right angle.
    pub diagonal: bool,
}
impl UiTutoLine {
    pub const fn new() -> Self {
        Self { thickness: None, color: None, dashed: false, diagonal: false }
    }
    pub const fn with_thickness(self, thickness: UiFloat) -> Self {
        Self { thickness: Some(thickness), ..self }
    }
    pub const fn with_color(self, color: Color) -> Self {
        Self { color: Some(color), ..self }
    }
    pub const fn with_dashed(self, dashed: bool) -> Self {
        Self { dashed, ..self }
    }
    pub const fn with_diagonal(self, diagonal: bool) -> Self {
        Self { diagonal, ..self }
    }
}

/// What a button does, written next to it, with a line between them.
///
/// ```ignore
/// let label = UiTutoLabel::new("Jump").with_line(UiTutoLine::new().with_dashed(true));
/// // Elsewhere than where the device puts it: on the right of its button, and above it.
/// let label = label.with_offset(UiVec::new(UiFloat::monitor_min(0.1), UiFloat::monitor_min(-0.05)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTutoLabel<'a> {
    /// `None`: nothing is shown, not even the line.
    pub text: Option<UiTutoText<'a>>,
    /// From the middle of the button to the end of the line, where the text is: `x` to the right, `y` down.
    /// `None`: where the device puts it.
    pub offset: Option<UiVec>,
    /// `None`: only the text.
    pub line: Option<UiTutoLine>,
}
impl Default for UiTutoLabel<'_> {
    fn default() -> Self {
        Self::EMPTY
    }
}
impl<'a> UiTutoLabel<'a> {
    /// Without text: not shown.
    pub const EMPTY: Self = Self { text: None, offset: None, line: Some(UiTutoLine::new()) };

    pub fn new(text: impl Into<UiTutoText<'a>>) -> Self {
        Self::EMPTY.with_text(text)
    }
    pub fn with_text(self, text: impl Into<UiTutoText<'a>>) -> Self {
        Self { text: Some(text.into()), ..self }
    }
    pub fn with_offset(self, offset: impl Into<Option<UiVec>>) -> Self {
        Self { offset: offset.into(), ..self }
    }
    pub fn with_line(self, line: impl Into<Option<UiTutoLine>>) -> Self {
        Self { line: line.into(), ..self }
    }

    /// Its text, if there is something to show.
    fn shown(&self) -> Option<UiTutoText<'a>> {
        self.text.filter(|text| !text.text.is_empty())
    }
    /// Its text, if the device chooses where it is.
    fn placed_by_device(&self) -> Option<UiTutoText<'a>> {
        self.shown().filter(|_| self.offset.is_none())
    }
    fn is_diagonal(&self) -> bool {
        self.line.is_some_and(|line| line.diagonal)
    }
}
impl<'a, T: Into<UiTutoText<'a>>> From<T> for UiTutoLabel<'a> {
    fn from(text: T) -> Self {
        Self::new(text)
    }
}

/// A button (`B`: of a gamepad, of the mouse, a key...) with its label. A part of a device ([`UiTutoGamepad`]...), or drawn alone:
/// its icon ([`UiInputIcon`]), and its label on its right.
///
/// ```ignore
/// ui.ui_add(UiTutoButton::new(KeyCode::Space).with_label("Jump"));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTutoButton<'a, B = UiInputButton> {
    pub button: B,
    pub label: UiTutoLabel<'a>,
    /// Shown pressed.
    pub pressed: bool,
}
impl<'a, B> UiTutoButton<'a, B> {
    pub const fn new(button: B) -> Self {
        Self { button, label: UiTutoLabel::EMPTY, pressed: false }
    }
    pub fn with_label(self, label: impl Into<UiTutoLabel<'a>>) -> Self {
        Self { label: label.into(), ..self }
    }
    pub fn with_pressed(self, pressed: bool) -> Self {
        Self { pressed, ..self }
    }
}
impl<B: Clone + Into<UiInputButton>> UiTutoButton<'_, B> {
    /// The size of its icon, and where its label is.
    fn alone<D: UiDrawer>(&self, ui: &mut D) -> (Vec2, [TutoBeside<'_>; 1]) {
        let style = ui.ui_style();
        let button: UiInputButton = self.button.clone().into();
        let height = ui.ui_world(&style.button.size.y);
        let width = if button.is_round() { height } else { (ui.text_size(&button.name(), height * ICON_TEXT).x + height * 0.5).max(height) };
        let ratio = height / width.max(0.0001);
        let radius = vec2(0.5, ratio / 2.);
        (vec2(width, height), [TutoBeside { center: radius, radius, named: true, offset: vec2(0.5 + ratio * 0.5, 0.), label: &self.label }])
    }
}
impl<D: UiDrawer, B: Clone + Into<UiInputButton>> Drawable<D> for UiTutoButton<'_, B> {
    type Output = UiOutput<UiInteraction>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let (icon, labels) = self.alone(ui);
        let (alloc, frame) = DeviceFrame::alloc_alone(ui, icon, &labels);
        let part = frame.part(ui, &alloc, 0, labels[0].center, labels[0].radius);
        let interaction = ui.ui_interact(&part, UiSense::BLOCK);
        if alloc.is_visible() {
            let mut look = interaction.look;
            look.active |= self.pressed;
            let mut clip = ui.ui_clip(alloc.clip);
            paint_input_icon(&mut *clip, &look, &self.button.clone().into(), frame.body, frame.y_up);
            let look = clip.ui_look(&alloc);
            frame.labels_beside(&mut *clip, &look, labels);
        }
        UiOutput::new(interaction, alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer, B: Clone + Into<UiInputButton>> UiElement<D> for UiTutoButton<'_, B> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let (icon, labels) = self.alone(ui);
        UiFloat::value_vec(TutoBeside::bounds(ui, icon, &labels).size * icon.x)
    }
}

/// `N` points of an arc of an ellipse, from the angle `start` to `end` in turns (`0` is the right, `0.25` the bottom).
fn arc<const N: usize>(center: Vec2, radius: Vec2, start: float, end: float) -> [Vec2; N] {
    std::array::from_fn(|i| center + (start + (end - start) * i as float / (N - 1) as float).turn().to_vec2(1.) * radius)
}

/// The body of a drawn device, seen on a panel.
fn device_color(style: &UiStyle) -> Color {
    style.color.surface.lerp(style.color.text_dim, 0.2)
}

/// The color of a part of a device, `base` when it is idle.
fn part_color(style: &UiStyle, look: &UiLook, base: Color) -> Color {
    if look.active { style.color.accent } else { base.lerp(style.color.text, 0.2 * look.hover) }
}

/// A label in the columns on the sides of a device: where its line starts, and its height. In widths of the device.
#[derive(Clone, Copy)]
struct TutoAnchor<'a> {
    from: Vec2,
    line: float,
    label: &'a UiTutoLabel<'a>,
}
impl TutoAnchor<'_> {
    fn is_right(&self) -> bool {
        self.from.x > 0.5
    }
    /// Where the line goes straight to the label.
    fn turn(&self) -> Vec2 {
        let side = (self.line - self.from.y).abs() * if self.is_right() { 1. } else { -1. };
        vec2(self.from.x + if self.label.is_diagonal() { side } else { 0. }, self.line)
    }
}

/// A label at an offset of its button. In widths of the device.
#[derive(Clone, Copy)]
struct TutoBeside<'a> {
    center: Vec2,
    radius: Vec2,
    /// The line stops at the edge of the button, not to go over its name. Else it goes to its middle.
    named: bool,
    /// When the label has none.
    offset: Vec2,
    label: &'a UiTutoLabel<'a>,
}
/// Where a [`TutoBeside`] is.
struct TutoPlaced {
    line: [Vec2; 3],
    text: Rect2,
    /// The height of the line of the text, in the world.
    size: float,
}
impl TutoBeside<'_> {
    fn place<D: UiDrawer>(&self, ui: &mut D, text: UiTutoText<'_>, width: float) -> TutoPlaced {
        let offset = self.label.offset.map_or(self.offset, |offset| ui.ui_world(&offset) / width);
        let size = text.world_size(ui);
        let (unit, long) = (size / width, ui.text_size(text.text, size).x / width);
        let to = self.center + offset;
        let line = tuto_route(self.center, if self.named { self.radius } else { Vec2::ZERO }, offset, self.label.is_diagonal());
        // After the line, or above or below it if it is vertical.
        let ends_vertical = offset.x.abs() <= 0.0001 || (self.label.is_diagonal() && offset.y.abs() > offset.x.abs());
        let pos = if !ends_vertical {
            vec2(if offset.x > 0. { to.x + unit * 0.3 } else { to.x - unit * 0.3 - long }, to.y - unit * 0.55)
        } else {
            vec2(to.x - long / 2., if offset.y > 0. { to.y + unit * 0.15 } else { to.y - unit * 1.25 })
        };
        TutoPlaced { line, text: Rect2::new(pos, vec2(long, unit * 1.1)), size }
    }
    /// What a part of `size` takes with its labels, in its widths.
    fn bounds<D: UiDrawer>(ui: &mut D, size: Vec2, labels: &[TutoBeside<'_>]) -> Rect2 {
        let width = size.x.max(0.0001);
        let (mut min, mut max) = (Vec2::ZERO, vec2(1., size.y / width));
        for beside in labels {
            let Some(text) = beside.label.shown() else { continue };
            let rect = beside.place(ui, text, width).text;
            let end = rect.pos + rect.size;
            min = vec2(min.x.min(rect.pos.x), min.y.min(rect.pos.y));
            max = vec2(max.x.max(end.x), max.y.max(end.y));
        }
        Rect2::from_corners(min, max)
    }
}

/// A line from a button at `center`, from its edge at `radius`, to `offset` from its middle: vertical (or at 45° if `diagonal`), then
/// straight. Its start, where it turns, and its end.
fn tuto_route(center: Vec2, radius: Vec2, offset: Vec2, diagonal: bool) -> [Vec2; 3] {
    let to = center + offset;
    let sign = vec2(offset.x.signum(), offset.y.signum());
    let (dx, dy) = (offset.x.abs(), offset.y.abs());
    let flat = dx > 0.0001 && dy > 0.0001;
    let short = dx.min(dy);
    let (turn, edge) = if flat && diagonal {
        (center + sign * short, sign * (radius.x.min(radius.y) * std::f32::consts::FRAC_1_SQRT_2 as float))
    } else if dy > 0.0001 {
        (vec2(center.x, to.y), vec2(0., sign.y * radius.y))
    } else {
        (to, vec2(sign.x * radius.x, 0.))
    };
    // It would turn inside the button: it is straight, from its side.
    if flat && (turn.y - center.y).abs() <= edge.y.abs() {
        let start = if diagonal && dy > dx { vec2(to.x, center.y + sign.y * radius.y) } else { vec2(center.x + sign.x * radius.x, to.y) };
        return [start, start, to];
    }
    [center + edge, turn, to]
}

/// A drawing of a device ([`UiTutoGamepad`], [`UiTutoMouse`]), in its widths from its top left corner, `y` going down.
#[derive(Clone, Copy)]
struct DeviceFrame {
    body: Rect2,
    /// What is left on each side of it, for its labels.
    side: float,
    /// Its height, for its width.
    ratio: float,
    y_up: bool,
}
impl DeviceFrame {
    /// In the middle of `rect`, `ratio` times as high as wide, at most `max_width` wide.
    fn new(rect: Rect2, ratio: float, max_width: float, y_up: bool) -> Self {
        let width = max_width.min(rect.size.y / ratio).max(0.0001);
        let size = vec2(width, width * ratio);
        Self { body: Rect2::new(rect.center() - size / 2., size), side: (rect.size.x - width) / 2., ratio, y_up }
    }
    /// A part drawn alone, of `size`, in the space it takes with its labels.
    fn alloc_alone<D: UiDrawer>(ui: &mut D, size: Vec2, labels: &[TutoBeside<'_>]) -> (UiAlloc, Self) {
        let bounds = TutoBeside::bounds(ui, size, labels);
        let whole = bounds.size * size.x;
        let alloc = ui.ui_alloc(UiFloat::value_vec(whole));
        let rect = alloc.align.unwrap_or(UiAlign::LEFT).place(alloc.rect, whole);
        let y_up = ui.ui_current().y_up;
        let below = bounds.pos.y + bounds.size.y - size.y / size.x;
        let corner = vec2(-bounds.pos.x, if y_up { below } else { -bounds.pos.y });
        (alloc, Self { body: Rect2::new(rect.pos + corner * size.x, size), side: 0., ratio: size.y / size.x, y_up })
    }
    fn at(&self, p: Vec2) -> Vec2 {
        to_corner(self.body, self.y_up, vec2(p.x, p.y / self.ratio))
    }
    fn shape(&self, center: Vec2, radius: Vec2) -> Rect2 {
        Rect2::from_corners(self.at(center - radius), self.at(center + radius))
    }
    /// The space of the part `i` of the device, to interact with it.
    fn part<D: UiDrawer>(&self, ui: &mut D, alloc: &UiAlloc, i: usize, center: Vec2, radius: Vec2) -> UiAlloc {
        let part = self.shape(center, radius);
        UiAlloc { id: alloc.id.child(i as u32), outer: part, rect: part, clip: ui.ui_clip_of(part, alloc.clip), align: None }
    }
    /// The part clicked, and the look of each one. `parts`: its center, its half size, and if it is shown pressed. `None`: not on
    /// this device.
    fn interact<D: UiDrawer, const N: usize>(&self, ui: &mut D, alloc: &UiAlloc, parts: [impl Into<Option<(Vec2, Vec2, bool)>>; N]) -> (Option<usize>, [UiLook; N]) {
        let mut clicked = None;
        let mut looks = [UiLook::default(); N];
        for (i, part) in parts.into_iter().enumerate() {
            let Some((center, radius, pressed)) = part.into() else { continue };
            let part = self.part(ui, alloc, i, center, radius);
            let interaction = ui.ui_interact(&part, UiSense::BLOCK);
            if interaction.is_clicked() {
                clicked = Some(i);
            }
            looks[i] = interaction.look;
            looks[i].active |= pressed;
        }
        (clicked, looks)
    }
    /// The name of a button in its middle, smaller if it is too wide.
    #[cfg(feature = "gamepad")]
    fn name<D: UiDrawer>(&self, ui: &mut D, button: impl Into<UiInputButton>, center: Vec2, radius: Vec2, color: Color) {
        let name = button.into().name();
        let size = radius.y * 1.5 * self.body.size.x;
        let width = ui.text_size(&name, size).x;
        let size = size * (radius.x * 1.7 * self.body.size.x / width.max(0.0001)).min(1.);
        let width = ui.text_size(&name, size).x;
        let middle = self.at(center);
        let pos = vec2(middle.x - width / 2., text_top(&*ui, middle.y, size, self.y_up));
        DrawWith::new(color, DrawTextUpright::new(&name, pos, size)).draw_in(ui);
    }
    /// A horizontal, a vertical or a 45° line, on the grid of the pixels: else it is one or two pixels thick, from where it falls.
    fn line<D: UiDrawer>(&self, ui: &mut D, from: Vec2, to: Vec2, thickness: float, color: Color, dashed: bool) {
        let (from, to) = (ui.ui_world_to_pixel(self.at(from)), ui.ui_world_to_pixel(self.at(to)));
        let thickness = (ui.ui_world_to_pixel(vec2(thickness, 0.)).x - ui.ui_world_to_pixel(Vec2::ZERO).x).abs().round().max(1.);
        if !dashed {
            return Self::line_in_pixels(ui, from, to, thickness, color);
        }
        let along: Vec2 = to - from;
        let length = along.x.abs().max(along.y.abs());
        // A whole number of pixels, and not thousands of them when it is zoomed.
        let period = (thickness * 8.).max(length / 256.).ceil();
        let dash = (period / 2.).ceil();
        let mut start = 0.;
        while start < length {
            let end = float::min(start + dash, length);
            Self::line_in_pixels(ui, from + along * (start / length), from + along * (end / length), thickness, color);
            start += period;
        }
    }
    fn line_in_pixels<D: UiDrawer>(ui: &mut D, from: Vec2, to: Vec2, thickness: float, color: Color) {
        let snap = |x: float| (x - thickness / 2.).round();
        if (from.x - to.x).abs() > 0.5 && (from.y - to.y).abs() > 0.5 {
            // As thick on each row of pixels, its sides between two pixels at the middle of the row.
            let (from, to) = (vec2(snap(from.x), snap(from.y)), vec2(snap(to.x), snap(to.y)));
            let shift = vec2((to.x - from.x) / (to.y - from.y) / 2., 0.);
            let side = vec2(thickness, 0.);
            let points = [from - shift, from - shift + side, to - shift + side, to - shift].map(|p| ui.ui_pixel_to_world(p));
            ui.fill_polygon(&points, color);
            return;
        }
        let min = vec2(snap(from.x.min(to.x)), snap(from.y.min(to.y)));
        let max = vec2(snap(from.x.max(to.x)) + thickness, snap(from.y.max(to.y)) + thickness);
        let (a, b) = (ui.ui_pixel_to_world(min), ui.ui_pixel_to_world(max));
        let rect = Rect2::from_corners(vec2(a.x.min(b.x), a.y.min(b.y)), vec2(a.x.max(b.x), a.y.max(b.y)));
        DrawWith::new(color, rect).draw_in(ui);
    }
    /// The line of a label, through `points`.
    fn label_line<D: UiDrawer>(&self, ui: &mut D, label: &UiTutoLabel<'_>, points: [Vec2; 3]) {
        let Some(line) = label.line else { return };
        ui.ui_paint(|_, ui, style| {
            let thickness = line.thickness.map_or_else(|| ui.ui_world(&style.line) * 0.5, |thickness| ui.ui_world(&thickness));
            let color = line.color.unwrap_or(style.color.text_dim);
            for part in points.windows(2) {
                if part[0] != part[1] {
                    self.line(ui, part[0], part[1], thickness, color, line.dashed);
                }
            }
        });
    }
    /// The labels of the buttons in a column on each side, each with a line to its button. They are smaller when they are too close
    /// to each other or too long: gives how much.
    fn labels<D: UiDrawer, const N: usize>(&self, ui: &mut D, look: &UiLook, anchors: [TutoAnchor<'_>; N]) -> float {
        let width = self.body.size.x;
        let sizes = anchors.map(|anchor| anchor.label.placed_by_device().map(|text| (text, text.world_size(ui))));
        let mut scale: float = 1.;
        for (i, (anchor, text)) in anchors.iter().zip(&sizes).enumerate() {
            let Some((text, size)) = text else { continue };
            // A pixel font is drawn at a whole number of times its size: it can still be too long the first time, and it has a
            // smallest size, where a smaller scale is useless.
            let mut best = (scale, float::INFINITY);
            for _ in 0..4 {
                // After the line, and the gap between it and the text.
                let room = (self.side - width * 0.1 - size * scale * 0.3).max(0.);
                let long = ui.text_size(text.text, size * scale).x;
                if long < best.1 {
                    best = (scale, long);
                }
                if long <= room {
                    break;
                }
                scale *= room / long;
            }
            scale = best.0;
            for (other, other_text) in anchors[..i].iter().zip(&sizes) {
                if let Some((_, other_size)) = other_text && anchor.is_right() == other.is_right() {
                    scale = scale.min((anchor.line - other.line).abs() * width / 1.1 / size.max(*other_size));
                }
            }
        }
        for (anchor, text) in anchors.into_iter().zip(sizes) {
            let Some((text, size)) = text else { continue };
            let size = size * scale;
            let right = anchor.is_right();
            let side = vec2(if right { 1.1 } else { -0.1 }, anchor.line);
            let end = self.at(side);
            let gap = size * 0.3;
            let x = if right { end.x + gap } else { end.x - gap - ui.text_size(text.text, size).x };
            let pos = vec2(x, text_top(&*ui, end.y, size, self.y_up));
            self.label_line(ui, anchor.label, [anchor.from, anchor.turn(), side]);
            text.paint(ui, look, pos, size);
        }
        scale
    }
    /// The labels at an offset of their button.
    fn labels_beside<'a, D: UiDrawer>(&self, ui: &mut D, look: &UiLook, labels: impl IntoIterator<Item = TutoBeside<'a>>) {
        for beside in labels {
            let Some(text) = beside.label.shown() else { continue };
            let placed = beside.place(ui, text, self.body.size.x);
            self.label_line(ui, beside.label, placed.line);
            let center = placed.text.center();
            let pos = vec2(self.at(placed.text.pos).x, text_top(&*ui, self.at(center).y, placed.size, self.y_up));
            text.paint(ui, look, pos, placed.size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: Vec2 = vec2(1., 1.);
    const RADIUS: Vec2 = vec2(0.5, 0.25);

    #[test]
    fn a_line_starts_at_the_edge_and_turns_once() {
        assert_eq!(tuto_route(CENTER, RADIUS, vec2(2., 0.), false), [vec2(1.5, 1.), vec2(3., 1.), vec2(3., 1.)]);
        assert_eq!(tuto_route(CENTER, RADIUS, vec2(0., -2.), false), [vec2(1., 0.75), vec2(1., -1.), vec2(1., -1.)]);
        assert_eq!(tuto_route(CENTER, RADIUS, vec2(-2., 1.), false), [vec2(1., 1.25), vec2(1., 2.), vec2(-1., 2.)]);
        // To the middle of a button without name.
        assert_eq!(tuto_route(CENTER, Vec2::ZERO, vec2(2., 1.), true), [CENTER, vec2(2., 2.), vec2(3., 2.)]);
    }

    #[test]
    fn a_line_does_not_turn_inside_its_button() {
        assert_eq!(tuto_route(CENTER, RADIUS, vec2(2., 0.125), false), [vec2(1.5, 1.125), vec2(1.5, 1.125), vec2(3., 1.125)]);
        assert_eq!(tuto_route(CENTER, RADIUS, vec2(0.125, 2.), true), [vec2(1.125, 1.25), vec2(1.125, 1.25), vec2(1.125, 3.)]);
    }

    #[test]
    fn an_empty_text_is_not_shown() {
        assert!(UiTutoLabel::EMPTY.shown().is_none());
        assert!(UiTutoLabel::new("").shown().is_none());
        assert!(UiTutoLabel::new("Jump").shown().is_some());
    }

    #[test]
    fn the_labels_of_a_mouse_are_given_by_button_or_by_index() {
        let pairs = UiTutoMouse::new().with_labels(&[(MouseButton::Right, "Aim"), (MouseButton::Middle, "Weapon")]);
        let by_index = UiTutoMouse::new().with_texts(&["", "Aim", "Weapon"]);
        assert!(by_index.left.label.shown().is_none());
        assert_eq!((pairs.right, pairs.middle), (by_index.right, by_index.middle));
        assert!(pairs.middle.label.is_diagonal());
    }

    #[cfg(feature = "gamepad")]
    #[test]
    fn the_labels_of_a_gamepad_are_given_by_button_or_by_index() {
        let mut texts = [""; GamepadButton::Unknown.index() as usize];
        texts[GamepadButton::South.index() as usize] = "Jump";
        texts[GamepadButton::DPadLeft.index() as usize] = "Spell";
                let by_index = UiTutoGamepad::new().with_texts(&texts);
        let by_button = UiTutoGamepad::new().with_labels(&[(GamepadButton::South, "Jump"), (GamepadButton::DPadLeft, "Spell")]);
        for (button, ..) in UiTutoGamepad::LAYOUT {
            assert_eq!(by_index.get(button).unwrap().label.shown(), by_button.get(button).unwrap().label.shown());
        }
        assert_eq!(by_button.south.label.text, Some("Jump".into()));
        assert_eq!(by_button.dpad.left.label.text, Some("Spell".into()));
        // Each button is at its place.
        for (button, ..) in UiTutoGamepad::LAYOUT {
            assert_eq!(by_button.get(button).map(|part| part.button), Some(button));
        }
    }
}
