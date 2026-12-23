//! [`UiTheme`]: the front end of the ui, as code. It draws each kind of element with a [`UiPainter`], from the [`UiStyle`] and
//! from the state of the element ([`UiLook`]).
use super::*;
use hexga_easing::{back_out, cubic_in_out};
use std::any::Any;

/// The state of an element, made by the ui from the code and the input: what a [`UiTheme`] needs to draw it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiLook {
    pub id: UiID,
    /// Under the cursor: the hot element. There is at most one.
    pub hot: bool,
    /// Held down: the active element. There is at most one.
    pub active: bool,
    /// Focused without the mouse (see [`UiNavigation`]): its focus is drawn over it ([`UiTheme::focus`]). There is at most one.
    pub focused: bool,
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
    /// Fills a convex polygon of the world, whatever its winding.
    fn paint_polygon(&mut self, points: &[Vec2], color: Color);
    /// A line through `points`, `thickness` wide, back to the first point if `closed`.
    fn paint_polyline(&mut self, points: &[Vec2], closed: bool, thickness: float, color: Color);

    /// A filled triangle.
    fn paint_triangle(&mut self, a: Vec2, b: Vec2, c: Vec2, color: Color) {
        self.paint_polygon(&[a, b, c], color);
    }
    /// A line from `from` to `to`, `thickness` wide.
    fn paint_line(&mut self, from: Vec2, to: Vec2, thickness: float, color: Color) {
        self.paint_polyline(&[from, to], false, thickness, color);
    }
    /// A part of a ring around `center`, from the angle `start` to `end` (in radians, from the axis `x`, toward the axis `y` of
    /// the world). `inner` is the part of the radius that is empty: `0` for a part of a disc (a pie), near `1` for a thin ring.
    fn paint_arc(&mut self, center: Vec2, radius: Vec2, inner: float, start: float, end: float, color: Color) {
        let segments = (((end - start).abs() / std::f32::consts::TAU as float) * 64.).ceil().max(1.) as usize;
        let at = |angle: float, scale: float| center + vec2(angle.cos() * radius.x, angle.sin() * radius.y) * scale;
        for i in 0..segments {
            let (a, b) = (start + (end - start) * i as float / segments as float, start + (end - start) * (i + 1) as float / segments as float);
            if inner <= 0. {
                self.paint_triangle(center, at(a, 1.), at(b, 1.), color);
            } else {
                self.paint_polygon(&[at(a, inner), at(a, 1.), at(b, 1.), at(b, inner)], color);
            }
        }
    }

    /// [`Self::paint_text`], slanted like an italic: the chars lean `slant` times their height to the right, around the middle
    /// of the line (`0.2` for an italic). Not slanted by default.
    fn paint_text_slanted(&mut self, text: &str, pos: Vec2, size: float, color: Color, slant: float) {
        let _ = slant;
        self.paint_text(text, pos, size, color);
    }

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
        // A text is drawn with `y` going up (see `DrawerText`): in a mirrored world (`y` going down, like the pixels of the popups),
        // it is mirrored back around `pos`.
        let matrix = self.matrix();
        if matrix[0][0] * matrix[1][1] - matrix[1][0] * matrix[0][1] < 0. {
            let mut mirror = Mat4::IDENTITY;
            mirror[1][1] = -1.;
            mirror[3][1] = pos.y * 2.;
            self.push_matrix(matrix * mirror);
            self.draw_text(text, pos, size);
            self.pop_matrix();
        } else {
            self.draw_text(text, pos, size);
        }
        self.pop_color();
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn paint_polygon(&mut self, points: &[Vec2], color: Color) {
        self.fill_polygon(points, color);
    }
    fn paint_polyline(&mut self, points: &[Vec2], closed: bool, thickness: float, color: Color) {
        if points.len() == 2 {
            DrawWith::new((color, LineThickness(thickness)), DrawLine::new(points[0], points[1])).draw_in(self);
        } else {
            self.stroke_path(points, closed, thickness, 0., color);
        }
    }
    fn paint_text_slanted(&mut self, text: &str, pos: Vec2, size: float, color: Color, slant: float) {
        if slant == 0. {
            return self.paint_text(text, pos, size, color);
        }
        // `x += slant * (y - middle)`, `y` going up on the screen.
        let matrix = self.matrix();
        let up = if matrix[1][1] >= 0. { 1. } else { -1. };
        let middle = pos.y - up * size / 2.;
        let mut shear = Mat4::IDENTITY;
        shear[1][0] = slant * up;
        shear[3][0] = -slant * up * middle;
        self.push_matrix(matrix * shear);
        self.paint_text(text, pos, size, color);
        self.pop_matrix();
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
        painter.paint_rect(rect, style.color.surface_for(look).faded(look.fade(style.fade_in)));
    }
    /// The box of a checkbox, and its mark when it is checked. `checked` goes from `0` (unchecked) to `1` (checked), animated in
    /// [`UiToggleStyle::time`] when it changes: the mark pops in, and shrinks away.
    fn checkbox(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, style.color.surface_for(look).faded(fade));
        if checked > 0. {
            let mark = Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * back_out(checked.clamp(0., 1.)));
            painter.paint_rect(mark, style.color.accent.faded(fade));
        }
    }
    /// The circle of a radio, and its mark when it is the selected one. `selected` goes from `0` to `1`, animated like
    /// [`Self::checkbox`].
    fn radio(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, selected: float) {
        let fade = look.fade(style.fade_in);
        let (center, radius) = (rect.center(), rect.size / 2.);
        painter.paint_ellipse(center, radius, style.color.surface_for(look).faded(fade));
        if selected > 0. {
            painter.paint_ellipse(center, radius * style.toggle.mark * back_out(selected.clamp(0., 1.)), style.color.accent.faded(fade));
        }
    }
    /// The track of a switch and its knob. `value` goes from `0` (off: the knob on the left) to `1` (on: on the right), animated
    /// in [`UiSwitchStyle::time`] when it changes.
    fn switch(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let fade = look.fade(style.fade_in);
        // Slow at both ends.
        let t = cubic_in_out(value.clamp(0., 1.));
        painter.paint_pill(rect, style.color.surface_for(look).lerp(style.color.accent, t).faded(fade));
        let radius = rect.size.y.abs() / 2.;
        let knob = radius * (0.72 + 0.08 * look.hover);
        let center = vec2(rect.pos.x + radius + (rect.size.x - radius * 2.) * t, rect.center().y);
        painter.paint_ellipse(center, Vec2::splat(knob), style.color.text_dim.lerp(style.color.on_accent, t).faded(fade));
    }
    /// A bar filled from the left up to `value`, between `0` and `1`.
    fn progress_bar(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, style.color.surface.faded(fade));
        painter.paint_rect(Rect2::new(rect.pos, vec2(rect.size.x * value.clamp(0., 1.), rect.size.y)), style.color.accent.faded(fade));
    }
    /// A line across a container.
    fn separator(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        painter.paint_rect(rect, style.color.border);
    }
    /// A scroll bar: its track, and its thumb (the visible part).
    fn scrollbar(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, track: Rect2, thumb: Rect2) {
        painter.paint_rect(track, style.color.active);
        let color = if look.active { style.color.accent } else { style.color.surface.lerp(style.color.hot, look.hover) };
        painter.paint_rect(thumb, color);
    }
    /// A window: its background, its title bar (its title is a text drawn after), and its outline.
    fn window(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, title_bar: Rect2) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, style.color.background.faded(fade));
        painter.paint_rect(title_bar, (if look.active { style.color.active } else { style.color.surface }).faded(fade));
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.border.faded(fade));
    }
    /// The handle that resizes an area, in its corner.
    fn resize_handle(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let color = if look.active { style.color.accent } else { style.color.border.lerp(style.color.hot, look.hover) };
        // A staircase, toward the corner.
        let step = rect.size / 3.;
        for i in 0..3 {
            let i = i as float;
            painter.paint_rect(Rect2::new(vec2(rect.pos.x + step.x * i, rect.pos.y), vec2(rect.size.x - step.x * i, step.y * (3. - i) / 3.)), color);
        }
    }
    /// The bar of a splitter, between its two parts: a line along it, in its middle.
    fn splitter(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let color = if look.active { style.color.accent } else { style.color.border.lerp(style.color.hot, look.hover) };
        let thickness = painter.paint_world(style.line) * 2.;
        let line = if rect.size.x < rect.size.y {
            Rect2::new(vec2(rect.pos.x + (rect.size.x - thickness) / 2., rect.pos.y), vec2(thickness, rect.size.y))
        } else {
            Rect2::new(vec2(rect.pos.x, rect.pos.y + (rect.size.y - thickness) / 2.), vec2(rect.size.x, thickness))
        };
        painter.paint_rect(line, color);
    }
    /// A square of the cross in the middle of a leaf of a [`UiDock`], while a tab is dragged over it. Dropped on it, the tab goes
    /// in `part` (a part of the square: a half for a new leaf on this side, all of it for a new tab). `hot`: under the cursor.
    fn dock_target(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2, part: Rect2, hot: bool) {
        let line = painter.paint_world(style.line);
        painter.paint_rect(rect, style.color.background);
        painter.paint_rect(part, if hot { style.color.accent } else { style.color.background.lerp(style.color.accent, 0.45) });
        painter.paint_outline(rect, line, if hot { style.color.accent } else { style.color.border });
    }
    /// Where a dragged tab of a [`UiDock`] would go: a half of a leaf (a new leaf there), all of it (a new tab), or a line between
    /// two titles.
    fn dock_preview(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        painter.paint_rect(rect, style.color.accent.faded(0.2));
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.accent.faded(0.8));
    }
    /// A text, a line being `size` high, the top left corner of its first line at `pos`.
    fn text(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, kind: UiTextKind, text: &str, pos: Vec2, size: float) {
        let color = match kind {
            UiTextKind::Caption => style.color.text_dim,
            _ => style.color.text,
        };
        painter.paint_text(text, pos, size, color.faded(look.fade(style.fade_in)));
    }
    /// A piece of a text with a format: bold, a link... (see [`UiTextAllow::Markdown`] and [`UiTextAllow::Url`]). `look` is the
    /// one of the whole text, the one of a link is in it ([`UiTextSpan::link`]).
    ///
    /// Bold is drawn twice, the second time [`UiTextSpan::BOLD`] times its size to the right: the space of the piece counts it.
    fn text_span(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, kind: UiTextKind, span: &UiTextSpan) {
        let fade = look.fade(style.fade_in);
        let format = span.format;
        let dim = kind == UiTextKind::Caption || format.is_quote() || span.heading == 6;
        let color = match span.link {
            // Toward the color of the text while hot.
            Some(link) => style.color.accent.lerp(style.color.text, if link.active { 0.8 } else { link.hover * 0.5 }),
            None if dim => style.color.text_dim,
            None => style.color.text,
        };
        if format.is_code() {
            painter.paint_rect(span.rect, style.color.surface.faded(fade));
        }
        if format.is_highlight() {
            painter.paint_rect(span.rect, style.color.accent.faded(fade * 0.35));
        }
        let color = color.faded(fade);
        let slant = if format.is_italic() { 0.2 } else { 0. };
        painter.paint_text_slanted(span.text, span.pos, span.size, color, slant);
        if format.is_bold() {
            painter.paint_text_slanted(span.text, span.pos + vec2(span.size * UiTextSpan::BOLD, 0.), span.size, color, slant);
        }
        // A line across the piece, `down` times the height of its line under its top. From the height of the line, as drawn: a
        // pixel font is drawn at a whole number of times its size, not at the size of the text.
        let height = span.rect.size.y.abs();
        let thickness = height * 0.065;
        let mut line = |down: float| {
            let y = if span.y_up { span.pos.y - height * down - thickness } else { span.pos.y + height * down };
            painter.paint_rect(Rect2::new(vec2(span.pos.x, y), vec2(span.rect.max_corner().x - span.pos.x, thickness)), color);
        };
        if format.is_link() {
            line(0.76);
        }
        if format.is_strike() {
            line(0.53);
        }
    }
    /// What goes around the texts in markdown ([`UiTextAllow::Markdown`]): the background of a code block, the bar of a quote...
    fn text_block(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, block: UiTextBlock, rect: Rect2) {
        let fade = look.fade(style.fade_in);
        match block {
            UiTextBlock::Code => painter.paint_rect(rect, style.color.surface.faded(fade)),
            UiTextBlock::Quote | UiTextBlock::Rule => painter.paint_rect(rect, style.color.border.faded(fade)),
            // A disc, then a square in a sub list.
            UiTextBlock::Bullet { level } => match level % 2 {
                0 => painter.paint_ellipse(rect.center(), rect.size / 2., style.color.text.faded(fade)),
                _ => painter.paint_rect(Rect2::new_centered(rect.center(), rect.size * 0.8), style.color.text_dim.faded(fade)),
            },
            UiTextBlock::Task { checked } => {
                painter.paint_outline(rect, rect.size.x.abs() * 0.12, style.color.text_dim.faded(fade));
                if checked {
                    painter.paint_rect(Rect2::new_centered(rect.center(), rect.size * 0.55), style.color.accent.faded(fade));
                }
            }
        }
    }

    /// Over the element focused without the mouse (see [`UiNavigation`]): drawn over the rest at the end of the frame.
    fn focus(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        let line = painter.paint_world(style.line) * 1.5;
        let ring = Rect2::new(rect.pos - Vec2::splat(line), rect.size + Vec2::splat(line * 2.));
        painter.paint_outline(ring, line, style.color.accent);
    }
    /// The background of a field: a text input, a number input. `focused`: it takes the keys.
    fn field(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, focused: bool) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, style.color.active.lerp(style.color.surface, look.hover * 0.5).faded(fade));
        let line = painter.paint_world(style.line);
        let border = if focused { style.color.accent } else { style.color.border };
        painter.paint_outline(rect, line, border.faded(fade));
    }
    /// Behind the selected part of a text.
    fn text_selection(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        painter.paint_rect(rect, style.color.accent.faded(0.45));
    }
    /// The cursor of a text: where the next char goes.
    fn text_cursor(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        painter.paint_rect(rect, style.color.text);
    }
    /// A text that tells what to write in an empty field (its placeholder), or a hint.
    fn hint_text(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, text: &str, pos: Vec2, size: float) {
        painter.paint_text(text, pos, size, style.color.text_dim.faded(look.fade(style.fade_in)));
    }
    /// The track of a slider, and the part of it that is filled (from the start to the thumb, or between the two thumbs).
    fn slider(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, track: Rect2, fill: Rect2) {
        let fade = look.fade(style.fade_in);
        painter.paint_pill(track, style.color.surface.faded(fade));
        if fill.size.x > 0. && fill.size.y > 0. {
            painter.paint_pill(fill, style.color.accent.faded(fade));
        }
    }
    /// The thumb of a slider, dragged.
    fn slider_thumb(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2) {
        let fade = look.fade(style.fade_in);
        painter.paint_ellipse(center, radius * (1. + 0.15 * look.hover), style.color.on_accent.lerp(style.color.text, 0.2).faded(fade));
        painter.paint_ellipse(center, radius * 0.45, (if look.active { style.color.accent } else { style.color.border }).faded(fade));
    }
    /// The background of a popup (a list of choices, a menu, a tooltip...), and its arrow toward what opened it: a triangle.
    fn popup(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2, arrow: Option<[Vec2; 3]>) {
        if let Some([a, b, c]) = arrow {
            painter.paint_triangle(a, b, c, style.color.border);
        }
        painter.paint_rect(rect, style.color.background);
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.border);
    }
    /// An item of a list: a choice of a popup, a row of a table, a node of a tree, a file. Highlighted when hot or `selected`.
    fn list_item(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, selected: bool) {
        let fade = look.fade(style.fade_in);
        if selected {
            painter.paint_rect(rect, style.color.accent.faded(fade * (0.55 + 0.25 * look.hover)));
        } else if look.hover > 0. || look.active {
            painter.paint_rect(rect, style.color.surface_for(look).faded(fade * look.hover.max(look.active as u8 as float)));
        }
    }
    /// Behind a tooltip.
    fn tooltip(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2, fade: float) {
        painter.paint_rect(rect, style.color.surface.faded(fade));
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.border.faded(fade));
    }
    /// Behind a short message in a corner ([`UiDrawer::ui_toast`]): `fade` from `0` (gone) to `1`.
    fn toast(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2, fade: float) {
        painter.paint_rect(rect, style.color.surface.lerp(style.color.hot, 0.5).faded(fade));
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.accent.faded(fade));
    }
    /// A toggle drawn as a button ([`UiToggleLook::Button`]): a toggle button, a part of a segmented button. `checked` from `0`
    /// to `1`.
    fn toggle_button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, style.color.surface_for(look).lerp(style.color.accent, checked.clamp(0., 1.)).faded(fade));
        let line = painter.paint_world(style.line) * 0.5;
        painter.paint_outline(rect, line, style.color.border.faded(fade));
    }
    /// A tab ([`UiToggleLook::Tab`]): `underline` is the line under it, `selected` from `0` to `1`.
    fn tab(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, underline: Rect2, selected: float) {
        let fade = look.fade(style.fade_in);
        painter.paint_rect(rect, style.color.background.lerp(style.color.surface_for(look), 0.5 + 0.5 * selected).faded(fade));
        painter.paint_rect(underline, style.color.border.lerp(style.color.accent, selected.clamp(0., 1.)).faded(fade));
    }
    /// A chip ([`UiToggleLook::Chip`]): a small pill, filled when `checked` (from `0` to `1`).
    fn chip(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        let line = painter.paint_world(style.line);
        painter.paint_pill(rect, style.color.border.lerp(style.color.accent, checked.clamp(0., 1.)).faded(fade));
        let inner = rect.crop_margin_intersect(Vec2::splat(line));
        painter.paint_pill(inner, style.color.surface_for(look).lerp(style.color.accent, checked.clamp(0., 1.) * 0.7).faded(fade));
    }
    /// An arrow: a triangle that shows if a part is open (a collapsing header, a node of a tree, a submenu...).
    fn arrow(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, points: [Vec2; 3]) {
        let color = style.color.text_dim.lerp(style.color.text, look.hover).faded(look.fade(style.fade_in));
        painter.paint_triangle(points[0], points[1], points[2], color);
    }
    /// A group: an outline around elements, cut where its title is.
    fn group_box(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2, title: Rect2) {
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.border);
        painter.paint_rect(title, style.color.background);
    }
    /// A small badge on the corner of an element: a number, a dot.
    fn badge(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        painter.paint_pill(rect, style.color.accent);
    }
    /// What is dragged, following the cursor ([`UiDrag`]). `content`: the caller draws the element over it
    /// ([`UiDrawer::ui_drag_ghost`]), only its shadow is drawn. Else it is the whole ghost, drawn at the end of the frame.
    fn drag_ghost(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2, content: bool) {
        let line = painter.paint_world(style.line) * 1.5;
        let grown = |by: float| Rect2::new(rect.pos - Vec2::splat(by), rect.size + Vec2::splat(by * 2.));
        painter.paint_rect(grown(line * 4.), Color::rgba(0., 0., 0., 0.3));
        if !content {
            painter.paint_rect(rect, style.color.accent.faded(0.3));
        }
        // Around it: the element drawn in it doesn't hide it.
        painter.paint_outline(grown(line), line, style.color.accent);
    }
    /// Where what is dragged would go ([`UiDrag::over`]): a gap in a list ([`UiDrawer::ui_drag_placeholder`]), the slot under it in
    /// an inventory.
    fn drop_target(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        let line = painter.paint_world(style.line);
        painter.paint_rect(rect, style.color.accent.faded(0.18));
        painter.paint_outline(rect, line * 1.5, style.color.accent.faded(0.9));
    }
    /// Over what is behind a modal window: `amount` from `0` to `1`.
    fn dim(&self, painter: &mut dyn UiPainter, _style: &UiStyle, rect: Rect2, amount: float) {
        // Black: the background is often the color of the panels.
        painter.paint_rect(rect, Color::rgba(0., 0., 0., amount));
    }
    /// A progress drawn on a ring (`inner` near `1`) or a disc (`inner` at `0`): the whole track, and the part from the angle
    /// `start` to `end` (see [`UiPainter::paint_arc`]).
    fn progress_ring(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2, inner: float, start: float, end: float) {
        let fade = look.fade(style.fade_in);
        let tau = std::f32::consts::TAU as float;
        painter.paint_arc(center, radius, inner, 0., tau, style.color.surface.faded(fade));
        if end != start {
            painter.paint_arc(center, radius, inner, start, end, style.color.accent.faded(fade));
        }
    }
    /// A key of a keyboard, a button of a mouse or of a gamepad, with its name drawn after ([`UiInputIcon`]). `round`: a button
    /// of a gamepad. `color`: its own color (the face buttons of a gamepad), else the one of the style.
    fn input_icon(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, round: bool, color: Option<Color>) {
        let fade = look.fade(style.fade_in);
        let line = painter.paint_world(style.line);
        let fill = color.unwrap_or(style.color.surface).lerp(style.color.hot, look.hover * 0.5);
        if round {
            painter.paint_ellipse(rect.center(), rect.size / 2., style.color.border.faded(fade));
            painter.paint_ellipse(rect.center(), rect.size / 2. - Vec2::splat(line), fill.faded(fade));
        } else {
            painter.paint_rect(rect, style.color.border.faded(fade));
            painter.paint_rect(rect.crop_margin_intersect(Vec2::splat(line)), fill.faded(fade));
        }
    }
}

/// The default look: flat rectangles, with the colors of the [`UiStyle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UiDefaultTheme;
impl UiTheme for UiDefaultTheme {}

