use super::*;

pub use hexga_core_utils::{Identity, identity};

pub mod prelude {
    //pub use super::traits::*;
    pub use super::{Identity, identity};
}
pub mod traits {}

impl<T> Has<T> for Identity<T>
where
    T: Clone,
{
    fn retrieve(&self) -> T {
        self.0.clone()
    }
}
impl<T> HasRef<T> for Identity<T> {
    fn retrive_ref(&self) -> &T {
        &self.0
    }
}
impl<T> HasMut<T> for Identity<T> {
    fn retrive_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
