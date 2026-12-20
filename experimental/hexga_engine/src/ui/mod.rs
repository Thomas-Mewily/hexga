//! The units that depend on the screen: [`UiNumber`], [`VecUi`] and [`RectUi`], converted with `to_world()` and `to_pixel()`.
use super::*;

mod ui_number;
pub use ui_number::*;
pub use hexga_engine_core::ui::{RectUi, RectUiOf, GetUiScale, UiConvert, UiNumber, UiScale, VecUi, VecUiOf};

pub mod prelude {
    pub use super::{RectUi, RectUiOf, UiNumber, UiScale, VecUi, VecUiOf};
}

pub mod traits {
    pub use super::ui_number::UiConvertExt;
    pub use super::{GetUiScale, UiConvert};
}
