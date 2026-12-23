#![doc = include_str!("../README.md")]
use hexga_app_event::prelude::*;
use hexga_bit_flags::bit_index;
use hexga_core::prelude::*;
use hexga_draw::prelude::*;
use hexga_event::prelude::*;
use hexga_image::prelude::*;
use hexga_math::prelude::*;
use hexga_utils::focus::{Continuity, FocusScaling};

/// What the units depend on, defined in `hexga_draw`.
pub use hexga_draw::ui::{GetUiResolution, UiResolution};

mod ui_float;
pub use ui_float::*;

mod ui_convert;
pub use ui_convert::*;

mod ui_id;
pub use ui_id::*;

mod ui_style;
pub use ui_style::*;

mod ui_theme;
pub use ui_theme::*;

mod ui_layout;
pub use ui_layout::*;

mod ui_memory;
pub use ui_memory::*;

mod ui_text_buffer;
pub use ui_text_buffer::*;

mod ui_state;
pub use ui_state::*;

mod ui_text_layout;
pub use ui_text_layout::*;

mod ui_drawer;
pub use ui_drawer::*;

mod element;
pub use element::*;

pub mod prelude {
    pub use crate::ui_format;
    pub use hexga_app_event::window::WindowLevel;
    pub use hexga_draw::ui::prelude::*;
    pub use super::traits::*;
    pub use super::{
        UiAlign, UiArea, UiAreaPressable, UiAreaToggle, UiAxis, UiButton, UiCheckbox, UiDefaultTheme, UiFloat, UiId, UiImage, UiInteraction, UiList, UiLook, UiMargin,
        UiOutput, UiPalette, UiProgressBar, UiRadio, UiRect, UiScope, UiScroll, UiScrollLayout, UiScrollList, UiScrollParam, UiScrollPos, UiSense, UiSeparator, UiSeparatorAxis, UiState, UiStyle,
        UiStrID, UiSwitch, UiText, UiTextAllow, UiTextAllowFlags, UiTextBlock, UiTextFormat, UiTextFormatFlags, UiTextKind, UiTextSpan, UiToggled, UiVec, UiVecOf, UiWindow, UiWindowMode, UiWriter,
    };
}

pub mod traits {
    pub use hexga_draw::ui::traits::*;
    pub use hexga_app_event::window::traits::Windowable;
    pub use super::{UiConvert, UiDrawer, UiElement, UiElementExt, UiFormat, UiPainter, UiResolutionMeasure, UiTheme};
}
