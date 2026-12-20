#![doc = include_str!("../README.md")]
use hexga_core::prelude::*;
use hexga_utils::button::ButtonStateEvolution;

/// The units that depend on the screen, defined in `hexga_draw`.
pub use hexga_draw::ui::{RectUi, RectUiOf, GetUiScale, UiConvert, UiNumber, UiScale, VecUi, VecUiOf};

mod ui_layout;
pub use ui_layout::*;

pub mod prelude {
    pub use hexga_draw::ui::prelude::*;
}

pub mod traits {
    pub use hexga_draw::ui::traits::*;
}
