use core::ops::{Deref, DerefMut};

/// Returns the value unchanged.
pub fn identity<T>(value: T) -> T {
    value
}

/// A transparent wrapper that holds a value.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(transparent)]
pub struct Identity<T>(pub T);

impl<T> Identity<T> {
    pub const fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T> AsRef<T> for Identity<T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}
impl<T> AsMut<T> for Identity<T> {
    fn as_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

impl<T> From<T> for Identity<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}
impl<T> Deref for Identity<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<T> DerefMut for Identity<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
