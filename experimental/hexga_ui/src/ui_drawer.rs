//! [`UiDrawer`]: a [`Drawer`] that lays out the ui, and knows the input.
use super::*;
use std::ops::{Deref, DerefMut};

/// What an element of the ui gives back: its value (the new state of a checkbox, the state of a button...), and where it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiOutput<T = ()> {
    pub value: T,
    /// Where it was drawn, in the world.
    pub rect: Rect2,
}
impl<T> UiOutput<T> {
    pub const fn new(value: T, rect: Rect2) -> Self {
        Self { value, rect }
    }
    /// The same place, with another value.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> UiOutput<U> {
        UiOutput { value: f(self.value), rect: self.rect }
    }
}

/// The main button (the left button of the mouse, or a finger) over an element.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiButtonState {
    /// The main button, wherever it is.
    pub state: ButtonStateEvolution,
    /// The cursor is over the element.
    pub hover: bool,
}
impl UiButtonState {
    /// Pressed over the element, in this frame.
    pub fn is_clicked(&self) -> bool {
        self.hover && self.state.is_pressed()
    }
    /// Held down over the element.
    pub fn is_down(&self) -> bool {
        self.hover && self.state.is_down()
    }
}

/// What the ui needs to know about the input, given by [`UiDrawer::ui_input`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UiInput {
    /// The cursor in the current world. `None` when it is outside of the window.
    pub cursor: Option<Vec2>,
    /// The main button: the left button of the mouse, or a finger.
    pub click: ButtonStateEvolution,
}
impl UiInput {
    /// No cursor, and the button is up.
    pub const NONE: Self = Self { cursor: None, click: ButtonStateEvolution::Up };

    /// With the main button held down in the previous frame (`was_down`) and in this one (`is_down`).
    pub const fn new(cursor: Option<Vec2>, was_down: bool, is_down: bool) -> Self {
        let click = match (was_down, is_down) {
            (false, false) => ButtonStateEvolution::Up,
            (false, true) => ButtonStateEvolution::Pressed,
            (true, true) => ButtonStateEvolution::Down,
            (true, false) => ButtonStateEvolution::Released,
        };
        Self { cursor, click }
    }
}
impl Default for UiInput {
    fn default() -> Self {
        Self::NONE
    }
}

/// A [`Drawer`] that lays out the ui: everything of the ui is drawn with it (see [`UiElement`]).
///
/// It knows the current container, and gives the space of each element: one after the other, along the axis of the container
/// (see [`UiSeparatorAxis`]). Change it with [`Self::ui_set_next`] for the next element only, or [`Self::ui_set_axis`].
///
/// Only 4 methods to implement: where the layout is stored, the input, and the whole screen. The layout is cleared at each frame
/// by the drawer.
///
/// ```ignore
/// let ui = &mut Draw;
/// let mut panel = ui.ui_panel(UiVec::new(UiFloat::monitor_min(0.3), UiFloat::ZERO), UiSeparatorAxis::Y);
/// if panel.ui_add(UiButton::new()).value.is_clicked() {
///     clicks += 1;
/// }
/// panel.ui_checkbox(&mut sound);
/// panel.ui_add(UiProgressBar::new(0.7));
/// ```
pub trait UiDrawer: Drawer + GetUiResolution {
    /// Runs `f` with the layout of this drawer.
    fn with_ui_layout<O>(&mut self, f: impl FnOnce(&mut UiLayout) -> O) -> O;
    /// The input, in the current world.
    fn ui_input(&self) -> UiInput;
    /// The whole screen, in the current world: the first container of a frame.
    fn ui_root(&self) -> Rect2;
    /// If the `y` of the world goes up: the elements start from the largest `y`.
    fn ui_y_up(&self) -> bool {
        true
    }

    /// A [`UiFloat`], a [`UiVec`] or a [`UiRect`] in the current world.
    fn ui_world<T: UiConvert>(&self, value: &T) -> T::World {
        value.to_world_in(&self.ui_resolution())
    }

    fn ui_style(&mut self) -> UiStyle {
        self.with_ui_layout(|layout| layout.style)
    }
    fn ui_set_style(&mut self, style: UiStyle) -> &mut Self
    where
        Self: Sized,
    {
        self.with_ui_layout(|layout| layout.style = style);
        self
    }

    /// The current container. The whole screen (inside the padding) at the start of a frame.
    fn ui_current(&mut self) -> UiContainer {
        if let Some(container) = self.with_ui_layout(|layout| layout.containers.last().copied()) {
            return container;
        }
        let style = self.ui_style();
        let padding = self.ui_world(&UiVec::splat(style.padding));
        let rect = shrink_rect(self.ui_root(), padding);
        let container = UiContainer::new(rect, UiSeparatorAxis::Min.resolve(rect.size, UiAxis::Y), self.ui_world(&style.spacing), self.ui_y_up());
        self.with_ui_layout(|layout| layout.containers.push(container));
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
    fn ui_set_axis(&mut self, axis: UiSeparatorAxis) -> &mut Self
    where
        Self: Sized,
    {
        let current = self.ui_current();
        let axis = axis.resolve(current.rect.size, current.axis);
        self.with_ui_layout(|layout| layout.containers.last_mut().map(|container| container.axis = axis));
        self
    }

    /// Places the next element by hand, from the bottom left corner of the current container (in the axes of the world), instead
    /// of the automatic layout. It doesn't take space in the container. `None`: back to the automatic layout.
    fn ui_set_next(&mut self, rect: impl Into<Option<UiRect>>) -> &mut Self
    where
        Self: Sized,
    {
        let rect = rect.into().map(|rect| {
            let origin = self.ui_current().rect.pos;
            let rect = self.ui_world(&rect);
            Rect2::new(origin + rect.pos, rect.size)
        });
        self.ui_set_next_world(rect)
    }
    /// [`Self::ui_set_next`] with a rectangle of the world.
    fn ui_set_next_world(&mut self, rect: Option<Rect2>) -> &mut Self
    where
        Self: Sized,
    {
        self.with_ui_layout(|layout| layout.next = rect);
        self
    }

    /// Takes the space of an element in the current container, and gives it in the world. A side of `0` takes all the remaining
    /// space on this side.
    ///
    /// The rectangle set by [`Self::ui_set_next`] instead, if there is one.
    fn ui_alloc(&mut self, size: UiVec) -> Rect2 {
        let size = self.ui_world(&size);
        self.ui_alloc_world(size)
    }
    /// [`Self::ui_alloc`] with a size in the world.
    fn ui_alloc_world(&mut self, size: Vec2) -> Rect2 {
        self.ui_current();
        self.with_ui_layout(|layout| match layout.next.take() {
            Some(rect) => rect,
            None => layout.containers.last_mut().map(|container| container.alloc(size)).unwrap_or_default(),
        })
    }
    /// Leaves an empty space along the axis of the current container.
    fn ui_space(&mut self, length: UiFloat) -> &mut Self
    where
        Self: Sized,
    {
        let length = self.ui_world(&length);
        self.ui_current();
        self.with_ui_layout(|layout| layout.containers.last_mut().map(|container| container.space(length)));
        self
    }

    /// A container in the next space of this size: its elements follow each other along `axis`, until the scope is dropped.
    ///
    /// A side of `0` takes all the remaining space on this side.
    fn ui_container(&mut self, size: UiVec, axis: UiSeparatorAxis) -> UiScope<'_, Self>
    where
        Self: Sized,
    {
        let rect = self.ui_alloc(size);
        self.ui_container_in(rect, axis)
    }
    /// A container in this rectangle of the world, until the scope is dropped. It doesn't take space in the current container.
    fn ui_container_in(&mut self, rect: Rect2, axis: UiSeparatorAxis) -> UiScope<'_, Self>
    where
        Self: Sized,
    {
        let current = self.ui_current();
        let spacing = self.ui_style().spacing;
        let spacing = self.ui_world(&spacing);
        let container = UiContainer::new(rect, axis.resolve(rect.size, current.axis), spacing, current.y_up);
        self.with_ui_layout(|layout| layout.containers.push(container));
        UiScope { drawer: self, rect }
    }
    /// A [`Self::ui_container`] with a background, and a padding (see [`UiStyle`]).
    fn ui_panel(&mut self, size: UiVec, axis: UiSeparatorAxis) -> UiScope<'_, Self>
    where
        Self: Sized,
    {
        let rect = self.ui_alloc(size);
        let style = self.ui_style();
        self.ui_fill(&rect, style.panel);
        let padding = self.ui_world(&UiVec::splat(style.padding));
        self.ui_container_in(shrink_rect(rect, padding), axis)
    }

    /// The cursor is over this rectangle of the world.
    fn ui_hover(&self, rect: Rect2) -> bool {
        self.ui_input().cursor.is_some_and(|cursor| rect.is_inside(cursor))
    }
    /// The main button over this rectangle of the world.
    fn ui_button_state(&self, rect: Rect2) -> UiButtonState {
        UiButtonState { state: self.ui_input().click, hover: self.ui_hover(rect) }
    }

    /// Draws `shape` with this color, then the color is back.
    fn ui_fill<S: Drawable<Self> + ?Sized>(&mut self, shape: &S, color: Color) -> S::Output
    where
        Self: Sized,
    {
        self.push_color(color);
        let output = shape.draw_in(self);
        self.pop_color();
        output
    }

    /// Draws an element (see [`UiElement`]). The same as `element.draw_in(ui)`.
    fn ui_add<E: Drawable<Self>>(&mut self, element: E) -> E::Output
    where
        Self: Sized,
    {
        element.draw_in(self)
    }
    /// A [`UiButton`].
    fn ui_button(&mut self) -> UiOutput<UiButtonState>
    where
        Self: Sized,
    {
        self.ui_add(UiButton::new())
    }
    /// A [`UiCheckbox`] that changes `checked` when clicked. Gives `true` when it changed.
    fn ui_checkbox(&mut self, checked: &mut bool) -> UiOutput<bool>
    where
        Self: Sized,
    {
        let output = self.ui_add(UiCheckbox::new(*checked));
        let changed = output.value != *checked;
        *checked = output.value;
        output.map(|_| changed)
    }
    /// A [`UiRadio`] that selects `value` in `selected` when clicked. Gives `true` when it changed.
    fn ui_radio<T: PartialEq + Clone>(&mut self, selected: &mut T, value: T) -> UiOutput<bool>
    where
        Self: Sized,
    {
        let UiOutput { value, rect } = self.ui_add(UiRadio::new(value, selected.clone()));
        let changed = value != *selected;
        *selected = value;
        UiOutput::new(changed, rect)
    }
}

/// While it lives, the elements drawn with it go in its container (see [`UiDrawer::ui_container`]). Dropped: back to the
/// previous container.
///
/// It is the drawer through [`Deref`], so containers can be nested.
#[must_use = "the container ends when the scope is dropped"]
pub struct UiScope<'a, D: UiDrawer> {
    drawer: &'a mut D,
    rect: Rect2,
}
impl<D: UiDrawer> UiScope<'_, D> {
    /// The rectangle of the container, in the world.
    pub fn rect(&self) -> Rect2 {
        self.rect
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
        self.drawer.with_ui_layout(|layout| layout.containers.pop());
    }
}

/// Something of the ui, drawn with a [`UiDrawer`]: it takes its space in the current container, and gives a [`UiOutput`].
pub trait UiElement<D>: Drawable<D> {
    /// The size it asks for. A side of `0` takes all the remaining space of its container on this side.
    fn ui_size_hint(&self) -> UiVec;
}
impl<D, T: UiElement<D> + ?Sized> UiElement<D> for &T {
    fn ui_size_hint(&self) -> UiVec {
        T::ui_size_hint(self)
    }
}

/// The adapters of every element.
pub trait UiElementExt: Sized {
    /// With an empty space of `margin` on each side.
    fn with_margin(self, margin: UiFloat) -> UiMargin<Self> {
        UiMargin::new(UiVec::splat(margin), self)
    }
    /// With an empty space of `margin.x` on the left and on the right, and of `margin.y` on the top and on the bottom.
    fn with_margin_xy(self, margin: UiVec) -> UiMargin<Self> {
        UiMargin::new(margin, self)
    }
}
impl<T> UiElementExt for T {}
