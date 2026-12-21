#![doc = include_str!("../README.md")]
use hexga_core::prelude::*;
use hexga_draw::prelude::*;
use hexga_image::prelude::*;
use hexga_math::prelude::*;
use hexga_utils::button::prelude::*;

/// What the units depend on, defined in `hexga_draw`.
pub use hexga_draw::ui::{GetUiResolution, UiResolution};

mod ui_float;
pub use ui_float::*;

mod ui_convert;
pub use ui_convert::*;

mod ui_layout;
pub use ui_layout::*;

mod ui_drawer;
pub use ui_drawer::*;

mod element;
pub use element::*;

pub mod prelude {
    pub use hexga_draw::ui::prelude::*;
    pub use super::traits::*;
    pub use super::{
        UiAxis, UiButton, UiButtonState, UiCheckbox, UiContainer, UiFixedList, UiFloat, UiInput, UiLayout, UiList, UiMargin, UiOutput, UiProgressBar, UiRadio,
        UiRect, UiRectangle, UiScope, UiSeparator, UiSeparatorAxis, UiStyle, UiVec, UiVecOf,
    };
}

pub mod traits {
    pub use hexga_draw::ui::traits::*;
    pub use super::{UiConvert, UiDrawer, UiElement, UiElementExt, UiResolutionMeasure};
}
