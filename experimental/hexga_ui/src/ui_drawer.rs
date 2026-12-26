//! [`UiDrawer`]: a [`Drawer`] that lays out the ui, reads its input, and draws it with its theme.
use super::*;
use std::hash::Hash;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

/// What an element of the ui gives back: its value (the new state of a checkbox, what a button did...), its id, and where it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiOutput<T = ()> {
    pub value: T,
    pub id: UiID,
    /// Where it was drawn, in the world (inside its margin).
    pub rect: Rect2,
}
impl<T> UiOutput<T> {
    pub const fn new(value: T, id: UiID, rect: Rect2) -> Self {
        Self { value, id, rect }
    }
    /// The same element, with another value.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> UiOutput<U> {
        UiOutput { value: f(self.value), id: self.id, rect: self.rect }
    }
}
impl UiOutput<UiInteraction> {
    /// Clicked: pressed, then released over it.
    pub fn is_clicked(&self) -> bool {
        self.value.clicked
    }
}

/// The space given to an element by [`UiDrawer::ui_alloc`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiAlloc {
    pub id: UiID,
    /// The space taken in its container, with its margin, in the world.
    pub outer: Rect2,
    /// The element, inside its margin, in the world.
    pub rect: Rect2,
    /// Where it can be seen, in pixels: [`Self::rect`] clipped by its containers. The scissor of the element.
    pub clip: Rect2i,
    /// Where it goes in its space when it is smaller, if it was asked ([`UiDrawer::ui_align`]).
    pub align: Option<UiAlign>,
}
impl UiAlloc {
    /// A part of it can be seen: it isn't scrolled out, or out of the screen.
    pub fn is_visible(&self) -> bool {
        self.clip.size.x > 0 && self.clip.size.y > 0
    }
    /// [`Self::clip`], with floats.
    pub fn clip_rect(&self) -> Rect2 {
        // Drawn to be found, but not on the screen.
        if self.clip == UiFind::OUT {
            return Rect2::ZERO;
        }
        Rect2::new(vec2(self.clip.pos.x as float, self.clip.pos.y as float), vec2(self.clip.size.x as float, self.clip.size.y as float))
    }
}

/// A [`Drawer`] of the ui: it lays it out, reads its input, remembers its state, and draws it with its theme. Everything of the ui
/// is drawn with it (see [`UiElement`]).
///
/// - **The layout**: the current container gives the space of each element, one after the other along its axis (see
///   [`UiSeparatorAxis`]), or in its cells. Change it for the next element only: its place ([`Self::ui_set_next`]), its size
///   ([`Self::ui_set_next_size`]), its margin ([`Self::ui_margin`]), its alignment ([`Self::ui_align`]), its id ([`Self::ui_id`]).
/// - **The input** comes from [`EventHandler<AppEvent>`] or [`EventHandler<AppEventAction>`]: the ui consumes the ones over
///   what it drew last. `Ok(None)` means consumed; `Ok(Some(event))` returns an unhandled event. Flow events pass through.
///   There is one hot element (under the cursor), and one active element (held down).
/// - **The front end**: the [`UiStyle`] and the theme ([`Self::Theme`], drawn by [`UiTheme`]) draw each element from its back end (its text, if it
///   is checked...) and its state ([`UiLook`]). Change them with [`Self::ui_style_mut`] and [`Self::ui_set_theme`].
/// - **The memory**: since when each element is visible (to fade it in), the scrolls, the sizes and the places of the windows.
///
/// Each element is clipped to its space (with the scissor). Only [`Self::with_ui`] to implement, and the events to send to the
/// state ([`UiState`]). Start each frame with [`UiState::begin_frame`].
///
/// ```ignore
/// let ui = &mut Draw;
/// let mut panel = ui.ui_panel(UiVec::new(UiFloat::monitor_min(0.3), UiFloat::ZERO), UiSeparatorAxis::Y);
/// panel.ui_title("Settings");
/// if panel.ui_button("Play").is_clicked() {
///     play();
/// }
/// panel.ui_checkbox(&mut sound, "Sound");
/// panel.ui_progress_bar(0.7);
/// ```
pub trait UiDrawer: Drawer + DrawerText + GetUiResolution + EventHandler<AppEventAction> + EventHandler<AppEvent> + Sized + 'static {
    /// How the elements are drawn: a value, kept in the [`UiState`] (and serialized with it), swapped or scoped at runtime.
    /// [`UiDefaultTheme`] for most drawers, with the kind of image the drawer draws in its [`UiSlices`].
    type Theme: UiTheme<Self> + Clone + Default + 'static;
    /// Runs `f` with the state of the ui of this drawer. Don't draw in `f`: the state may be borrowed.
    fn with_ui<O>(&mut self, f: impl FnOnce(&mut UiState<Self::Theme>) -> O) -> O;

    // The world and the pixels.

    /// A [`UiFloat`], a [`UiVec`] or a [`UiRect`] in the current world.
    fn ui_world<T: UiConvert>(&self, value: &T) -> T::World {
        value.to_world_in(&self.ui_resolution())
    }
    /// The pixel (`y` going down) of a position of the current world.
    fn ui_world_to_pixel(&self, pos: Vec2) -> Vec2 {
        let viewport = self.viewport().rect;
        let clip = self.matrix() * vec4(pos.x, pos.y, 0., 1.);
        let w = if clip.w == 0. { 1. } else { clip.w };
        viewport.pos + viewport.size * vec2((clip.x / w + 1.) / 2., (1. - clip.y / w) / 2.)
    }
    /// The position in the current world (at `z = 0`) of a pixel (`y` going down).
    fn ui_pixel_to_world(&self, pixel: Vec2) -> Vec2 {
        let (matrix, viewport) = (self.matrix(), self.viewport().rect);
        let coef = (pixel - viewport.pos) / viewport.size;
        let (x, y) = (coef.x * 2. - 1., 1. - coef.y * 2.);
        // For `z = 0`, the matrix is 3 equations of `(x, y, 1)`, solved with the cross products of their coefficients.
        let row = |i: usize| [matrix[0][i], matrix[1][i], matrix[3][i]];
        let cross = |a: [float; 3], b: [float; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let (row_x, row_y, row_w) = (row(0), row(1), row(3));
        let (from_x, from_y, from_w) = (cross(row_y, row_w), cross(row_w, row_x), cross(row_x, row_y));
        let determinant = row_w[0] * from_w[0] + row_w[1] * from_w[1] + row_w[2] * from_w[2];
        if determinant == 0. {
            return Vec2::ZERO;
        }
        let [world_x, world_y, w] = std::array::from_fn(|i| (from_x[i] * x + from_y[i] * y + from_w[i]) / determinant);
        if w == 0. { Vec2::ZERO } else { vec2(world_x / w, world_y / w) }
    }
    /// The pixels (`y` going down) covered by a rectangle of the current world.
    fn ui_rect_to_pixel(&self, rect: Rect2) -> Rect2 {
        // All the corners: the world can be rotated.
        let (min, max) = (rect.min_corner(), rect.max_corner());
        let [a, b, c, d] = [min, vec2(max.x, min.y), max, vec2(min.x, max.y)].map(|corner| self.ui_world_to_pixel(corner));
        Rect2::from_corners(a.min(b).min(c.min(d)), a.max(b).max(c.max(d)))
    }
    /// The pixels of `rect` (in the world) that are in `parent` (in pixels): a scissor.
    ///
    /// Empty when nothing of it can be seen: but while the ui is searched ([`UiFind`]), what is scrolled out has a clip out of the
    /// screen, so it is still drawn (and found).
    fn ui_clip_of(&mut self, rect: Rect2, parent: Rect2i) -> Rect2i {
        let pixel = self.ui_rect_to_pixel(rect);
        let (min, max) = (pixel.pos, pixel.pos + pixel.size);
        let pixel = Rect2i::from_min_max(vec2i(min.x.floor() as int, min.y.floor() as int), vec2i(max.x.ceil() as int, max.y.ceil() as int));
        let clip = parent.intersect_or_empty(pixel);
        let empty = clip.size.x <= 0 || clip.size.y <= 0;
        if empty && self.with_ui(|ui| ui.memory.find.as_ref().is_some_and(UiFind::is_drawing_all)) { UiFind::OUT } else { clip }
    }
    /// The current viewport, in the current world: the first container of a frame.
    fn ui_root(&self) -> Rect2 {
        let viewport: Rectangle<Vector<f32, 2>> = self.viewport().rect;
        Rect2::from_corners(self.ui_pixel_to_world(viewport.min_corner()), self.ui_pixel_to_world(viewport.max_corner()))
    }
    /// If the `y` of the world goes up: the elements start from the largest `y`.
    fn ui_y_up(&self) -> bool {
        self.ui_world_to_pixel(vec2(0., 1.)).y <= self.ui_world_to_pixel(Vec2::ZERO).y
    }

    // The front end.

    /// The front end, as data: how the ui looks.
    fn ui_style(&mut self) -> Rc<UiStyle> {
        self.with_ui(|ui| ui.style())
    }
    /// A [`UiStyle`], or an `Rc<UiStyle>` kept to share it without cloning it.
    fn ui_set_style(&mut self, style: impl Into<Rc<UiStyle>>) -> &mut Self {
        self.with_ui(|ui| ui.set_style(style));
        self
    }
    /// The elements drawn while the scope lives have this style, the others keep theirs: different looks on the same screen.
    /// Dropped: back to the previous style. The scopes can be nested.
    /// The menus and the lists of choices are drawn at the end of the frame, over the rest: they have the style of the ui.
    ///
    /// Keep the style in an `Rc<UiStyle>` to use it each frame without allocating:
    ///
    /// ```ignore
    /// let light = Rc::new(UiStyle::LIGHT);
    /// let mut panel = Draw.ui_scope_style(light.clone_handle());
    /// panel.ui_button("Drawn with the light style");
    /// ```
    fn ui_scope_style(&mut self, style: impl Into<Rc<UiStyle>>) -> UiStyleScope<'_, Self> {
        let previous = self.with_ui(|ui| {
            let previous = ui.style();
            ui.set_style(style);
            previous
        });
        UiStyleScope { drawer: self, style: Some(previous), theme: None }
    }
    /// Changes the style while the scope lives, from the current one: `ui.ui_scope_style_mut(|style| style.margin_coef = 0.)`.
    /// It clones the style: for each frame, prefer an `Rc<UiStyle>` made once with [`Self::ui_scope_style`].
    fn ui_scope_style_mut(&mut self, f: impl FnOnce(&mut UiStyle)) -> UiStyleScope<'_, Self> {
        let mut style = (*self.ui_style()).clone();
        f(&mut style);
        self.ui_scope_style(style)
    }
    /// Changes the style: `Draw.ui_style_mut(|style| style.margin_coef = 2.)`.
    fn ui_style_mut<O>(&mut self, f: impl FnOnce(&mut UiStyle) -> O) -> O {
        self.with_ui(|ui| f(ui.style_mut()))
    }
    /// The front end, as code and data: how each kind of element is drawn.
    fn ui_theme(&mut self) -> Rc<Self::Theme> {
        self.with_ui(|ui| ui.theme())
    }
    /// A theme, or an `Rc` of it kept to share it without cloning it.
    fn ui_set_theme(&mut self, theme: impl Into<Rc<Self::Theme>>) -> &mut Self {
        self.with_ui(|ui| ui.set_theme(theme));
        self
    }
    /// Changes the theme: `Draw.ui_theme_mut(|theme| theme.shape = UiThemeShape::Outline)`.
    fn ui_theme_mut<O>(&mut self, f: impl FnOnce(&mut Self::Theme) -> O) -> O {
        self.with_ui(|ui| f(ui.theme_mut()))
    }
    /// The elements drawn while the scope lives are drawn by this theme, like [`Self::ui_scope_style`]. Keep the theme in an
    /// `Rc` to use it each frame without allocating.
    fn ui_scope_theme(&mut self, theme: impl Into<Rc<Self::Theme>>) -> UiStyleScope<'_, Self> {
        let previous = self.with_ui(|ui| {
            let previous = ui.theme();
            ui.set_theme(theme);
            previous
        });
        UiStyleScope { drawer: self, style: None, theme: Some(previous) }
    }
    /// The elements drawn while the scope lives have this style and this theme: [`Self::ui_scope_style`] and
    /// [`Self::ui_scope_theme`] at once.
    fn ui_scope_style_theme(&mut self, style: impl Into<Rc<UiStyle>>, theme: impl Into<Rc<Self::Theme>>) -> UiStyleScope<'_, Self> {
        let previous = self.with_ui(|ui| {
            let previous = (ui.style(), ui.theme());
            ui.set_style(style);
            ui.set_theme(theme);
            previous
        });
        UiStyleScope { drawer: self, style: Some(previous.0), theme: Some(previous.1) }
    }
    /// Changes the theme while the scope lives, from the current one: `ui.ui_scope_theme_mut(|theme| theme.shape = UiThemeShape::Outline)`.
    /// It clones the theme: for each frame, prefer an `Rc` made once with [`Self::ui_scope_theme`].
    fn ui_scope_theme_mut(&mut self, f: impl FnOnce(&mut Self::Theme)) -> UiStyleScope<'_, Self> {
        let mut theme = (*self.ui_theme()).clone();
        f(&mut theme);
        self.ui_scope_theme(theme)
    }
    /// Draws with the theme, the drawer, and the style: `ui.ui_paint(|theme, ui, style| theme.panel(ui, style, rect))`.
    fn ui_paint<O>(&mut self, f: impl FnOnce(&dyn UiTheme<Self>, &mut Self, &UiStyle) -> O) -> O {
        let (theme, style, dynamic, searching) = self.with_ui(|ui| (ui.theme(), ui.style(), ui.dynamic_theme.clone(), ui.memory.find.as_ref().is_some_and(UiFind::is_searching)));
        let painter: &dyn UiTheme<Self> = match &dynamic {
            Some(dynamic) => dynamic.downcast_ref::<UiDynTheme<Self>>().expect("dynamic theme belongs to another drawer").as_theme(),
            None => theme.as_ref(),
        };
        if searching { f(&UiFindTheme(painter), self, &style) } else { f(painter, self, &style) }
    }

    // The search.

    /// Opens the search in the ui with this text ([`UiFind`]), as `Ctrl + F` does, or closes it with `None`.
    fn ui_set_find(&mut self, query: Option<&str>) -> &mut Self {
        self.with_ui(|ui| match query {
            Some(query) => _ = ui.memory.open_find().set_query(query),
            None => ui.memory.close_find(),
        });
        self
    }
    /// `text` is drawn at `pos` (its top left corner, `size` high) without the theme: the search in the ui finds it, and highlights
    /// its matches. Call it before drawing the text. The texts drawn by the theme already do it.
    fn ui_find_text(&mut self, text: &str, pos: Vec2, size: float) {
        if !self.with_ui(|ui| ui.memory.find.as_ref().is_some_and(UiFind::is_searching)) {
            return;
        }
        for (i, line) in text.split('\n').enumerate() {
            let matches = self.with_ui(|ui| ui.memory.find.as_ref().map_or(Vec::new(), |find| find.matches(line)));
            for at in matches {
                let down = i as float * size;
                let y_up = self.ui_current().y_up;
                let start = if at.start == 0 { 0. } else { self.text_size(&line[..at.start], size).x };
                let end = self.text_size(&line[..at.end], size).x;
                let rect = Rect2::new(vec2(pos.x + start, if y_up { pos.y - down - size } else { pos.y + down }), vec2(end - start, size));
                let clip = self.scissor();
                let clip = Rect2::new(vec2(clip.pos.x as float, clip.pos.y as float), vec2(clip.size.x as float, clip.size.y as float));
                let pixel = self.ui_rect_to_pixel(rect);
                if let Some(current) = self.with_ui(|ui| ui.memory.find.as_mut().and_then(|find| find.add(pixel, clip))) {
                    self.ui_paint(|theme, ui, style| theme.find_match(ui, style, rect, current));
                }
            }
        }
    }
    /// What is drawn until [`UiFind::end_area`] is scrolled in `view`.
    #[doc(hidden)]
    fn ui_find_area(&mut self, id: UiID, view: Rect2, lines: Option<(UiAxis, float, usize)>) {
        if self.with_ui(|ui| ui.memory.find.is_none()) {
            return;
        }
        let view = self.ui_rect_to_pixel(view);
        let pixel = (self.ui_pixel_to_world(Vec2::ONE) - self.ui_pixel_to_world(Vec2::ZERO)).abs();
        let scroll = match lines {
            Some((axis, step, columns)) => UiFindScroll::Lines { axis, step: step / axis.of(pixel).max(0.000001), columns },
            None => UiFindScroll::Position(pixel),
        };
        self.with_ui(|ui| ui.memory.find.as_mut().map(|find| find.begin_area(id, view, scroll)));
    }

    /// Overrides painting with runtime code; `None` restores the data theme.
    /// The style is still data. Serializing UI state with this override fails.
    fn ui_set_dynamic_theme(&mut self, theme: Option<UiDynTheme<Self>>) -> &mut Self {
        self.with_ui(|ui| ui.dynamic_theme = theme.map(|theme| Rc::new(theme) as Rc<dyn std::any::Any>));
        self
    }

    /// Temporarily installs (or disables) a runtime painter, restoring it on drop.
    fn ui_scope_dynamic_theme(&mut self, theme: Option<UiDynTheme<Self>>) -> UiDynThemeScope<'_, Self> {
        let previous = self.with_ui(|ui| ui.dynamic_theme.take());
        self.ui_set_dynamic_theme(theme);
        UiDynThemeScope { drawer: self, previous }
    }

    /// It can show a [`UiWindow`] in its own window of the platform ([`UiWindowMode::Native`]). `false` by default: the
    /// native windows are drawn by the ui.
    fn ui_can_open_native_window(&self) -> bool {
        false
    }
    /// The order of the letters of the keyboard of the user: what [`UiKeyboardLayout::System`] is for a [`UiVirtualKeyboard`].
    /// [`UiKeyboardLayout::Qwerty`] by default: the drawer of a platform knows it from the locale of the user
    /// (the crate `hexga_locale`).
    fn ui_keyboard_layout(&self) -> UiKeyboardLayout {
        UiKeyboardLayout::Qwerty
    }

    /// Synchronizes a window's client rectangle in viewport pixels when changing modes.
    fn ui_window_geometry(&mut self, _id: UiID, _mode: UiWindowMode, rect: Rect2) -> Rect2 {
        rect
    }

    /// Opens the native rendering scope for a window. A drawer that reports
    /// native window support must implement this method and restore its previous
    /// rendering target when the returned scope ends.
    ///
    /// The backend owns platform window creation, input routing and close events.
    /// `None` means the window is closed or its surface is not ready this frame.
    fn ui_native_window<C: Drawable<Self>>(&mut self, _window: &UiWindow<C>, _open: &mut bool) -> Option<UiScope<'_, Self>> {
        None
    }

    // The memory.

    /// The time of the frame, in seconds.
    fn ui_time(&mut self) -> float {
        self.with_ui(|ui| ui.memory.time)
    }
    /// The time since the previous frame, in seconds.
    fn ui_dt(&mut self) -> float {
        self.with_ui(|ui| ui.memory.dt)
    }
    /// The input of the frame: the cursor and the main button, in pixels.
    fn ui_input(&mut self) -> UiInput {
        self.with_ui(|ui| ui.memory.input)
    }
    /// Asks for this cursor of the mouse in this frame: for an element under the cursor, or held (a bar to resize...). The last
    /// one asked wins. The drawer shows it (see [`UiCursor`]).
    fn ui_set_cursor(&mut self, cursor: UiCursor) -> &mut Self {
        self.with_ui(|ui| ui.memory.cursor = cursor);
        self
    }
    /// Asks for this cursor of the mouse while the element of `interaction` is under it or held (see [`Self::ui_set_cursor`]).
    fn ui_cursor_over(&mut self, interaction: &UiInteraction, cursor: UiCursor) -> &mut Self {
        if interaction.is_hot() || interaction.is_down() {
            self.ui_set_cursor(cursor);
        }
        self
    }
    /// The element of `interaction` can be dragged: asks for the cursor of something to drag while it is under the cursor
    /// ([`UiCursor::Grab`]), and of something dragged while it is held ([`UiCursor::Grabbing`]). A window by its title bar, a
    /// handle, a slider... ([`Self::ui_drag`] does it.)
    fn ui_cursor_drag(&mut self, interaction: &UiInteraction) -> &mut Self {
        if interaction.is_down() {
            self.ui_set_cursor(UiCursor::Grabbing);
        } else if interaction.is_hot() {
            self.ui_set_cursor(UiCursor::Grab);
        }
        self
    }
    /// For how long an element has been visible, in seconds: ex: to fade it in. `0` when it wasn't drawn in the previous frame.
    fn ui_visible_time(&mut self, id: UiID) -> float {
        self.with_ui(|ui| ui.memory.visible_time(id))
    }
    /// A number of the element `id` that goes toward `target`, a change of `1` taking `duration` seconds: ex: the knob of a
    /// switch. See [`UiMemory::animate`].
    fn ui_animate(&mut self, id: UiID, target: float, duration: float) -> float {
        self.with_ui(|ui| ui.memory.animate(id, target, duration))
    }
    /// The element under the cursor.
    fn ui_hot(&mut self) -> Option<UiID> {
        self.with_ui(|ui| ui.memory.hot)
    }
    /// The element held down.
    fn ui_active(&mut self) -> Option<UiID> {
        self.with_ui(|ui| ui.memory.active)
    }
    /// The cursor is over the ui drawn last: a click there is for the ui, not for the game behind it.
    fn ui_is_hovered(&mut self) -> bool {
        self.with_ui(|ui| ui.memory.is_hovered() || ui.memory.active.is_some())
    }
    /// The scroll of an element (ex: the id of a [`UiScrollList`], in its [`UiOutput`]). `None` if it never scrolled.
    fn ui_scroll(&mut self, id: UiID) -> Option<UiScroll> {
        self.with_ui(|ui| ui.memory.scrolls.get(&id).copied())
    }
    /// Changes the scroll of an element: where it is, where it goes, and how it moves ([`UiScrollParam`]).
    fn ui_set_scroll(&mut self, id: UiID, scroll: UiScroll) -> &mut Self {
        self.with_ui(|ui| ui.memory.scrolls.insert(id, scroll));
        self
    }

    // The texts.

    /// Writes a text in the single string of the frame, without allocating a `String`: `ui.ui_str(ui_format!("{score} points"))`.
    /// Every element with a text takes the result, or directly the `ui_format!`: `ui.ui_text(ui_format!("{score} points"))`.
    ///
    /// An element made of a text (ex: [`UiButton`]) formats it to get its size, then to draw it: give it a [`UiStrID`] to format it
    /// once, as [`Self::ui_button`] does.
    fn ui_str<T: UiFormat>(&mut self, text: T) -> UiStrID {
        self.with_ui(|ui| ui.text.write(&text))
    }
    /// Writes a text by parts in the single string of the frame. Don't use the drawer in `f`: the state may be borrowed.
    ///
    /// ```ignore
    /// let names = ui.ui_format(|writer| {
    ///     for player in &players {
    ///         write!(writer, "{} ", player.name)?;
    ///     }
    ///     Ok(())
    /// });
    /// ui.ui_text(names);
    /// ```
    fn ui_format(&mut self, f: impl FnOnce(&mut UiWriter<'_>) -> std::fmt::Result) -> UiStrID {
        self.with_ui(|ui| ui.text.format(f))
    }
    /// Runs `f` with this drawer and the text of `text` (empty if it is expired), to draw it. What `f` writes with [`Self::ui_str`] or
    /// [`Self::ui_format`] is expired after it.
    ///
    /// Without drawing, the state gives the text directly: `ui.with_ui(|ui| ui.get_ui_str(&text).len())`.
    fn with_ui_str<O>(&mut self, text: UiStrID, f: impl FnOnce(&mut Self, &str) -> O) -> O {
        if let Some(text) = text.as_persistent() {
            return f(self, text);
        }
        let texts = self.with_ui(|ui| ui.text.lend());
        let output = f(self, texts.get(&text));
        self.with_ui(|ui| ui.text = texts);
        output
    }

    // The layout.

    /// The current container. The whole screen at the start of a frame.
    fn ui_current(&mut self) -> UiContainer {
        if let Some(container) = self.with_ui(|ui| ui.layout.containers.last().copied()) {
            return container;
        }
        let rect = self.ui_root();
        let clip = self.ui_clip_of(rect, self.scissor());
        let container = UiContainer::new(UiID::ROOT, rect, UiSeparatorAxis::Min.resolve(rect.size, UiAxis::Y), self.ui_y_up(), clip);
        self.with_ui(|ui| ui.layout.containers.push(container));
        container
    }
    /// The size of the current container, in the world.
    fn ui_size(&mut self) -> Vec2 {
        self.ui_current().rect.size
    }
    /// The space not taken yet in the current container, in the world.
    fn ui_remaining(&mut self) -> Rect2 {
        self.ui_current().remaining()
    }
    /// No space left in the current container.
    fn ui_is_full(&mut self) -> bool {
        self.ui_current().is_full()
    }
    /// The axis along which the elements of the current container follow each other.
    fn ui_axis(&mut self) -> UiAxis {
        self.ui_current().axis
    }
    /// Changes the axis of the current container, for the next elements.
    fn ui_set_axis(&mut self, axis: UiSeparatorAxis) -> &mut Self {
        let current = self.ui_current();
        let axis = axis.resolve(current.rect.size, current.axis);
        self.with_ui(|ui| ui.layout.containers.last_mut().map(|container| container.axis = axis));
        self
    }
    /// Leaves an empty space along the axis of the current container.
    fn ui_space(&mut self, length: UiFloat) -> &mut Self {
        let length = self.ui_world(&length);
        self.ui_current();
        self.with_ui(|ui| ui.layout.containers.last_mut().map(|container| container.space(length)));
        self
    }

    // The next element.

    /// The id of the next element is made from `hint`, instead of from its index in its container: it is kept when the elements
    /// before it change. `ui.ui_id("settings").ui_button("Settings")`.
    fn ui_id(&mut self, hint: impl Hash) -> &mut Self {
        let hint = UiID::hash_hint(&hint);
        self.with_ui(|ui| ui.layout.next.id = Some(hint));
        self
    }
    /// The name of the presentation of the next element. Unlike an id, several elements can share it. It only remembers the
    /// concept of the element ([`UiMemory::concepts`]): the engine finds the presentation in a file, see `ui_named`.
    fn ui_name(&mut self, name: &str) -> &mut Self {
        let name = UiID::hash_hint(name);
        self.with_ui(|ui| ui.layout.next.name = Some(name));
        self
    }
    /// The look of the next element, stronger than the one asked by the code or by the style:
    /// `ui.ui_set_look(UiChoiceLook::Combo).ui_choice(&mut difficulty, CHOICES)`.
    fn ui_set_look(&mut self, look: impl Into<UiLookPatch>) -> &mut Self {
        let look = look.into();
        self.with_ui(|ui| ui.layout.next.look = look);
        self
    }
    /// The look of the next element: the one asked for it ([`Self::ui_set_look`]), else by the `code`, else by the style
    /// ([`UiStyle::look`]). Called by an element before it takes its space.
    fn ui_look_of<L: UiLookKind>(&mut self, code: Option<L>) -> L {
        self.with_ui(|ui| {
            if let Some(name) = ui.layout.next.name {
                ui.memory.concepts.insert(name, L::CONCEPT);
            }
            L::asked(&ui.layout.next.look).or(code).unwrap_or_else(|| L::of(&ui.style().look))
        })
    }
    /// The id the next element will have.
    fn ui_next_id(&mut self) -> UiID {
        let container = self.ui_current();
        self.with_ui(|ui| match ui.layout.next.id {
            Some(hint) => container.id.child_hint(hint),
            None => container.id.child(container.children),
        })
    }
    /// Places the next element by hand, from the bottom left corner of the current container (in the axes of the world), instead
    /// of the automatic layout. It doesn't take space in the container. `None`: back to the automatic layout.
    fn ui_set_next(&mut self, rect: impl Into<Option<UiRect>>) -> &mut Self {
        let rect = rect.into().map(|rect| {
            let origin = self.ui_current().rect.pos;
            let rect = self.ui_world(&rect);
            Rect2::new(origin + rect.pos, rect.size)
        });
        self.ui_set_next_world(rect)
    }
    /// [`Self::ui_set_next`] with a rectangle of the world.
    fn ui_set_next_world(&mut self, rect: Option<Rect2>) -> &mut Self {
        self.with_ui(|ui| ui.layout.next.rect = rect);
        self
    }
    /// Places the next element exactly in `rect`, without its made margin: an element inside another one.
    fn ui_place_next(&mut self, rect: Rect2) -> &mut Self {
        self.with_ui(|ui| {
            ui.layout.next.rect = Some(rect);
            ui.layout.next.margin_coef = Some(0.);
        });
        self
    }
    /// The size of the next element, instead of the one it asks for. A side of `0` takes all the remaining space on this side.
    fn ui_set_next_size(&mut self, size: impl Into<Option<UiVec>>) -> &mut Self {
        let size = size.into();
        self.with_ui(|ui| ui.layout.next.size = size);
        self
    }
    /// Adds `margin` on each side of the next element, to its made margin ([`UiStyle::margin`]).
    fn ui_margin(&mut self, margin: UiFloat) -> &mut Self {
        self.ui_margin_xy(UiVec::splat(margin))
    }
    /// Adds `margin.x` on the left and on the right of the next element, and `margin.y` on the top and on the bottom.
    fn ui_margin_xy(&mut self, margin: UiVec) -> &mut Self {
        self.with_ui(|ui| {
            let next = &mut ui.layout.next.margin;
            *next = UiVec::new(next.x + margin.x, next.y + margin.y);
        });
        self
    }
    /// Multiplies the made margin of the next element by `coef`, instead of [`UiStyle::margin_coef`]: `0` removes it.
    fn ui_set_margin_coef(&mut self, coef: float) -> &mut Self {
        self.with_ui(|ui| ui.layout.next.margin_coef = Some(coef));
        self
    }
    /// Where the next element goes in its space when it is smaller: centered, on the left...
    fn ui_align(&mut self, align: UiAlign) -> &mut Self {
        self.with_ui(|ui| ui.layout.next.align = Some(align));
        self
    }
    /// The next element goes at the end of the container (at the bottom, or on the right), instead of after the previous
    /// elements: a status bar, a button "Quit" at the bottom of a menu. The next ones at the end go before it.
    fn ui_at_end(&mut self) -> &mut Self {
        self.with_ui(|ui| ui.layout.next.at_end = true);
        self
    }
    /// Leaves an empty space until only `keep` is left in the container, along its axis: the next elements, `keep` long, are at
    /// its end. See also [`Self::ui_at_end`].
    fn ui_spacer(&mut self, keep: UiFloat) -> &mut Self {
        let keep = self.ui_world(&keep);
        let current = self.ui_current();
        let left = current.axis.of(current.remaining().size);
        self.with_ui(|ui| ui.layout.containers.last_mut().map(|container| container.space((left - keep).max(0.))));
        self
    }

    // The focus.

    /// The focused element: the one `Enter` clicks, or the text input that takes the keys.
    fn ui_focus(&mut self) -> Option<UiID> {
        self.with_ui(|ui| ui.memory.focus)
    }
    /// Focuses an element (ex: the id of a [`UiTextInput`], in its [`UiOutput`]), or removes the focus with `None`.
    fn ui_set_focus(&mut self, id: Option<UiID>) -> &mut Self {
        self.with_ui(|ui| match id {
            Some(id) => ui.memory.focus = Some(id),
            None => ui.memory.unfocus(),
        });
        self
    }
    /// Goes in `direction` at the next frame, as with its key ([`UiNavigation::directions`]): the focus moves, or the focused element
    /// changes (a slider, a carousel...).
    fn ui_navigate(&mut self, direction: UiDirection) -> &mut Self {
        self.with_ui(|ui| ui.memory.navigate_to(direction));
        self
    }
    /// The device used last: to show the prompt of the right one ([`UiInputIcon::prompt`]).
    fn ui_device(&mut self) -> UiDevice {
        self.with_ui(|ui| ui.memory.device)
    }

    // Over the rest.

    /// Shows `text` next to the cursor when the element `id` stays hot for a moment ([`UiPopupStyle::tooltip_delay`]): after
    /// it, with the id in its output. `ui.ui_tooltip(ui.ui_button("Save").id, "Ctrl + S")`.
    fn ui_tooltip<T: UiFormat>(&mut self, id: UiID, text: T) -> &mut Self {
        let delay = self.ui_style().popup.tooltip_delay;
        let shown = self.with_ui(|ui| {
            let memory = &ui.memory;
            let visible = memory.time - memory.hot_since - delay;
            (memory.hot == Some(id) && visible >= 0. && memory.active.is_none()).then_some((memory.input.cursor.unwrap_or_default(), visible))
        });
        if let Some((at, visible)) = shown {
            let text = self.ui_str(text);
            self.with_ui(|ui| {
                let text = ui.text.get(&text).to_string();
                ui.memory.tooltip = Some(UiTooltip { text, at, visible });
            });
        }
        self
    }
    /// Shows a short message in a corner for a moment ([`UiPopupStyle::toast_time`]): ex: "Saved". The bar at its bottom shrinks with
    /// the time it still stays.
    fn ui_toast<T: UiFormat>(&mut self, text: T) -> &mut Self {
        let duration = self.ui_style().popup.toast_time;
        let text = self.ui_str(text);
        self.with_ui(|ui| {
            let text = ui.text.get(&text).to_string();
            let since = ui.memory.time;
            ui.memory.toasts.push(UiToast { text, since, duration });
        });
        self
    }
    /// Puts a text in the clipboard of the platform: taken by the drawer at the next frame ([`UiState::take_clipboard`]).
    fn ui_set_clipboard(&mut self, text: String) -> &mut Self {
        self.with_ui(|ui| ui.memory.clipboard = Some(text));
        self
    }
    /// Ends a frame: draws over the rest what must be on top (the popups, the tooltip, the toasts, the focus, what is dragged).
    /// `hexga_engine` calls it after the frame of the app: else, call it after the ui of the frame.
    fn ui_end_frame(&mut self) {
        draw_overlays(self);
    }

    // The elements.

    /// Takes the space of an element in the current container: what was asked for it ([`UiNext`]) is used, then forgotten.
    ///
    /// Its margin is `UiStyle::margin * margin_coef + the margin asked for it`. A side of `0` takes all the remaining space on this
    /// side.
    fn ui_alloc(&mut self, size: UiVec) -> UiAlloc {
        self.ui_alloc_exact(size, Vector2::splat(false))
    }
    /// [`Self::ui_alloc`], but a side of `0` where `exact` is `true` stays `0` (the element only takes its margin there), instead
    /// of taking all the remaining space: for a size measured from the style or the content (a line of `0`, an empty text...),
    /// not asked. A size asked with [`Self::ui_set_next_size`] is never exact.
    fn ui_alloc_exact(&mut self, size: UiVec, exact: Vector2<bool>) -> UiAlloc {
        let container = self.ui_current();
        let style = self.ui_style();
        let next = self.with_ui(|ui| std::mem::take(&mut ui.layout.next));
        let exact = if next.size.is_some() { Vector2::splat(false) } else { exact };
        let size = self.ui_world(&next.size.unwrap_or(size));
        let coef = next.margin_coef.unwrap_or(style.margin_coef);
        let margin = self.ui_world(&UiVec::new(style.margin.x * coef + next.margin.x, style.margin.y * coef + next.margin.y));
        let with_margin = |wanted: float, margin: float, exact: bool| if wanted > 0. || exact { wanted.max(0.) + margin * 2. } else { 0. };
        let (id, outer) = self.with_ui(|ui| {
            let container = ui.layout.containers.last_mut().expect("the root container");
            let id = match next.id {
                Some(hint) => container.id.child_hint(hint),
                None => container.id.child(container.children),
            };
            container.children += 1;
            let wanted = vec2(with_margin(size.x, margin.x, exact.x), with_margin(size.y, margin.y, exact.y));
            // With an alignment, a measured side takes all the room across the container (and along it, on top of the others),
            // and the element is placed in it: a text centered in a column, or over an image.
            let room = match (next.align, container.flow, container.cells) {
                (Some(_), UiFlow::Stack, None) => Vector2::splat(false),
                (Some(_), UiFlow::Line, None) => match container.axis {
                    UiAxis::X => Vector2::new(exact.x, false),
                    UiAxis::Y => Vector2::new(false, exact.y),
                },
                _ => exact,
            };
            // The sides that take all the room ask for nothing.
            let asked = vec2(if room.x == exact.x { wanted.x } else { 0. }, if room.y == exact.y { wanted.y } else { 0. });
            let outer = match next.rect {
                Some(rect) => rect,
                None if next.at_end => container.alloc_end(asked, room),
                None => container.alloc_exact(asked, room),
            };
            let outer = match next.align {
                Some(align) if room != exact && next.rect.is_none() => {
                    let measured = vec2(if exact.x { wanted.x } else { outer.size.x }, if exact.y { wanted.y } else { outer.size.y });
                    align.place(outer, measured)
                }
                _ => outer,
            };
            (id, outer)
        });
        let rect = outer.crop_margin_intersect(margin);
        UiAlloc { id, outer, rect, clip: self.ui_clip_of(rect, container.clip), align: next.align }
    }
    /// [`Self::ui_alloc`] with a size in the world.
    fn ui_alloc_world(&mut self, size: Vec2) -> UiAlloc {
        self.ui_alloc(UiFloat::value_vec(size))
    }
    /// The state of an element that doesn't read the input: since when it is visible.
    fn ui_look(&mut self, alloc: &UiAlloc) -> UiLook {
        self.with_ui(|ui| ui.memory.see(alloc.id))
    }
    /// The element reads the input: it can be the hot one (under the cursor), and the active one (held down). The events over it
    /// that it senses are consumed until the next frame.
    fn ui_interact(&mut self, alloc: &UiAlloc, sense: UiSense) -> UiInteraction {
        let hover_time = self.ui_style().hover_time;
        let rect = alloc.clip_rect();
        self.with_ui(|ui| ui.memory.interact(alloc.id, rect, sense, hover_time))
    }
    /// What the fingers do over the element `id` in this frame, in the current world: they scroll it (if it senses it:
    /// [`UiSense::pan`]), zoom and rotate it ([`UiSense::zoom`]). `None` when they don't.
    ///
    /// ```ignore
    /// let interaction = ui.ui_interact(&alloc, UiSense::SCROLL.with_pan(UiFingerAxes::Vertical));
    /// if let Some(gesture) = ui.ui_gesture(alloc.id) {
    ///     offset += gesture.scroll.y;
    /// }
    /// ```
    fn ui_gesture(&mut self, id: UiID) -> Option<UiGesture> {
        let gesture = self.with_ui(|ui| ui.memory.gesture(id))?;
        let pos = self.ui_pixel_to_world(gesture.pos);
        Some(UiGesture { pos, scroll: pos - self.ui_pixel_to_world(gesture.pos - gesture.scroll), ..gesture })
    }
    /// Clips what is drawn to `clip`, in pixels, until the scope is dropped: ex: [`UiAlloc::clip`].
    fn ui_clip(&mut self, clip: Rect2i) -> UiScope<'_, Self> {
        self.push_scissor(clip);
        UiScope { drawer: self, id: UiID::ROOT, rect: Rect2::ZERO, container: false, scissor: true, on_end: None }
    }
    /// The size of a text of this kind, in the world.
    fn ui_text_size(&mut self, text: &str, kind: UiTextKind) -> Vec2 {
        let size = self.ui_style().text.size(kind);
        let size = self.ui_world(&size);
        self.text_size(text, size)
    }

    // The containers.

    /// A container in the next space of this size: its elements follow each other along `axis`, clipped to it, until the scope
    /// is dropped. A side of `0` takes all the remaining space on this side.
    fn ui_container(&mut self, size: UiVec, axis: UiSeparatorAxis) -> UiScope<'_, Self> {
        let alloc = self.ui_alloc(size);
        self.ui_container_in(&alloc, axis)
    }
    /// A container in a space taken with [`Self::ui_alloc`], with its id: its elements follow each other along `axis`.
    fn ui_container_in(&mut self, alloc: &UiAlloc, axis: UiSeparatorAxis) -> UiScope<'_, Self> {
        let current = self.ui_current();
        let container = UiContainer::new(alloc.id, alloc.rect, axis.resolve(alloc.rect.size, current.axis), current.y_up, alloc.clip);
        self.ui_push_container(container)
    }
    /// The elements go in `container` until the scope is dropped, clipped to it.
    fn ui_push_container(&mut self, container: UiContainer) -> UiScope<'_, Self> {
        self.with_ui(|ui| ui.layout.containers.push(container));
        self.push_scissor(container.clip);
        UiScope { drawer: self, id: container.id, rect: container.rect, container: true, scissor: true, on_end: None }
    }
    /// A grid in the next space of this size: its elements fill cells of `cell`, one row after the other, from the top left.
    fn ui_grid(&mut self, size: UiVec, cell: UiVec) -> UiScope<'_, Self> {
        let alloc = self.ui_alloc(size);
        let cell = self.ui_world(&cell);
        let current = self.ui_current();
        let container = UiContainer::new(alloc.id, alloc.rect, UiAxis::Y, current.y_up, alloc.clip).with_cells(cell);
        self.ui_push_container(container)
    }
    /// A [`Self::ui_container`] with a background, and a padding ([`UiStyle::padding`]). The clicks on it are for the ui.
    fn ui_panel(&mut self, size: UiVec, axis: UiSeparatorAxis) -> UiScope<'_, Self> {
        let alloc = self.ui_alloc(size);
        self.ui_panel_in(&alloc, axis)
    }
    /// A [`Self::ui_panel`] in a space taken with [`Self::ui_alloc`].
    fn ui_panel_in(&mut self, alloc: &UiAlloc, axis: UiSeparatorAxis) -> UiScope<'_, Self> {
        self.ui_interact(alloc, UiSense::BLOCK);
        if alloc.is_visible() {
            let mut clip = self.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| theme.panel(ui, style, alloc.rect));
        }
        let padding = self.ui_style().padding;
        let padding = self.ui_world(&UiVec::splat(padding));
        let inner = alloc.rect.crop_margin_intersect(padding);
        let clip = self.ui_clip_of(inner, alloc.clip);
        self.ui_container_in(&UiAlloc { rect: inner, clip, ..*alloc }, axis)
    }
    /// The content of an element: a container in its space, with its id, where its parts are placed with [`Self::ui_place_next`].
    fn ui_inside(&mut self, alloc: &UiAlloc) -> UiScope<'_, Self> {
        self.ui_container_in(alloc, UiSeparatorAxis::Current)
    }

    // Drawing.

    /// Draws `shape` with this color, then the color is back.
    fn ui_fill<S: Drawable<Self> + ?Sized>(&mut self, shape: &S, color: Color) -> S::Output {
        self.push_color(color);
        let output = shape.draw_in(self);
        self.pop_color();
        output
    }
    /// Draws an element (see [`UiElement`]). The same as `element.draw_in(ui)`.
    fn ui_add<E: Drawable<Self>>(&mut self, element: E) -> E::Output {
        element.draw_in(self)
    }
    /// Draws the element if `enabled`. Otherwise, its space is still taken, and nothing is drawn.
    fn ui_enable<E: UiElement<Self>>(&mut self, enabled: bool, element: E) -> Option<E::Output> {
        if enabled {
            Some(element.draw_in(self))
        } else {
            let size = element.ui_size(self);
            self.ui_alloc(size);
            None
        }
    }

    // The common elements.

    /// A [`UiText`].
    fn ui_text<T: UiFormat>(&mut self, text: T) -> UiOutput<Option<String>> {
        self.ui_add(UiText::new(text))
    }
    /// A [`UiText`] of the kind [`UiTextKind::Title`].
    fn ui_title<T: UiFormat>(&mut self, text: T) -> UiOutput<Option<String>> {
        self.ui_add(UiText::title(text))
    }
    /// A [`UiText`] in markdown, with links to click ([`UiText::markdown`]): gives the link clicked in it
    /// ([`UiOutput::clicked_link`]).
    fn ui_markdown<T: UiFormat>(&mut self, text: T) -> UiOutput<Option<String>> {
        self.ui_add(UiText::markdown(text))
    }
    /// A [`UiButton`] with a text.
    fn ui_button<T: UiFormat>(&mut self, text: T) -> UiOutput<UiInteraction> {
        let text = self.ui_str(text);
        self.ui_add(UiButton::new(UiText::new(text)))
    }
    /// A [`UiCheckbox`] with a label, that changes `checked` when clicked. Gives `true` when it changed.
    fn ui_checkbox<T: UiFormat>(&mut self, checked: &mut bool, label: T) -> UiOutput<bool> {
        let label = self.ui_str(label);
        let output = self.ui_add(UiCheckbox::new(*checked).with_text(label));
        *checked = output.value.checked;
        output.map(|toggled| toggled.changed)
    }
    /// A [`UiToggleLook::Switch`] with a label, that changes `on` when clicked. Gives `true` when it changed.
    fn ui_switch<T: UiFormat>(&mut self, on: &mut bool, label: T) -> UiOutput<bool> {
        let label = self.ui_str(label);
        let output = self.ui_add(UiCheckbox::new(*on).with_text(label).with_look(UiToggleLook::Switch));
        *on = output.value.checked;
        output.map(|toggled| toggled.changed)
    }
    /// A [`UiRadio`] with a label, that selects `value` in `selected` when clicked. Gives `true` when it changed.
    fn ui_radio<T: PartialEq + Clone, L: UiFormat>(&mut self, selected: &mut T, value: T, label: L) -> UiOutput<bool> {
        let label = self.ui_str(label);
        let output = self.ui_add(UiRadio::new(value, selected.clone()).with_text(label));
        let changed = output.value != *selected;
        *selected = output.value.clone();
        output.map(|_| changed)
    }
    /// A [`UiChoice`]: `state` is what is picked in `choices`, one `T`, an `Option<T>`, a `Vec<T>`... Shown like the style says
    /// ([`UiLooks::choice`]): radios, tabs, a combo box... Gives `true` when it changed.
    fn ui_choice<T, L: std::fmt::Display, S: UiPick<T>>(&mut self, state: &mut S, choices: &[(T, L)]) -> UiOutput<bool> {
        UiChoice::new(choices).show(self, state)
    }
    /// A [`Self::ui_choice`] shown with `look`.
    fn ui_radios<T, L: std::fmt::Display, S: UiPick<T>>(&mut self, state: &mut S, choices: &[(T, L)], look: UiChoiceLook) -> UiOutput<bool> {
        UiChoice::new(choices).with_look(look).show(self, state)
    }
    /// Some [`UiSections`]: `state` is what is open in `sections`, and `content` draws an open one. Shown like the style says
    /// ([`UiLooks::sections`]): collapsing headers, tabs, a list on the left... Gives `true` when it changed.
    fn ui_sections<T, L: std::fmt::Display, S: UiPick<T>>(&mut self, state: &mut S, sections: &[(T, L)], content: impl FnMut(&mut Self, &T)) -> UiOutput<bool> {
        UiSections::new(sections).show(self, state, content)
    }
    /// A [`UiCollapsing`] with a text: its content is in the scope while `open`.
    fn ui_collapsing<T: UiFormat>(&mut self, label: T, open: &mut bool) -> Option<UiScope<'_, Self>> {
        let label = self.ui_str(label);
        UiCollapsing::new(UiText::new(label)).with_indent(false).show(self, open)
    }
    /// A [`UiCollapsing`] of an accordion: the part `index` is open when `open` is `Some(index)`. Opening it closes the others.
    ///
    /// ```ignore
    /// for (i, (title, text)) in parts.iter().enumerate() {
    ///     if let Some(mut content) = ui.ui_accordion(&mut open, i, title) {
    ///         content.ui_text(text);
    ///     }
    /// }
    /// ```
    fn ui_accordion<T: UiFormat>(&mut self, open: &mut Option<usize>, index: usize, label: T) -> Option<UiScope<'_, Self>> {
        let mut is_open = *open == Some(index);
        let label = self.ui_str(label);
        let scope = UiCollapsing::new(UiText::new(label)).with_indent(false).show(self, &mut is_open);
        if is_open {
            *open = Some(index);
        } else if *open == Some(index) {
            *open = None;
        }
        scope
    }

    // The containers.

    /// Scrolls any content on both axes, in the next space of this size: the wheel (`Shift` for the other axis), a finger, and the bars
    /// on the sides when the content is bigger. The next elements go in it until the scope is dropped. Its content is measured
    /// at each frame.
    fn ui_scroll_area(&mut self, size: UiVec) -> UiScope<'_, Self> {
        scroll_area(self, size)
    }
    /// Two parts side by side along `axis` (the first one on the left, or at the top), in the next space of this size, separated
    /// by a bar dragged to change `part`: the share of the first one, from `0` to `1`. Gives their spaces, for
    /// [`Self::ui_container_in`] or [`Self::ui_panel_in`].
    fn ui_splitter(&mut self, size: UiVec, axis: UiSeparatorAxis, part: &mut float) -> [UiAlloc; 2] {
        splitter(self, size, axis, part)
    }
    /// A [`UiDock`] in all the room left: its tabs in splits that are resized, moved by their title, and detached in windows,
    /// like in an IDE. `content` draws the shown tab of each leaf. Draw it after the rest: its windows are over it.
    fn ui_dock<T: UiFormat + Hash>(&mut self, dock: &mut UiDock<T>, content: impl FnMut(&mut Self, &mut T)) {
        dock.show(self, UiVec::ZERO, content)
    }
    /// A border with a title, around the next elements until the scope is dropped: to group them.
    fn ui_group_box<T: UiFormat>(&mut self, size: UiVec, title: T) -> UiScope<'_, Self> {
        group_box(self, size, title)
    }
    /// A container in the next space of this size, with its elements placed by `flow`: going to the next line when the line is
    /// full ([`UiFlow::WRAP`]: tags, chips), on top of each other ([`UiFlow::Stack`]: a text over an image), or in the columns of
    /// a masonry ([`UiFlow::masonry`]: a Pinterest grid).
    fn ui_flow(&mut self, size: UiVec, flow: UiFlow) -> UiScope<'_, Self> {
        let alloc = self.ui_alloc(size);
        let current = self.ui_current();
        let axis = match flow {
            UiFlow::Wrap { .. } => UiAxis::X,
            _ => UiAxis::Y,
        };
        self.ui_push_container(UiContainer::new(alloc.id, alloc.rect, axis, current.y_up, alloc.clip).with_flow(flow))
    }
    /// A container at `ratio` (its width divided by its height), as big as it fits in the next space of this size, placed with
    /// `align`: a screen of a game in the ui.
    fn ui_aspect_ratio(&mut self, size: UiVec, ratio: float, align: UiAlign) -> UiScope<'_, Self> {
        aspect_ratio(self, size, ratio, align)
    }
    /// A bar across the current container, its elements side by side: a toolbar here, or a status bar at the end of the
    /// container (`at_end`). A button takes all the room left in a row: give it a size (`bar.ui_set_next_size(...)`).
    fn ui_bar(&mut self, at_end: bool) -> UiScope<'_, Self> {
        bar(self, at_end)
    }
    /// A panel that slides in from a side of the current container while `open`, `size` wide, over the rest: draw it last.
    /// `Escape` (or `East`) hides it.
    fn ui_side_panel(&mut self, side: UiSide, size: UiFloat, open: &mut bool) -> Option<UiScope<'_, Self>> {
        side_panel(self, side, size, open)
    }
    /// A row of a property grid: its name on the left ([`UiListStyle::label`] of the width), and its value in the scope, on the
    /// right (an input with a size of `0` takes all the space).
    fn ui_property<T: UiFormat>(&mut self, name: T) -> UiScope<'_, Self> {
        property(self, name)
    }
    /// Darkens the whole screen, and blocks the clicks on what is behind: draw it just before a modal window.
    fn ui_dim(&mut self, amount: float) -> &mut Self {
        dim(self, amount);
        self
    }

    /// A small badge on the top right corner of an element (its [`UiOutput::rect`]): a number (unread messages), or a dot
    /// with an empty text.
    fn ui_badge<T: UiFormat>(&mut self, element: Rect2, text: T) -> &mut Self {
        badge(self, element, text);
        self
    }
    /// A [`UiNumber`] shown with `max` stars to click ([`UiNumberLook::Stars`]), to give a score: `value` of them are filled. Gives `true` when it changed.
    fn ui_rating(&mut self, value: &mut u32, max: u32) -> UiOutput<bool> {
        let output = self.ui_add(UiNumber::new(*value as float).with_range(0., max as float).with_continuity(Continuity::Discrete).with_look(UiNumberLook::Stars));
        *value = output.value.value as u32;
        output.map(|edited| edited.changed)
    }
    /// A path of parts to click (`Folder > Sub > File`), to go back to a parent: gives the index of the part clicked.
    fn ui_breadcrumb<T: std::fmt::Display>(&mut self, parts: &[T]) -> UiOutput<Option<usize>> {
        breadcrumb(self, parts)
    }
    /// The steps of a process (a wizard), `current` highlighted, the ones before it done: gives the step done clicked, to go
    /// back to it.
    fn ui_stepper<T: std::fmt::Display>(&mut self, steps: &[T], current: usize) -> UiOutput<Option<usize>> {
        stepper(self, steps, current)
    }
    /// Pages shown one at a time, in the next space of this size: `pages` is their number, or their names (`&["Shop", "Map"]`),
    /// shown over their dots. The content of the page goes in the scope: `match page { ... }`.
    ///
    /// `page` is changed by a click on a side (at any height), on a dot, by a swipe, and when it is focused (a click focuses it) by
    /// the directions left and right: the keys of [`UiNavigation::directions`], or a gamepad.
    fn ui_carousel(&mut self, size: UiVec, page: &mut usize, pages: impl UiPages) -> UiScope<'_, Self> {
        carousel(self, size, page, &pages)
    }
    /// A text at `pos` (in the world) that rises and fades out during `duration`, `age` after it appeared: damage, points. Keep
    /// its age.
    fn ui_floating_text<T: UiFormat>(&mut self, pos: Vec2, text: T, age: Duration, duration: Duration) -> &mut Self {
        floating_text(self, pos, text, age, duration);
        self
    }

    /// The editor of `value`, named `name` ([`UiInspect`]). Gives `true` when it changed.
    fn ui_inspect<T: UiInspect + ?Sized>(&mut self, value: &mut T, name: &str) -> bool {
        value.ui_inspect(self, name)
    }
    /// The fields of `value` in a tree named `name`, each one with its editor, from its serde serialization
    /// ([`UiSerdeInspector`]): an edit is applied when the value deserializes with it. Gives `true` when it changed.
    #[cfg(feature = "serde")]
    fn ui_serde<T: serde::Serialize + serde::de::DeserializeOwned>(&mut self, value: &mut T, name: &str) -> bool {
        UiSerdeInspector::new(name).show(self, value)
    }
    /// A view of another world in the next space of this size, seen by `camera`: dragged, it moves; the wheel zooms at the
    /// cursor. Two fingers zoom it, and rotate it if it has a [`UiCamera::rotation`]. The next elements are drawn in its world until the scope is dropped (a scene, a map, a render target as an
    /// image...).
    fn ui_viewport(&mut self, size: UiVec, camera: &mut UiCamera) -> UiScope<'_, Self> {
        viewport(self, size, camera)
    }

    /// A [`UiProgressBar`] filled up to `value`, between `0` and `1`.
    fn ui_progress_bar(&mut self, value: float) -> UiOutput {
        self.ui_add(UiProgressBar::new(value))
    }
    /// A [`UiSeparator`].
    fn ui_separator(&mut self) -> UiOutput {
        self.ui_add(UiSeparator::new())
    }
    /// A [`UiArea`]: a panel between a minimum and a maximum size, that can be resized. The next elements go in it until the
    /// scope is dropped.
    fn ui_area<'a>(&'a mut self, area: &UiArea) -> UiScope<'a, Self> {
        area.show(self)
    }
    /// A [`UiWindow`] over the rest, while `open`: it can be moved by its title bar, and closed. The next elements go in it until
    /// the scope is dropped. Draw it last: it is on top.
    fn ui_window<C: Drawable<Self>>(&mut self, window: &UiWindow<C>, open: &mut bool) -> Option<UiScope<'_, Self>> {
        window.show(self, open)
    }
    /// A [`UiScrollList`]: `item` draws the element of this index in its slot, only for the visible ones.
    fn ui_scroll_list<I: IntoIterator + Clone, O>(&mut self, list: &UiScrollList<I>, item: impl FnMut(&mut Self, usize, I::Item) -> O) -> UiOutput<Vec<(usize, O)>> {
        list.show(self, item)
    }
    /// A [`UiTextInput`] on one line, that edits `text`.
    fn ui_text_input(&mut self, text: &mut String) -> UiOutput<UiTextEdited> {
        UiTextInput::new().show(self, text)
    }
    /// A [`UiNumber`] within the range's hard limits, shown like the style says ([`UiLooks::number`]): a field to drag or to type
    /// in, a slider, a knob... Shared with sliders through [`UiRangeSource`].
    fn ui_number(&mut self, value: &mut float, range: impl UiRangeSource) -> UiOutput<bool> {
        let bounds = range.bounds();
        let output = self.ui_add(UiNumber::new(*value).with_range(bounds.min, bounds.max));
        *value = output.value.value;
        output.map(|edited| edited.changed)
    }
    /// A [`UiColorButton`] that changes `color` with a picker in a popup. Gives `true` when it changed.
    fn ui_color(&mut self, color: &mut Color) -> UiOutput<bool> {
        let output = self.ui_add(UiColorButton::new(*color));
        let changed = output.value != *color;
        *color = output.value;
        output.map(|_| changed)
    }
    /// A slider using range endpoints. `&mut range` also shows editable bounds; [`UiRange`] keeps them inside hard limits.
    fn ui_slider(&mut self, value: &mut float, mut range: impl UiRangeSource) -> UiOutput<bool> {
        if !range.is_editable() {
            let bounds = range.bounds();
            let output = self.ui_add(UiNumber::new(*value).with_range(bounds.ui_min, bounds.ui_max).with_look(UiNumberLook::Slider));
            *value = output.value.value;
            return output.map(|slid| slid.changed);
        }
        let old_bounds = range.bounds();
        let style = self.ui_style();
        let height = if self.ui_axis() == UiAxis::X { UiFloat::ZERO } else { UiFloat::value(self.ui_world(&style.slider.size.y).max(self.ui_world(&style.field.size.y))) };
        self.ui_set_margin_coef(0.);
        let mut row = self.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
        let bounds = crate::ui_range::edit_range_bounds(&mut *row, &mut range);
        row.ui_id("value").ui_set_next_size(UiVec::ZERO);
        let output = row.ui_slider(value, bounds.ui_min..=bounds.ui_max);
        UiOutput::new(output.value || bounds != old_bounds, row.id(), row.rect())
    }
    /// A two-thumb slider. An overlapping pair selects its thumb from the first direction of movement.
    fn ui_range_slider(&mut self, low: &mut float, high: &mut float, mut range: impl UiRangeSource) -> UiOutput<bool> {
        if !range.is_editable() {
            let bounds = range.bounds();
            let slider = UiSlider::range(*low, *high, bounds.ui_min, bounds.ui_max);
            let slider = if self.ui_axis() == UiAxis::X { slider.with_size(UiVec::ZERO) } else { slider };
            let output = self.ui_add(slider);
            (*low, *high) = (output.value.value, output.value.end);
            return output.map(|slid| slid.changed);
        }
        let old_bounds = range.bounds();
        let style = self.ui_style();
        let height = if self.ui_axis() == UiAxis::X { UiFloat::ZERO } else { UiFloat::value(self.ui_world(&style.slider.size.y).max(self.ui_world(&style.field.size.y))) };
        self.ui_set_margin_coef(0.);
        let mut row = self.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
        let bounds = crate::ui_range::edit_range_bounds(&mut *row, &mut range);
        row.ui_id("value").ui_set_next_size(UiVec::ZERO);
        let output = row.ui_range_slider(low, high, bounds.ui_min..=bounds.ui_max);
        UiOutput::new(output.value || bounds != old_bounds, row.id(), row.rect())
    }
    /// An editor followed by a small reset arrow. The default belongs to the caller, so any editable value can use it.
    fn ui_resettable<T: Clone + PartialEq>(&mut self, value: &mut T, default: T, edit: impl FnOnce(&mut Self, &mut T) -> UiOutput<bool>) -> UiOutput<bool> {
        let old = value.clone();
        let style = self.ui_style();
        let button = UiButton::new(UiText::new("")).ui_size(self);
        let height = if self.ui_axis() == UiAxis::X { UiFloat::ZERO } else { UiFloat::value(self.ui_world(&style.field.size.y).max(self.ui_world(&button).y) + self.ui_world(&style.margin.y) * style.margin_coef * 2.) };
        self.ui_set_margin_coef(0.);
        let mut row = self.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
        let side = UiFloat::value(row.rect().size.y);
        row.ui_id("reset").ui_at_end().ui_set_margin_coef(0.).ui_set_next_size(UiVec::new(side, UiFloat::ZERO));
        let reset = row.ui_add(UiButton::new(UiText::new("")));
        if reset.is_clicked() {
            *value = default;
        }
        let (look, rect, y_up) = (reset.value.look, reset.rect, row.ui_current().y_up);
        row.ui_paint(|_, ui, style| paint_reset_arrow(ui, rect, y_up, style.color.text_dim.lerp(style.color.text, look.hover)));
        row.ui_id("editor").ui_set_next_size(UiVec::ZERO);
        edit(&mut *row, value);
        UiOutput::new(*value != old, row.id(), row.rect())
    }
    /// A slider with a reset arrow restoring `default`.
    fn ui_slider_default(&mut self, value: &mut float, range: impl UiRangeSource, default: float) -> UiOutput<bool> {
        self.ui_resettable(value, default, |ui, value| ui.ui_slider(value, range))
    }
    /// A [`UiComboBox`] of `choices`, that changes the index `selected`. Gives `true` when it changed.
    fn ui_combo_box<T: std::fmt::Display>(&mut self, selected: &mut usize, choices: &[T]) -> UiOutput<bool> {
        let output = self.ui_add(UiComboBox::new(*selected, choices));
        let changed = output.value != *selected;
        *selected = output.value;
        output.map(|_| changed)
    }
    /// Some [`UiActions`], shown like the style says ([`UiLooks::actions`]): buttons, a list, a `...` button, a radial menu... Gives
    /// the one chosen.
    fn ui_actions<'a>(&mut self, items: &'a [UiMenuItem<'a>]) -> Option<&'a UiMenuItem<'a>> {
        self.ui_add(UiActions::new(items)).value
    }
    /// A bar of menus (`File`, `Edit`...), all the width of the current container: each one opens its [`UiMenuItem`]s in a popup.
    /// Gives the item chosen.
    ///
    /// ```ignore
    /// const FILE: &[UiMenuItem] = &[UiMenuItem::new("Open").with_shortcut("Ctrl+O"), UiMenuItem::SEPARATOR, UiMenuItem::new("Quit")];
    /// const EDIT: &[UiMenuItem] = &[UiMenuItem::new("Undo"), UiMenuItem::new("Redo")];
    /// match ui.ui_menu_bar(&[("File", FILE), ("Edit", EDIT)]).map(|item| item.label) {
    ///     Some("Quit") => quit(),
    ///     _ => {}
    /// }
    /// ```
    fn ui_menu_bar<'a>(&mut self, menus: &'a [(&'a str, &'a [UiMenuItem<'a>])]) -> Option<&'a UiMenuItem<'a>> {
        menu_bar(self, menus.len(), |index| (menus[index].0, menus[index].1, true)).value.chosen
    }
    /// The [`UiMenuItem`]s in a popup at the cursor, opened by a click with the other button (the right one, or a long touch) on
    /// the element of `interaction`. Gives the item chosen: `ui.ui_context_menu(&ui.ui_button("File").value, ITEMS)`.
    fn ui_context_menu<'a>(&mut self, interaction: &UiInteraction, items: &'a [UiMenuItem<'a>]) -> Option<&'a UiMenuItem<'a>> {
        context_menu(self, interaction, items)
    }
    /// A [`UiFloating`] content while `open`, shown like the style says ([`UiLooks::floating`]): a window, a side panel... Draw it
    /// last.
    fn ui_floating<T: UiFormat>(&mut self, title: T, open: &mut bool) -> Option<UiScope<'_, Self>> {
        UiFloating::new(title).show(self, open)
    }
    /// A [`UiPopup`] next to `source` (a rectangle of the world) while `open`. Draw it last.
    fn ui_popup(&mut self, source: Rect2, open: &mut bool) -> Option<UiScope<'_, Self>> {
        UiPopup::new(source).show(self, open)
    }
    /// A [`UiDatePicker`] that changes `date` with a calendar in a popup, or typed. Gives `true` when it changed.
    fn ui_date(&mut self, date: &mut Date) -> UiOutput<bool> {
        let output = self.ui_add(UiDatePicker::new(*date));
        *date = output.value.date;
        output.map(|picked| picked.changed)
    }

    // Drag and drop.

    /// The element of `interaction`, in `rect`, can be dragged with `payload` (an index, an id...): when it is held down and
    /// moved ([`UiDrag::THRESHOLD`]). Gives `true` while it is dragged: its ghost follows the cursor (see [`UiDrag`]). The cursor
    /// shows it ([`Self::ui_cursor_drag`]).
    ///
    /// In something that scrolls ([`UiSense::pan`]), a finger holds it for a moment before it drags it.
    fn ui_drag(&mut self, interaction: &UiInteraction, rect: Rect2, payload: u64) -> bool {
        let pixel = self.ui_rect_to_pixel(rect);
        self.ui_cursor_drag(interaction);
        self.with_ui(|ui| {
            let memory = &mut ui.memory;
            let cursor = memory.input.cursor.unwrap_or_default();
            let threshold = memory.drag_threshold();
            if interaction.pressed {
                memory.drag = Some(UiDrag { source: interaction.id, payload, grab: cursor - pixel.pos, size: pixel.size, start: cursor, pos: cursor, moved: false, over: None });
            }
            let dragged = match &mut memory.drag {
                Some(drag) if drag.source == interaction.id => {
                    drag.moved |= (cursor - drag.start).length() > threshold;
                    drag.pos = cursor;
                    drag.moved
                }
                _ => false,
            };
            if dragged {
                memory.cursor = UiCursor::Grabbing;
            }
            dragged
        })
    }
    /// What is dragged (it moved far enough), with where it would go ([`UiDrag::over`]): known from the start of the frame, to
    /// show it before drawing the drop zones.
    fn ui_dragged(&mut self) -> Option<UiDrag> {
        self.with_ui(|ui| ui.memory.drag.filter(|drag| drag.moved))
    }
    /// What is dragged, released in this frame (anywhere): given once. Its [`UiDrag::over`] says in which drop zone, and where.
    fn ui_dropped(&mut self) -> Option<UiDrag> {
        self.with_ui(|ui| {
            let memory = &mut ui.memory;
            let drag = memory.drag.filter(|drag| drag.moved && memory.input.released)?;
            memory.drag = None;
            Some(drag)
        })
    }
    /// `rect` takes what is dragged: a list, a column, the slots of an inventory. Its elements are given next, in their order,
    /// with [`Self::ui_drop_item`]: what is dragged over it knows where it would go among them ([`UiDrag::over`], from the next
    /// frame). `axis`: how they follow each other, `None` for a grid (in rows). `zone` is the key of the zone, for the caller.
    fn ui_drop_zone(&mut self, zone: u64, rect: Rect2, axis: Option<UiAxis>) {
        let clip = current_clip(self, rect);
        let rect = Rect2::new(clip.pos.to_float(), clip.size.to_float());
        self.with_ui(|ui| ui.memory.drops.zone(zone, rect, axis));
    }
    /// The next element of the last drop zone ([`Self::ui_drop_zone`]), in `rect`.
    fn ui_drop_item(&mut self, rect: Rect2) {
        let pixel = self.ui_rect_to_pixel(rect);
        self.with_ui(|ui| ui.memory.drops.item(pixel));
    }
    /// While something is dragged: a container at the cursor, as big as its source, over what was drawn before it. To draw the
    /// element itself there, instead of the ghost of the theme ([`UiTheme::drag_ghost`]). Call it after the rest of the ui, to be
    /// over it.
    ///
    /// ```ignore
    /// if let Some(drag) = ui.ui_dragged()
    ///     && let Some(mut ghost) = ui.ui_drag_ghost()
    /// {
    ///     ghost.ui_button(tasks[drag.payload as usize]);
    /// }
    /// ```
    fn ui_drag_ghost(&mut self) -> Option<UiScope<'_, Self>> {
        let drag = self.ui_dragged()?;
        let pixel = drag.rect();
        let rect = Rect2::from_corners(self.ui_pixel_to_world(pixel.min_corner()), self.ui_pixel_to_world(pixel.max_corner()));
        self.with_ui(|ui| ui.memory.drops.ghost_drawn = Some(ui.memory.frame));
        let screen = self.ui_clip_of(self.ui_root(), Rect2i::new(vec2i(-100_000, -100_000), vec2i(200_000, 200_000)));
        let clip = self.ui_clip_of(rect, screen);
        let mut whole = self.ui_clip(screen);
        whole.ui_paint(|theme, ui, style| theme.drag_ghost(ui, style, rect, true));
        drop(whole);
        let current = self.ui_current();
        let id = UiID(UiID::hash_hint(&("drag ghost", drag.source.0)));
        let mut ghost = self.ui_push_container(UiContainer::new(id, rect, current.axis, current.y_up, clip));
        // The element fills it, as its source.
        ghost.ui_place_next(rect);
        Some(ghost)
    }
    /// The space of what is dragged, in the next place of the current container: the gap where it would go
    /// ([`UiTheme::drop_target`]). Nothing if nothing is dragged.
    fn ui_drag_placeholder(&mut self) -> Option<UiAlloc> {
        let drag = self.ui_dragged()?;
        let size = self.ui_pixel_to_world(drag.size) - self.ui_pixel_to_world(Vec2::ZERO);
        let alloc = self.ui_alloc_world(size.abs());
        if alloc.is_visible() {
            let rect = alloc.rect;
            let mut clip = self.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| theme.drop_target(ui, style, rect));
        }
        Some(alloc)
    }
    /// What is dragged, while it is over `rect`: to show where it would go.
    fn ui_drag_over(&mut self, rect: Rect2) -> Option<UiDrag> {
        let pixel = self.ui_rect_to_pixel(rect);
        self.with_ui(|ui| {
            let memory = &ui.memory;
            let cursor = memory.input.cursor?;
            memory.drag.filter(|drag| drag.moved && contains(pixel, cursor))
        })
    }
    /// What is dragged, released over `rect`: given once.
    fn ui_drop(&mut self, rect: Rect2) -> Option<UiDrag> {
        let released = self.ui_input().released;
        let drag = self.ui_drag_over(rect).filter(|_| released)?;
        self.with_ui(|ui| ui.memory.drag = None);
        Some(drag)
    }
}

/// While it lives, what is drawn with it is clipped, and the elements go in its container (see [`UiDrawer::ui_container`]).
/// Dropped: back to the previous container and scissor.
///
/// It is the drawer through [`Deref`], so containers can be nested.
#[must_use = "the container ends when the scope is dropped"]
pub struct UiScope<'a, D: UiDrawer> {
    drawer: &'a mut D,
    id: UiID,
    rect: Rect2,
    container: bool,
    scissor: bool,
    on_end: Option<fn(&mut D)>,
}
impl<D: UiDrawer> UiScope<'_, D> {
    /// Runs after the container and clipping scopes have ended.
    pub fn with_on_end(mut self, callback: fn(&mut D)) -> Self {
        assert!(self.on_end.is_none(), "this scope already has a cleanup callback");
        self.on_end = Some(callback);
        self
    }

    /// The rectangle of the container, in the world.
    pub fn rect(&self) -> Rect2 {
        self.rect
    }
    /// The id of the container.
    pub fn id(&self) -> UiID {
        self.id
    }
}
impl<D: UiDrawer> Deref for UiScope<'_, D> {
    type Target = D;
    fn deref(&self) -> &D {
        self.drawer
    }
}
impl<D: UiDrawer> DerefMut for UiScope<'_, D> {
    fn deref_mut(&mut self) -> &mut D {
        self.drawer
    }
}
impl<D: UiDrawer> Drop for UiScope<'_, D> {
    fn drop(&mut self) {
        if self.container {
            self.drawer.with_ui(|ui| ui.layout.last_popped = ui.layout.containers.pop());
        }
        if self.scissor {
            self.drawer.pop_scissor();
        }
        if let Some(callback) = self.on_end {
            callback(self.drawer);
        }
    }
}

/// While it lives, the elements are drawn with another style or theme ([`UiDrawer::ui_scope_style`],
/// [`UiDrawer::ui_scope_theme`]): different looks on the same screen. Dropped: back to the previous ones.
///
/// It is the drawer through [`Deref`], so the scopes can be nested, with the containers.
#[must_use = "the style ends when the scope is dropped"]
pub struct UiStyleScope<'a, D: UiDrawer> {
    drawer: &'a mut D,
    /// To put back.
    style: Option<Rc<UiStyle>>,
    theme: Option<Rc<D::Theme>>,
}
impl<D: UiDrawer> Deref for UiStyleScope<'_, D> {
    type Target = D;
    fn deref(&self) -> &D {
        self.drawer
    }
}
impl<D: UiDrawer> DerefMut for UiStyleScope<'_, D> {
    fn deref_mut(&mut self) -> &mut D {
        self.drawer
    }
}
impl<D: UiDrawer> Drop for UiStyleScope<'_, D> {
    fn drop(&mut self) {
        let (style, theme) = (self.style.take(), self.theme.take());
        self.drawer.with_ui(|ui| {
            if let Some(style) = style {
                ui.set_style(style);
            }
            if let Some(theme) = theme {
                ui.set_theme(theme);
            }
        });
    }
}

/// Something of the ui, drawn with a [`UiDrawer`]: it takes its space in the current container ([`UiDrawer::ui_alloc`]), and
/// gives a [`UiOutput`].
///
/// It only holds its back end (its text, if it is checked...): its look comes from the [`UiStyle`] and the [`UiTheme`].
pub trait UiElement<D>: Drawable<D> {
    /// The size it asks for, without its margin. A side of `0` takes all the remaining space of its container on this side.
    fn ui_size(&self, ui: &mut D) -> UiVec;
}
impl<D, T: UiElement<D> + ?Sized> UiElement<D> for &T {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        T::ui_size(self, ui)
    }
}
impl<D, T: UiElement<D> + ?Sized> UiElement<D> for &mut T {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        T::ui_size(self, ui)
    }
}

/// The adapters of every element.
pub trait UiElementExt: Sized {
    /// With `margin` more on each side, added to its made margin.
    fn with_margin(self, margin: UiFloat) -> UiMargin<Self> {
        UiMargin::new(UiVec::splat(margin), self)
    }
    /// With `margin.x` more on the left and on the right, and `margin.y` more on the top and on the bottom.
    fn with_margin_xy(self, margin: UiVec) -> UiMargin<Self> {
        UiMargin::new(margin, self)
    }
}
impl<T> UiElementExt for T {}
