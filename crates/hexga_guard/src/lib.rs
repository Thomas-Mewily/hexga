#![doc = include_str!("../README.md")]
#![cfg_attr(all(feature = "std", feature = "feature_mapped_lock_guards"), feature(mapped_lock_guards))]
#![cfg_attr(not(feature = "std"), no_std)]

use core::fmt::Debug;
use core::ops::{Deref, DerefMut};

/// Provides access to the resource it holds through a guard.
///
/// `Guarded<T>` focuses on the resource it holds,
/// while `Get<Idx>` looks up a collection entry by index.
pub trait Guarded<T: ?Sized> {
    type Guard<'a>: Deref<Target = T>
    where
        Self: 'a;

    type Error<'a>: Debug
    where
        Self: 'a;

    /// Tries to return a guard that dereferences to the inner value,
    /// while blocking the current thread until it is able to do so.
    ///
    /// This function never panics.
    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>>;

    /// Returns a guard that dereferences to the inner value,
    /// while blocking the current thread until it is able to do so.
    ///
    /// May panic on exceptional behavior (ex poisoned mutex, wrong thread for SingleThreadCell...)
    #[track_caller]
    fn get<'a>(&'a self) -> Self::Guard<'a> {
        self.try_get().expect("poisoned")
    }
}

/// Provides mutable access to the resource it holds through a guard.
///
/// `GuardedMut<T>` focuses on the resource it holds,
/// while `GetMut<Idx>` looks up a collection entry by index for mutable access.
pub trait GuardedMut<T: ?Sized> {
    type GuardMut<'a>: DerefMut<Target = T>
    where
        Self: 'a;
    type Error<'a>: Debug
    where
        Self: 'a;

    /// Tries to return a mutable guard that dereferences to the inner value,
    /// while blocking the current thread until it is able to do so.
    ///
    /// This function never panics.
    fn try_get_mut<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::Error<'a>>;

    /// Returns a mutable guard that dereferences to the inner value,
    /// while blocking the current thread until it is able to do so.
    ///
    /// May panic on exceptional behavior (ex poisoned mutex, wrong thread for SingleThreadCell)
    #[track_caller]
    fn get_mut<'a>(&'a self) -> Self::GuardMut<'a> {
        self.try_get_mut().expect("poisoned")
    }
}

/// [`Guarded`], without blocking: fails if the resource can't be accessed right now (ex: locked elsewhere).
pub trait GuardedNonBlocking<T: ?Sized>: Guarded<T> {
    type NonBlockingError<'a>: Debug
    where
        Self: 'a;

    /// Tries to return a guard that dereferences to the inner value, only if it is available now:
    /// fails instead of blocking the current thread (ex: [`std::sync::Mutex::try_lock`]).
    ///
    /// This function never panics.
    fn try_get_non_blocking<'a>(&'a self) -> Result<Self::Guard<'a>, Self::NonBlockingError<'a>>;
}

/// [`GuardedMut`], without blocking: fails if the resource can't be accessed right now (ex: locked elsewhere).
pub trait GuardedMutNonBlocking<T: ?Sized>: GuardedMut<T> {
    type NonBlockingError<'a>: Debug
    where
        Self: 'a;

    /// Tries to return a mutable guard that dereferences to the inner value, only if it is available now:
    /// fails instead of blocking the current thread (ex: [`std::sync::Mutex::try_lock`]).
    ///
    /// This function never panics.
    fn try_get_mut_non_blocking<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::NonBlockingError<'a>>;
}

/// A guard that dereferences to a resource and can be mapped to one of its parts.
pub trait Guard<'a, T>: Deref<Target = T>
where
    T: ?Sized,
{
    type Mapped<U>
    where
        U: 'a + ?Sized;
    fn guard_map<U, F>(self, f: F) -> Self::Mapped<U>
    where
        F: FnOnce(&T) -> &U,
        U: 'a + ?Sized;
}
/// A guard that dereferences mutably to a resource and can be mapped to one of its parts.
pub trait GuardMut<'a, T>: DerefMut<Target = T>
where
    T: ?Sized,
{
    type MappedMut<U>
    where
        U: 'a + ?Sized;
    fn guard_map_mut<U, F>(self, f: F) -> Self::MappedMut<U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: 'a + ?Sized;
}

pub fn map<'a, G, T, U, F>(guard: G, f: F) -> G::Mapped<U>
where
    F: FnOnce(&T) -> &U,
    T: ?Sized,
    G: Guard<'a, T>,
{
    G::guard_map(guard, f)
}

pub fn map_mut<'a, G, T, U, F>(guard: G, f: F) -> G::MappedMut<U>
where
    F: FnOnce(&mut T) -> &mut U,
    T: ?Sized,
    G: GuardMut<'a, T>,
{
    G::guard_map_mut(guard, f)
}

// implementations:

impl<'a, T> Guard<'a, T> for &'a T {
    type Mapped<U>
        = &'a U
    where
        U: 'a + ?Sized;
    fn guard_map<U, F>(self, f: F) -> Self::Mapped<U>
    where
        F: FnOnce(&'a T) -> &'a U,
        U: 'a + ?Sized,
    {
        f(self)
    }
}
impl<'a, T> Guard<'a, T> for &'a mut T {
    type Mapped<U>
        = &'a U
    where
        U: 'a + ?Sized;
    fn guard_map<U, F>(self, f: F) -> Self::Mapped<U>
    where
        F: FnOnce(&'a T) -> &'a U,
        U: 'a + ?Sized,
    {
        f(self)
    }
}
impl<'a, T> GuardMut<'a, T> for &'a mut T {
    type MappedMut<U>
        = &'a mut U
    where
        U: 'a + ?Sized;
    fn guard_map_mut<U, F>(self, f: F) -> Self::MappedMut<U>
    where
        F: FnOnce(&'a mut T) -> &'a mut U,
        U: 'a + ?Sized,
    {
        f(self)
    }
}

impl<T> Guarded<T> for hexga_core_utils::Identity<T> {
    type Guard<'a>
        = &'a T
    where
        Self: 'a;

    type Error<'a>
        = ()
    where
        Self: 'a;

    fn get<'a>(&'a self) -> Self::Guard<'a> {
        &self.0
    }

    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>> {
        Ok(&self.0)
    }
}

#[cfg(feature = "std")]
impl<T: ?Sized> Guarded<T> for std::cell::RefCell<T> {
    type Guard<'a>
        = std::cell::Ref<'a, T>
    where
        Self: 'a;
    #[track_caller]
    fn get<'a>(&'a self) -> Self::Guard<'a> {
        self.borrow()
    }

    type Error<'a>
        = std::cell::BorrowError
    where
        Self: 'a;
    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>> {
        self.try_borrow()
    }
}
#[cfg(feature = "std")]
impl<T: ?Sized> GuardedMut<T> for std::cell::RefCell<T> {
    type GuardMut<'a>
        = std::cell::RefMut<'a, T>
    where
        Self: 'a;
    #[track_caller]
    fn get_mut<'a>(&'a self) -> Self::GuardMut<'a> {
        self.borrow_mut()
    }

    type Error<'a>
        = std::cell::BorrowMutError
    where
        Self: 'a;
    fn try_get_mut<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::Error<'a>> {
        self.try_borrow_mut()
    }
}

#[cfg(feature = "std")]
impl<T: ?Sized> Guarded<T> for std::sync::Mutex<T> {
    type Guard<'a>
        = std::sync::MutexGuard<'a, T>
    where
        Self: 'a;

    type Error<'a>
        = std::sync::PoisonError<std::sync::MutexGuard<'a, T>>
    where
        Self: 'a;
    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>> {
        self.lock()
    }
}

#[cfg(feature = "std")]
impl<T: ?Sized> GuardedMut<T> for std::sync::Mutex<T> {
    type GuardMut<'a>
        = std::sync::MutexGuard<'a, T>
    where
        Self: 'a;

    type Error<'a>
        = std::sync::PoisonError<std::sync::MutexGuard<'a, T>>
    where
        Self: 'a;
    fn try_get_mut<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::Error<'a>> {
        self.lock()
    }
}

#[cfg(feature = "std")]
impl<T: ?Sized> Guarded<T> for std::sync::RwLock<T> {
    type Guard<'a>
        = std::sync::RwLockReadGuard<'a, T>
    where
        Self: 'a;

    type Error<'a>
        = std::sync::PoisonError<std::sync::RwLockReadGuard<'a, T>>
    where
        Self: 'a;
    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>> {
        self.read()
    }
}
// TODO: use feature_mapped_lock_guards : MappedRwLockWriteGuard when it will be stable ?
// That way `{ guard.get_mut().guard_map(|v| &v.x) }` will compile, currently it will complain about a temporary value dropped created by `.get_mut()`, because mapping it don't move the guard
#[cfg(feature = "std")]
impl<T: ?Sized> GuardedMut<T> for std::sync::RwLock<T> {
    type GuardMut<'a>
        = std::sync::RwLockWriteGuard<'a, T>
    where
        Self: 'a;

    type Error<'a>
        = std::sync::PoisonError<std::sync::RwLockWriteGuard<'a, T>>
    where
        Self: 'a;
    fn try_get_mut<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::Error<'a>> {
        self.write()
    }
}

/// Never blocks: the same as [`Guarded::try_get`].
#[cfg(feature = "std")]
impl<T: ?Sized> GuardedNonBlocking<T> for std::cell::RefCell<T> {
    type NonBlockingError<'a>
        = std::cell::BorrowError
    where
        Self: 'a;
    fn try_get_non_blocking<'a>(&'a self) -> Result<Self::Guard<'a>, Self::NonBlockingError<'a>> {
        self.try_borrow()
    }
}
/// Never blocks: the same as [`GuardedMut::try_get_mut`].
#[cfg(feature = "std")]
impl<T: ?Sized> GuardedMutNonBlocking<T> for std::cell::RefCell<T> {
    type NonBlockingError<'a>
        = std::cell::BorrowMutError
    where
        Self: 'a;
    fn try_get_mut_non_blocking<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::NonBlockingError<'a>> {
        self.try_borrow_mut()
    }
}

#[cfg(feature = "std")]
impl<T: ?Sized> GuardedNonBlocking<T> for std::sync::Mutex<T> {
    type NonBlockingError<'a>
        = std::sync::TryLockError<std::sync::MutexGuard<'a, T>>
    where
        Self: 'a;
    fn try_get_non_blocking<'a>(&'a self) -> Result<Self::Guard<'a>, Self::NonBlockingError<'a>> {
        self.try_lock()
    }
}
#[cfg(feature = "std")]
impl<T: ?Sized> GuardedMutNonBlocking<T> for std::sync::Mutex<T> {
    type NonBlockingError<'a>
        = std::sync::TryLockError<std::sync::MutexGuard<'a, T>>
    where
        Self: 'a;
    fn try_get_mut_non_blocking<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::NonBlockingError<'a>> {
        self.try_lock()
    }
}

#[cfg(feature = "std")]
impl<T: ?Sized> GuardedNonBlocking<T> for std::sync::RwLock<T> {
    type NonBlockingError<'a>
        = std::sync::TryLockError<std::sync::RwLockReadGuard<'a, T>>
    where
        Self: 'a;
    fn try_get_non_blocking<'a>(&'a self) -> Result<Self::Guard<'a>, Self::NonBlockingError<'a>> {
        self.try_read()
    }
}
#[cfg(feature = "std")]
impl<T: ?Sized> GuardedMutNonBlocking<T> for std::sync::RwLock<T> {
    type NonBlockingError<'a>
        = std::sync::TryLockError<std::sync::RwLockWriteGuard<'a, T>>
    where
        Self: 'a;
    fn try_get_mut_non_blocking<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::NonBlockingError<'a>> {
        self.try_write()
    }
}

// TODO: impl it for SyncUnsafeCell<T> and all the std::sync::nonpoison::... type once they are stabilized

#[cfg(feature = "std")]
impl<'a, T: ?Sized> Guard<'a, T> for std::cell::Ref<'a, T> {
    type Mapped<U>
        = std::cell::Ref<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map<U, F>(self, f: F) -> Self::Mapped<U>
    where
        F: FnOnce(&T) -> &U,
        U: 'a + ?Sized,
    {
        Self::map(self, f)
    }
}
// Todo: impl Guard for RefMut when downgrade() will be available
#[cfg(feature = "std")]
impl<'a, T: ?Sized> GuardMut<'a, T> for std::cell::RefMut<'a, T> {
    type MappedMut<U>
        = std::cell::RefMut<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map_mut<U, F>(self, f: F) -> Self::MappedMut<U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: 'a + ?Sized,
    {
        Self::map(self, f)
    }
}

#[cfg(all(feature = "std", feature = "feature_mapped_lock_guards"))]
impl<'a, T: ?Sized> Guard<'a, T> for std::sync::RwLockReadGuard<'a, T> {
    type Mapped<U>
        = std::sync::MappedRwLockReadGuard<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map<U, F>(self, f: F) -> Self::Mapped<U>
    where
        F: FnOnce(&T) -> &U,
        U: 'a + ?Sized,
    {
        Self::map(self, f)
    }
}

#[cfg(all(feature = "std", feature = "feature_mapped_lock_guards"))]
impl<'a, T: ?Sized> Guard<'a, T> for std::sync::RwLockWriteGuard<'a, T> {
    type Mapped<U>
        = std::sync::MappedRwLockReadGuard<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map<U, F>(self, f: F) -> Self::Mapped<U>
    where
        F: FnOnce(&T) -> &U,
        U: 'a + ?Sized,
    {
        Self::downgrade(self).guard_map(f)
    }
}

#[cfg(all(feature = "std", feature = "feature_mapped_lock_guards"))]
impl<'a, T: ?Sized> GuardMut<'a, T> for std::sync::RwLockWriteGuard<'a, T> {
    type MappedMut<U>
        = std::sync::MappedRwLockWriteGuard<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map_mut<U, F>(self, f: F) -> Self::MappedMut<U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: 'a + ?Sized,
    {
        Self::map(self, f)
    }
}

#[cfg(all(feature = "std", feature = "feature_mapped_lock_guards"))]
impl<'a, T> Guard<'a, T> for std::sync::MappedRwLockReadGuard<'a, T> {
    type Mapped<U>
        = std::sync::MappedRwLockReadGuard<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map<U, F>(self, f: F) -> Self::Mapped<U>
    where
        F: FnOnce(&T) -> &U,
        U: 'a + ?Sized,
    {
        Self::map(self, f)
    }
}
// Todo: impl Guard for MappedRwLockWriteGuard when downgrade() will be available
#[cfg(all(feature = "std", feature = "feature_mapped_lock_guards"))]
impl<'a, T> GuardMut<'a, T> for std::sync::MappedRwLockWriteGuard<'a, T> {
    type MappedMut<U>
        = std::sync::MappedRwLockWriteGuard<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map_mut<U, F>(self, f: F) -> Self::MappedMut<U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: 'a + ?Sized,
    {
        Self::map(self, f)
    }
}

// Can't impl yet Guard for std::sync::MutexGuard and std::sync::MappedMutexGuard
// by delegating it to GuardMut, because fn guard_map expect a fn that return a mutable reference.
// More generally, you can't map a const reference with mutex guard:
// https://doc.rust-lang.org/std/sync/struct.MutexGuard.html#method.map is `&mut` only

#[cfg(all(feature = "std", feature = "feature_mapped_lock_guards"))]
impl<'a, T> GuardMut<'a, T> for std::sync::MutexGuard<'a, T> {
    type MappedMut<U>
        = std::sync::MappedMutexGuard<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map_mut<U, F>(self, f: F) -> Self::MappedMut<U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: 'a + ?Sized,
    {
        Self::map(self, f)
    }
}
#[cfg(all(feature = "std", feature = "feature_mapped_lock_guards"))]
impl<'a, T> GuardMut<'a, T> for std::sync::MappedMutexGuard<'a, T> {
    type MappedMut<U>
        = std::sync::MappedMutexGuard<'a, U>
    where
        U: 'a + ?Sized;
    fn guard_map_mut<U, F>(self, f: F) -> Self::MappedMut<U>
    where
        F: FnOnce(&mut T) -> &mut U,
        U: 'a + ?Sized,
    {
        Self::map(self, f)
    }
}

pub mod prelude {
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{Guard, GuardMut, Guarded, GuardedMut, GuardedMutNonBlocking, GuardedNonBlocking};
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use std::{
        cell::RefCell,
        sync::{Mutex, RwLock, TryLockError},
    };

    #[test]
    fn non_blocking_fails_instead_of_waiting() {
        let mutex = Mutex::new(1);
        {
            let _locked = mutex.get_mut();
            assert!(matches!(GuardedNonBlocking::try_get_non_blocking(&mutex), Err(TryLockError::WouldBlock)));
            assert!(matches!(mutex.try_get_mut_non_blocking(), Err(TryLockError::WouldBlock)));
        }
        assert_eq!(*mutex.try_get_mut_non_blocking().unwrap(), 1);

        let rwlock = RwLock::new(2);
        {
            let _read = Guarded::get(&rwlock);
            // Many readers, but no writer
            assert_eq!(*rwlock.try_get_non_blocking().unwrap(), 2);
            assert!(matches!(rwlock.try_get_mut_non_blocking(), Err(TryLockError::WouldBlock)));
        }
        {
            let _written = rwlock.get_mut();
            assert!(matches!(rwlock.try_get_non_blocking(), Err(TryLockError::WouldBlock)));
        }
        assert_eq!(*rwlock.try_get_mut_non_blocking().unwrap(), 2);

        let cell = RefCell::new(3);
        {
            let _borrowed = cell.get_mut();
            assert!(cell.try_get_non_blocking().is_err());
            assert!(cell.try_get_mut_non_blocking().is_err());
        }
        assert_eq!(*cell.try_get_non_blocking().unwrap(), 3);
    }
}
