use super::*;

pub mod tweening;
pub use tweening::*;

/// Thank to [the simple_easing crate](https://docs.rs/simple-easing/latest/simple_easing/) crate for the easing function
/// I needed to edit it because I work with `float` / `Coef` and not `f32` 
pub mod easing;
pub use easing::*;


// todo : lerp and easing using Time+Dt
pub trait Lerpable : Mul<float,Output=Self> + Add<Self,Output=Self> where Self: Sized
{
    /// Restricted between [0..1]
    fn lerp(self, dest : Self, coef : Coef) -> Self { self.lerp_unchecked(dest, coef.min(1.).max(0.)) }

    /// Not restricted between [0..1]
    fn lerp_unchecked(self, dest : Self, coef : Coef) -> Self { self * (1. - coef) + dest * coef  }
}
impl<T : Mul<float,Output=T> + Add<T,Output=T>> Lerpable for T {}