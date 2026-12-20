use super::*;

/// The part of the target that can be drawn on, in pixels: what is outside of it is not drawn.
pub type Scissor = Rect2i;

pub trait GetScissor {
    fn scissor(&self) -> Scissor;
}
pub trait SetScissor {
    fn set_scissor(&mut self, scissor: Scissor) -> &mut Self;
}

stack_extension! {
    /// The stack of the scissor of the next draw calls.
    pub stack(Scissor) {
        ScissorStackPush::push_scissor(scissor: Scissor => scissor);
        ScissorStackDup::dup_scissor;
        ScissorStackPop::pop_scissor -> Scissor;
        ScissorStackScope::{scope_scissor, scope_scissor_fn};
        ScissorStackExtension;
    }
}

pub mod prelude {
    pub use super::Scissor;
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{GetScissor, ScissorStackDup, ScissorStackExtension, ScissorStackPop, ScissorStackPush, ScissorStackScope, SetScissor};
}
