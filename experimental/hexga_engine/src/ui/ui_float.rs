use super::*;

impl GetUiResolution for Draw {
    /// What a [`UiFloat`] depends on: the current monitor, window, viewport and matrix.
    ///
    /// Without a monitor (ex: in a browser that doesn't say it), the window is used instead.
    fn ui_resolution(&self) -> UiResolution {
        let viewport = self.viewport().rect.size;
        if let Some((window, monitor)) = super::native::resolution() {
            return UiResolution::new(monitor, window, viewport, &self.matrix());
        }
        let (window, monitor) = CurrentWindow::try_with(|window| (window.size().to_float(), window.current_monitor().map(|monitor| monitor.size().to_float())))
            .unwrap_or((viewport, None));
        UiResolution::new(monitor, window, viewport, &self.matrix())
    }
}

/// Converts a [`UiFloat`], a [`UiVec`] or a [`UiRect`] with the current monitor, window, viewport and matrix of [`Draw`].
///
/// ```ignore
/// // A square of 5% of the monitor, wherever the camera looks at.
/// let size = UiVec::splat(UiFloat::monitor_min(0.05));
/// Draw.quad().pos(pos).size(size.to_world()).color(Color::RED);
/// ```
pub trait UiConvertExt: UiConvert {
    /// In the unit of the current world.
    fn to_world(&self) -> Self::World {
        self.to_world_in(&Draw.ui_resolution())
    }
    /// In pixels, rounded to the nearest.
    fn to_pixel(&self) -> Self::Pixel {
        self.to_pixel_in(&Draw.ui_resolution())
    }
}
impl<T: UiConvert + ?Sized> UiConvertExt for T {}
