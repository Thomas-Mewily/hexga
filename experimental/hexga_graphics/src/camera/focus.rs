//! [`FocusRect`] (in `hexga_utils`): a rectangle of the world a 2D camera must show, whatever the size of the viewport.
use super::*;

pub use hexga::utils::focus::{Continuity, FocusAspect, FocusRect, FocusScaling, FocusedRect};

/// A 2D camera, for its viewport.
impl<F: Float> GetCamera<F> for FocusedRect<F> {
    fn have_depth(&self) -> bool {
        false
    }
}
