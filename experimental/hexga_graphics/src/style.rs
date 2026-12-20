//! The style of the next shapes (see [`hexga_draw::style`]), and the stack of the sampler.

use super::*;

pub use hexga_draw::style::*;

/// Reads and changes the style of the next shapes.
pub trait DrawStyle<F: Float = float>: GetDrawColor + SetDrawColor + GetColorMix + SetColorMix + GetLineThickness<F> + SetLineThickness<F> + GetFont + SetFont {}
impl<T, F: Float> DrawStyle<F> for T where T: GetDrawColor + SetDrawColor + GetColorMix + SetColorMix + GetLineThickness<F> + SetLineThickness<F> + GetFont + SetFont {}

stack_extension! {
    /// The stack of [`SetOptionalSampler::set_sampler`]: `None` uses the sampler of each texture.
    pub stack(Option<Sampler>) {
        SamplerStackPush::push_sampler(sampler: impl Into<Option<Sampler>> => sampler.into());
        SamplerStackDup::dup_sampler;
        SamplerStackPop::pop_sampler -> Option<Sampler>;
        SamplerStackScope::{scope_sampler, scope_sampler_fn, with_sampler};
        SamplerStackExtension;
    }
}

pub mod prelude {
    pub use super::traits::*;
    pub use hexga_draw::style::prelude::*;
}
pub mod traits {
    pub use super::{DrawStyle, SamplerStackDup, SamplerStackExtension, SamplerStackPop, SamplerStackPush, SamplerStackScope};
    pub use hexga_draw::style::traits::*;
}
