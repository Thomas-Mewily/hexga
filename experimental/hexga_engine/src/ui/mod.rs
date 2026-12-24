//! The ui of `hexga_ui`, drawn with [`Draw`]: it is a [`UiDrawer`].
//!
//! Its units depend on the screen: [`UiFloat`], [`UiVec`] and [`UiRect`], converted with `to_world()` and `to_pixel()`.
use super::*;

mod ui_float;
pub use ui_float::*;

mod ui_drawer;
pub(crate) use ui_drawer::{begin_ui_frame, end_ui_frame};

mod ui_theme;
pub use ui_theme::{UiDrawTheme, UiGlass, UiThemeImage};

pub use hexga_engine_core::ui::*;

pub mod prelude {
    pub use hexga_engine_core::ui::prelude::*;
    pub use super::{UiDrawTheme, UiGlass, UiThemeImage};
}

pub mod traits {
    pub use super::ui_float::UiConvertExt;
    pub use hexga_engine_core::ui::traits::*;
}

pub(crate) mod native;
