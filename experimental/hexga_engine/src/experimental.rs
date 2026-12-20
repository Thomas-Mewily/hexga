use super::*;
use crate::event_loop::window::{UserAttentionType, WindowButtonFlags, WindowLevel};

/// The window. Use [`CurrentWindow`].
pub static WINDOW: SingletonOptionRw<AppWindow> = SingletonOptionRw::uninit();
pub static GRAPHICS: SingletonOptionMutex<Graphics> = SingletonOptionMutex::uninit();
pub static INPUT: SingletonLazyRw<InputState> = SingletonLazyRw::default();

