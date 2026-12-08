use super::*;
use crate::event_loop::window::{UserAttentionType, WindowButtonFlags, WindowLevel};

pub static WINDOW: SingletonOptionMutex<AppWindow> = SingletonOptionMutex::uninit();
pub static GRAPHICS: SingletonOptionMutex<Graphics> = SingletonOptionMutex::uninit();
pub static INPUT: SingletonLazyRw<InputState> = SingletonLazyRw::default();

