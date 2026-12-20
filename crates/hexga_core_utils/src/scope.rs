use core::ops::DerefMut;

/// Begins a scope, that ends when its guard is dropped.
///
/// Using a ScopeGuard/DropGuard/somethings with a custom destructor is better
/// than an `begin()` and `end()` fn, because Drop is called, even when unwinding after a panic.
///
/// Two ways to use it:
/// - with a guard: `let guard = value.scope();`, the scope ends when `guard` is dropped;
/// - with a function: `value.scope_fn(|guard| ...)`, the scope ends after it, even if it panics.
///
/// To begin a scope with a value: [`ScopeWith`].
pub trait Scope
{
    /// Ends the scope when dropped. It derefs to the value.
    type Scope<'a>: DerefMut<Target = Self>
    where
        Self: 'a;

    /// Begins the scope, until the guard is dropped.
    #[must_use = "the scope ends when the guard is dropped"]
    #[track_caller]
    fn scope(&mut self) -> Self::Scope<'_>;

    /// Runs `f` in the scope, with the guard. The scope ends after `f`, even if `f` panics.
    #[track_caller]
    fn scope_fn<'s, F, R>(&'s mut self, f: F) -> R
    where
        F: FnOnce(&mut Self::Scope<'s>) -> R,
    {
        let mut guard = self.scope();
        f(&mut guard)
    }
}

/// Begins a scope associated with a value, that ends when its guard is dropped (see [`Scope`]).
///
/// Two ways to use it:
/// - with a guard: `let guard = value.scope_with(&x);`, the scope ends when `guard` is dropped;
/// - with a function: `value.scope_fn_with(x, |guard| ...)`, the scope ends after it, even if it panics.
pub trait ScopeWith<T = ()>
{
    /// Ends the scope when dropped. It derefs to the value.
    type Scope<'a>: DerefMut<Target = Self>
    where
        Self: 'a;

    /// Begins the scope with `value`, until the guard is dropped.
    #[must_use = "the scope ends when the guard is dropped"]
    #[track_caller]
    fn scope_with(&mut self, value: &T) -> Self::Scope<'_>;

    /// Runs `f` in the scope of `value`, with the guard. The scope ends after `f`, even if `f` panics.
    #[track_caller]
    fn scope_fn_with<'s, F, R>(&'s mut self, value: T, f: F) -> R
    where
        F: FnOnce(&mut Self::Scope<'s>) -> R,
    {
        let mut guard = self.scope_with(&value);
        f(&mut guard)
    }
}
impl<S> ScopeWith<()> for S
where
    S: Scope,
{
    type Scope<'a>
        = S::Scope<'a>
    where
        Self: 'a;

    fn scope_with(&mut self, _value: &()) -> Self::Scope<'_> { Scope::scope(self) }
}
