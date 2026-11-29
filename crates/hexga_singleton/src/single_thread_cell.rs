use super::*;

use std::thread::ThreadId;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DifferentThreadError;

impl Debug for DifferentThreadError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "different thread")
    }
}

/// A value that can be read and written by only one thread.
///
/// Ownership is granted to the first thread that accesses it, first come, first served.
/// Once a thread owns the value, no other thread can read or modify it.
///
/// Even though `SingleThread<T>` implements [`Sync`] and [`Send`], it can only be accessed
/// by the first thread that uses it. Any attempt to access it from a different thread will fail.
pub struct SingleThreadCell<T> {
    value: RefCell<T>,
    id: std::sync::OnceLock<ThreadId>,
}
unsafe impl<T> Sync for SingleThreadCell<T> {}
unsafe impl<T> Send for SingleThreadCell<T> {}

impl<T> SingleThreadCell<T> {
    pub const fn new(value: T) -> Self {
        Self {
            value: RefCell::new(value),
            id: std::sync::OnceLock::new(),
        }
    }

    #[inline(always)]
    pub fn is_same_thread(&self) -> Result<(), DifferentThreadError> {
        if std::thread::current().id() == *self.id.get_or_init(|| std::thread::current().id()) {
            Ok(())
        } else {
            Err(DifferentThreadError)
        }
    }
    #[inline(always)]
    pub(crate) fn assert_same_thread(&self) {
        self.is_same_thread().unwrap();
    }
}

#[derive(Debug)]
pub enum SingleThreadError {
    DifferentThread(DifferentThreadError),
    Borrow(BorrowError),
    NotInit(NotInitError),
}
impl From<DifferentThreadError> for SingleThreadError {
    fn from(value: DifferentThreadError) -> Self {
        Self::DifferentThread(value)
    }
}
impl From<BorrowError> for SingleThreadError {
    fn from(value: BorrowError) -> Self {
        Self::Borrow(value)
    }
}

impl<T> Guarded<T> for SingleThreadCell<T> {
    type Guard<'a>
        = Ref<'a, T>
    where
        Self: 'a;

    fn get<'a>(&'a self) -> Self::Guard<'a> {
        self.assert_same_thread();
        self.value.borrow()
    }
    type Error<'a>
        = SingleThreadError
    where
        Self: 'a;
    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>> {
        self.is_same_thread()?;
        Ok(self.value.try_borrow()?)
    }
}
impl_singleton_methods!(SingleThreadCell);

#[derive(Debug)]
pub enum SingleThreadMutError {
    DifferentThread(DifferentThreadError),
    BorrowMut(BorrowMutError),
    NotInit(NotInitError),
}
impl From<DifferentThreadError> for SingleThreadMutError {
    fn from(value: DifferentThreadError) -> Self {
        Self::DifferentThread(value)
    }
}
impl From<BorrowMutError> for SingleThreadMutError {
    fn from(value: BorrowMutError) -> Self {
        Self::BorrowMut(value)
    }
}
impl<T> GuardedMut<T> for SingleThreadCell<T> {
    type GuardMut<'a>
        = RefMut<'a, T>
    where
        Self: 'a;
    fn get_mut<'a>(&'a self) -> Self::GuardMut<'a> {
        self.assert_same_thread();
        self.value.borrow_mut()
    }
    type Error<'a>
        = SingleThreadMutError
    where
        Self: 'a;
    fn try_get_mut<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::Error<'a>> {
        self.is_same_thread()?;
        Ok(self.value.try_borrow_mut()?)
    }
}
