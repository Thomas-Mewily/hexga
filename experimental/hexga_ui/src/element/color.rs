use super::*;

/// A color chosen with the mouse: a square of its saturation and its brightness, a bar of its hue, a bar of its opacity
/// ([`Self::alpha`]), and its code (`#RRGGBB`, to copy or to type). Gives the new color.
///
/// [`UiColorButton`] is a small button that opens it in a popup.
///
/// ```ignore
/// color = ui.ui_add(UiColorPicker::new(color).with_alpha(true)).value;
/// // A button that opens it:
/// ui.ui_color(&mut color);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiColorPicker {
    pub color: Color,
    /// A bar for its opacity, and its code with it (`#RRGGBBAA`).
    pub alpha: bool,
    /// `None`: as wide as [`UiPopupStyle::width`], a square and its bars. A side of `0` takes all the remaining space.
    pub size: Option<UiVec>,
}
impl UiColorPicker {
    pub const fn new(color: Color) -> Self {
        Self { color, alpha: false, size: None }
    }
    pub const fn with_alpha(self, alpha: bool) -> Self {
        Self { alpha, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiColorPicker {
    type Output = UiOutput<Color>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let gap = ui.ui_world(&style.margin).y;
        let bar = ui.ui_world(&style.slider.size.y) * 0.6;
        let field = ui.ui_world(&style.field.size.y);
        let mut color = self.color;

        // From the top: the square, the hue, the opacity, the code.
        let bars = if self.alpha { 2. } else { 1. };
        let square_height = (rect.size.y - (bar + gap) * bars - field - gap).max(0.);
        let from_top = |offset: float, height: float| Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y + rect.size.y - offset - height } else { rect.pos.y + offset }), vec2(rect.size.x, height));
        let square = from_top(0., square_height);
        let hue_bar = from_top(square_height + gap, bar);
        let alpha_bar = from_top(square_height + (gap + bar) + gap, bar);
        let code = from_top(square_height + (gap + bar) * bars + gap, field);

        // The hue is kept: it is lost in a gray.
        let hue_id = id.child_hint(UiID::hash_hint("hue"));
        let (h, mut s, mut v) = rgb_to_hsv(color);
        let kept = ui.with_ui(|ui| ui.memory.numbers.get(&hue_id).copied());
        let mut hue = match kept {
            Some(kept) if is_close(hsv_to_color(kept, s, v, color.a), color) => kept,
            _ => h,
        };
        let mut moved = false;
        let input = ui.ui_input();
        let cursor = input.cursor.map(|cursor| ui.ui_pixel_to_world(cursor));
        let part = |ui: &mut D, index: u32, part: Rect2| -> (UiLook, Option<Vec2>) {
            let alloc = UiAlloc { id: id.child(index), outer: part, rect: part, clip: ui.ui_clip_of(part, alloc.clip), align: None };
            let interaction = ui.ui_interact(&alloc, UiSense::BLOCK);
            ui.ui_cursor_drag(&interaction);
            let at = cursor.filter(|_| interaction.is_down()).map(|cursor| from_corner(part, y_up, cursor));
            (interaction.look, at)
        };
        let (_, at) = part(ui, 0, square);
        if let Some(at) = at {
            (s, v, moved) = (at.x, 1. - at.y, true);
        }
        let (hue_look, at) = part(ui, 1, hue_bar);
        if let Some(at) = at {
            (hue, moved) = (at.x.min(0.9999), true);
        }
        let mut alpha = color.a;
        let alpha_look = if self.alpha {
            let (look, at) = part(ui, 2, alpha_bar);
            if let Some(at) = at {
                (alpha, moved) = (at.x, true);
            }
            look
        } else {
            UiLook::default()
        };
        if moved {
            color = hsv_to_color(hue, s, v, alpha);
        }
        ui.with_ui(|ui| ui.memory.numbers.insert(hue_id, hue));

        // The code, typed.
        let code_id = ui.ui_id("code").ui_next_id();
        let kept = ui.with_ui(|ui| ui.memory.texts.remove(&code_id));
        let mut text = kept.unwrap_or_else(|| hex(color, self.alpha));
        ui.ui_id("code").ui_set_next_world(Some(code)).ui_set_margin_coef(0.);
        let filter: fn(char) -> bool = |c| c.is_ascii_hexdigit() || c == '#';
        let edited = UiTextInput::new().with_filter(filter).with_max_chars(9).show(ui, &mut text).value;
        if edited.focused {
            if edited.changed
                && let Some(typed) = parse_hex(&text)
            {
                color = typed;
            }
            ui.with_ui(|ui| ui.memory.texts.insert(code_id, text));
        }

        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                // The square: the saturation to the right, the brightness to the top.
                const CELLS: usize = 12;
                let cell = square.size / CELLS as float;
                for i in 0..CELLS {
                    for j in 0..CELLS {
                        let (cs, cv) = ((i as float + 0.5) / CELLS as float, 1. - (j as float + 0.5) / CELLS as float);
                        let corner = to_corner(square, y_up, vec2(i as float / CELLS as float, (j + if y_up { 1 } else { 0 }) as float / CELLS as float));
                        DrawWith::new(hsv_to_color(hue, cs, cv, 1.), Rect2::new(corner, cell * 1.02)).draw_in(ui);
                    }
                }
                let line = ui.ui_world(&style.line);
                DrawOutline::new(square).with_thickness(line).with_align(-1.).with_color(style.color.border).draw_in(ui);
                let mark = to_corner(square, y_up, vec2(s, 1. - v));
                let r = Vec2::splat(bar * 0.35);
                DrawWith::new(style.color.background, DrawEllipse::new(mark, r + Vec2::splat(line))).draw_in(ui);
                DrawWith::new(hsv_to_color(hue, s, v, 1.), DrawEllipse::new(mark, r)).draw_in(ui);
                // The hue.
                const STEPS: usize = 24;
                let step = hue_bar.size.x / STEPS as float;
                for i in 0..STEPS {
                    DrawWith::new(hsv_to_color((i as float + 0.5) / STEPS as float, 1., 1., 1.), Rect2::new(vec2(hue_bar.pos.x + i as float * step, hue_bar.pos.y), vec2(step * 1.05, hue_bar.size.y))).draw_in(ui);
                }
                DrawOutline::new(hue_bar).with_thickness(line).with_align(-1.).with_color(style.color.border).draw_in(ui);
                let x = hue_bar.pos.x + hue * hue_bar.size.x;
                let thumb = Rect2::new(vec2(x - line * 1.5, hue_bar.pos.y - line), vec2(line * 3., hue_bar.size.y + line * 2.));
                DrawWith::new(style.color.text.lerp(style.color.accent, hue_look.hover), thumb).draw_in(ui);
                if self.alpha {
                    paint_swatch(ui, style, alpha_bar, Color::rgba(color.r, color.g, color.b, 0.));
                    for i in 0..STEPS {
                        let part = Rect2::new(vec2(alpha_bar.pos.x + i as float * step, alpha_bar.pos.y), vec2(step * 1.05, alpha_bar.size.y));
                        DrawWith::new(Color::rgba(color.r, color.g, color.b, (i as float + 0.5) / STEPS as float), part).draw_in(ui);
                    }
                    DrawOutline::new(alpha_bar).with_thickness(line).with_align(-1.).with_color(style.color.border).draw_in(ui);
                    let x = alpha_bar.pos.x + color.a * alpha_bar.size.x;
                    let thumb = Rect2::new(vec2(x - line * 1.5, alpha_bar.pos.y - line), vec2(line * 3., alpha_bar.size.y + line * 2.));
                    DrawWith::new(style.color.text.lerp(style.color.accent, alpha_look.hover), thumb).draw_in(ui);
                }
            });
        }
        UiOutput::new(color, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiColorPicker {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        if let Some(size) = self.size {
            return size;
        }
        let style = ui.ui_style();
        let width = ui.ui_world(&style.popup.width);
        let bar = ui.ui_world(&style.slider.size.y) * 0.6;
        let gap = ui.ui_world(&style.margin).y;
        let field = ui.ui_world(&style.field.size.y);
        let bars = if self.alpha { 2. } else { 1. };
        UiFloat::value_vec(vec2(width, width * 0.75 + (bar + gap) * bars + field + gap))
    }
}

/// A small button of a color: a click opens a [`UiColorPicker`] in a popup under it. Gives the new color.
///
/// ```ignore
/// color = ui.ui_add(UiColorButton::new(color)).value;
/// // The same:
/// ui.ui_color(&mut color);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiColorButton {
    pub color: Color,
    /// The picker has a bar for the opacity.
    pub alpha: bool,
    /// `None`: as high as a text input, twice as wide.
    pub size: Option<UiVec>,
}
impl UiColorButton {
    pub const fn new(color: Color) -> Self {
        Self { color, alpha: false, size: None }
    }
    pub const fn with_alpha(self, alpha: bool) -> Self {
        Self { alpha, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiColorButton {
    type Output = UiOutput<Color>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let interaction = ui.ui_interact(&alloc, UiSense::CLICK);
        ui.ui_cursor_over(&interaction, UiCursor::Pointer);
        let mut color = self.color;
        if let Some(UiOverlayResult::Color(picked)) = ui.with_ui(|ui| ui.memory.take_overlay_result(alloc.id)) {
            color = picked;
        }
        if interaction.is_clicked() {
            let anchor = ui.ui_rect_to_pixel(alloc.rect);
            let alpha = self.alpha;
            ui.with_ui(|ui| {
                if ui.memory.is_overlay_of(alloc.id) {
                    ui.memory.overlay = None;
                } else {
                    ui.memory.open_overlay(alloc.id, anchor, true, UiOverlayKind::Color { color, alpha });
                }
            });
        }
        if alloc.is_visible() {
            let look = interaction.look;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| {
                theme.button(ui, style, &look, alloc.rect);
                let inset = ui.ui_world(&style.line) * 3.;
                paint_swatch(ui, style, alloc.rect.crop_margin_intersect(Vec2::splat(inset)), color);
            });
        }
        UiOutput::new(color, alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiColorButton {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let height = ui.ui_style().field.size.y;
        self.size.unwrap_or(UiVec::new(UiFloat::value(ui.ui_world(&height) * 2.), height))
    }
}

/// Paints `color` in `rect`, over a checkerboard if it is transparent.
pub(crate) fn paint_swatch<D: UiDrawer>(ui: &mut D, style: &UiStyle, rect: Rect2, color: Color) {
    if color.a < 1. {
        let side = (rect.size.y / 2.).max(0.0001);
        let columns = (rect.size.x / side).ceil() as usize;
        DrawWith::new(style.color.surface, rect).draw_in(ui);
        for i in 0..columns {
            for j in 0..2 {
                if (i + j) % 2 == 0 {
                    let x = rect.pos.x + i as float * side;
                    let width = side.min(rect.pos.x + rect.size.x - x);
                    DrawWith::new(style.color.text_dim.faded(0.5), Rect2::new(vec2(x, rect.pos.y + j as float * side), vec2(width, side))).draw_in(ui);
                }
            }
        }
    }
    DrawWith::new(color, rect).draw_in(ui);
}

/// Where `point` is in `rect`, from `0` to `1`, from the top left corner.
pub(crate) fn from_corner(rect: Rect2, y_up: bool, point: Vec2) -> Vec2 {
    let coef = (point - rect.pos) / rect.size.max(Vec2::splat(0.0001));
    vec2(coef.x.clamp(0., 1.), if y_up { 1. - coef.y.clamp(0., 1.) } else { coef.y.clamp(0., 1.) })
}

/// The point at `coef` of `rect`, from `0` to `1`, from the top left corner.
pub(crate) fn to_corner(rect: Rect2, y_up: bool, coef: Vec2) -> Vec2 {
    rect.pos + rect.size * vec2(coef.x, if y_up { 1. - coef.y } else { coef.y })
}

/// The same color, but for the rounding.
fn is_close(a: Color, b: Color) -> bool {
    (a.r - b.r).abs() < 0.002 && (a.g - b.g).abs() < 0.002 && (a.b - b.b).abs() < 0.002
}

/// The hue, the saturation and the brightness of `color`, from `0` to `1`.
pub(crate) fn rgb_to_hsv(color: Color) -> (float, float, float) {
    let (r, g, b) = (color.r, color.g, color.b);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= 0. {
        0.
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.) / 6.
    } else if max == g {
        ((b - r) / delta + 2.) / 6.
    } else {
        ((r - g) / delta + 4.) / 6.
    };
    (hue, if max <= 0. { 0. } else { delta / max }, max)
}

/// The color of this hue, saturation and brightness, from `0` to `1`.
pub(crate) fn hsv_to_color(hue: float, saturation: float, value: float, alpha: float) -> Color {
    let h = hue.rem_euclid(1.) * 6.;
    let i = h.floor();
    let f = h - i;
    let (p, q, t) = (value * (1. - saturation), value * (1. - saturation * f), value * (1. - saturation * (1. - f)));
    let (r, g, b) = match i as i32 % 6 {
        0 => (value, t, p),
        1 => (q, value, p),
        2 => (p, value, t),
        3 => (p, q, value),
        4 => (t, p, value),
        _ => (value, p, q),
    };
    Color::rgba(r, g, b, alpha)
}

/// `#RRGGBB`, or `#RRGGBBAA` with its opacity.
pub(crate) fn hex(color: Color, alpha: bool) -> String {
    let byte = |c: float| (c.clamp(0., 1.) * 255.).round() as u8;
    if alpha {
        format!("#{:02X}{:02X}{:02X}{:02X}", byte(color.r), byte(color.g), byte(color.b), byte(color.a))
    } else {
        format!("#{:02X}{:02X}{:02X}", byte(color.r), byte(color.g), byte(color.b))
    }
}

/// The color of `#RRGGBB` or `#RRGGBBAA` (the `#` is optional).
pub(crate) fn parse_hex(text: &str) -> Option<Color> {
    let text = text.trim().trim_start_matches('#');
    if !(text.len() == 6 || text.len() == 8) || !text.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok().map(|b| b as float / 255.);
    Some(Color::rgba(byte(0)?, byte(1)?, byte(2)?, if text.len() == 8 { byte(3)? } else { 1. }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let color = Color::rgba(1., 0.5, 0., 1.);
        assert_eq!(hex(color, false), "#FF8000");
        let parsed = parse_hex("#FF8000").unwrap();
        assert!((parsed.g - 128. / 255.).abs() < 0.001);
        assert_eq!(parse_hex("12345"), None);
        assert_eq!(hex(parse_hex("0a0b0c80").unwrap(), true), "#0A0B0C80");
    }

    #[test]
    fn hsv_round_trip() {
        for color in [Color::rgba(1., 0., 0., 1.), Color::rgba(0.2, 0.6, 0.4, 1.), Color::rgba(0.5, 0.5, 0.5, 1.)] {
            let (h, s, v) = rgb_to_hsv(color);
            let back = hsv_to_color(h, s, v, 1.);
            assert!((back.r - color.r).abs() < 0.001 && (back.g - color.g).abs() < 0.001 && (back.b - color.b).abs() < 0.001);
        }
    }
}
