use super::*;

mod ui_number;
pub use ui_number::*;

pub mod prelude {
    pub use super::ui_number::{RectUi, RectUiOf, UiNumber, UiScale, VecUi, VecUiOf};
}

pub mod traits {
    pub use super::ui_number::UiConvert;
}
