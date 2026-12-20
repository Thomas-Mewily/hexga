
The default render matrix should be pixel coordinates identity, but (0, 0) is the center of the window. X positive is right, Y positive is Up (not down)


User should use 
pub fn focus(&mut self, focus: impl Into<FocusRect>) -> FocusScope.

(It basically a way to remap the current viewport position)


Viewport : Rect2f // the portion of the screen where to draw. // Coordinate Mapping

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ViewportRect<F: Float = float> {
    /// The portion of the current render target
    pub render_target: Rectangle2<F>,
    /// How source coordinate remap to the current rectangle
    pub remapped : Rectangle2<F>,
}

pub struct ViewportOption
{
    pub depth: Range<F>,
    pub clip: bool,
}


#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viewport<F: Float = float> {

    pub rect: ViewportRect, // + Deref/Deref

    pub depth: Range<F>,
    pub clip: bool,

    pub clip: bool, // <- scissor api is removeed, replaced by this field.
}

No bad because focus is just about the area transformation ?

pub triat IViewport
{
    fn area(&self) -> Rect2f;
    fn set_area(&mut self, a: Rect2f) -> &mut Self;

    fn depth/set_depth...
    fn clip/set_clip...

    // fn focus go here.
}

impled for Has<Viewport>, so Viewport and the immediates api structs.

Draw.set_cl




# Rework code

Also this suck, make it a trait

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

Always prefer trait to self impl, it's good to share behavior.

# Draft / Don't do it

The default render matrix should be pixel coordinates identity, but (0, 0) is the center of the window. X positive is right, Y positive is Up (not down)



#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ViewportRect<F: Float = float> {
    /// The portion of the current render target
    pub render_target: Rectangle2<F>,
    /// How source coordinate remap to the current rectangle (litteraly use the `remap` fn)
    pub remapped : Rectangle2<F>,
}

pub struct ViewportOption
{
    pub depth: Range<F>,
    pub clip: bool,
}


#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viewport<F: Float = float> {

    pub rect: ViewportRect, // + Deref/Deref

    pub depth: Range<F>,
    pub clip: bool,

    pub clip: bool, // <- scissor api is removeed, replaced by this field.
}