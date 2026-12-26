//! The layout: where the next element goes, in the current container. Made again at each frame.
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
    /// A vector of `along` on this axis, and `across` on the other one.
    pub fn vector<T>(self, along: T, across: T) -> Vector2<T> {
        match self {
            Self::X => Vector2::new(along, across),
            Self::Y => Vector2::new(across, along),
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

/// The cells of a container that is a grid: its elements fill them one row after the other, from the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiCells {
    /// The size of a cell, in the world.
    pub cell: Vec2,
    /// The number of cells in a row: at least one.
    pub columns: usize,
}

/// How the elements of a container are placed, when it isn't a grid ([`UiCells`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiFlow {
    /// One after the other along the axis.
    #[default]
    Line,
    /// Side by side, going to the next line when there is no more room on the line (ex: tags, words).
    Wrap {
        /// From the top to the current line.
        line: float,
        /// The height of the current line: its highest element.
        height: float,
    },
    /// On top of each other, in the same space (ex: a text over an image).
    Stack,
    /// In columns, each element under the shortest column: a masonry (like Pinterest). Up to [`UiFlow::MASONRY`] columns.
    Masonry {
        columns: u8,
        /// The height of each column.
        heights: [float; UiFlow::MASONRY],
    },
}
impl UiFlow {
    /// The most columns of a [`UiFlow::Masonry`].
    pub const MASONRY: usize = 12;
    pub const WRAP: Self = Self::Wrap { line: 0., height: 0. };
    /// A masonry of `columns` columns (at most [`Self::MASONRY`]).
    pub const fn masonry(columns: usize) -> Self {
        let columns = if columns == 0 { 1 } else if columns > Self::MASONRY { Self::MASONRY } else { columns };
        Self::Masonry { columns: columns as u8, heights: [0.; Self::MASONRY] }
    }
}

/// A part of the screen where elements are laid out, one after the other, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiContainer {
    /// The id of the container: the ids of its elements are made from it.
    pub id: UiID,
    /// Where its elements go.
    pub rect: Rect2,
    /// The axis along which its elements follow each other.
    pub axis: UiAxis,
    /// The length already taken along the axis, from the start (the left, or the top).
    pub used: float,
    /// If the `y` of the world goes up: the top is then the largest `y`.
    pub y_up: bool,
    /// The number of elements already in it: the index of the next one, for its id.
    pub children: u32,
    /// The number of spaces already taken: the index of the next cell of a grid.
    pub placed: u32,
    /// The cells of a grid, instead of the axis.
    pub cells: Option<UiCells>,
    /// Where its elements can be seen, in pixels: the scissor of its elements.
    pub clip: Rect2i,
    /// How its elements are placed, when it isn't a grid.
    pub flow: UiFlow,
    /// Its elements can go past its end along its axis: they are placed anyway, out of it (the content of a scroll area).
    pub overflow: bool,
    /// The length taken at its end along the axis, by the elements placed there ([`UiDrawer::ui_at_end`]).
    pub used_end: float,
    /// The largest size of an element across the axis: the width of the content of a scroll area.
    pub extent: float,
}
impl UiContainer {
    pub fn new(id: UiID, rect: Rect2, axis: UiAxis, y_up: bool, clip: Rect2i) -> Self {
        Self { id, rect, axis, used: 0., y_up, children: 0, placed: 0, cells: None, clip, flow: UiFlow::Line, overflow: false, used_end: 0., extent: 0. }
    }
    /// A grid of cells of `cell`, as many in a row as it fits (at least one).
    pub fn with_cells(self, cell: Vec2) -> Self {
        let columns = if cell.x > 0. { Ord::max((self.rect.size.x / cell.x).floor() as usize, 1) } else { 1 };
        Self { cells: Some(UiCells { cell, columns }), axis: UiAxis::Y, ..self }
    }
    pub fn with_flow(self, flow: UiFlow) -> Self {
        Self { flow, ..self }
    }
    /// Its elements can go past its end along its axis.
    pub fn with_overflow(self, overflow: bool) -> Self {
        Self { overflow, ..self }
    }

    /// The length used along the axis: by the elements at its start, and at its end.
    fn used_len(&self) -> float {
        let len = self.axis.of(self.rect.size);
        if self.overflow { self.used } else { self.used.min(len).max(0.) }
    }

    /// The space not taken yet.
    pub fn remaining(&self) -> Rect2 {
        let (pos, size) = (self.rect.pos, self.rect.size);
        let used = self.used_len();
        let left = (self.axis.of(size) - used - self.used_end).max(0.);
        match self.axis {
            UiAxis::X => Rect2::new(vec2(pos.x + used, pos.y), vec2(left, size.y)),
            UiAxis::Y => Rect2::new(vec2(pos.x, if self.y_up { pos.y + self.used_end } else { pos.y + used }), vec2(size.x, left)),
        }
    }

    /// No space left along the axis. In a grid: the next cell would be out of it. Never in a container that overflows, or that
    /// stacks its elements.
    pub fn is_full(&self) -> bool {
        if self.overflow {
            return false;
        }
        match (self.cells, self.flow) {
            (Some(UiCells { cell, columns }), _) => (self.placed as usize / Ord::max(columns, 1) + 1) as float * cell.y > self.rect.size.y + 1e-4,
            (None, UiFlow::Line) => self.used + self.used_end >= self.axis.of(self.rect.size),
            (None, UiFlow::Wrap { line, .. }) => line >= self.rect.size.y,
            (None, UiFlow::Stack) => false,
            (None, UiFlow::Masonry { columns, heights }) => heights[..columns as usize].iter().all(|height| *height >= self.rect.size.y),
        }
    }

    /// Takes the space of the next element, at the start of what remains: on the left, or on the top. In a grid: the next cell.
    ///
    /// A side of `0` (or less) takes all the remaining space on this side.
    pub fn alloc(&mut self, size: Vec2) -> Rect2 {
        self.alloc_exact(size, Vector2::splat(false))
    }
    /// [`Self::alloc`], but a side of `0` (or less) where `exact` is `true` stays `0`, instead of taking all the remaining space.
    pub fn alloc_exact(&mut self, size: Vec2, exact: Vector2<bool>) -> Rect2 {
        self.placed += 1;
        if let Some(cells) = self.cells {
            return self.alloc_cell(cells);
        }
        let fill = |wanted: float, available: float, exact: bool| if exact { wanted.max(0.) } else if wanted > 0. { wanted } else { available.max(0.) };
        let (pos, full) = (self.rect.pos, self.rect.size);
        // The top of a place `down` from the top, for something `height` high.
        let top = |down: float, height: float| if self.y_up { pos.y + full.y - down - height } else { pos.y + down };
        match self.flow {
            UiFlow::Stack => {
                let size = vec2(fill(size.x, full.x, exact.x), fill(size.y, full.y, exact.y));
                Rect2::new(vec2(pos.x, top(0., size.y)), size)
            }
            UiFlow::Wrap { mut line, mut height } => {
                let mut size = vec2(fill(size.x, full.x - self.used, exact.x), size.y);
                if self.used > 0. && self.used + size.x > full.x + 1e-4 {
                    line += height;
                    height = 0.;
                    self.used = 0.;
                    size.x = fill(size.x, full.x, exact.x);
                }
                size.y = fill(size.y, full.y - line, exact.y);
                let rect = Rect2::new(vec2(pos.x + self.used, top(line, size.y)), size);
                self.used += size.x;
                height = height.max(size.y);
                self.extent = self.extent.max(line + height);
                self.flow = UiFlow::Wrap { line, height };
                rect
            }
            UiFlow::Masonry { columns, mut heights } => {
                let columns = Ord::max(columns as usize, 1);
                let width = full.x / columns as float;
                let (column, _) = heights[..columns].iter().enumerate().fold((0, float::MAX), |best, (i, h)| if *h < best.1 { (i, *h) } else { best });
                let height = if size.y > 0. { size.y } else { width };
                let rect = Rect2::new(vec2(pos.x + width * column as float, top(heights[column], height)), vec2(width, height));
                heights[column] += height;
                self.used = heights[..columns].iter().fold(0., |a: float, b| a.max(*b));
                self.flow = UiFlow::Masonry { columns: columns as u8, heights };
                rect
            }
            UiFlow::Line => {
                let axis = self.axis;
                let used = self.used_len();
                let available = (axis.of(full) - used - self.used_end).max(0.);
                let along = fill(axis.of(size), available, axis.of(exact));
                let across = fill(axis.opposite().of(size), axis.opposite().of(full), axis.opposite().of(exact));
                self.used = used + along;
                self.extent = self.extent.max(across);
                match axis {
                    UiAxis::X => Rect2::new(vec2(pos.x + used, top(0., across)), vec2(along, across)),
                    UiAxis::Y => Rect2::new(vec2(pos.x, top(used, along)), vec2(across, along)),
                }
            }
        }
    }
    /// Takes the space of the next element at the end of what remains, along the axis: on the right, or at the bottom. The
    /// next ones at the end go before it.
    pub fn alloc_end(&mut self, size: Vec2, exact: Vector2<bool>) -> Rect2 {
        self.placed += 1;
        let fill = |wanted: float, available: float, exact: bool| if exact { wanted.max(0.) } else if wanted > 0. { wanted } else { available.max(0.) };
        let (pos, full) = (self.rect.pos, self.rect.size);
        let axis = self.axis;
        let available = (axis.of(full) - self.used_len() - self.used_end).max(0.);
        let along = fill(axis.of(size), available, axis.of(exact));
        let across = fill(axis.opposite().of(size), axis.opposite().of(full), axis.opposite().of(exact));
        let end = self.used_end;
        self.used_end += along;
        match axis {
            UiAxis::X => Rect2::new(vec2(pos.x + full.x - end - along, if self.y_up { pos.y + full.y - across } else { pos.y }), vec2(along, across)),
            UiAxis::Y => Rect2::new(vec2(pos.x, if self.y_up { pos.y + end } else { pos.y + full.y - end - along }), vec2(across, along)),
        }
    }

    /// The next cell of a grid: [`Self::placed`] was just counted.
    fn alloc_cell(&mut self, UiCells { cell, columns }: UiCells) -> Rect2 {
        let index = self.placed as usize - 1;
        let (column, row) = (index % Ord::max(columns, 1), index / Ord::max(columns, 1));
        self.used = (row + 1) as float * cell.y;
        let top = if self.y_up { self.rect.pos.y + self.rect.size.y - (row + 1) as float * cell.y } else { self.rect.pos.y + row as float * cell.y };
        Rect2::new(vec2(self.rect.pos.x + column as float * cell.x, top), cell)
    }

    /// Leaves an empty space along the axis.
    pub fn space(&mut self, length: float) {
        self.used += length;
    }
}

/// What is asked for the next element only: given before it, used by its [`UiDrawer::ui_alloc`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiNext {
    /// The hash of its id hint ([`UiDrawer::ui_id`]).
    pub id: Option<u64>,
    /// Its place in the world (with its margin), instead of the automatic layout ([`UiDrawer::ui_set_next`]).
    pub rect: Option<Rect2>,
    /// Its size, instead of the one it asks for ([`UiDrawer::ui_set_next_size`]).
    pub size: Option<UiVec>,
    /// Added to its made margin ([`UiDrawer::ui_margin`]).
    pub margin: UiVec,
    /// Instead of [`UiStyle::margin_coef`] ([`UiDrawer::ui_set_margin_coef`]).
    pub margin_coef: Option<float>,
    /// Where it goes in its space when it is smaller ([`UiDrawer::ui_align`]).
    pub align: Option<UiAlign>,
    /// At the end of the container, instead of after the previous elements ([`UiDrawer::ui_at_end`]).
    #[cfg_attr(feature = "serde", serde(default))]
    pub at_end: bool,
    /// Its look, stronger than the one asked by the code ([`UiDrawer::ui_set_look`]).
    #[cfg_attr(feature = "serde", serde(default))]
    pub look: UiLookPatch,
    /// The hash of the name of its presentation, shared by several elements unlike its id ([`UiDrawer::ui_name`]).
    #[cfg_attr(feature = "serde", serde(default))]
    pub name: Option<u64>,
}

/// The layout of a frame: the stack of the containers, and what is asked for the next element.
///
/// Cleared at each frame: the first container is then the whole screen (see [`UiDrawer::ui_root`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiLayout {
    /// The current container is the last one.
    pub containers: Vec<UiContainer>,
    pub next: UiNext,
    /// The container of the last scope dropped: what its content took (ex: to scroll it, or to open it smoothly).
    pub last_popped: Option<UiContainer>,
}
impl UiLayout {
    pub const fn new() -> Self {
        Self {
            containers: Vec::new(),
            next: UiNext { id: None, rect: None, size: None, margin: UiVec::ZERO, margin_coef: None, align: None, at_end: false, look: UiLookPatch::NONE, name: None },
            last_popped: None,
        }
    }
    /// For a new frame: removes the containers and what was asked for the next element.
    pub fn clear(&mut self) {
        self.containers.clear();
        self.next = UiNext::default();
        self.last_popped = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn container(rect: Rect2, axis: UiAxis, y_up: bool) -> UiContainer {
        UiContainer::new(UiID::ROOT, rect, axis, y_up, Rect2i::ZERO)
    }

    #[test]
    fn a_column_starts_from_the_top() {
        let mut column = container(rect2(0., 0., 10., 10.), UiAxis::Y, true);
        assert_eq!(column.alloc(vec2(4., 2.)), rect2(0., 8., 4., 2.));
        // A side of 0 takes all the width.
        assert_eq!(column.alloc(vec2(0., 3.)), rect2(0., 5., 10., 3.));
        assert_eq!(column.remaining(), rect2(0., 0., 10., 5.));
        assert!(!column.is_full());
        // All the remaining height.
        assert_eq!(column.alloc(vec2(0., 0.)), rect2(0., 0., 10., 5.));
        assert!(column.is_full());
    }

    #[test]
    fn an_exact_side_of_0_takes_no_space() {
        let mut column = container(rect2(0., 0., 10., 10.), UiAxis::Y, true);
        // A line of 0: no height, but all the width.
        assert_eq!(column.alloc_exact(vec2(0., 0.), Vector2::new(false, true)), rect2(0., 10., 10., 0.));
        assert_eq!(column.remaining(), rect2(0., 0., 10., 10.));
        assert_eq!(column.alloc_exact(vec2(0., 2.), Vector2::splat(true)), rect2(0., 8., 0., 2.));
    }

    #[test]
    fn a_row_starts_from_the_left() {
        let mut row = container(rect2(0., 0., 10., 10.), UiAxis::X, true);
        assert_eq!(row.alloc(vec2(3., 2.)), rect2(0., 8., 3., 2.));
        row.space(1.);
        assert_eq!(row.alloc(vec2(2., 0.)), rect2(4., 0., 2., 10.));
        // With y going down, the top is the smallest y.
        let mut down = container(rect2(0., 0., 10., 10.), UiAxis::Y, false);
        down.alloc(vec2(0., 2.));
        assert_eq!(down.alloc(vec2(0., 2.)), rect2(0., 2., 10., 2.));
    }

    #[test]
    fn a_grid_fills_rows_from_the_top_left() {
        let mut grid = container(rect2(0., 0., 10., 10.), UiAxis::Y, true).with_cells(vec2(4., 2.));
        assert_eq!(grid.cells.unwrap().columns, 2);
        assert_eq!(grid.alloc(Vec2::ZERO), rect2(0., 8., 4., 2.));
        assert_eq!(grid.alloc(Vec2::ZERO), rect2(4., 8., 4., 2.));
        assert_eq!(grid.alloc(Vec2::ZERO), rect2(0., 6., 4., 2.));
        assert_eq!(grid.used, 4.);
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
