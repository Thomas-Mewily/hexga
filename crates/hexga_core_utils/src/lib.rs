#![no_std]
#![doc = include_str!("../README.md")]

/// Runs an operation in a scope.
///
/// The scope ends when its guard is dropped (see [`Self::begin`]): also when unwinding after a panic,
/// so it can't stay begun by mistake.
pub trait Scoped
{
    /// Ends the scope when dropped. It can borrow the value (ex: a lock guard), or not.
    type Guard<'a>
    where
        Self: 'a;

    /// Begins the scope, until the guard is dropped.
    #[must_use = "the scope ends when the guard is dropped"]
    fn begin(&mut self) -> Self::Guard<'_>;

    /// Runs `f` in the scope. The scope ends after `f`, even if `f` panics.
    fn scope<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        let _guard = self.begin();
        f()
    }
}
impl<S> ScopedWith<()> for S
where
    S: Scoped,
{
    type Guard<'a>
        = S::Guard<'a>
    where
        Self: 'a;

    fn begin_with(&mut self, _value: &()) -> Self::Guard<'_> { Scoped::begin(self) }
}

/// Runs an operation in a scope associated with a value (see [`Scoped`]).
pub trait ScopedWith<T = ()>
{
    /// Ends the scope when dropped.
    type Guard<'a>
    where
        Self: 'a;

    /// Begins the scope with `value`, until the guard is dropped.
    #[must_use = "the scope ends when the guard is dropped"]
    fn begin_with(&mut self, value: &T) -> Self::Guard<'_>;

    /// Runs `f` in the scope of `value`. The scope ends after `f`, even if `f` panics.
    fn scope_with<F, R>(&mut self, value: T, f: F) -> R
    where
        F: FnOnce(T) -> R,
    {
        let _guard = self.begin_with(&value);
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

pub trait EnableExtension: Enable
{
    fn is_disable(&self) -> bool { !self.is_enable() }
}

impl<T: Enable + ?Sized> EnableExtension for T {}

pub trait SetEnableExtension: SetEnable
{
    fn enable(&mut self) { self.set_enable(true); }

    fn disable(&mut self) { self.set_enable(false); }

    fn set_disable(&mut self, disable: bool) { self.set_enable(!disable); }
}

impl<T: SetEnable + ?Sized> SetEnableExtension for T {}
