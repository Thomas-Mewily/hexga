#![doc = include_str!("../README.md")]
use hexga_app_event::prelude::*;
use hexga_bit_flags::bit_index;
use hexga_core::prelude::*;
use hexga_draw::prelude::*;
use hexga_event::prelude::*;
use hexga_image::prelude::*;
use hexga_math::prelude::*;
use hexga_utils::focus::{Continuity, FocusScaling};
use hexga_calendar::{Date, days_in_month};
use hexga_app_event::input::{KeyNamed, KeyText};

/// What the units depend on, defined in `hexga_draw`.
pub use hexga_draw::ui::{GetUiResolution, UiResolution};

mod ui_range;
pub use ui_range::*;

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

mod ui_dyn_theme;
pub use ui_dyn_theme::*;

mod ui_look;
pub use ui_look::*;

mod ui_design;
pub use ui_design::*;

mod ui_layout;
pub use ui_layout::*;

mod ui_memory;
pub use ui_memory::*;

mod ui_touch;
pub use ui_touch::*;

mod ui_find;
pub use ui_find::*;

mod ui_text_edit;
pub use ui_text_edit::*;

mod ui_overlay;
pub use ui_overlay::*;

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
    pub use super::{UiDynTheme, UiDynThemeScope};
    pub use super::{UiLayoutTheme, UiLengthEdit, UiStylePatch, UiWidgetLayout, UiLayoutFiles};
    pub use crate::ui_format;
    pub use hexga_app_event::window::WindowLevel;
    pub use hexga_draw::ui::prelude::*;
    pub use super::traits::*;
    pub use super::{
        UiRange, UiRangeSource, UiAlign, UiAlloc, UiArea, UiAreaPressable, UiAreaToggle, UiAxis, UiButton, UiCheckbox, UiDefaultTheme, UiFlatTheme, UiFloat, UiID, UiImage, UiSlice, UiSlices, UiThemeShape, UiInteraction, UiLightbox, UiList, UiListed, UiLook,
        UiMargin, UiOutput, UiPalette, UiProgressBar, UiProgressShape, UiRadio, UiRect, UiScope, UiStyleScope, UiScroll, UiScrollLayout, UiScrollList, UiScrollParam, UiScrollPos, UiSense,
        UiSeparator, UiSeparatorAxis, UiState, UiStyle, UiStrID, UiText, UiTextAllow, UiTextAllowFlags, UiTextBlock, UiTextFormat, UiTextFormatFlags, UiTextKind,
        UiTextSpan, UiToggled, UiToggleLook, UiVec, UiVecOf, UiWindow, UiWindowButton, UiWindowMode, UiWindowState, UiWriter,
    };
    pub use super::{UiActions, UiChoice, UiCollection, UiFloating, UiIcon, UiIconKind, UiNumber, UiPick, UiSectionPart, UiSections};
    pub use super::{UiActionsLook, UiChoiceLook, UiCollectionLook, UiConcept, UiFloatingLook, UiLookKind, UiLookPatch, UiLooks, UiNumberLook, UiSectionsLook};
    pub use super::{UiFingerAxes, UiGesture};
    pub use super::{UiCursor, UiDevice, UiDirection, UiFind, UiDrag, UiDropOver, UiFlow, UiKeyPress, UiMenuItem, UiSide};
    pub use super::{UiNumberEdited, UiNumberInput, UiSlid, UiSlider, UiTextEdited, UiTextInput};
    pub use super::{UiCalendar, UiColorButton, UiColorPicker, UiComboBox, UiDatePicked, UiDatePicker, UiPopup};
    pub use super::{UiCollapsing, UiDock, UiDockNode, UiDockWindow, UiPlot, UiPlotKind, UiRepartition, UiRepartitionShape, UiTable, UiTabled};
    pub use super::{UiInputButton, UiInputIcon, UiKeyBinding, UiVirtualJoystick, UiVirtualKeyboard, UiKeyboardAllow, UiKeyboardAllowFlags, UiKeyboardLayout};
    pub use super::{UiBatterie, UiTutoButton, UiTutoKeyboard, UiTutoLabel, UiTutoLine, UiTutoMouse, UiTutoNames, UiTutoText};
    #[cfg(feature = "gamepad")]
    pub use super::{UiTutoDpad, UiTutoGamepad, UiTutoStick};
    pub use super::{UiDialogue, UiDialogueBox, UiRadial, UiRadialMenu};
    pub use super::{UiBytes, UiCamera, UiConsole, UiCurveEditor, UiFileDialog, UiFileEntry, UiGradientEditor, UiGraphed, UiHistory, UiLink, UiPathBar, UiMemoryFileSystem, UiFs, UiFileExplorer, UiNode, UiNodeGraph, UiPath, UiTimeline, UiTrack};
    #[cfg(not(target_arch = "wasm32"))]
    pub use super::UiStdFileSystem;
    #[cfg(feature = "serde")]
    pub use super::{UiSerdeEditor, UiSerdeFormat, UiSerdeInspector};
}

pub mod traits {
    pub use hexga_draw::ui::traits::*;
    pub use hexga_app_event::window::traits::Windowable;
    pub use super::{UiConvert, UiDrawer, UiElement, UiElementExt, UiFileSystem, UiFormat, UiInspect, UiResolutionMeasure, UiTheme};
}
