use super::*;

/// The GPU surface of the main window.
pub type AppWindowSurface = GpuSurfaceConfigured<'static>;
/// The main window, with its GPU surface.
pub type AppWindow = hexga_event_loop::window::Window<AppWindowSurface>;
