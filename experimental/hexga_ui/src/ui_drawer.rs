//! [`UiDrawer`]: a [`Drawer`] that lays out the ui, reads its input, and draws it with its theme.
use super::*;
use std::hash::Hash;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

/// What an element of the ui gives back: its value (the new state of a checkbox, what a button did...), its id, and where it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiOutput<T = ()> {
    pub value: T,
    pub id: UiId,
    /// Where it was drawn, in the world (inside its margin).
    pub rect: Rect2,
}
impl<T> UiOutput<T> {
    pub const fn new(value: T, id: UiId, rect: Rect2) -> Self {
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
    pub id: UiId,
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
        Rect2::new(vec2(self.clip.pos.x as float, self.clip.pos.y as float), vec2(self.clip.size.x as float, self.clip.size.y as float))
    }
}

/// A [`Drawer`] of the ui: it lays it out, reads its input, remembers its state, and draws it with its theme. Everything of the ui
/// is drawn with it (see [`UiElement`]).
///
/// - **The layout**: the current container gives the space of each element, one after the other along its axis (see
///   [`UiSeparatorAxis`]), or in its cells. Change it for the next element only: its place ([`Self::ui_set_next`]), its size
///   ([`Self::ui_set_next_size`]), its margin ([`Self::ui_margin`]), its alignment ([`Self::ui_align`]), its id ([`Self::ui_id`]).
/// - **The input** comes from the events ([`EventHandler<AppEventAction>`]): the ui consumes the ones over what it drew last.
///   There is one hot element (under the cursor), and one active element (held down).
/// - **The front end**: the [`UiStyle`] (data) and the [`UiTheme`] (code) draw each element from its back end (its text, if it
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
pub trait UiDrawer: Drawer + DrawerText + GetUiResolution + EventHandler<AppEventAction> + Sized + 'static {
    /// Runs `f` with the state of the ui of this drawer. Don't draw in `f`: the state may be borrowed.
    fn with_ui<O>(&mut self, f: impl FnOnce(&mut UiState) -> O) -> O;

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
        Rect2::from_corners(self.ui_world_to_pixel(rect.min_corner()), self.ui_world_to_pixel(rect.max_corner()))
    }
    /// The pixels of `rect` (in the world) that are in `parent` (in pixels): a scissor.
    fn ui_clip_of(&self, rect: Rect2, parent: Rect2i) -> Rect2i {
        let pixel = self.ui_rect_to_pixel(rect);
        let (min, max) = (pixel.pos, pixel.pos + pixel.size);
        let pixel = Rect2i::from_min_max(vec2i(min.x.floor() as int, min.y.floor() as int), vec2i(max.x.ceil() as int, max.y.ceil() as int));
        parent.intersect_or_empty(pixel)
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
    fn ui_set_style(&mut self, style: UiStyle) -> &mut Self {
        self.with_ui(|ui| ui.set_style(style));
        self
    }
    /// Changes the style: `Draw.ui_style_mut(|style| style.margin_coef = 2.)`.
    fn ui_style_mut<O>(&mut self, f: impl FnOnce(&mut UiStyle) -> O) -> O {
        self.with_ui(|ui| f(ui.style_mut()))
    }
    /// The front end, as code: how each kind of element is drawn.
    fn ui_theme(&mut self) -> Rc<dyn UiTheme> {
        self.with_ui(|ui| ui.theme())
    }
    fn ui_set_theme(&mut self, theme: impl UiTheme + 'static) -> &mut Self {
        self.with_ui(|ui| ui.set_theme(Rc::new(theme)));
        self
    }
    /// Draws with the theme, the drawer as its painter, and the style: `ui.ui_paint(|theme, painter, style| theme.panel(painter, style, rect))`.
    fn ui_paint<O>(&mut self, f: impl FnOnce(&dyn UiTheme, &mut dyn UiPainter, &UiStyle) -> O) -> O {
        let (theme, style) = self.with_ui(|ui| (ui.theme(), ui.style()));
        f(&*theme, self, &style)
    }

    /// It can show a [`UiWindow`] in its own window of the platform ([`UiWindowMode::Native`]). `false` by default: the
    /// native windows are drawn by the ui.
    fn ui_can_open_native_window(&self) -> bool {
        false
    }

    /// Synchronizes a window's client rectangle in viewport pixels when changing modes.
    fn ui_window_geometry(&mut self, _id: UiId, _mode: UiWindowMode, rect: Rect2) -> Rect2 {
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
    /// For how long an element has been visible, in seconds: ex: to fade it in. `0` when it wasn't drawn in the previous frame.
    fn ui_visible_time(&mut self, id: UiId) -> float {
        self.with_ui(|ui| ui.memory.visible_time(id))
    }
    /// A number of the element `id` that goes toward `target`, a change of `1` taking `duration` seconds: ex: the knob of a
    /// switch. See [`UiMemory::animate`].
    fn ui_animate(&mut self, id: UiId, target: float, duration: float) -> float {
        self.with_ui(|ui| ui.memory.animate(id, target, duration))
    }
    /// The element under the cursor.
    fn ui_hot(&mut self) -> Option<UiId> {
        self.with_ui(|ui| ui.memory.hot)
    }
    /// The element held down.
    fn ui_active(&mut self) -> Option<UiId> {
        self.with_ui(|ui| ui.memory.active)
    }
    /// The cursor is over the ui drawn last: a click there is for the ui, not for the game behind it.
    fn ui_is_hovered(&mut self) -> bool {
        self.with_ui(|ui| ui.memory.is_hovered() || ui.memory.active.is_some())
    }
    /// The scroll of an element (ex: the id of a [`UiScrollList`], in its [`UiOutput`]). `None` if it never scrolled.
    fn ui_scroll(&mut self, id: UiId) -> Option<UiScroll> {
        self.with_ui(|ui| ui.memory.scrolls.get(&id).copied())
    }
    /// Changes the scroll of an element: where it is, where it goes, and how it moves ([`UiScrollParam`]).
    fn ui_set_scroll(&mut self, id: UiId, scroll: UiScroll) -> &mut Self {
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
        let container = UiContainer::new(UiId::ROOT, rect, UiSeparatorAxis::Min.resolve(rect.size, UiAxis::Y), self.ui_y_up(), clip);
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
        let hint = UiId::hash_hint(&hint);
        self.with_ui(|ui| ui.layout.next.id = Some(hint));
        self
    }
    /// The id the next element will have.
    fn ui_next_id(&mut self) -> UiId {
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
            let outer = match next.rect {
                Some(rect) => rect,
                None => container.alloc_exact(vec2(with_margin(size.x, margin.x, exact.x), with_margin(size.y, margin.y, exact.y)), exact),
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
    /// Clips what is drawn to `clip`, in pixels, until the scope is dropped: ex: [`UiAlloc::clip`].
    fn ui_clip(&mut self, clip: Rect2i) -> UiScope<'_, Self> {
        self.push_scissor(clip);
        UiScope { drawer: self, id: UiId::ROOT, rect: Rect2::ZERO, container: false, scissor: true, on_end: None }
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
        self.ui_interact(alloc, UiSense::CLICK);
        if alloc.is_visible() {
            let mut clip = self.ui_clip(alloc.clip);
            clip.ui_paint(|theme, painter, style| theme.panel(painter, style, alloc.rect));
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
    /// A [`UiSwitch`] with a label, that changes `on` when clicked. Gives `true` when it changed.
    fn ui_switch<T: UiFormat>(&mut self, on: &mut bool, label: T) -> UiOutput<bool> {
        let label = self.ui_str(label);
        let output = self.ui_add(UiSwitch::new(*on).with_text(label));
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
}

/// While it lives, what is drawn with it is clipped, and the elements go in its container (see [`UiDrawer::ui_container`]).
/// Dropped: back to the previous container and scissor.
///
/// It is the drawer through [`Deref`], so containers can be nested.
#[must_use = "the container ends when the scope is dropped"]
pub struct UiScope<'a, D: UiDrawer> {
    drawer: &'a mut D,
    id: UiId,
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
    pub fn id(&self) -> UiId {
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
            self.drawer.with_ui(|ui| ui.layout.containers.pop());
        }
        if self.scissor {
            self.drawer.pop_scissor();
        }
        if let Some(callback) = self.on_end {
            callback(self.drawer);
        }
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
