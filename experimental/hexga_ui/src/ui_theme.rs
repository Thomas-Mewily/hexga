//! [`UiTheme`]: how the elements are drawn, from the [`UiStyle`], from their state ([`UiLook`]) and from the data of the theme.
//! [`UiDefaultTheme`]: a theme as data (its shape, its images), and the flat look ([`UiFlatTheme`]).
use super::*;
use hexga_easing::{back_out, cubic_in_out};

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

/// How each kind of element is drawn by the drawer `D`: the code of a theme. From the [`UiStyle`] (the colors, the sizes...),
/// from the state of the element ([`UiLook`]), and from the theme itself: its data. Every method has a default: the flat look
/// ([`UiFlatTheme`]).
///
/// The elements delegate their look to it: a [`UiButton`] takes its space, reads the input, then asks the theme to draw its
/// background, and its content draws itself in it. The theme draws with the drawer itself: any [`Drawable`] (a rectangle, a
/// [`RoundedRect`], a [`DrawTextUpright`]...), a texture, a shader.
///
/// A theme is a value, not code chosen at runtime: the theme of a drawer is of its type [`UiDrawer::Theme`] ([`UiDefaultTheme`]:
/// its shapes and its images are fields), kept by its [`UiState`] next to the style, changed at any time
/// ([`UiDrawer::ui_set_theme`], [`UiDrawer::ui_scope_theme`]), saved and loaded with serde.
///
/// ```ignore
/// /// The radios drawn like checkboxes.
/// #[derive(Clone, Default)]
/// struct Square;
/// impl<D: UiDrawer> UiTheme<D> for Square {
///     fn radio(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, selected: float) {
///         self.checkbox(ui, style, look, rect, selected);
///     }
/// }
/// impl UiDrawer for MyDrawer {
///     type Theme = Square;
///     // ...
/// }
/// ```
pub trait UiTheme<D: UiDrawer> {
    /// Behind a panel.
    fn panel(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        DrawWith::new(style.color.background, rect).draw_in(ui);
    }
    /// The background of a button, behind its content.
    fn button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
        DrawWith::new(style.color.surface_for(look).faded(look.fade(style.fade_in)), rect).draw_in(ui);
    }
    /// The box of a checkbox, and its mark when it is checked. `checked` goes from `0` (unchecked) to `1` (checked), animated in
    /// [`UiToggleStyle::time`] when it changes: the mark pops in, and shrinks away.
    fn checkbox(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        DrawWith::new(style.color.surface_for(look).faded(fade), rect).draw_in(ui);
        if checked > 0. {
            let mark = Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * back_out(checked.clamp(0., 1.)));
            DrawWith::new(style.color.accent.faded(fade), mark).draw_in(ui);
        }
    }
    /// The circle of a radio, and its mark when it is the selected one. `selected` goes from `0` to `1`, animated like
    /// [`Self::checkbox`].
    fn radio(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, selected: float) {
        let fade = look.fade(style.fade_in);
        let (center, radius) = (rect.center(), rect.size / 2.);
        DrawWith::new(style.color.surface_for(look).faded(fade), DrawEllipse::new(center, radius)).draw_in(ui);
        if selected > 0. {
            DrawWith::new(style.color.accent.faded(fade), DrawEllipse::new(center, radius * style.toggle.mark * back_out(selected.clamp(0., 1.)))).draw_in(ui);
        }
    }
    /// The track of a switch and its knob. `value` goes from `0` (off: the knob on the left) to `1` (on: on the right), animated
    /// in [`UiSwitchStyle::time`] when it changes.
    fn switch(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let fade = look.fade(style.fade_in);
        // Slow at both ends.
        let t = cubic_in_out(value.clamp(0., 1.));
        DrawWith::new(style.color.surface_for(look).lerp(style.color.accent, t).faded(fade), RoundedRect::pill(rect)).draw_in(ui);
        let radius = rect.size.y.abs() / 2.;
        let knob = radius * (0.72 + 0.08 * look.hover);
        let center = vec2(rect.pos.x + radius + (rect.size.x - radius * 2.) * t, rect.center().y);
        DrawWith::new(style.color.text_dim.lerp(style.color.on_accent, t).faded(fade), DrawEllipse::new(center, Vec2::splat(knob))).draw_in(ui);
    }
    /// A bar filled from the left up to `value`, between `0` and `1`.
    fn progress_bar(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let fade = look.fade(style.fade_in);
        DrawWith::new(style.color.surface.faded(fade), rect).draw_in(ui);
        DrawWith::new(style.color.accent.faded(fade), Rect2::new(rect.pos, vec2(rect.size.x * value.clamp(0., 1.), rect.size.y))).draw_in(ui);
    }
    /// A line across a container.
    fn separator(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        DrawWith::new(style.color.border, rect).draw_in(ui);
    }
    /// A scroll bar: its track, and its thumb (the visible part).
    fn scrollbar(&self, ui: &mut D, style: &UiStyle, look: &UiLook, track: Rect2, thumb: Rect2) {
        DrawWith::new(style.color.active, track).draw_in(ui);
        let color = if look.active { style.color.accent } else { style.color.surface.lerp(style.color.hot, look.hover) };
        DrawWith::new(color, thumb).draw_in(ui);
    }
    /// A window: its background, its title bar (its title is a text drawn after), and its outline.
    fn window(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, title_bar: Rect2) {
        let fade = look.fade(style.fade_in);
        DrawWith::new(style.color.background.faded(fade), rect).draw_in(ui);
        DrawWith::new((if look.active { style.color.active } else { style.color.surface }).faded(fade), title_bar).draw_in(ui);
        let line = ui.ui_world(&style.line);
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border.faded(fade)).draw_in(ui);
    }
    /// The button that closes a window, at the end of its title bar: a cross, on [`UiPalette::danger`] when it is hot.
    fn close_button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let fade = look.fade(style.fade_in);
        let hover = if look.active { 1. } else { look.hover };
        if hover > 0. {
            let color = if look.active { style.color.danger.lerp(style.color.active, 0.4) } else { style.color.danger };
            DrawWith::new(color.faded(fade * hover), rect).draw_in(ui);
        }
        let (center, arm) = (rect.center(), rect.size.x.min(rect.size.y) * 0.18);
        let thickness = ui.ui_world(&style.line) * 1.4;
        let color = style.color.text.lerp(style.color.on_accent, hover).faded(fade);
        for side in [vec2(arm, arm), vec2(arm, -arm)] {
            ui.stroke_path(&[center - side, center + side], false, thickness, 0., color);
        }
    }
    /// A button at the end of the title bar of a window, before the one that closes it: a line at the bottom to minimize it, a square
    /// to maximize it, two squares to restore it, an arrow out of a square to show it in its own window, and into it to put it
    /// back. `y_up`: `y` goes up in `rect`.
    fn window_button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, button: UiWindowButton, rect: Rect2, y_up: bool) {
        let fade = look.fade(style.fade_in);
        let hover = if look.active { 1. } else { look.hover };
        if hover > 0. {
            let color = if look.active { style.color.active } else { style.color.hot };
            DrawWith::new(color.faded(fade * hover), rect).draw_in(ui);
        }
        let (center, arm) = (rect.center(), rect.size.x.min(rect.size.y) * 0.17);
        let thickness = ui.ui_world(&style.line) * 1.4;
        let color = style.color.text.faded(fade);
        // `y` going down, in parts of its size.
        let at = |x: float, y: float| center + vec2(x, if y_up { -y } else { y }) * arm;
        match button {
            UiWindowButton::Minimize => ui.stroke_path(&[at(-1., 0.8), at(1., 0.8)], false, thickness, 0., color),
            UiWindowButton::Maximize => ui.stroke_path(&[at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)], true, thickness, 0., color),
            UiWindowButton::Restore => {
                ui.stroke_path(&[at(-1.1, -0.5), at(0.5, -0.5), at(0.5, 1.1), at(-1.1, 1.1)], true, thickness, 0., color);
                // The one behind: what the first one doesn't hide.
                ui.stroke_path(&[at(-0.5, -1.1), at(1.1, -1.1), at(1.1, 0.5)], false, thickness, 0., color);
            }
            UiWindowButton::Native | UiWindowButton::Ui => {
                // The square, open where the arrow goes.
                ui.stroke_path(&[at(-0.2, -0.8), at(-1.1, -0.8), at(-1.1, 1.1), at(0.8, 1.1), at(0.8, 0.2)], false, thickness, 0., color);
                let (from, tip, back) = if button == UiWindowButton::Native { ((-0.2, 0.2), (1.2, -1.2), -0.8) } else { ((1.2, -1.2), (-0.3, 0.3), 0.8) };
                ui.stroke_path(&[at(from.0, from.1), at(tip.0, tip.1)], false, thickness, 0., color);
                ui.stroke_path(&[at(tip.0 + back, tip.1), at(tip.0, tip.1), at(tip.0, tip.1 - back)], false, thickness, 0., color);
            }
        }
    }
    /// The handle that resizes an area, in its corner.
    fn resize_handle(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let color = if look.active { style.color.accent } else { style.color.border.lerp(style.color.hot, look.hover) };
        // A staircase, toward the corner.
        let step = rect.size / 3.;
        for i in 0..3 {
            let i = i as float;
            DrawWith::new(color, Rect2::new(vec2(rect.pos.x + step.x * i, rect.pos.y), vec2(rect.size.x - step.x * i, step.y * (3. - i) / 3.))).draw_in(ui);
        }
    }
    /// The bar of a splitter, between its two parts: a line along it, in its middle.
    fn splitter(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let color = if look.active { style.color.accent } else { style.color.border.lerp(style.color.hot, look.hover) };
        let thickness = ui.ui_world(&style.line) * 2.;
        let line = if rect.size.x < rect.size.y {
            Rect2::new(vec2(rect.pos.x + (rect.size.x - thickness) / 2., rect.pos.y), vec2(thickness, rect.size.y))
        } else {
            Rect2::new(vec2(rect.pos.x, rect.pos.y + (rect.size.y - thickness) / 2.), vec2(rect.size.x, thickness))
        };
        DrawWith::new(color, line).draw_in(ui);
    }
    /// A square of the cross in the middle of a leaf of a [`UiDock`], while a tab is dragged over it. Dropped on it, the tab goes
    /// in `part` (a part of the square: a half for a new leaf on this side, all of it for a new tab). `hot`: under the cursor.
    fn dock_target(&self, ui: &mut D, style: &UiStyle, rect: Rect2, part: Rect2, hot: bool) {
        let line = ui.ui_world(&style.line);
        DrawWith::new(style.color.background, rect).draw_in(ui);
        DrawWith::new(if hot { style.color.accent } else { style.color.background.lerp(style.color.accent, 0.45) }, part).draw_in(ui);
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(if hot { style.color.accent } else { style.color.border }).draw_in(ui);
    }
    /// Where a dragged tab of a [`UiDock`] would go: a half of a leaf (a new leaf there), all of it (a new tab), or a line between
    /// two titles.
    fn dock_preview(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        DrawWith::new(style.color.accent.faded(0.2), rect).draw_in(ui);
        let line = ui.ui_world(&style.line);
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.accent.faded(0.8)).draw_in(ui);
    }
    /// A text, a line being `size` high, the top left corner of its first line at `pos`.
    fn text(&self, ui: &mut D, style: &UiStyle, look: &UiLook, kind: UiTextKind, text: &str, pos: Vec2, size: float) {
        let color = match kind {
            UiTextKind::Caption => style.color.text_dim,
            _ => style.color.text,
        };
        DrawWith::new(color.faded(look.fade(style.fade_in)), DrawTextUpright::new(text, pos, size)).draw_in(ui);
    }
    /// A piece of a text with a format: bold, a link... (see [`UiTextAllow::Markdown`] and [`UiTextAllow::Url`]). `look` is the
    /// one of the whole text, the one of a link is in it ([`UiTextSpan::link`]).
    ///
    /// Bold is drawn twice, the second time [`UiTextSpan::BOLD`] times its size to the right: the space of the piece counts it.
    fn text_span(&self, ui: &mut D, style: &UiStyle, look: &UiLook, kind: UiTextKind, span: &UiTextSpan) {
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
            DrawWith::new(style.color.surface.faded(fade), span.rect).draw_in(ui);
        }
        if format.is_highlight() {
            DrawWith::new(style.color.accent.faded(fade * 0.35), span.rect).draw_in(ui);
        }
        let color = color.faded(fade);
        let slant = if format.is_italic() { 0.2 } else { 0. };
        DrawWith::new(color, DrawTextUpright::new(span.text, span.pos, span.size).with_slant(slant)).draw_in(ui);
        if format.is_bold() {
            DrawWith::new(color, DrawTextUpright::new(span.text, span.pos + vec2(span.size * UiTextSpan::BOLD, 0.), span.size).with_slant(slant)).draw_in(ui);
        }
        // A line across the piece, `down` times the height of its line under its top. From the height of the line, as drawn: a
        // pixel font is drawn at a whole number of times its size, not at the size of the text.
        let height = span.rect.size.y.abs();
        let thickness = height * 0.065;
        let mut line = |down: float| {
            let y = if span.y_up { span.pos.y - height * down - thickness } else { span.pos.y + height * down };
            DrawWith::new(color, Rect2::new(vec2(span.pos.x, y), vec2(span.rect.max_corner().x - span.pos.x, thickness))).draw_in(ui);
        };
        if format.is_link() {
            line(0.76);
        }
        if format.is_strike() {
            line(0.53);
        }
    }
    /// What goes around the texts in markdown ([`UiTextAllow::Markdown`]): the background of a code block, the bar of a quote...
    fn text_block(&self, ui: &mut D, style: &UiStyle, look: &UiLook, block: UiTextBlock, rect: Rect2) {
        let fade = look.fade(style.fade_in);
        match block {
            UiTextBlock::Code => DrawWith::new(style.color.surface.faded(fade), rect).draw_in(ui),
            UiTextBlock::Quote | UiTextBlock::Rule => DrawWith::new(style.color.border.faded(fade), rect).draw_in(ui),
            // A disc, then a square in a sub list.
            UiTextBlock::Bullet { level } => match level % 2 {
                0 => DrawWith::new(style.color.text.faded(fade), DrawEllipse::new(rect.center(), rect.size / 2.)).draw_in(ui),
                _ => DrawWith::new(style.color.text_dim.faded(fade), Rect2::new_centered(rect.center(), rect.size * 0.8)).draw_in(ui),
            },
            UiTextBlock::Task { checked } => {
                DrawOutline::new(rect).with_thickness(rect.size.x.abs() * 0.12).with_align(-1.).with_color(style.color.text_dim.faded(fade)).draw_in(ui);
                if checked {
                    DrawWith::new(style.color.accent.faded(fade), Rect2::new_centered(rect.center(), rect.size * 0.55)).draw_in(ui);
                }
            }
        }
    }

    /// Over the element focused without the mouse (see [`UiNavigation`]): drawn over the rest at the end of the frame.
    fn focus(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        let line = ui.ui_world(&style.line) * 1.5;
        let ring = Rect2::new(rect.pos - Vec2::splat(line), rect.size + Vec2::splat(line * 2.));
        DrawOutline::new(ring).with_thickness(line).with_align(-1.).with_color(style.color.accent).draw_in(ui);
    }
    /// The background of a field: a text input, a number input. `focused`: it takes the keys.
    fn field(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, focused: bool) {
        let fade = look.fade(style.fade_in);
        DrawWith::new(style.color.active.lerp(style.color.surface, look.hover * 0.5).faded(fade), rect).draw_in(ui);
        let line = ui.ui_world(&style.line);
        let border = if focused { style.color.accent } else { style.color.border };
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(border.faded(fade)).draw_in(ui);
    }
    /// Behind the selected part of a text.
    fn text_selection(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        DrawWith::new(style.color.accent.faded(0.45), rect).draw_in(ui);
    }
    /// The cursor of a text: where the next char goes.
    fn text_cursor(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        DrawWith::new(style.color.text, rect).draw_in(ui);
    }
    /// A text that tells what to write in an empty field (its placeholder), or a hint.
    fn hint_text(&self, ui: &mut D, style: &UiStyle, look: &UiLook, text: &str, pos: Vec2, size: float) {
        DrawWith::new(style.color.text_dim.faded(look.fade(style.fade_in)), DrawTextUpright::new(text, pos, size)).draw_in(ui);
    }
    /// The track of a slider, and the part of it that is filled (from the start to the thumb, or between the two thumbs).
    fn slider(&self, ui: &mut D, style: &UiStyle, look: &UiLook, track: Rect2, fill: Rect2) {
        let fade = look.fade(style.fade_in);
        DrawWith::new(style.color.surface.faded(fade), RoundedRect::pill(track)).draw_in(ui);
        if fill.size.x > 0. && fill.size.y > 0. {
            DrawWith::new(style.color.accent.faded(fade), RoundedRect::pill(fill)).draw_in(ui);
        }
    }
    /// The thumb of a slider, dragged.
    fn slider_thumb(&self, ui: &mut D, style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2) {
        let fade = look.fade(style.fade_in);
        DrawWith::new(style.color.on_accent.lerp(style.color.text, 0.2).faded(fade), DrawEllipse::new(center, radius * (1. + 0.15 * look.hover))).draw_in(ui);
        DrawWith::new((if look.active { style.color.accent } else { style.color.border }).faded(fade), DrawEllipse::new(center, radius * 0.45)).draw_in(ui);
    }
    /// The background of a popup (a list of choices, a menu, a tooltip...), and its arrow toward what opened it: a triangle.
    fn popup(&self, ui: &mut D, style: &UiStyle, rect: Rect2, arrow: Option<[Vec2; 3]>) {
        if let Some([a, b, c]) = arrow {
            ui.fill_polygon(&[a, b, c], style.color.border);
        }
        DrawWith::new(style.color.background, rect).draw_in(ui);
        let line = ui.ui_world(&style.line);
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border).draw_in(ui);
    }
    /// An item of a list: a choice of a popup, a row of a table, a node of a tree, a file. Highlighted when hot or `selected`.
    fn list_item(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, selected: bool) {
        let fade = look.fade(style.fade_in);
        if selected {
            DrawWith::new(style.color.accent.faded(fade * (0.55 + 0.25 * look.hover)), rect).draw_in(ui);
        } else if look.hover > 0. || look.active {
            DrawWith::new(style.color.surface_for(look).faded(fade * look.hover.max(look.active as u8 as float)), rect).draw_in(ui);
        }
    }
    /// Behind a tooltip.
    fn tooltip(&self, ui: &mut D, style: &UiStyle, rect: Rect2, fade: float) {
        DrawWith::new(style.color.surface.faded(fade), rect).draw_in(ui);
        let line = ui.ui_world(&style.line);
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border.faded(fade)).draw_in(ui);
    }
    /// Behind a short message in a corner ([`UiDrawer::ui_toast`]): `fade` from `0` (gone) to `1`.
    fn toast(&self, ui: &mut D, style: &UiStyle, rect: Rect2, fade: float) {
        DrawWith::new(style.color.surface.lerp(style.color.hot, 0.5).faded(fade), rect).draw_in(ui);
        let line = ui.ui_world(&style.line);
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.accent.faded(fade)).draw_in(ui);
    }
    /// The time a message in a corner still stays, over the bottom of [`Self::toast`]: `bar` is as wide as the message at first, and
    /// shrinks until it is gone.
    fn toast_time(&self, ui: &mut D, style: &UiStyle, bar: Rect2, fade: float) {
        DrawWith::new(style.color.accent.faded(fade), bar).draw_in(ui);
    }
    /// A toggle drawn as a button ([`UiToggleLook::Button`]): a toggle button, a part of a segmented button. `checked` from `0`
    /// to `1`.
    fn toggle_button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        DrawWith::new(style.color.surface_for(look).lerp(style.color.accent, checked.clamp(0., 1.)).faded(fade), rect).draw_in(ui);
        let line = ui.ui_world(&style.line) * 0.5;
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border.faded(fade)).draw_in(ui);
    }
    /// A tab ([`UiToggleLook::Tab`]): `underline` is the line under it, `selected` from `0` to `1`.
    fn tab(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, underline: Rect2, selected: float) {
        let fade = look.fade(style.fade_in);
        DrawWith::new(style.color.background.lerp(style.color.surface_for(look), 0.5 + 0.5 * selected).faded(fade), rect).draw_in(ui);
        DrawWith::new(style.color.border.lerp(style.color.accent, selected.clamp(0., 1.)).faded(fade), underline).draw_in(ui);
    }
    /// A chip ([`UiToggleLook::Chip`]): a small pill, filled when `checked` (from `0` to `1`).
    fn chip(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        let line = ui.ui_world(&style.line);
        DrawWith::new(style.color.border.lerp(style.color.accent, checked.clamp(0., 1.)).faded(fade), RoundedRect::pill(rect)).draw_in(ui);
        let inner = rect.crop_margin_intersect(Vec2::splat(line));
        DrawWith::new(style.color.surface_for(look).lerp(style.color.accent, checked.clamp(0., 1.) * 0.7).faded(fade), RoundedRect::pill(inner)).draw_in(ui);
    }
    /// An arrow: a triangle that shows if a part is open (a collapsing header, a node of a tree, a submenu...).
    fn arrow(&self, ui: &mut D, style: &UiStyle, look: &UiLook, points: [Vec2; 3]) {
        let color = style.color.text_dim.lerp(style.color.text, look.hover).faded(look.fade(style.fade_in));
        ui.fill_polygon(&[points[0], points[1], points[2]], color);
    }
    /// A group: an outline around elements, cut where its title is.
    fn group_box(&self, ui: &mut D, style: &UiStyle, rect: Rect2, title: Rect2) {
        let line = ui.ui_world(&style.line);
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border).draw_in(ui);
        DrawWith::new(style.color.background, title).draw_in(ui);
    }
    /// A small badge on the corner of an element: a number, a dot.
    fn badge(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        DrawWith::new(style.color.accent, RoundedRect::pill(rect)).draw_in(ui);
    }
    /// What is dragged, following the cursor ([`UiDrag`]). `content`: the caller draws the element over it
    /// ([`UiDrawer::ui_drag_ghost`]), only its shadow is drawn. Else it is the whole ghost, drawn at the end of the frame.
    fn drag_ghost(&self, ui: &mut D, style: &UiStyle, rect: Rect2, content: bool) {
        let line = ui.ui_world(&style.line) * 1.5;
        let grown = |by: float| Rect2::new(rect.pos - Vec2::splat(by), rect.size + Vec2::splat(by * 2.));
        DrawWith::new(Color::rgba(0., 0., 0., 0.3), grown(line * 4.)).draw_in(ui);
        if !content {
            DrawWith::new(style.color.accent.faded(0.3), rect).draw_in(ui);
        }
        // Around it: the element drawn in it doesn't hide it.
        DrawOutline::new(grown(line)).with_thickness(line).with_align(-1.).with_color(style.color.accent).draw_in(ui);
    }
    /// Where what is dragged would go ([`UiDrag::over`]): a gap in a list ([`UiDrawer::ui_drag_placeholder`]), the slot under it in
    /// an inventory.
    fn drop_target(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        let line = ui.ui_world(&style.line);
        DrawWith::new(style.color.accent.faded(0.18), rect).draw_in(ui);
        DrawOutline::new(rect).with_thickness(line * 1.5).with_align(-1.).with_color(style.color.accent.faded(0.9)).draw_in(ui);
    }
    /// Behind a text found by the search in the ui ([`UiFind`]). `current`: the one scrolled to.
    fn find_match(&self, ui: &mut D, style: &UiStyle, rect: Rect2, current: bool) {
        let color = if current { rgb(1., 0.5, 0.05) } else { rgb(1., 0.85, 0.1) };
        DrawWith::new(color.faded(if current { 0.45 } else { 0.25 }), rect).draw_in(ui);
        if current {
            let line = ui.ui_world(&style.line);
            DrawOutline::new(rect).with_thickness(line).with_color(color).draw_in(ui);
        }
    }
    /// Over what is behind a modal window: `amount` from `0` to `1`.
    fn dim(&self, ui: &mut D, _style: &UiStyle, rect: Rect2, amount: float) {
        // Black: the background is often the color of the panels.
        DrawWith::new(Color::rgba(0., 0., 0., amount), rect).draw_in(ui);
    }
    /// A progress drawn on a ring (`inner` near `1`) or a disc (`inner` at `0`): the whole track, and the part from the angle
    /// `start` to `end` (see [`DrawArc`]).
    fn progress_ring(&self, ui: &mut D, style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2, inner: float, start: float, end: float) {
        let fade = look.fade(style.fade_in);
        let tau = std::f32::consts::TAU as float;
        DrawWith::new(style.color.surface.faded(fade), DrawArc::new(center, radius, 0., tau).with_inner(inner)).draw_in(ui);
        if end != start {
            DrawWith::new(style.color.accent.faded(fade), DrawArc::new(center, radius, start, end).with_inner(inner)).draw_in(ui);
        }
    }
    /// A key of a keyboard, a button of a mouse or of a gamepad, with its name drawn after ([`UiInputIcon`]). `round`: a button
    /// of a gamepad. `color`: its own color (the face buttons of a gamepad), else the one of the style.
    fn input_icon(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, round: bool, color: Option<Color>) {
        let fade = look.fade(style.fade_in);
        let line = ui.ui_world(&style.line);
        let fill = color.unwrap_or(style.color.surface).lerp(style.color.hot, look.hover * 0.5);
        if round {
            DrawWith::new(style.color.border.faded(fade), DrawEllipse::new(rect.center(), rect.size / 2.)).draw_in(ui);
            DrawWith::new(fill.faded(fade), DrawEllipse::new(rect.center(), rect.size / 2. - Vec2::splat(line))).draw_in(ui);
        } else {
            DrawWith::new(style.color.border.faded(fade), rect).draw_in(ui);
            DrawWith::new(fill.faded(fade), rect.crop_margin_intersect(Vec2::splat(line))).draw_in(ui);
        }
    }
}



/// The flat look: rectangles in the colors of the [`UiStyle`]. The defaults of [`UiTheme`], for any drawer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiFlatTheme;
impl<D: UiDrawer> UiTheme<D> for UiFlatTheme {}

/// The shape of the elements of a [`UiDefaultTheme`]: their backgrounds (the buttons, the fields, the panels...), their marks,
/// their bars.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiThemeShape {
    /// Filled rectangles, in the colors of the style ([`UiFlatTheme`]).
    #[default]
    Flat,
    /// Filled, with round corners: their radius is `corner` times the shortest side of each element (`0.5`: pills). The panels
    /// are less round, and the toggles keep their shape.
    Round { corner: float },
    /// Only outlines, like on a terminal: the hot element is filled with a dim color, the bars are made of blocks, the radios
    /// are diamonds.
    Outline,
}

impl Random for UiThemeShape {
    /// Often round.
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        match rng.random_inside(&(0..5)) {
            0 => Self::Flat,
            1 => Self::Outline,
            _ => Self::Round { corner: rng.random_inside(&(0.08..=0.5)) },
        }
    }
}

/// The default theme, as data: the shape of the elements ([`UiThemeShape`]), and images to draw some of them ([`UiSlices`]: a
/// frame of pixel art, a texture of wood...). Everything else is drawn flat ([`UiFlatTheme`]), the texts too.
///
/// `I` is the type of the images: anything drawn in a rectangle by the drawer ([`DrawableInRect`]), `()` for none. Saved and
/// loaded with the style when `I` can be.
///
/// ```ignore
/// Draw.ui_set_theme(UiDefaultTheme::new().with_shape(UiThemeShape::Round { corner: 0.3 }));
/// // A frame of stone for the panels, the buttons of wood.
/// let slices = UiSlices::new().with_panel(UiSlice::new(NineSlice::uniform(stone, 5. / 16.), m(0.03))).with_button(UiSlice::new(NineSlice::uniform(wood, 0.3), m(0.02)));
/// Draw.ui_set_theme(UiDefaultTheme::new().with_slices(slices));
/// ```
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiDefaultTheme<I = ()> {
    pub shape: UiThemeShape,
    /// The elements drawn with an image, over [`Self::shape`].
    pub slices: UiSlices<I>,
}
impl<I> Default for UiDefaultTheme<I> {
    fn default() -> Self {
        Self::new()
    }
}
/// A random shape, without any image.
impl<I> Random for UiDefaultTheme<I> {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        Self::new().with_shape(UiThemeShape::random(rng))
    }
}
impl<I> UiDefaultTheme<I> {
    /// Flat, without any image.
    pub const fn new() -> Self {
        Self { shape: UiThemeShape::Flat, slices: UiSlices::new() }
    }
    pub fn with_shape(self, shape: UiThemeShape) -> Self {
        Self { shape, ..self }
    }
    pub fn with_slices<I2>(self, slices: UiSlices<I2>) -> UiDefaultTheme<I2> {
        UiDefaultTheme { shape: self.shape, slices }
    }

    /// The radius of the corners of `rect` when the shape is round. `panel`: less round.
    fn radius(&self, rect: Rect2, panel: bool) -> Option<float> {
        match self.shape {
            UiThemeShape::Round { corner } => Some(rect.size.x.abs().min(rect.size.y.abs()) * if panel { corner * 0.12 } else { corner }),
            _ => None,
        }
    }
    /// Fills `rect` with `color`: round when the shape is round.
    fn fill<D: UiDrawer>(&self, ui: &mut D, rect: Rect2, color: Color, panel: bool) {
        match self.radius(rect, panel) {
            Some(radius) => DrawWith::new(color, RoundedRect::new(rect, radius)).draw_in(ui),
            None => DrawWith::new(color, rect).draw_in(ui),
        }
    }
    /// The outline of `rect`, inside it: round when the shape is round.
    fn outline<D: UiDrawer>(&self, ui: &mut D, rect: Rect2, thickness: float, color: Color) {
        match self.radius(rect, false) {
            Some(radius) => DrawOutline::new(RoundedRect::new(rect, radius)).with_thickness(thickness).with_align(-1.).with_color(color).draw_in(ui),
            None => DrawOutline::new(rect).with_thickness(thickness).with_align(-1.).with_color(color).draw_in(ui),
        }
    }
    /// The 4 corners of the diamond in `rect`: a radio of [`UiThemeShape::Outline`].
    fn diamond(rect: Rect2) -> [Vec2; 4] {
        let (center, half) = (rect.center(), rect.size / 2.);
        [vec2(center.x + half.x, center.y), vec2(center.x, center.y + half.y), vec2(center.x - half.x, center.y), vec2(center.x, center.y - half.y)]
    }
}

impl<D: UiDrawer, I: DrawableInRect<D>> UiTheme<D> for UiDefaultTheme<I> {
    fn panel(&self, ui: &mut D, style: &UiStyle, rect: Rect2) {
        if let Some(slice) = &self.slices.panel {
            return slice.draw_in_rect(ui, rect, slice.color);
        }
        match self.shape {
            UiThemeShape::Flat => UiFlatTheme.panel(ui, style, rect),
            UiThemeShape::Round { .. } => self.fill(ui, rect, style.color.background, true),
            UiThemeShape::Outline => {
                DrawWith::new(style.color.background, rect).draw_in(ui);
                let line = ui.ui_world(&style.line);
                DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border).draw_in(ui);
            }
        }
    }
    fn button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let fade = look.fade(style.fade_in);
        if let Some(slice) = &self.slices.button {
            return slice.draw_in_rect(ui, rect, slice.tint(look, 0.).faded(fade));
        }
        match self.shape {
            UiThemeShape::Flat => UiFlatTheme.button(ui, style, look, rect),
            UiThemeShape::Round { .. } => self.fill(ui, rect, style.color.surface_for(look).faded(fade), false),
            UiThemeShape::Outline => {
                if look.active || look.hover > 0. {
                    DrawWith::new(style.color.surface_for(look).faded(fade), rect).draw_in(ui);
                }
                let line = ui.ui_world(&style.line);
                DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border.lerp(style.color.accent, look.hover).faded(fade)).draw_in(ui);
            }
        }
    }
    fn toggle_button(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let (fade, checked) = (look.fade(style.fade_in), checked.clamp(0., 1.));
        if let Some(slice) = &self.slices.button {
            return slice.draw_in_rect(ui, rect, slice.tint(look, checked).faded(fade));
        }
        match self.shape {
            UiThemeShape::Flat => UiFlatTheme.toggle_button(ui, style, look, rect, checked),
            UiThemeShape::Round { .. } => self.fill(ui, rect, style.color.surface_for(look).lerp(style.color.accent, checked).faded(fade), false),
            UiThemeShape::Outline => {
                self.button(ui, style, look, rect);
                if checked > 0. {
                    let line = ui.ui_world(&style.line) * 2.;
                    DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.accent.faded(checked * fade)).draw_in(ui);
                }
            }
        }
    }
    fn checkbox(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        match self.shape {
            UiThemeShape::Flat => UiFlatTheme.checkbox(ui, style, look, rect, checked),
            UiThemeShape::Round { .. } => {
                self.fill(ui, rect, style.color.surface_for(look).faded(fade), false);
                if checked > 0. {
                    let mark = Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * back_out(checked.clamp(0., 1.)));
                    self.fill(ui, mark, style.color.accent.faded(fade), false);
                }
            }
            UiThemeShape::Outline => {
                let line = ui.ui_world(&style.line);
                DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border.lerp(style.color.accent, look.hover).faded(fade)).draw_in(ui);
                if checked > 0. {
                    let mark = Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * checked.clamp(0., 1.));
                    DrawWith::new(style.color.accent.faded(fade), mark).draw_in(ui);
                }
            }
        }
    }
    fn radio(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, selected: float) {
        if self.shape != UiThemeShape::Outline {
            return UiFlatTheme.radio(ui, style, look, rect, selected);
        }
        let (fade, line) = (look.fade(style.fade_in), ui.ui_world(&style.line));
        ui.stroke_path(&Self::diamond(rect), true, line, 0., style.color.border.lerp(style.color.accent, look.hover).faded(fade));
        if selected > 0. {
            let mark = Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * selected.clamp(0., 1.));
            ui.fill_polygon(&Self::diamond(mark), style.color.accent.faded(fade));
        }
    }
    fn switch(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        if self.shape != UiThemeShape::Outline {
            return UiFlatTheme.switch(ui, style, look, rect, value);
        }
        let (fade, line, value) = (look.fade(style.fade_in), ui.ui_world(&style.line), value.clamp(0., 1.));
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(style.color.border.lerp(style.color.accent, look.hover.max(value)).faded(fade)).draw_in(ui);
        // A square knob, from the left to the right.
        let side = rect.size.y.abs() - line * 4.;
        let x = rect.pos.x + line * 2. + (rect.size.x - side - line * 4.) * value;
        DrawWith::new(style.color.text_dim.lerp(style.color.accent, value).faded(fade), Rect2::new(vec2(x, rect.center().y - side / 2.), Vec2::splat(side))).draw_in(ui);
    }
    fn progress_bar(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let (fade, value) = (look.fade(style.fade_in), value.clamp(0., 1.));
        match self.shape {
            UiThemeShape::Flat => UiFlatTheme.progress_bar(ui, style, look, rect, value),
            UiThemeShape::Round { .. } => {
                self.fill(ui, rect, style.color.surface.faded(fade), false);
                let filled = Rect2::new(rect.pos, vec2(rect.size.x * value, rect.size.y));
                if filled.size.x > 0. {
                    self.fill(ui, filled, style.color.accent.faded(fade), false);
                }
            }
            UiThemeShape::Outline => {
                // Blocks a bit wider than high, the filled ones up to `value`.
                let height = rect.size.y.abs();
                let count = (rect.size.x / (height * 1.5)).floor().max(1.) as usize;
                let (step, gap) = (rect.size.x / count as float, height * 0.3);
                let filled = (value * count as float).round() as usize;
                for i in 0..count {
                    let block = Rect2::new(vec2(rect.pos.x + step * i as float, rect.pos.y), vec2(step - gap, rect.size.y));
                    DrawWith::new(if i < filled { style.color.accent } else { style.color.surface }.faded(fade), block).draw_in(ui);
                }
            }
        }
    }
    fn field(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, focused: bool) {
        let fade = look.fade(style.fade_in);
        if let Some(slice) = &self.slices.field {
            return slice.draw_in_rect(ui, rect, slice.tint(look, if focused { 1. } else { 0. }).faded(fade));
        }
        let line = ui.ui_world(&style.line);
        match self.shape {
            UiThemeShape::Flat => UiFlatTheme.field(ui, style, look, rect, focused),
            UiThemeShape::Round { .. } => {
                self.fill(ui, rect, style.color.active.lerp(style.color.surface, look.hover * 0.5).faded(fade), false);
                let border = if focused { style.color.accent } else { style.color.border };
                self.outline(ui, rect, line, border.faded(fade));
            }
            UiThemeShape::Outline => {
                let border = if focused { style.color.accent } else { style.color.border.lerp(style.color.text_dim, look.hover) };
                DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(border.faded(fade)).draw_in(ui);
            }
        }
    }
    fn list_item(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, selected: bool) {
        if !matches!(self.shape, UiThemeShape::Round { .. }) {
            return UiFlatTheme.list_item(ui, style, look, rect, selected);
        }
        let fade = look.fade(style.fade_in);
        if selected {
            self.fill(ui, rect, style.color.accent.faded(fade * (0.55 + 0.25 * look.hover)), false);
        } else if look.hover > 0. || look.active {
            self.fill(ui, rect, style.color.surface_for(look).faded(fade * look.hover.max(look.active as u8 as float)), false);
        }
    }
    fn slider(&self, ui: &mut D, style: &UiStyle, look: &UiLook, track: Rect2, fill: Rect2) {
        if self.shape != UiThemeShape::Outline {
            return UiFlatTheme.slider(ui, style, look, track, fill);
        }
        // A thin line.
        let (fade, line) = (look.fade(style.fade_in), ui.ui_world(&style.line));
        DrawWith::new(style.color.border.faded(fade), Rect2::new(vec2(track.pos.x, track.center().y - line / 2.), vec2(track.size.x, line))).draw_in(ui);
        if fill.size.x > 0. {
            DrawWith::new(style.color.accent.faded(fade), Rect2::new(vec2(fill.pos.x, fill.center().y - line), vec2(fill.size.x, line * 2.))).draw_in(ui);
        }
    }
    fn slider_thumb(&self, ui: &mut D, style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2) {
        if self.shape != UiThemeShape::Outline {
            return UiFlatTheme.slider_thumb(ui, style, look, center, radius);
        }
        let (fade, line) = (look.fade(style.fade_in), ui.ui_world(&style.line));
        let rect = Rect2::new_centered(center, radius * 1.6);
        DrawWith::new(style.color.background.faded(fade), rect).draw_in(ui);
        let color = if look.active { style.color.accent } else { style.color.text_dim.lerp(style.color.text, look.hover) };
        DrawOutline::new(rect).with_thickness(line).with_align(-1.).with_color(color.faded(fade)).draw_in(ui);
    }
    fn window(&self, ui: &mut D, style: &UiStyle, look: &UiLook, rect: Rect2, title_bar: Rect2) {
        let fade = look.fade(style.fade_in);
        let Some(slice) = &self.slices.window else {
            return UiFlatTheme.window(ui, style, look, rect, title_bar);
        };
        slice.draw_in_rect(ui, rect, slice.color.faded(fade));
        if let Some(slice) = &self.slices.title_bar {
            slice.draw_in_rect(ui, title_bar, slice.tint(look, 0.).faded(fade));
        }
    }
    fn popup(&self, ui: &mut D, style: &UiStyle, rect: Rect2, arrow: Option<[Vec2; 3]>) {
        match &self.slices.popup {
            Some(slice) => slice.draw_in_rect(ui, rect, slice.color),
            None => UiFlatTheme.popup(ui, style, rect, arrow),
        }
    }
    fn tooltip(&self, ui: &mut D, style: &UiStyle, rect: Rect2, fade: float) {
        match &self.slices.tooltip {
            Some(slice) => slice.draw_in_rect(ui, rect, slice.color.faded(fade)),
            None => UiFlatTheme.tooltip(ui, style, rect, fade),
        }
    }
}
