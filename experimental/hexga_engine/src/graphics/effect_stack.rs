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
    pub fn with(mut self, effect: impl Into<ShaderState>) -> Self {
        self.push(effect);
        self
    }

    /// The effects, in order.
    pub fn effects(&self) -> &[ShaderState] {
        &self.effects
    }

    /// Draws the texture with the effects, in `rect` of the current target (with the current camera), like a [`DrawQuad`] of the
    /// texture.
    pub fn draw(&mut self, texture: &Texture, rect: Rect2) {
        let effects: Vec<&ShaderState> = self.effects.iter().filter(|effect| effect.shader.is_some()).collect();
        let Some((last, before)) = effects.split_last() else {
            rect.with_texture(texture).draw();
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
                world.with_texture(source).with((Color::WHITE, *effect)).draw();
                Draw.set_color_mix(mix);
            });
            source = Texture::from(target);
        }
        rect.with_texture(source).with(*last).draw();
    }
}

/// Adds an effect at the end: a [`Shader`], a [`ShaderState`] or an effect ([`Vignette`], [`Bloom`]... see [`IShaderEffect`]).
impl<E: Into<ShaderState>> Push<E> for EffectStack {
    type Output = ();
    fn push(&mut self, effect: E) -> Self::Output {
        self.effects.push(effect.into());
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
impl<E: Into<ShaderState>> Extend<E> for EffectStack {
    fn extend<I: IntoIterator<Item = E>>(&mut self, effects: I) {
        self.effects.extend(effects.into_iter().map(Into::into));
    }
}
impl<E: Into<ShaderState>> FromIterator<E> for EffectStack {
    fn from_iter<I: IntoIterator<Item = E>>(effects: I) -> Self {
        Self { effects: effects.into_iter().map(Into::into).collect(), targets: Vec::new() }
    }
}
