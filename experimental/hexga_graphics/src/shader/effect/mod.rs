//! The built-in shader effects, one file each: [`ShaderEffect`] (the first ones, in one shader: [`ColorShift`], [`Fisheye`],
//! [`Pixelate`], [`Blur`]), and [`Vignette`], [`Bloom`], [`LightRays`], [`Glow`]...
//!
//! Each one is an [`IShaderEffect`]: a value whose default changes nothing, and gives no shader ([`GetOptionalShader::shader`] is
//! `None`), so it doesn't split the draw calls either. They work on the first texture: to change a whole scene, draw it on a
//! [`RenderTarget`], then its texture with the effect.
//!
//! ```ignore
//! // Only the colors.
//! Draw.push_shader(ColorShift { hue: 120.degree(), ..___() });
//! // The texture of a scene drawn on a render target, darker on its edges.
//! Draw.set_effects(Vignette { strength: 0.8, ..___() });
//! Draw.quad().rect(rect).with(Texture::from(&scene));
//! ```

use super::*;

mod ishader_effect;
pub use ishader_effect::*;

mod shader_effect;
pub use shader_effect::*;
mod color_shift;
pub use color_shift::*;
mod fisheye;
pub use fisheye::*;
mod pixelate;
pub use pixelate::*;
mod blur;
pub use blur::*;

mod bloom;
pub use bloom::*;
mod chromatic_aberration;
pub use chromatic_aberration::*;
mod color_grade;
pub use color_grade::*;
mod dither;
pub use dither::*;
mod edge_detect;
pub use edge_detect::*;
mod film_grain;
pub use film_grain::*;
mod frosted_glass;
pub use frosted_glass::*;
mod glow;
pub use glow::*;
mod gradient_map;
pub use gradient_map::*;
mod halftone;
pub use halftone::*;
mod hologram;
pub use hologram::*;
mod holographic;
pub use holographic::*;
mod light_rays;
pub use light_rays::*;
mod posterize;
pub use posterize::*;
mod shockwave;
pub use shockwave::*;
mod toon;
pub use toon::*;
mod vignette;
pub use vignette::*;
mod voronoi;
pub use voronoi::*;
mod wireframe;
pub use wireframe::*;
mod wobble;
pub use wobble::*;

/// Packs a shared field into two shader parameters; see `scalar_field` in the default shader.
pub fn scalar_field_params<T: Float + CastInto<GpuFloat>>(field: ScalarField<T>) -> [GVec4; 2] {
    [effect_param(field.center.x, field.center.y, field.dead_zone, field.radius),
     effect_param(field.falloff, field.shape_mix, field.intensity, T::ZERO)]
}
/// Packs a waveform for the default shader's `waveform(angle, settings)` function.
pub fn waveform_params<T: Float + CastInto<GpuFloat>>(wave: Waveform<T>) -> GVec4 {
    effect_param(wave.shape, wave.exponent, wave.absolute, wave.phase)
}

/// 4 values of an effect, as a parameter of its shader.
fn effect_param<T: CastInto<GpuFloat>>(x: T, y: T, z: T, w: T) -> GVec4 {
    gvec4(x.cast_into(), y.cast_into(), z.cast_into(), w.cast_into())
}

/// A color, as a parameter of a shader: linear, like the color of the vertices.
fn effect_color<T: CastInto<GpuFloat>>(color: Rgba<T>) -> GVec4 {
    let Rgba { r, g, b, a } = color;
    effect_param(r, g, b, a)
}

/// A constant of an effect, in its float.
fn effect_value<T: Float>(value: f64) -> T {
    T::cast_from(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compiles<E: IShaderEffect>() {
        if let Err(ShaderError::Compile(message)) = Shader::compile(ShaderLanguage::Wgsl, &effect_source(&E::wgsl())) {
            panic!("{} doesn't compile: {message}", std::any::type_name::<E>());
        }
    }

    fn is_neutral_by_default<E: IShaderEffect>() {
        assert!(E::default().is_neutral(), "{}", std::any::type_name::<E>());
        assert_eq!(E::default().shader(), None, "{}", std::any::type_name::<E>());
    }

    macro_rules! each_effect {
        ($check:ident, $($effect:ident),*) => {
            $($check::<$effect<GpuFloat>>();)*
        };
    }

    #[test]
    fn every_effect_compiles() {
        each_effect!(
            compiles, BlurPass, Rainbow, Stars, Iridescence, CoverageDither, Glass, ShaderClip, ShaderEffect, ColorShift, Fisheye, Pixelate, Blur, Bloom, ChromaticAberration, ColorGrade, Dither, EdgeDetect, FilmGrain,
            FrostedGlass, Glow, GradientMap, Halftone, Hologram, Holographic, LightRays, Posterize, Shockwave, Toon, Vignette, Voronoi, Wireframe, Wobble
        );
    }

    #[test]
    fn every_default_effect_changes_nothing() {
        each_effect!(
            is_neutral_by_default, Rainbow, Stars, Iridescence, Glass, ShaderClip, ShaderEffect, ColorShift, Fisheye, Pixelate, Blur, Bloom, ChromaticAberration, ColorGrade, Dither, EdgeDetect,
            FilmGrain, FrostedGlass, Glow, GradientMap, Halftone, Hologram, Holographic, LightRays, Posterize, Shockwave, Toon, Vignette, Voronoi, Wobble
        );
        // The wireframe needs the barycentric coordinates of a `DrawWireframe`: it always draws its lines.
        assert!(!Wireframe::<GpuFloat>::default().is_neutral());
    }

    #[test]
    fn spatial_effects_disable_and_interpolate() {
        assert!(Rainbow::<GpuFloat> { strength: -1., ..Default::default() }.is_neutral());
        assert!(Glass::<GpuFloat> { strength: 1., field: ScalarField { intensity: 0., ..Default::default() }, ..Default::default() }.is_neutral());
        let a = ShaderClip::<GpuFloat> { strength: 1., ..Default::default() };
        let b = ShaderClip { shape_mix: 1., hollow: 1., wave: Waveform { shape: 3., ..Default::default() }, ..a };
        let middle = a.lerp(b, 0.5);
        assert_eq!(middle.shape_mix, 0.5);
        assert_eq!(middle.hollow, 0.5);
        assert_eq!(middle.wave.shape, 1.5);
        // Explicit conversion preserves both passes even without an initialized GPU.
        let passes = Blur::new(0.5f32).effect_passes();
        assert_eq!(passes.len(), 2);
        assert_eq!(passes[0].params[0], gvec4(0.5, 0., 0., 0.));
        assert_eq!(passes[1].params[0], gvec4(0.5, 1., 0., 0.));
        assert!(Blur::new(-1.0f32).effect_passes().is_empty());
    }

    #[test]
    fn an_effect_converts_to_a_shader_state() {
        let vignette = Vignette { strength: 0.5, ..___() };
        assert_eq!(ShaderState::from(vignette).params, vignette.effect_params());
        assert_eq!(ShaderState::from(Vignette::<GpuFloat>::default()).shader, None);
    }
}

mod rainbow;
pub use rainbow::*;
mod stars;
pub use stars::*;
mod iridescence;
pub use iridescence::*;
mod coverage_dither;
pub use coverage_dither::*;
mod glass;
pub use glass::*;
mod shader_clip;
pub use shader_clip::*;
