use super::*;
use std::ops::Deref;

/// While it lives, [`Draw`] shows the rectangle asked to [`Draw::focus`]. When dropped, the previous camera and viewport are back.
///
/// Gives what is visible: it is a [`FocusedRect`] through [`Deref`].
///
/// Drop it before the next frame.
#[must_use = "the focus ends when the scope is dropped"]
pub struct FocusScope {
    focused: FocusedRect,
    old_camera: Camera,
    old_viewport: Viewport,
}

impl Draw {
    /// Shows a rectangle of the world in the current viewport, until the scope is dropped.
    ///
    /// ```ignore
    /// {
    ///     let focused = Draw.focus(rect2(0., 0., 16., 9.));
    ///     Draw.quad(DrawQuad::new(focused.got, Color::BLACK)); // the whole viewport
    ///     Draw.quad(DrawQuad::new(focused.expected, Color::BLUE)); // the 16x9 rectangle
    /// }
    /// // The previous camera is back.
    /// ```
    pub fn focus(&mut self, focus: impl Into<FocusRect>) -> FocusScope {
        let viewport = self.viewport();
        self.focus_in(viewport, focus)
    }

    /// Like [`Self::focus`] in another viewport, ex: a part of the screen. The current viewport is also back at the end of the scope.
    ///
    /// ```ignore
    /// // Split screen
    /// for (viewport, player) in Draw.viewport().split_x(2.).zip(&players) {
    ///     let focused = Draw.focus_in(viewport, Rect2::new_centered(player.pos, vec2(16., 9.)));
    ///     draw_world();
    /// }
    /// ```
    pub fn focus_in(&mut self, viewport: Viewport, focus: impl Into<FocusRect>) -> FocusScope {
        let scope = FocusScope { focused: focus.into().focus_in(viewport.area), old_camera: self.camera(), old_viewport: self.viewport() };
        self.set_viewport(Viewport { area: scope.focused.viewport, depth: viewport.depth });
        self.set_camera(scope.focused.camera());
        scope
    }

    /// [`Self::focus`] during `f`: the previous camera and viewport are back after it.
    ///
    /// ```ignore
    /// Draw.focus_scope(rect2(0., 0., 16., 9.), |focused| {
    ///     Draw.quad(DrawQuad::new(focused.expected, Color::BLUE));
    /// });
    /// ```
    pub fn focus_scope<O>(&mut self, focus: impl Into<FocusRect>, f: impl FnOnce(&FocusedRect) -> O) -> O {
        f(&self.focus(focus))
    }

    /// [`Self::focus_in`] during `f`: the previous camera and viewport are back after it.
    pub fn focus_scope_in<O>(&mut self, viewport: Viewport, focus: impl Into<FocusRect>, f: impl FnOnce(&FocusedRect) -> O) -> O {
        f(&self.focus_in(viewport, focus))
    }
}

impl Deref for FocusScope {
    type Target = FocusedRect;
    fn deref(&self) -> &FocusedRect {
        &self.focused
    }
}

impl Drop for FocusScope {
    fn drop(&mut self) {
        Draw.set_viewport(self.old_viewport.clone());
        Draw.set_camera(self.old_camera);
    }
}
