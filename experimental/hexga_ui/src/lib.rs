#![doc = include_str!("../README.md")]
use hexga_core::prelude::*;
use hexga_math::prelude::*;
use hexga_utils::button::ButtonStateEvolution;

/// What the units depend on, defined in `hexga_draw`.
pub use hexga_draw::prelude::*;

mod element;
pub use element::*;

mod ui_convert;
pub use ui_convert::*;

mod ui_layout;
pub use ui_layout::*;

pub mod prelude {
    pub use hexga_draw::ui::prelude::*;
    pub use super::traits::*;
    pub use super::{RectUi, RectangleUi, UiNumber, VecUi, VecUiOf};
}

pub mod traits {
    pub use hexga_draw::ui::traits::*;
    pub use super::{UiConvert, UiScaleMeasure};
}
