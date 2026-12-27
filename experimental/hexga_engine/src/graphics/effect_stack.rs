use super::*;

/// Several effects, one after the other: each one changes what the previous ones gave, ex: a wobble, then a chromatic
/// aberration, then a vignette.
///
/// One shader draws at a time, so the effects go through two [`RenderTarget`]s, in turn: each effect but the last draws the
/// whole texture once more, the last one draws it where it is asked. The effects that change nothing (no shader: an effect at
/// its default value) are skipped.
///
/// ```ignore
/// let mut effects = EffectStack::default();
/// loop {
///     AppLoop.next_frame().await;
///     // ... the scene drawn on `scene`, a render target.
///     effects.clear();
///     effects.push(Wobble { amplitude: 0.01, ..___() });
///     effects.push(Vignette { strength: 0.8, ..___() });
///     effects.draw(&Texture::from(&scene), rect);
/// }
/// ```
///
/// Keep it between the frames: it keeps its targets, made again only when the size of the texture changes. A texture with
/// transparent parts keeps them: the effects but the last replace the pixels of their target ([`BlendMode::OPAQUE`]).
#[derive(Clone, Debug, Default)]
pub struct EffectStack {
    effects: Vec<ShaderState>,
    targets: Vec<RenderTarget>,
}

impl EffectStack {
    /// With one more effect, at the end.
    pub fn with(mut self, effect: impl IntoEffectPasses) -> Self {
        self.push(effect);
        self
    }

    /// The effects, in order.
    pub fn effects(&self) -> &[ShaderState] {
        &self.effects
    }

    /// Draws the texture with the effects, in `rect` of the current target (with the current camera), like a `Draw.quad()` of the
    /// texture.
    pub fn draw(&mut self, texture: &Texture, rect: Rect2) {
        let effects: Vec<&ShaderState> = self.effects.iter().filter(|effect| effect.shader.is_some()).collect();
        let Some((last, before)) = effects.split_last() else {
            Draw.quad().rect(rect).texture(texture);
            return;
        };
        let size = texture.size();
        self.targets.retain(|target| target.size() == size);
        while self.targets.len() < Ord::min(before.len(), 2) {
            self.targets.push(RenderTarget::new(size));
        }

        // The texture with the effects so far: the texture, then the target of the last effect.
        let mut source = texture.clone();
        for (effect, target) in before.iter().zip(self.targets.iter().cycle()) {
            Draw.with_render_target(target.clone_handle(), |pen| {
                pen.clear_target(Color::rgba(0., 0., 0., 0.));
                // The size of the target: it fills it.
                let world = rect2(0., 0., size.x as float, size.y as float);
                let _focus = Draw.focus(world);
                let _opaque = Draw.scope_blend_mode(BlendMode::OPAQUE);
                // The current color and its mix (an opacity...) are only applied once: by the last effect.
                let mix = Draw.color_mix();
                Draw.set_color_mix(ColorMix::IDENTITY);
                Draw.quad().rect(world).texture(source).color(Color::WHITE).with(*effect);
                Draw.set_color_mix(mix);
            });
            source = Texture::from(target);
        }
        Draw.quad().rect(rect).texture(source).with(*last);
    }
}

/// Adds an effect at the end: a [`Shader`], a [`ShaderState`] or an effect ([`Vignette`], [`Bloom`]... see [`IShaderEffect`]).
impl<E: IntoEffectPasses> Push<E> for EffectStack {
    type Output = ();
    fn push(&mut self, effect: E) -> Self::Output {
        self.effects.extend(effect.into_effect_passes());
    }
}
/// Removes the last effect.
impl Pop<ShaderState> for EffectStack {
    fn pop(&mut self) -> Option<ShaderState> {
        self.effects.pop()
    }
}
/// Removes the effects, and keeps the targets.
impl Clear for EffectStack {
    fn clear(&mut self) {
        self.effects.clear();
    }
}
impl<E: IntoEffectPasses> Extend<E> for EffectStack {
    fn extend<I: IntoIterator<Item = E>>(&mut self, effects: I) {
        self.effects.extend(effects.into_iter().flat_map(IntoEffectPasses::into_effect_passes));
    }
}
impl<E: IntoEffectPasses> FromIterator<E> for EffectStack {
    fn from_iter<I: IntoIterator<Item = E>>(effects: I) -> Self {
        Self { effects: effects.into_iter().flat_map(IntoEffectPasses::into_effect_passes).collect(), targets: Vec::new() }
    }
}


// A lease removes its targets from the pool until drawing finishes, so nested effects cannot sample their own output.
struct EffectLease(Option<EffectCapture>);
struct EffectCapture {
    scene: RenderTarget,
    stack: EffectStack,
}
thread_local! {
    static EFFECT_TARGETS: std::cell::RefCell<Vec<EffectCapture>> = const { std::cell::RefCell::new(Vec::new()) };
}
impl Drop for EffectLease {
    fn drop(&mut self) {
        if let Some(capture) = self.0.take() {
            EFFECT_TARGETS.with_borrow_mut(|pool| {
                // Bound retained GPU memory across size changes and unrelated scenes.
                if pool.len() >= 4 { pool.remove(0); }
                pool.push(capture);
            });
        }
    }
}
impl Draw {
    /// Captures drawing in `rect`, applies effects in order, and composites it back into that rectangle.
    /// The capture resolution follows the current viewport. Targets are cached automatically and can be nested.
    /// Use `stack.push(effect)` in `configure`; blur expands to separable passes. The closure draws in the current world.
    /// This captures only `draw`'s contents. For backdrop glass, include the backdrop in the captured drawing.
    pub fn with_effects<O>(&mut self, rect: Rect2, configure: impl FnOnce(&mut EffectStack), draw: impl FnOnce(&mut Draw) -> O) -> O {
        let pixels = self.ui_rect_to_pixel(rect).size;
        let size = vec2i(Ord::max(pixels.x.ceil() as int, 1), Ord::max(pixels.y.ceil() as int, 1));
        let cached = EFFECT_TARGETS.with_borrow_mut(|pool| {
            pool.iter().position(|entry| entry.scene.size() == size).map(|index| pool.swap_remove(index))
        });
        let mut lease = EffectLease(Some(cached.unwrap_or_else(|| EffectCapture { scene: RenderTarget::new(size), stack: EffectStack::default() })));
        let capture = lease.0.as_mut().unwrap();
        capture.stack.clear();
        configure(&mut capture.stack);
        let output = self.with_render_target(capture.scene.clone_handle(), |pen| {
            pen.clear_target(Color::rgba(0., 0., 0., 0.));
            let _focus = pen.focus(rect);
            let _shader = pen.scope_shader(None::<Shader>);
            let _color = pen.scope_color(Color::WHITE);
            let _mix = pen.scope_color_mix(ColorMix::IDENTITY);
            draw(pen)
        });
        capture.stack.draw(&Texture::from(&capture.scene), rect);
        output
    }

    /// Applies a stack to an existing texture with automatically cached intermediate targets.
    pub fn draw_effects(&mut self, texture: &Texture, rect: Rect2, configure: impl FnOnce(&mut EffectStack)) {
        // Reuse the same lease pool; the scene is also available for later capture calls of this size.
        let size = texture.size();
        let cached = EFFECT_TARGETS.with_borrow_mut(|pool| {
            pool.iter().position(|entry| entry.scene.size() == size).map(|index| pool.swap_remove(index))
        });
        let mut lease = EffectLease(Some(cached.unwrap_or_else(|| EffectCapture { scene: RenderTarget::new(size), stack: EffectStack::default() })));
        let capture = lease.0.as_mut().unwrap();
        capture.stack.clear();
        configure(&mut capture.stack);
        capture.stack.draw(texture, rect);
    }
}
