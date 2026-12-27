//! The cursor drawn by the engine, at the end of each frame (see [`CurrentCursor::set_software`]).
use super::*;
use crate::event_loop::window::{CursorImage, SoftwareCursor};
use std::sync::Arc;

/// Draws the [`SoftwareCursor`] on top of the frame. Keeps the texture of its image.
#[derive(Default)]
pub(crate) struct SoftwareCursorDrawer {
    texture: Option<(Arc<CursorImage>, Texture)>,
}

impl SoftwareCursorDrawer {
    /// Draws the cursor at the mouse, over everything drawn in the frame: the state of [`Draw`] is back after it.
    ///
    /// Returns whether the cursor is animated: the next frame has to be drawn even if nothing else changes.
    pub(crate) fn draw(&mut self) -> bool {
        let Some(cursor) = CurrentCursor.software() else {
            // Not kept: the system draws it.
            self.texture = None;
            return false;
        };
        // The whole window, like at the beginning of the frame: the app may have left another viewport.
        let window = CurrentWindow.size();
        if !Input.is_mouse_inside() || window.x <= 0 || window.y <= 0 {
            return cursor.animated;
        }
        let window_size = window.to_float();

        let texture = match &self.texture {
            Some((image, texture)) if Arc::ptr_eq(image, &cursor.image) => texture.clone_handle(),
            _ => {
                let texture = Texture::from(&cursor.image.image);
                self.texture = Some((cursor.image.clone(), texture.clone_handle()));
                texture
            }
        };

        // In pixels, `y` going down, on whole pixels: the image stays sharp.
        let size = cursor.image.image.size().to_float() * cursor.scale;
        let top_left = (Input.mouse_pos() - cursor.image.center.to_float() * cursor.scale).round();
        // In the normalized device coordinates of the whole window: from -1 to 1, `y` going up.
        let bottom_left = vec2(top_left.x / window_size.x * 2. - 1., 1. - (top_left.y + size.y) / window_size.y * 2.);
        let rect = Rect2::new(bottom_left, size / window_size * 2.);

        let (param, color, mix) = (Draw.draw_param(), Draw.color(), Draw.color_mix());
        let viewport = Viewport { rect: window_size.to_rect().into(), ..Viewport::default() };
        let sampler = if cursor.scale.fract() == 0. { Sampler::NEAREST } else { Sampler::LINEAR };
        Draw.set_draw_param(DrawParam { viewport, scissor: window.to_rect(), sampler: Some(sampler), ..DrawParam::default() });
        Draw.set_color(Color::WHITE).set_color_mix(ColorMix::IDENTITY);
        Draw.quad().rect(rect).texture(&texture);
        Draw.set_draw_param(param).set_color(color).set_color_mix(mix);
        cursor.animated
    }
}
