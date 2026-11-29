#![no_std]
#![doc = include_str!("../README.md")]

/// Begins a scope, that ends when its guard is dropped.
/// 
/// Using a ScopeGuard/DropGuard/somethings with a custom destructor is better
/// than an `begin()` and `end()` fn, because Drop is called, even when unwinding after a panic.
///
/// See [`Scope::scope`] to run an operation in it.
pub trait ScopeGuard
{
    /// Ends the scope when dropped. It can borrow the value (ex: a lock guard), or not.
    type Guard<'a>
    where
        Self: 'a;

    /// Begins the scope, until the guard is dropped.
    #[must_use = "the scope ends when the guard is dropped"]
    fn scope_guard(&mut self) -> Self::Guard<'_>;
}

/// Runs an operation in a scope.
///
/// Implemented for every [`ScopeGuard`]. Implement it directly if the scope can't be a guard.
pub trait Scope
{
    /// Runs `f` in the scope. The scope ends after `f`, even if `f` panics.
    fn scope<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce() -> R;
}
impl<S> Scope for S
where
    S: ScopeGuard + ?Sized,
{
    fn scope<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        let _guard = self.scope_guard();
        f()
    }
}



impl<S> ScopeWith<()> for S
where
    S: ScopeGuard,
{
    type Guard<'a>
        = S::Guard<'a>
    where
        Self: 'a;

    fn scope_guard_with(&mut self, _value: &()) -> Self::Guard<'_> { ScopeGuard::scope_guard(self) }
}

/// Runs an operation in a scope associated with a value (see [`ScopeGuard`]).
pub trait ScopeWith<T = ()>
{
    /// Ends the scope when dropped.
    type Guard<'a>
    where
        Self: 'a;

    /// Begins the scope with `value`, until the guard is dropped.
    #[must_use = "the scope ends when the guard is dropped"]
    fn scope_guard_with(&mut self, value: &T) -> Self::Guard<'_>;

    /// Runs `f` in the scope of `value`. The scope ends after `f`, even if `f` panics.
    fn scope_with<F, R>(&mut self, value: T, f: F) -> R
    where
        F: FnOnce(T) -> R,
    {
        let _guard = self.scope_guard_with(&value);
        f(value)
    }
}





pub trait Enable
{
    fn is_enable(&self) -> bool;
}

pub trait SetEnable
{
    fn set_enable(&mut self, enable: bool);
}

pub trait EnableExt: Enable
{
    fn is_disable(&self) -> bool { !self.is_enable() }
}

impl<T: Enable + ?Sized> EnableExt for T {}

pub trait SetEnableExt: SetEnable
{
    fn enable(&mut self) { self.set_enable(true); }

    fn disable(&mut self) { self.set_enable(false); }

    fn set_disable(&mut self, disable: bool) { self.set_enable(!disable); }
}

impl<T: SetEnable + ?Sized> SetEnableExt for T {}
