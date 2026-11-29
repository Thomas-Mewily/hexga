use super::*;

// Prevision for https://smallcultfollowing.com/babysteps/blog/2025/10/07/the-handle-trait/
pub trait CloneHandle: Clone {
    fn clone_handle(&self) -> Self {
        self.clone()
    }
}
impl<T> CloneHandle for core::cell::RefCell<T> where T: ?Sized + Clone {}

impl<T> CloneHandle for rc::Rc<T> where T: ?Sized {}
impl<T> CloneHandle for rc::Weak<T> where T: ?Sized {}
impl<T> CloneHandle for sync::Arc<T> where T: ?Sized {}
impl<T> CloneHandle for sync::Weak<T> where T: ?Sized {}
impl<T> CloneHandle for Option<T> where T: CloneHandle {}
impl<T, E> CloneHandle for Result<T, E>
where
    T: CloneHandle,
    E: CloneHandle,
{
}

pub mod prelude {
    pub use super::traits::*;
}
pub mod traits {
    pub use super::CloneHandle;
}
