# Shared shader controls

`Waveform` and `ScalarField<T, N>` live in `hexga_math` and are available through the prelude. They have CPU evaluation and matching helpers in every default/custom WGSL shader. `waveform_params` and `scalar_field_params` pack them into the existing shader parameter slots.

A waveform takes radians and returns -1..1. Its continuous `shape` control moves through sine (0), triangle (1), sawtooth (2), and square (3). `exponent` shapes the peaks, `absolute` blends towards the absolute value, and `phase` offsets the angle. A large exponent makes narrow peaks; an exponent approaching zero makes a powered sine square-like. Explicit saw, triangle and square functions are also available. Discontinuous waves can alias at high frequencies; use lower frequencies for smooth edges.

A scalar field describes spatial influence independently of animation. `center`, `dead_zone`, and `radius` use the same coordinates. `shape_mix` interpolates Euclidean and max-axis distance. Positive `falloff` fades outward; negative values grow outward for hollow effects; zero is uniform. `intensity <= 0` disables spatial effects. The dead zone is a flat core (zero for a hollow field), not an additional cutout. Normalize coordinates for an ellipse, or correct their aspect ratio for a circle.

`Rainbow`, `Stars`, `Iridescence`, and `Glass` use this field. Direction, speed, and radial animation are separate from the influence shape: square influence can contain directional or radial animation. New effect values, fields, waveforms, and `ShaderClip` can be interpolated with `.lerp(other, amount)`.

`ShaderClip` is a shader alpha mask, separate from the rectangular viewport/scissor. It blends a circle/ellipse and a rounded rectangle, with feathering, reverse/hollow mode, and an animated waveform boundary. It can follow any other effect in a stack. `Vignette` uses the same waveform helpers and can darken either side of its boundary.

`CoverageDither` implements ordered screen-door transparency: it retains a fraction of fully opaque pixels and discards the others, accounting for the source alpha. Its default still converts partial alpha to coverage; it is intentionally not an identity shader. `Glass` filters an explicitly supplied backdrop and adds refraction, tint and vibrancy. It cannot sample previously rendered window pixels implicitly.

# Immediate effects and temporary targets

```rust,ignore
Draw.with_effects(rect, |effects| {
    effects.push(Blur::new(0.4));
    effects.push(Rainbow { strength: 0.7, ..Default::default() });
    effects.push(ShaderClip { strength: 1., ..Default::default() });
}, |pen| {
    // Draw the scene in rect's world coordinates.
    rect.with_color(Color::BLUE).draw_in(pen);
});
```

The immediate API leases cached targets; nested calls receive separate targets. Up to four capture sets are retained, and resolution follows the current viewport. No render-target lifetime needs to be managed by the example. For an existing texture, use `Draw.draw_effects(&texture, rect, |effects| ...)`.

An explicit `EffectStack` remains available. Push typed effects to preserve their pass plans: `Blur` expands to two 11-tap Gaussian passes, and `Holographic` expands to rainbow, reflection and stars. A `ShaderState` represents a single explicit pass. Direct blur/composite shaders use a 24-tap disk kernel; bloom and glow use 24 taps instead of 64. These are bounded-kernel quality/performance tradeoffs, not measured frame-rate guarantees. Transparent content needs a margin for blur/glow to spread into.

# Examples

Run `cargo run -p hexga_engine --example shader_lab` for sliders and a draggable effect-order list. The demos live in `experimental/hexga_engine/examples/shader_lab/`. Individual starting views: `rainbow`, `stars`, `iridescence`, `glass`, `coverage_dither`, `shader_clip`, `hollow`, `waveforms`, and `vignette`. The waveform example overlays a CPU curve on a GPU waveform visualization.

The list already returns `Option<(usize, usize)>` as `UiListed::swap`. Apply the swap after drawing its rows. Draggable rows own their pointer interaction; embedded buttons do not also activate.

Mouse-wheel events use line units. Platform pixel deltas are normalized at 100 pixels per line (including small touchpad deltas), and the shader examples use smaller adjustment increments.

Star density reveals fixed candidates without moving existing stars. `Stars::scale` changes the candidate plane separately; `count` is the approximate population within that plane. Size controls change the star shapes, not their positions. The holographic preset uses restrained foil color, reflection and sparse glints to preserve the artwork.
