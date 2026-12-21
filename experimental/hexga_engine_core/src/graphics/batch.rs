//! Joins the consecutive draw calls that only read other textures of the same gpu texture (a page of the atlas): each glyph of a
//! text is a texture, so a text would be one draw call for each of its chars.
//!
//! The part of the gpu texture that a texture is belongs to the uniform of its draw call (see `shader_base.wgsl`). Here it is applied
//! to the uv of the vertices instead, so the draw calls joined share one uniform: the whole gpu texture.
//!
//! Each element of a ui is clipped by its own scissor: a scissor that cuts nothing of the geometry can be replaced by a bigger one.
use super::*;

/// A pixel is drawn when its center is in the geometry and in the scissor: the centers outside of a scissor are half a pixel away from
/// it, so a geometry that is outside of it by less than that is not cut.
const SCISSOR_MARGIN: float = 0.25;

/// A draw call of the frame, once joined with the next ones: see [`GpuRender::batch_draw_calls`].
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Batch {
    /// The uv of its vertices are the ones of its gpu texture, and not of its texture.
    pub(crate) in_page: bool,
    /// Where its geometry is drawn, in the pixels of its target. `None` before it is computed, `Some(None)` when it can't be known
    /// (some of it is behind the camera...).
    bounds: Option<Option<MinMax<float, 2>>>,
}

impl GpuRender {
    /// Joins the draw calls of the frame when it draws the same thing, in the same order: before its vertices are sent to the gpu.
    /// `window_size`: the size of the target `None`.
    pub(crate) fn batch_draw_calls(&mut self, render: &mut ImmediateRender, window_size: Vec2i) {
        let ImmediateRender { geometry, draw_call: calls } = render;
        self.batches.clear();
        // The draw calls kept are moved at the beginning.
        let mut kept = 0;
        for i in 0..calls.len() {
            if calls[i].is_geometry_empty() {
                continue;
            }
            let (before, after) = calls.split_at_mut(i);
            if let (Some(last), Some(batch)) = (before[..kept].last_mut(), self.batches.last_mut())
                && join(last, batch, &mut after[0], geometry.vertices_mut(), &self.white_pixel, window_size)
            {
                continue;
            }
            calls.swap(kept, i);
            self.batches.push(Batch::default());
            kept += 1;
        }
        calls.truncate(kept);
    }
}

/// Draws `next` with `last`, the draw call before it, if it can: `false` else, and nothing changes. `batch`: the one of `last`.
fn join(last: &mut DrawCall, batch: &mut Batch, next: &mut DrawCall, vertices: &mut [Vertex], white_pixel: &TextureSampled, window_size: Vec2i) -> bool {
    let (Some(geometry), Some(added)) = (batchable_geometry(last), batchable_geometry(next)) else {
        return false;
    };
    let (texture, added_texture) = (last.textures[0].clone_handle(), next.textures[0].clone_handle());
    let (texture, added_texture) = (texture.as_ref(), added_texture.as_ref());
    let raw = |texture: Option<&TextureSampled>| texture.unwrap_or(white_pixel).raw().clone_handle();
    // A white pixel is the same with any filter.
    let same_filter = match (texture, added_texture) {
        (Some(texture), Some(added)) => last.sampler.unwrap_or(texture.sampler).filter == next.sampler.unwrap_or(added.sampler).filter,
        _ => true,
    };
    // The default shader doesn't read its parameters. The scissor is compared last: it needs the geometry.
    let same_param = last.camera == next.camera && last.viewport == next.viewport && last.render_state == next.render_state && last.target == next.target;
    let follows = geometry.vertices.end == added.vertices.start && geometry.indices.end == added.indices.start;
    if !same_filter
        || !same_param
        || !follows
        || raw(texture) != raw(added_texture)
        || !(batch.in_page || is_inside(texture, &vertices[geometry.vertices.as_std()]))
        || !is_inside(added_texture, &vertices[added.vertices.as_std()])
    {
        return false;
    }
    let target_size = last.target.as_ref().map_or(window_size, RenderTarget::size);
    let pixels = |range: std::ops::Range<usize>| pixel_bounds(last, target_size, &vertices[range]);
    let union = |a: Option<MinMax<float, 2>>, b: Option<MinMax<float, 2>>| a.zip(b).map(|(a, b)| MinMax::new(a.min.min(b.min), a.max.max(b.max)));
    if last.scissor != next.scissor {
        let batch_bounds = *batch.bounds.get_or_insert_with(|| pixels(geometry.vertices.as_std()));
        let added_bounds = pixels(added.vertices.as_std());
        let Some(scissor) = shared_scissor(last.scissor, batch_bounds, next.scissor, added_bounds) else {
            return false;
        };
        last.scissor = scissor;
        batch.bounds = Some(union(batch_bounds, added_bounds));
    } else if let Some(batch_bounds) = batch.bounds {
        // Kept up to date once known: computing them again for the whole batch each time would be quadratic.
        batch.bounds = Some(union(batch_bounds, pixels(added.vertices.as_std())));
    }

    if !std::mem::replace(&mut batch.in_page, true) {
        move_uv_in_page(texture, &mut vertices[geometry.vertices.as_std()], white_pixel);
    }
    move_uv_in_page(added_texture, &mut vertices[added.vertices.as_std()], white_pixel);
    if last.textures[0].is_none() {
        // The filter is the one of the first real texture.
        last.textures[0] = next.textures[0].take();
        last.sampler = next.sampler;
    }
    last.geometry = DrawGeometry::Immediate(DrawGeometryImmediate {
        vertices: (geometry.vertices.start..added.vertices.end).into(),
        indices: (geometry.indices.start..added.indices.end).into(),
    });
    true
}

/// The geometry of a draw call that can be joined with other ones: with the default shader, that only reads the first texture. Another
/// shader can do anything with the uv.
fn batchable_geometry(call: &DrawCall) -> Option<DrawGeometryImmediate> {
    match call.geometry {
        DrawGeometry::Immediate(geometry) if call.shader.is_none() && call.textures[1..].iter().all(Option::is_none) => Some(geometry),
        _ => None,
    }
}

/// The texture is only read inside of it: else it needs the address of its sampler (repeat, mirror...), which is applied by the shader.
fn is_inside(texture: Option<&TextureSampled>, vertices: &[Vertex]) -> bool {
    texture.is_none() || vertices.iter().all(|vertex| (0.0..=1.0).contains(&vertex.uv[0].x) && (0.0..=1.0).contains(&vertex.uv[0].y))
}

/// From the uv of the texture to the ones of its gpu texture: the center of the white pixel when there is no texture.
fn move_uv_in_page(texture: Option<&TextureSampled>, vertices: &mut [Vertex], white_pixel: &TextureSampled) {
    let rect = texture.unwrap_or(white_pixel).uv_rect();
    for Vertex { uv: [uv, ..], .. } in vertices {
        let inside = if texture.is_some() { *uv } else { gvec2(0.5, 0.5) };
        *uv = rect.pos + inside * rect.size;
    }
}

/// The scissor that draws the geometries of two draw calls like their own scissors do, if there is one. The bounds are the ones of
/// [`pixel_bounds`].
fn shared_scissor(scissor: Scissor, bounds: Option<MinMax<float, 2>>, next_scissor: Scissor, next_bounds: Option<MinMax<float, 2>>) -> Option<Scissor> {
    let covers = |scissor: Scissor, bounds: Option<MinMax<float, 2>>| {
        bounds.is_some_and(|bounds| {
            let scissor = MinMax::from(scissor.to_float());
            bounds.min.all_with(scissor.min, |bound, min| bound >= min - SCISSOR_MARGIN)
                && bounds.max.all_with(scissor.max, |bound, max| bound <= max + SCISSOR_MARGIN)
        })
    };
    match (covers(scissor, bounds), covers(next_scissor, next_bounds)) {
        // Neither cuts anything: the one around both.
        (true, true) => Some(Scissor::from_min_max(scissor.pos.min(next_scissor.pos), (scissor.pos + scissor.size).max(next_scissor.pos + next_scissor.size))),
        (false, true) => covers(scissor, next_bounds).then_some(scissor),
        (true, false) => covers(next_scissor, bounds).then_some(next_scissor),
        (false, false) => None,
    }
}

/// Where the vertices of the draw call are, in the pixels of a target of `target_size`: like the gpu does it (see
/// `Graphics::render_frame`). `None` when some of them are behind the camera.
fn pixel_bounds(call: &DrawCall, target_size: Vec2i, vertices: &[Vertex]) -> Option<MinMax<float, 2>> {
    let viewport = target_size.to_rect().to_float().intersect_or_empty(call.viewport.rect);
    let mut bounds = MinMax::new(Vec2::splat(float::INFINITY), Vec2::splat(float::NEG_INFINITY));
    for vertex in vertices {
        let clip = call.camera.matrix * vec4(vertex.pos.x as float, vertex.pos.y as float, vertex.pos.z as float, 1.);
        if !(clip.w > float::EPSILON) {
            return None;
        }
        // The y of the pixels goes down.
        let ndc = vec2(clip.x / clip.w, -clip.y / clip.w);
        let pixel = viewport.pos + (ndc + Vec2::ONE) * 0.5 * viewport.size;
        bounds = MinMax::new(bounds.min.min(pixel), bounds.max.max(pixel));
    }
    Some(bounds)
}
