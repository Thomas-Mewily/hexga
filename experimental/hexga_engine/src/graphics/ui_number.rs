use super::*;

impl Draw {
    /// What a [`UiNumber`] depends on: the current monitor, window, viewport and matrix.
    ///
    /// Without a monitor (ex: in a browser that doesn't say it), the window is used instead.
    pub fn ui_scale(&self) -> UiScale {
        let viewport = self.viewport().rect.size;
        let (window, monitor) = match WINDOW.try_get_mut() {
            Ok(window) => (window.size().to_float(), window.current_monitor().map(|monitor| monitor.size().to_float())),
            Err(_) => (viewport, None),
        };
        UiScale {
            monitor: monitor.filter(|size| size.x > 0. && size.y > 0.).unwrap_or(window),
            window,
            viewport,
            pixel_per_unit: UiScale::pixel_per_unit(&self.matrix(), viewport),
        }
    }
}

/// Converts a [`UiNumber`], a [`VecUi`] or a [`RectUi`] with the current monitor, window, viewport and matrix.
///
/// ```ignore
/// // A square of 5% of the monitor, wherever the camera looks at.
/// let size = VecUi::splat(UiNumber::monitor_min(0.05));
/// Draw.quad(DrawQuad::new(Rect2::new(pos, size.to_world()), Color::RED));
/// ```
pub trait UiConvertExt: UiConvert {
    /// In the unit of the current world.
    fn to_world(&self) -> Self::World {
        self.to_world_in(&Draw.ui_scale())
    }
    /// In pixels, rounded to the nearest.
    fn to_pixel(&self) -> Self::Pixel {
        self.to_pixel_in(&Draw.ui_scale())
    }
}
impl<T: UiConvert + ?Sized> UiConvertExt for T {}
