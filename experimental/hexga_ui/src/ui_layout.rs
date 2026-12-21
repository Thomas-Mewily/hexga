//! The layout: where the next element goes, in the current container.
use super::*;

/// The axis along which the elements of a container follow each other.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiAxis {
    /// Side by side, from the left.
    X,
    /// One under the other, from the top.
    #[default]
    Y,
}
impl UiAxis {
    /// The other axis.
    pub const fn opposite(self) -> Self {
        match self {
            Self::X => Self::Y,
            Self::Y => Self::X,
        }
    }
    /// The coordinate of `vector` on this axis.
    pub fn of<T: Copy>(self, vector: Vector2<T>) -> T {
        match self {
            Self::X => vector.x,
            Self::Y => vector.y,
        }
    }
}

/// How a new container splits its space: the axis along which its elements follow each other, resolved when it is made.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiSeparatorAxis {
    /// Split on the X axis: the elements are side by side.
    X,
    /// Split on the Y axis: the elements are one under the other.
    Y,
    /// Split along the largest side of the container (side by side in a wide one).
    Max,
    /// Split along the smallest side of the container (one under the other in a wide one).
    #[default]
    Min,
    /// The opposite of the current container.
    Opposite,
    /// The same as the current container.
    Current,
}
impl UiSeparatorAxis {
    /// The axis for a container of this size, in a container that uses `current`.
    pub fn resolve(self, size: Vec2, current: UiAxis) -> UiAxis {
        match self {
            Self::X => UiAxis::X,
            Self::Y => UiAxis::Y,
            Self::Max => if size.x >= size.y { UiAxis::X } else { UiAxis::Y },
            Self::Min => if size.x >= size.y { UiAxis::Y } else { UiAxis::X },
            Self::Opposite => current.opposite(),
            Self::Current => current,
        }
    }
}

/// A part of the screen where elements are laid out, one after the other, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiContainer {
    /// Where its elements go.
    pub rect: Rect2,
    /// The axis along which its elements follow each other.
    pub axis: UiAxis,
    /// The length already taken along the axis, from the start (the left, or the top).
    pub used: float,
    /// The space between two elements.
    pub spacing: float,
    /// If the `y` of the world goes up: the top is then the largest `y`.
    pub y_up: bool,
}
impl UiContainer {
    pub fn new(rect: Rect2, axis: UiAxis, spacing: float, y_up: bool) -> Self {
        Self { rect, axis, used: 0., spacing, y_up }
    }

    /// The space not taken yet.
    pub fn remaining(&self) -> Rect2 {
        let (pos, size) = (self.rect.pos, self.rect.size);
        let used = self.used.min(self.axis.of(size));
        match self.axis {
            UiAxis::X => Rect2::new(vec2(pos.x + used, pos.y), vec2(size.x - used, size.y)),
            UiAxis::Y => Rect2::new(vec2(pos.x, if self.y_up { pos.y } else { pos.y + used }), vec2(size.x, size.y - used)),
        }
    }

    /// No space left along the axis.
    pub fn is_full(&self) -> bool {
        self.used >= self.axis.of(self.rect.size)
    }

    /// Takes the space of the next element, at the start of what remains: on the left, or on the top.
    ///
    /// A side of `0` (or less) takes all the remaining space on this side.
    pub fn alloc(&mut self, size: Vec2) -> Rect2 {
        let remaining = self.remaining();
        let fill = |wanted: float, available: float| if wanted > 0. { wanted } else { available.max(0.) };
        let size = vec2(fill(size.x, remaining.size.x), fill(size.y, remaining.size.y));
        let y = if self.y_up { remaining.pos.y + remaining.size.y - size.y } else { remaining.pos.y };
        self.used += self.axis.of(size) + self.spacing;
        Rect2::new(vec2(remaining.pos.x, y), size)
    }

    /// Leaves an empty space along the axis.
    pub fn space(&mut self, length: float) {
        self.used += length;
    }
}

/// The colors and the sizes of the ui.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiStyle {
    /// The background of a panel.
    pub panel: Color,
    /// An element that does nothing.
    pub idle: Color,
    /// An element under the cursor.
    pub hover: Color,
    /// An element held down.
    pub active: Color,
    /// What is checked, selected or filled.
    pub accent: Color,
    /// Between two elements of a container.
    pub spacing: UiFloat,
    /// Between the edge of a panel and its elements.
    pub padding: UiFloat,
    /// The thickness of a line, ex: a separator.
    pub line: UiFloat,
}
impl UiStyle {
    /// Sizes that depend on the monitor: the ui is as big on every screen, whatever the size of the window.
    pub const DEFAULT: Self = Self {
        panel: Color::rgba(0.012, 0.014, 0.02, 1.),
        idle: Color::rgba(0.045, 0.05, 0.065, 1.),
        hover: Color::rgba(0.1, 0.11, 0.14, 1.),
        active: Color::rgba(0.025, 0.028, 0.036, 1.),
        accent: Color::rgba(0.05, 0.3, 1., 1.),
        spacing: UiFloat::monitor_min(0.008),
        padding: UiFloat::monitor_min(0.012),
        line: UiFloat::monitor_min(0.002),
    };
}
impl Default for UiStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The state of the layout: the stack of containers, and the next rectangle when it is set by hand.
///
/// Cleared at each frame by the drawer: the first container is then the whole screen (see [`UiDrawer::ui_root`]).
#[derive(Clone, Debug, PartialEq)]
pub struct UiLayout {
    /// The current container is the last one.
    pub containers: Vec<UiContainer>,
    /// The rectangle of the next element, in the world, instead of the automatic layout (see [`UiDrawer::ui_set_next`]).
    pub next: Option<Rect2>,
    pub style: UiStyle,
}
impl UiLayout {
    pub const fn new() -> Self {
        Self { containers: Vec::new(), next: None, style: UiStyle::DEFAULT }
    }
    /// For a new frame: removes the containers and the next rectangle, and keeps the style.
    pub fn clear(&mut self) {
        self.containers.clear();
        self.next = None;
    }
}
impl Default for UiLayout {
    fn default() -> Self {
        Self::new()
    }
}

/// A rectangle smaller by `margin` on each side (never negative).
pub(crate) fn shrink_rect(rect: Rect2, margin: Vec2) -> Rect2 {
    let size = rect.size - margin * 2.;
    Rect2::new(rect.pos + margin, vec2(size.x.max(0.), size.y.max(0.)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_starts_from_the_top() {
        let mut column = UiContainer::new(rect2(0., 0., 10., 10.), UiAxis::Y, 1., true);
        assert_eq!(column.alloc(vec2(4., 2.)), rect2(0., 8., 4., 2.));
        // A side of 0 takes all the width.
        assert_eq!(column.alloc(vec2(0., 3.)), rect2(0., 4., 10., 3.));
        assert_eq!(column.remaining(), rect2(0., 0., 10., 3.));
        assert!(!column.is_full());
        // All the remaining height.
        assert_eq!(column.alloc(vec2(0., 0.)), rect2(0., 0., 10., 3.));
        assert!(column.is_full());
    }

    #[test]
    fn a_row_starts_from_the_left() {
        let mut row = UiContainer::new(rect2(0., 0., 10., 10.), UiAxis::X, 0., true);
        assert_eq!(row.alloc(vec2(3., 2.)), rect2(0., 8., 3., 2.));
        row.space(1.);
        assert_eq!(row.alloc(vec2(2., 0.)), rect2(4., 0., 2., 10.));
        // With y going down, the top is the smallest y.
        let mut down = UiContainer::new(rect2(0., 0., 10., 10.), UiAxis::Y, 0., false);
        down.alloc(vec2(0., 2.));
        assert_eq!(down.alloc(vec2(0., 2.)), rect2(0., 2., 10., 2.));
    }

    #[test]
    fn the_separator_axis_depends_on_the_container() {
        let wide = vec2(16., 9.);
        assert_eq!(UiSeparatorAxis::Max.resolve(wide, UiAxis::Y), UiAxis::X);
        assert_eq!(UiSeparatorAxis::Min.resolve(wide, UiAxis::Y), UiAxis::Y);
        assert_eq!(UiSeparatorAxis::Opposite.resolve(wide, UiAxis::Y), UiAxis::X);
        assert_eq!(UiSeparatorAxis::Current.resolve(wide, UiAxis::X), UiAxis::X);
    }
}
