//! The parameters of the debug menu of the engine: see `DebugMenu` in `hexga_engine`.
use super::*;
use hexga::bit_flags::bit_index;

/// A panel of the debug menu.
#[bit_index(default = one)]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub enum DebugPanel {
    /// The frames per second, the updates per second, and the time of a frame.
    Frame,
    /// The time of the last frames, stacked by what took it (draw, update, events, engine).
    Timeline,
    /// The memory of the cpu and of the gpu in use, and what the frames allocate.
    Memory,
    /// What the frames draw: draw calls, vertices, textures...
    Draw,
    /// The pages of the texture packer, with their textures.
    Textures,
    /// The loaded assets, sorted by type, size, load time or path.
    Assets,
    /// The shortcuts of the app (debug menu, screenshot, fullscreen...), to remap them.
    Shortcuts,
    /// The wireframe of what the app draws, the screenshots and the exports of the profiler.
    Render,
    /// Live editing of reusable UI themes and named presentation rules.
    UiDesign,
}

impl DebugPanel {
    /// The title of the panel, like `Frame` or `Shortcuts`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Frame => "Frame",
            Self::Timeline => "Timeline",
            Self::Memory => "Memory",
            Self::Draw => "Draw",
            Self::Textures => "Textures",
            Self::Assets => "Assets",
            Self::Shortcuts => "Shortcuts",
            Self::Render => "Render",
            Self::UiDesign => "UI design",
        }
    }

    pub const fn category(self) -> &'static str {
        match self {
            Self::Frame | Self::Timeline | Self::Memory | Self::Draw => "Performance",
            Self::Textures | Self::Assets => "Resources",
            Self::Shortcuts | Self::Render => "Tools",
            Self::UiDesign => "Interface design",
        }
    }
}

/// The debug menu of the engine: opened and closed with the shortcut of [`AppShortcut::debug_menu`] (`F7` by default), or with a
/// small button in a corner of the window.
///
/// Each of its [`DebugPanel`] can be pinned: it is still shown once the menu is closed, ex: the frames per second over the game.
///
/// By default, the menu can be opened in debug ([`Self::DEBUG`]), and not in release ([`Self::NONE`]).
///
/// ```
/// use hexga_engine_core::prelude::*;
/// // The frames per second always shown, even in release.
/// let menu = DebugMenuParam::DEBUG.with_pinned(DebugPanel::Frame.flags());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DebugMenuParam {
    /// The menu can be opened.
    pub enabled: bool,
    /// The menu is open when the app starts.
    pub open: bool,
    /// A small button in a corner of the window opens the menu, when it is closed.
    pub button: bool,
    /// The panels open in the menu, the others are only listed.
    pub panels: DebugPanelFlags,
    /// The panels still shown when the menu is closed. Even if the menu can't be opened.
    pub pinned: DebugPanelFlags,
    /// The edges of the triangles drawn by the app, over them: see [`Wireframe`]. Not over the debug menu.
    pub wireframe: Option<Wireframe>,
}

impl DebugMenuParam {
    /// Can be opened, with its button, closed when the app starts.
    pub const DEBUG: Self = Self { enabled: true, open: false, button: true, panels: DebugPanelFlags::Frame, pinned: DebugPanelFlags::EMPTY, wireframe: None };
    /// Can't be opened, and nothing is shown.
    pub const NONE: Self = Self { enabled: false, open: false, button: false, panels: DebugPanelFlags::EMPTY, pinned: DebugPanelFlags::EMPTY, wireframe: None };

    pub fn with_enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
    pub fn with_open(self, open: bool) -> Self {
        Self { open, ..self }
    }
    pub fn with_button(self, button: bool) -> Self {
        Self { button, ..self }
    }
    pub fn with_panels(self, panels: DebugPanelFlags) -> Self {
        Self { panels, ..self }
    }
    pub fn with_pinned(self, pinned: DebugPanelFlags) -> Self {
        Self { pinned, ..self }
    }
    pub fn with_wireframe(self, wireframe: Option<Wireframe>) -> Self {
        Self { wireframe, ..self }
    }

    /// The panels to show: the [`Self::panels`] open in the menu if it is open, else the [`Self::pinned`] ones.
    pub fn shown(&self) -> DebugPanelFlags {
        if self.enabled && self.open { self.panels } else { self.pinned }
    }
}

impl Default for DebugMenuParam {
    fn default() -> Self {
        Self::DEBUG
        //if cfg!(debug_assertions) { Self::DEBUG } else { Self::NONE }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_panels_stay_once_closed() {
        let menu = DebugMenuParam::DEBUG.with_panels(DebugPanel::Frame | DebugPanel::Assets).with_pinned(DebugPanel::Frame.flags());
        assert_eq!(menu.shown(), DebugPanel::Frame.flags());
        assert_eq!(menu.with_open(true).shown(), DebugPanel::Frame | DebugPanel::Assets);
        // Never open when it can't be.
        assert_eq!(menu.with_open(true).with_enabled(false).shown(), DebugPanel::Frame.flags());
        assert!(DebugMenuParam::NONE.shown().is_empty());
    }
}
