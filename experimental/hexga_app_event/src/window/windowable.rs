//! What every window has ([`Windowable`]): a window of the platform, or one drawn by a ui inside another window.
use super::*;

/// What every window has: a window of the platform, or one drawn by a ui inside another window (ex: `hexga_ui`'s
/// `UiWindow`).
///
/// What only the windows of the platform can do (the monitors, the cursor, the taskbar...) is in the `WindowableNative`
/// trait of `hexga_event_loop`.
pub trait Windowable {
    /// How it is ordered with the other windows.
    fn level(&self) -> WindowLevel;
    fn set_level(&mut self, level: WindowLevel) -> &mut Self;
    fn with_level(mut self, level: WindowLevel) -> Self
    where
        Self: Sized,
    {
        self.set_level(level);
        self
    }

    /// It has a button to close it.
    fn is_closable(&self) -> bool;
    fn set_closable(&mut self, closable: bool) -> &mut Self;
    fn with_closable(mut self, closable: bool) -> Self
    where
        Self: Sized,
    {
        self.set_closable(closable);
        self
    }
}

/// A window level groups windows with respect to their z-position.
///
/// The relative ordering between windows in different window levels is fixed.
/// The z-order of a window within the same window level may change dynamically on user interaction.
///
/// ## Platform-specific
///
/// - **iOS / Android / Web / Wayland:** Unsupported.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum WindowLevel {
    /// The window will always be below normal windows.
    ///
    /// This is useful for a widget-based app.
    AlwaysOnBottom,

    /// The default.
    #[default]
    Normal,

    /// The window will always be on top of normal windows.
    AlwaysOnTop,
}

#[cfg(feature = "winit")]
impl From<WindowLevel> for winit::window::WindowLevel {
    fn from(value: WindowLevel) -> Self {
        use winit::window::WindowLevel as W;
        match value {
            WindowLevel::AlwaysOnBottom => W::AlwaysOnBottom,
            WindowLevel::Normal => W::Normal,
            WindowLevel::AlwaysOnTop => W::AlwaysOnTop,
        }
    }
}
