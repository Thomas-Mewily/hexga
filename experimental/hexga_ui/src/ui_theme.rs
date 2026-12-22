//! [`UiTheme`]: the front end of the ui, as code. It draws each kind of element with a [`UiPainter`], from the [`UiStyle`] and
//! from the state of the element ([`UiLook`]).
use super::*;
use std::any::Any;

/// The state of an element, made by the ui from the code and the input: what a [`UiTheme`] needs to draw it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiLook {
    pub id: UiId,
    /// Under the cursor: the hot element. There is at most one.
    pub hot: bool,
    /// Held down: the active element. There is at most one.
    pub active: bool,
    /// How much it is hot, from `0` to `1`: it follows [`Self::hot`] in [`UiStyle::hover_time`], for a smooth color.
    pub hover: float,
    /// For how long it has been visible, in seconds (see [`UiDrawer::ui_visible_time`]).
    pub visible: float,
}
impl UiLook {
    /// From `0` (just visible) to `1` (visible for `duration` seconds or more): to fade it in. `1` when `duration` is `0`.
    pub fn fade(&self, duration: float) -> float {
        if duration <= 0. { 1. } else { (self.visible / duration).clamp(0., 1.) }
    }
}

/// What a [`UiTheme`] draws with: the drawer of the ui, without its type. Every [`Drawer`] that draws texts is one.
///
/// [`Self::as_any_mut`] gives the drawer itself, to draw more than rectangles and texts: ex: `Draw` in `hexga_engine`, for its
/// textures and its shaders.
pub trait UiPainter: GetUiResolution {
    /// Fills a rectangle of the world.
    fn paint_rect(&mut self, rect: Rect2, color: Color);
    /// Fills an ellipse of the world: a circle on the screen in a world stretched by `radius`.
    fn paint_ellipse(&mut self, center: Vec2, radius: Vec2, color: Color);
    /// The size of a text with the current font, a line being `size` high (see [`DrawerText`]).
    fn paint_text_size(&self, text: &str, size: float) -> Vec2;
    /// Draws a text, the top left corner of its first line at `pos` (see [`DrawerText`]).
    fn paint_text(&mut self, text: &str, pos: Vec2, size: float, color: Color);
    /// The drawer, to downcast it: `painter.as_any_mut().downcast_mut::<Draw>()`.
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// The outline of a rectangle, inside it.
    fn paint_outline(&mut self, rect: Rect2, thickness: float, color: Color) {
        let (min, max) = (rect.min_corner(), rect.max_corner());
        let t = thickness.min(rect.size.x / 2.).min(rect.size.y / 2.).max(0.);
        self.paint_rect(Rect2::new(min, vec2(rect.size.x, t)), color);
        self.paint_rect(Rect2::new(vec2(min.x, max.y - t), vec2(rect.size.x, t)), color);
        self.paint_rect(Rect2::new(vec2(min.x, min.y + t), vec2(t, rect.size.y - 2. * t)), color);
        self.paint_rect(Rect2::new(vec2(max.x - t, min.y + t), vec2(t, rect.size.y - 2. * t)), color);
    }
    /// A rectangle with round ends: a half circle on each of its shortest sides.
    fn paint_pill(&mut self, rect: Rect2, color: Color) {
        let radius = rect.size.x.min(rect.size.y).abs() / 2.;
        let (min, max) = (rect.min_corner(), rect.max_corner());
        let center = rect.center();
        if rect.size.x >= rect.size.y {
            self.paint_rect(Rect2::new(vec2(min.x + radius, min.y), vec2(rect.size.x - radius * 2., rect.size.y)), color);
            self.paint_ellipse(vec2(min.x + radius, center.y), Vec2::splat(radius), color);
            self.paint_ellipse(vec2(max.x - radius, center.y), Vec2::splat(radius), color);
        } else {
            self.paint_rect(Rect2::new(vec2(min.x, min.y + radius), vec2(rect.size.x, rect.size.y - radius * 2.)), color);
            self.paint_ellipse(vec2(center.x, min.y + radius), Vec2::splat(radius), color);
            self.paint_ellipse(vec2(center.x, max.y - radius), Vec2::splat(radius), color);
        }
    }
    /// A [`UiFloat`], a [`UiVec`] or a [`UiRect`] in the current world.
    fn paint_world(&self, value: UiFloat) -> float {
        value.to_world_in(&self.ui_resolution())
    }
    /// A [`UiVec`] in the current world.
    fn paint_world_vec(&self, value: UiVec) -> Vec2 {
        value.to_world_in(&self.ui_resolution())
    }
}
impl<D: Drawer + DrawerText + GetUiResolution + 'static> UiPainter for D {
    fn paint_rect(&mut self, rect: Rect2, color: Color) {
        self.push_color(color);
        rect.draw_in(self);
        self.pop_color();
    }
    fn paint_ellipse(&mut self, center: Vec2, radius: Vec2, color: Color) {
        self.push_color(color);
        DrawEllipse::new(center, radius).draw_in(self);
        self.pop_color();
    }
    fn paint_text_size(&self, text: &str, size: float) -> Vec2 {
        self.text_size(text, size)
    }
    fn paint_text(&mut self, text: &str, pos: Vec2, size: float, color: Color) {
        self.push_color(color);
        self.draw_text(text, pos, size);
        self.pop_color();
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// The front end of the ui, as code: how each kind of element is drawn, from the [`UiStyle`] (the front end, as data) and from
/// its state ([`UiLook`], the back end). Every method has a default: the look of [`UiDefaultTheme`].
///
/// The elements delegate their look to it: a [`UiButton`] takes its space, reads the input, then asks the theme to draw its
/// background, and its content draws itself in it. Choose one with [`UiDrawer::ui_set_theme`]:
///
/// ```ignore
/// struct Square;
/// impl UiTheme for Square {
///     fn radio(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, selected: float) {
///         // A radio drawn like a checkbox.
///         self.checkbox(painter, style, look, rect, selected);
///     }
/// }
/// Draw.ui_set_theme(Square);
/// ```
pub trait UiTheme {
    /// Behind a panel.
    fn panel(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        painter.paint_rect(rect, style.color.background);
    }
    /// The background of a button, behind its content.
    fn button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2) {
        painter.paint_rect(rect, faded(surface_color(style, look), look.fade(style.fade_in)));
    }
    /// The box of a checkbox, and its mark when it is checked. `checked` goes from `0` (unchecked) to `1` (checked), animated in
    /// [`UiToggleStyle::time`] when it changes: the mark pops in, and shrinks away.
    fn checkbox(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, faded(surface_color(style, look), fade));
        if checked > 0. {
            let mark = Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * pop(checked));
            painter.paint_rect(mark, faded(style.color.accent, fade));
        }
    }
    /// The circle of a radio, and its mark when it is the selected one. `selected` goes from `0` to `1`, animated like
    /// [`Self::checkbox`].
    fn radio(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, selected: float) {
        let fade = look.fade(style.fade_in);
        let (center, radius) = (rect.center(), rect.size / 2.);
        painter.paint_ellipse(center, radius, faded(surface_color(style, look), fade));
        if selected > 0. {
            painter.paint_ellipse(center, radius * style.toggle.mark * pop(selected), faded(style.color.accent, fade));
        }
    }
    /// The track of a switch and its knob. `value` goes from `0` (off: the knob on the left) to `1` (on: on the right), animated
    /// in [`UiSwitchStyle::time`] when it changes.
    fn switch(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let fade = look.fade(style.fade_in);
        // Slow at both ends.
        let t = value.clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        painter.paint_pill(rect, faded(lerp_color(surface_color(style, look), style.color.accent, t), fade));
        let radius = rect.size.y.abs() / 2.;
        let knob = radius * (0.72 + 0.08 * look.hover);
        let center = vec2(rect.pos.x + radius + (rect.size.x - radius * 2.) * t, rect.center().y);
        painter.paint_ellipse(center, Vec2::splat(knob), faded(lerp_color(style.color.text_dim, style.color.on_accent, t), fade));
    }
    /// A bar filled from the left up to `value`, between `0` and `1`.
    fn progress_bar(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, faded(style.color.surface, fade));
        painter.paint_rect(Rect2::new(rect.pos, vec2(rect.size.x * value.clamp(0., 1.), rect.size.y)), faded(style.color.accent, fade));
    }
    /// A line across a container.
    fn separator(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        painter.paint_rect(rect, style.color.border);
    }
    /// A scroll bar: its track, and its thumb (the visible part).
    fn scrollbar(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, track: Rect2, thumb: Rect2) {
        painter.paint_rect(track, style.color.active);
        let color = if look.active { style.color.accent } else { lerp_color(style.color.surface, style.color.hot, look.hover) };
        painter.paint_rect(thumb, color);
    }
    /// A window: its background, its title bar (its title is a text drawn after), and its outline.
    fn window(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, title_bar: Rect2) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, faded(style.color.background, fade));
        painter.paint_rect(title_bar, faded(if look.active { style.color.active } else { style.color.surface }, fade));
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, faded(style.color.border, fade));
    }
    /// The handle that resizes an area, in its corner.
    fn resize_handle(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let color = if look.active { style.color.accent } else { lerp_color(style.color.border, style.color.hot, look.hover) };
        // A staircase, toward the corner.
        let step = rect.size / 3.;
        for i in 0..3 {
            let i = i as float;
            painter.paint_rect(Rect2::new(vec2(rect.pos.x + step.x * i, rect.pos.y), vec2(rect.size.x - step.x * i, step.y * (3. - i) / 3.)), color);
        }
    }
    /// A text, a line being `size` high, the top left corner of its first line at `pos`.
    fn text(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, kind: UiTextKind, text: &str, pos: Vec2, size: float) {
        let color = match kind {
            UiTextKind::Caption => style.color.text_dim,
            _ => style.color.text,
        };
        painter.paint_text(text, pos, size, faded(color, look.fade(style.fade_in)));
    }
}

/// The default look: flat rectangles, with the colors of the [`UiStyle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UiDefaultTheme;
impl UiTheme for UiDefaultTheme {}

/// The color of an element that can be hot or active: [`UiPalette::surface`], toward [`UiPalette::hot`] when it is hot.
pub fn surface_color(style: &UiStyle, look: &UiLook) -> Color {
    if look.active { style.color.active } else { lerp_color(style.color.surface, style.color.hot, look.hover) }
}
/// From `0` (`t = 0`) to `1` (`t = 1`), a little past `1` before it settles: the size of a mark that pops in.
pub fn pop(t: float) -> float {
    let t = t.clamp(0., 1.) - 1.;
    // The ease out back.
    let back = 1.70158;
    1. + (back + 1.) * t * t * t + back * t * t
}
/// `color` with its alpha multiplied by `alpha`.
pub fn faded(color: Color, alpha: float) -> Color {
    Color::rgba(color.r, color.g, color.b, color.a * alpha)
}
/// From `a` (`coef = 0`) to `b` (`coef = 1`).
pub fn lerp_color(a: Color, b: Color, coef: float) -> Color {
    let mix = |a: float, b: float| a + (b - a) * coef;
    Color::rgba(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), mix(a.a, b.a))
}
