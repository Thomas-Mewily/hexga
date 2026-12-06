use super::*;

mod typedef;
pub use typedef::*;

mod layout;
pub use layout::*;

mod details;
pub use details::*;

mod grid;
pub use grid::*;

mod igrid;
pub use igrid::*;

mod entries;
pub use entries::*;

mod view;
pub use view::*;

mod iter;
pub use iter::*;

mod view_mut;
pub use view_mut::*;

mod iter_mut;
pub use iter_mut::*;

mod ispatial;
pub use ispatial::{GridNearestCells, GridNearestCellsMut};

pub mod prelude {
    use super::traits::*;
    pub use super::grid::GridOf;
    //pub use super::layout::{BijectionVectorToUsize, RowMajor, RowMajorYDown};
    pub use super::{igrid::GridErrorOf, typedef::*};
}

pub mod traits {
    pub use super::{
        igrid::{IGrid, ToGrid, VectorToGrid},
        layout::GridBijection,
    };
}
