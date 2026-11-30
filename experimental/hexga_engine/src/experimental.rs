use super::*;
use hexga_event_loop::window::{UserAttentionType, WindowButtonFlags, WindowLevel};

pub static WINDOW: Singleton<AppWindow> = Singleton::uninit();
pub static GRAPHICS: Singleton<Graphics> = Singleton::uninit();
