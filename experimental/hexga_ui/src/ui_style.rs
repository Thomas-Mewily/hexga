//! [`UiStyle`]: the front end of the ui, as data. How it looks: the colors, the sizes, the margins, the speed of the animations...
use super::*;

/// The front end of the ui, as data: how it looks (the colors, the sizes of the texts and of the elements, the margins, the
/// speed of the animations...). It is read by the [`UiTheme`], which draws the elements with it.
///
/// The elements only hold their back end (the text to show, if a checkbox is checked...): everything else comes from here. Change
/// it with [`UiDrawer::ui_style_mut`]:
///
/// ```ignore
/// Draw.ui_style_mut(|style| {
///     style.margin = UiVec::splat(UiFloat::pixel(6.));
///     style.color.accent = Color::rgba(1., 0.3, 0.05, 1.);
/// });
/// ```
///
/// The sizes depend on the monitor by default: the ui is as big on every screen, whatever the size of the window.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct UiStyle {
    /// How each concept is shown (tabs or radios for a choice...), when neither the element nor the code asks for a look.
    pub look: UiLooks,
    pub color: UiPalette,
    pub text: UiTextStyle,
    /// The margin made for each element, on each side of it: around a button, a text... Two elements are `2 * margin` apart.
    ///
    /// The margin of an element is `margin * margin_coef + the margin asked for it` (see [`UiDrawer::ui_margin`]).
    pub margin: UiVec,
    /// Multiplies [`Self::margin`]: `0` removes the made margins. Changed for the next element only with
    /// [`UiDrawer::ui_set_margin_coef`].
    pub margin_coef: float,
    /// Between the edge of a panel or of a window, and its elements.
    pub padding: UiFloat,
    /// The thickness of a line: a separator, an outline.
    pub line: UiFloat,
    /// The time an element takes to appear, in seconds: it fades in. `0`: no animation.
    pub fade_in: float,
    /// How fast the color of an element follows the cursor, in seconds: the hot color comes in this time.
    pub hover_time: float,
    pub button: UiButtonStyle,
    /// The checkboxes and the radios.
    pub toggle: UiToggleStyle,
    pub switch: UiSwitchStyle,
    pub progress_bar: UiProgressBarStyle,
    pub scroll: UiScrollStyle,
    pub window: UiWindowStyle,
    pub area: UiAreaStyle,
    /// The text inputs and the number inputs.
    pub field: UiFieldStyle,
    pub slider: UiSliderStyle,
    /// The popups, the tooltips and the toasts.
    pub popup: UiPopupStyle,
    /// The items of the lists: the choices of a popup, the rows of a table, the nodes of a tree...
    pub list: UiListStyle,
    /// The plots and the charts.
    pub plot: UiPlotStyle,
}

impl UiStyle {
    /// Dark, with a blue accent.
    pub const DEFAULT: Self = Self {
        look: UiLooks::DEFAULT,
        color: UiPalette::DARK,
        text: UiTextStyle::DEFAULT,
        margin: UiVec::new(UiFloat::monitor_min(0.004), UiFloat::monitor_min(0.004)),
        margin_coef: 1.,
        padding: UiFloat::monitor_min(0.01),
        line: UiFloat::monitor_min(0.002),
        fade_in: 4.0 / 60.,
        hover_time: 0.08,
        button: UiButtonStyle::DEFAULT,
        toggle: UiToggleStyle::DEFAULT,
        switch: UiSwitchStyle::DEFAULT,
        progress_bar: UiProgressBarStyle::DEFAULT,
        scroll: UiScrollStyle::DEFAULT,
        window: UiWindowStyle::DEFAULT,
        area: UiAreaStyle::DEFAULT,
        field: UiFieldStyle::DEFAULT,
        slider: UiSliderStyle::DEFAULT,
        popup: UiPopupStyle::DEFAULT,
        list: UiListStyle::DEFAULT,
        plot: UiPlotStyle::DEFAULT,
    };
    /// [`Self::DEFAULT`] with the light colors.
    pub const LIGHT: Self = Self { color: UiPalette::LIGHT, ..Self::DEFAULT };

    /// Every size multiplied by `coef`: the texts, the elements, the margins, the lines... `0.5` gives a compact ui, like a debug
    /// menu. The colors and the times are kept.
    ///
    /// The pixel font of Hexga is drawn at a whole number of times its line (17 pixels): its texts take the closest one.
    ///
    /// ```ignore
    /// let compact = Draw.ui_style().scaled(0.5);
    /// let mut ui = Draw.ui_scope_style(compact);
    /// ```
    pub fn scaled(&self, coef: float) -> Self {
        let f = |value: UiFloat| value * coef;
        let v = |value: UiVec| value.map(f);
        Self {
            look: self.look,
            color: self.color.clone(),
            text: UiTextStyle { body: f(self.text.body), title: f(self.text.title), caption: f(self.text.caption) },
            margin: v(self.margin),
            margin_coef: self.margin_coef,
            padding: f(self.padding),
            line: f(self.line),
            fade_in: self.fade_in,
            hover_time: self.hover_time,
            button: UiButtonStyle { size: v(self.button.size), padding: v(self.button.padding), ..self.button },
            toggle: UiToggleStyle { size: f(self.toggle.size), gap: f(self.toggle.gap), ..self.toggle },
            switch: UiSwitchStyle { size: v(self.switch.size), ..self.switch },
            progress_bar: UiProgressBarStyle { size: v(self.progress_bar.size) },
            scroll: UiScrollStyle { bar: f(self.scroll.bar), ..self.scroll },
            window: UiWindowStyle { title: f(self.window.title), size: v(self.window.size) },
            area: UiAreaStyle { handle: f(self.area.handle) },
            field: UiFieldStyle { size: v(self.field.size), padding: v(self.field.padding), cursor: f(self.field.cursor), ..self.field },
            slider: UiSliderStyle { size: v(self.slider.size), track: f(self.slider.track), thumb: f(self.slider.thumb) },
            popup: UiPopupStyle { arrow: f(self.popup.arrow), width: f(self.popup.width), ..self.popup },
            list: UiListStyle { item: f(self.list.item), indent: f(self.list.indent), ..self.list },
            plot: UiPlotStyle { size: v(self.plot.size), line: f(self.plot.line) },
        }
    }
}
impl Default for UiStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Random colors that stay readable ([`UiPalette`]), with the margins, the padding and the lines of [`UiStyle::DEFAULT`] made a bit
/// smaller or bigger. The looks and the sizes of the elements are the default ones.
impl Random for UiStyle {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        let default = Self::DEFAULT;
        let margin = rng.random_inside(&(0.6..=1.4));
        Self {
            color: UiPalette::random(rng),
            margin: default.margin.map(|side| side * margin),
            padding: default.padding * rng.random_inside(&(0.7..=1.4)),
            line: default.line * rng.random_inside(&(0.5..=1.5)),
            ..default
        }
    }
}

/// The colors of a [`UiStyle`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiPalette {
    /// Behind the elements: a panel, a window.
    pub background: Color,
    /// An element that does nothing: a button, the box of a checkbox, the track of a bar...
    pub surface: Color,
    /// The hot element: under the cursor.
    pub hot: Color,
    /// The active element: held down.
    pub active: Color,
    /// What is checked, selected or filled.
    pub accent: Color,
    pub text: Color,
    /// A text less important: a caption.
    pub text_dim: Color,
    /// An outline: around a window.
    pub border: Color,
    /// What is drawn over [`Self::accent`]: the knob of a switch that is on.
    pub on_accent: Color,
    /// What closes or destroys, under the cursor: the close button of a window. An error too, like in the log of the debug menu.
    pub danger: Color,
    /// To be careful about: a warning, a value close to its limit.
    pub warning: Color,
    /// It worked, it is on, it is saved...
    pub success: Color,
    /// Good to know: a hint, a message of a log.
    pub info: Color,
}
/// [`UiPalette::DARK`].
impl Default for UiPalette {
    fn default() -> Self {
        Self::DARK
    }
}
impl UiPalette {
    /// The colors are linear: they look lighter on the screen.
    pub const DARK: Self = Self {
        background: Color::rgba(0.012, 0.014, 0.02, 1.),
        surface: Color::rgba(0.045, 0.05, 0.065, 1.),
        hot: Color::rgba(0.1, 0.11, 0.14, 1.),
        active: Color::rgba(0.025, 0.028, 0.036, 1.),
        accent: Color::rgba(0.05, 0.3, 1., 1.),
        text: Color::rgba(0.9, 0.92, 0.95, 1.),
        text_dim: Color::rgba(0.35, 0.37, 0.42, 1.),
        border: Color::rgba(0.15, 0.17, 0.22, 1.),
        on_accent: Color::rgba(0.95, 0.96, 1., 1.),
        danger: Color::rgba(0.75, 0.02, 0.03, 1.),
        warning: Color::rgba(0.9, 0.38, 0.02, 1.),
        success: Color::rgba(0.05, 0.5, 0.1, 1.),
        info: Color::rgba(0.03, 0.42, 0.75, 1.),
    };
    pub const LIGHT: Self = Self {
        background: Color::rgba(0.8, 0.82, 0.86, 1.),
        surface: Color::rgba(0.62, 0.65, 0.7, 1.),
        hot: Color::rgba(0.5, 0.53, 0.6, 1.),
        active: Color::rgba(0.4, 0.42, 0.48, 1.),
        accent: Color::rgba(0.02, 0.2, 0.8, 1.),
        text: Color::rgba(0.01, 0.01, 0.015, 1.),
        text_dim: Color::rgba(0.15, 0.16, 0.2, 1.),
        border: Color::rgba(0.3, 0.32, 0.38, 1.),
        on_accent: Color::rgba(1., 1., 1., 1.),
        danger: Color::rgba(0.75, 0.02, 0.03, 1.),
        warning: Color::rgba(0.5, 0.17, 0., 1.),
        success: Color::rgba(0.01, 0.22, 0.04, 1.),
        info: Color::rgba(0., 0.17, 0.38, 1.),
    };

    /// How well `a` is read over `b`: from `1` (the same) to `21` (black on white). A text needs at least `4.5`.
    pub fn contrast(a: Color, b: Color) -> float {
        // The colors are linear.
        let light = |color: Color| 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b + 0.05;
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    /// `color` for a text: changed toward [`Self::text`] as little as needed to be read over [`Self::background`].
    ///
    /// ```ignore
    /// style.color.text = style.color.readable(style.color.danger);
    /// ```
    pub fn readable(&self, color: Color) -> Color {
        (0..20).map(|i| color.lerp(self.text, i as float / 20.)).find(|color| Self::contrast(*color, self.background) >= 4.5).unwrap_or(self.text)
    }

    /// The color of an element that can be hot or active: [`Self::surface`], toward [`Self::hot`] when it is hot, and
    /// [`Self::active`] while it is held down.
    pub fn surface_for(&self, look: &UiLook) -> Color {
        if look.active { self.active } else { self.surface.lerp(self.hot, look.hover) }
    }
}

/// Dark or light, around a random hue, with an accent of a hue that goes with it. The texts are always readable over what is behind
/// them.
impl Random for UiPalette {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        let hue: float = rng.random();
        let tint = rng.random_inside(&(0.05..=0.4));
        // The same hue, close to it, or on the other side.
        let accent_hue = hue + rng.random_inside(&[0., 0.08, -0.08, 0.33, -0.33, 0.42, 0.5, 0.58]);
        let accent_tint = rng.random_inside(&(0.6..=1.));
        // As light as it looks: the colors are linear.
        let color = |hue: float, saturation: float, light: float| {
            let color: Color = Hsla::hsl(hue.rem_euclid(1.), saturation, light).to_rgba();
            let linear = |channel: float| channel.powf(2.2);
            Color::rgba(linear(color.r), linear(color.g), linear(color.b), 1.)
        };
        let gray = |light: float| color(hue, tint, light);
        let dark = rng.random_chance(0.65 as float);
        // The background, what is over it, the hot one, the active one and the border.
        let base: float = rng.random_inside(&(0.05..=0.14));
        let [background, surface, hot, active, border] = if dark { [0., 0.09, 0.17, 0.04, 0.27] } else { [0., 0.09, 0.19, 0.26, 0.33] }.map(|step: float| gray(if dark { base + step } else { 1. - base - step }));
        let (text, text_dim) = if dark { (gray(0.96), gray(0.68)) } else { (gray(0.05), gray(0.3)) };
        let accent = color(accent_hue, accent_tint, if dark { rng.random_inside(&(0.45..=0.62)) } else { rng.random_inside(&(0.35..=0.48)) });
        let (white, black) = (color(accent_hue, 0.2, 0.98), color(accent_hue, 0.2, 0.05));
        let on_accent = if Self::contrast(white, accent) >= Self::contrast(black, accent) { white } else { black };
        Self { background, surface, hot, active, accent, text, text_dim, border, on_accent, ..if dark { Self::DARK } else { Self::LIGHT } }
    }
}

/// What a text is: the back end chooses it, the [`UiTextStyle`] gives its size.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiTextKind {
    /// Most texts: a label, the text of a button.
    #[default]
    Body,
    /// Above the others: the title of a window, of a part.
    Title,
    /// Less important: a hint, a number.
    Caption,
}

/// The texts of a [`UiStyle`]: the height of a line of each [`UiTextKind`].
///
/// They depend on the monitor: a text is as readable on every screen, whatever the size of the window or of the viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiTextStyle {
    pub body: UiFloat,
    pub title: UiFloat,
    pub caption: UiFloat,
}
impl UiTextStyle {
    /// On a monitor 1080 pixels high: 34, 40 and 28 pixels. The pixel font of Hexga (a line of 17 pixels) is drawn at a whole
    /// number of times its line, the closest: twice for each one (34 pixels). Twice as big on a monitor 2160 pixels high.
    pub const DEFAULT: Self = Self { body: UiFloat::monitor_min(0.0315), title: UiFloat::monitor_min(0.037), caption: UiFloat::monitor_min(0.026) };
    /// The height of a line of this kind.
    pub const fn size(&self, kind: UiTextKind) -> UiFloat {
        match kind {
            UiTextKind::Body => self.body,
            UiTextKind::Title => self.title,
            UiTextKind::Caption => self.caption,
        }
    }
}

/// The buttons of a [`UiStyle`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiButtonStyle {
    /// The smallest size of a button: bigger when its content is bigger. A side of `0` takes all the remaining space on this side.
    pub size: UiVec,
    /// Between the edge of a button and its content.
    pub padding: UiVec,
    /// Where its content goes in it.
    pub align: UiAlign,
}
impl UiButtonStyle {
    pub const DEFAULT: Self = Self {
        size: UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.04)),
        padding: UiVec::new(UiFloat::monitor_min(0.01), UiFloat::monitor_min(0.006)),
        align: UiAlign::CENTER,
    };
}

/// The checkboxes and the radios of a [`UiStyle`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiToggleStyle {
    /// The side of the box of a checkbox, of the circle of a radio.
    pub size: UiFloat,
    /// The part of the box filled by the mark when it is checked, from `0` to `1`.
    pub mark: float,
    /// Between the box and the label.
    pub gap: UiFloat,
    /// The time the mark takes to appear or to go away, in seconds. `0`: no animation.
    pub time: float,
}
impl UiToggleStyle {
    pub const DEFAULT: Self = Self { size: UiFloat::monitor_min(0.03), mark: 0.55, gap: UiFloat::monitor_min(0.008), time: 0.12 };
}

/// The switches of a [`UiStyle`] (see [`UiToggleLook::Switch`]). Their label is [`UiToggleStyle::gap`] after them.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSwitchStyle {
    /// The size of the track: its knob is a circle as high as it.
    pub size: UiVec,
    /// The time the knob takes to go from one side to the other, in seconds. `0`: no animation.
    pub time: float,
}
impl UiSwitchStyle {
    pub const DEFAULT: Self = Self { size: UiVec::new(UiFloat::monitor_min(0.054), UiFloat::monitor_min(0.03)), time: 0.15 };
}

/// The progress bars of a [`UiStyle`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiProgressBarStyle {
    /// A side of `0` takes all the remaining space on this side.
    pub size: UiVec,
}
impl UiProgressBarStyle {
    pub const DEFAULT: Self = Self { size: UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.016)) };
}

/// The scrolling of a [`UiStyle`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiScrollStyle {
    /// The thickness of a scroll bar.
    pub bar: UiFloat,
    /// How a new scroll moves (see [`UiDrawer::ui_set_scroll`] for the one of an element).
    pub param: UiScrollParam,
}
impl UiScrollStyle {
    pub const DEFAULT: Self = Self { bar: UiFloat::monitor_min(0.008), param: UiScrollParam::DEFAULT };
}

/// The windows of a [`UiStyle`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiWindowStyle {
    /// The height of the title bar.
    pub title: UiFloat,
    /// The size of a window that doesn't ask for one.
    pub size: UiVec,
}
impl UiWindowStyle {
    pub const DEFAULT: Self = Self { title: UiFloat::monitor_min(0.04), size: UiVec::new(UiFloat::monitor_min(0.4), UiFloat::monitor_min(0.3)) };
}

/// The areas of a [`UiStyle`] (see [`UiArea`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiAreaStyle {
    /// The side of the handle that resizes an area.
    pub handle: UiFloat,
}
impl UiAreaStyle {
    pub const DEFAULT: Self = Self { handle: UiFloat::monitor_min(0.018) };
}

/// The text inputs and the number inputs of a [`UiStyle`] (see [`UiTextInput`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiFieldStyle {
    /// The size of a field on one line. A side of `0` takes all the remaining space on this side.
    pub size: UiVec,
    /// Between the edge of a field and its text.
    pub padding: UiVec,
    /// The width of the cursor.
    pub cursor: UiFloat,
    /// The cursor blinks: shown, then hidden, for this time each, in seconds. `0`: it doesn't blink.
    pub blink: float,
}
impl UiFieldStyle {
    pub const DEFAULT: Self = Self {
        size: UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.04)),
        padding: UiVec::new(UiFloat::monitor_min(0.008), UiFloat::monitor_min(0.006)),
        cursor: UiFloat::monitor_min(0.0018),
        blink: 0.5,
    };
}

/// The sliders of a [`UiStyle`] (see [`UiSlider`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSliderStyle {
    /// The size of a slider. A side of `0` takes all the remaining space on this side.
    pub size: UiVec,
    /// The thickness of its track.
    pub track: UiFloat,
    /// The radius of its thumbs.
    pub thumb: UiFloat,
}
impl UiSliderStyle {
    pub const DEFAULT: Self =
        Self { size: UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.035)), track: UiFloat::monitor_min(0.008), thumb: UiFloat::monitor_min(0.011) };
}

/// The popups of a [`UiStyle`]: the lists of choices, the menus, the tooltips, the toasts...
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiPopupStyle {
    /// The size of the arrow of a popup toward what opened it.
    pub arrow: UiFloat,
    /// The smallest width of a list of choices, of a menu.
    pub width: UiFloat,
    /// The time the cursor stays over an element before its tooltip shows, in seconds.
    pub tooltip_delay: float,
    /// The time a toast stays, in seconds.
    pub toast_time: float,
}
impl UiPopupStyle {
    pub const DEFAULT: Self = Self { arrow: UiFloat::monitor_min(0.012), width: UiFloat::monitor_min(0.16), tooltip_delay: 0.5, toast_time: 3. };
}

/// The lists of a [`UiStyle`]: the choices of a popup, the rows of a table, the nodes of a tree, the files...
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiListStyle {
    /// The height of an item.
    pub item: UiFloat,
    /// How much a sub tree is shifted to the right.
    pub indent: UiFloat,
    /// The part of the width of a row of properties for its name ([`UiDrawer::ui_property`]), from `0` to `1`.
    pub label: float,
}
impl UiListStyle {
    pub const DEFAULT: Self = Self { item: UiFloat::monitor_min(0.034), indent: UiFloat::monitor_min(0.02), label: 0.4 };
}

/// The plots and the charts of a [`UiStyle`] (see [`UiPlot`] and [`UiRepartition`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiPlotStyle {
    /// The size of a plot or of a chart that doesn't ask for one. A side of `0` takes all the remaining space on this side.
    pub size: UiVec,
    /// The thickness of the line of a plot.
    pub line: UiFloat,
}
impl UiPlotStyle {
    pub const DEFAULT: Self = Self { size: UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.16)), line: UiFloat::monitor_min(0.003) };
}

/// Where an element smaller than its space goes in it: the part of the extra space on the left (`x`) and below (`y`, in a world
/// where `y` goes up), from `0` to `1`. The same as the `center` of a [`FocusRect`](hexga_utils::focus::FocusRect).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiAlign(pub Vec2);
impl UiAlign {
    pub const CENTER: Self = Self(Vec2::new(0.5, 0.5));
    pub const LEFT: Self = Self(Vec2::new(0., 0.5));
    pub const RIGHT: Self = Self(Vec2::new(1., 0.5));
    pub const TOP: Self = Self(Vec2::new(0.5, 1.));
    pub const BOTTOM: Self = Self(Vec2::new(0.5, 0.));
    pub const TOP_LEFT: Self = Self(Vec2::new(0., 1.));
    pub const TOP_RIGHT: Self = Self(Vec2::new(1., 1.));
    pub const BOTTOM_LEFT: Self = Self(Vec2::new(0., 0.));
    pub const BOTTOM_RIGHT: Self = Self(Vec2::new(1., 0.));

    /// A rectangle of `size` in `outer` (not bigger), placed with this alignment.
    pub fn place(self, outer: Rect2, size: Vec2) -> Rect2 {
        let size = vec2(size.x.clamp(0., outer.size.x.max(0.)), size.y.clamp(0., outer.size.y.max(0.)));
        Rect2::new(outer.pos + (outer.size - size) * self.0, size)
    }
    /// A rectangle of the aspect ratio of `size`, as big as `scaling` says in `outer`, placed with this alignment. The scale of a
    /// [`FocusRect`](hexga_utils::focus::FocusRect): ex: an image that keeps its aspect ratio.
    pub fn fit(self, outer: Rect2, size: Vec2, scaling: FocusScaling) -> Rect2 {
        let scale = scaling.scale(size, outer.size);
        self.place(outer, size * scale)
    }
}
impl Default for UiAlign {
    fn default() -> Self {
        Self::CENTER
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_random_palette_is_readable() {
        struct Steps(u64);
        impl RandomSource for Steps {
            /// SplitMix64.
            fn next_u64(&mut self) -> u64 {
                self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                z ^ (z >> 31)
            }
        }
        let mut rng = Steps(1);
        for _ in 0..2000 {
            let color = UiPalette::random(&mut rng);
            for behind in [color.background, color.surface, color.hot, color.active] {
                assert!(UiPalette::contrast(color.text, behind) >= 4.5, "{color:?}");
            }
            assert!(UiPalette::contrast(color.text_dim, color.background) >= 3., "{color:?}");
            assert!(UiPalette::contrast(color.on_accent, color.accent) >= 4., "{color:?}");
            for message in [color.danger, color.warning, color.success, color.info] {
                assert!(UiPalette::contrast(color.readable(message), color.background) >= 4.5, "{color:?}");
            }
        }
    }
}
