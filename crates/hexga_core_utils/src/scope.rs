/// Begins a scope, that ends when its guard is dropped.
///
/// Using a ScopeGuard/DropGuard/somethings with a custom destructor is better
/// than an `begin()` and `end()` fn, because Drop is called, even when unwinding after a panic.
///
/// Two ways to use it:
/// - with a guard: `let guard = value.scope_guard();`, the scope ends when `guard` is dropped;
/// - with a function: `value.scope(|guard| ...)`, the scope ends after it, even if it panics.
pub trait ScopeGuard
{
    /// Ends the scope when dropped. It can borrow the value (ex: a lock guard), or not.
    type Guard<'a>
    where
        Self: 'a;

    /// Begins the scope, until the guard is dropped.
    #[must_use = "the scope ends when the guard is dropped"]
    fn scope_guard(&mut self) -> Self::Guard<'_>;

    /// Runs `f` in the scope, with the guard. The scope ends after `f`, even if `f` panics.
    fn scope<'s, F, R>(&'s mut self, f: F) -> R
    where
        F: FnOnce(&mut Self::Guard<'s>) -> R,
    {
        let mut guard = self.scope_guard();
        f(&mut guard)
    }
}

/// Begins a scope associated with a value, that ends when its guard is dropped (see [`ScopeGuard`]).
///
/// Two ways to use it:
/// - with a guard: `let guard = value.scope_guard_with(&x);`, the scope ends when `guard` is dropped;
/// - with a function: `value.scope_with(x, |guard| ...)`, the scope ends after it, even if it panics.
pub trait ScopeWith<T = ()>
{
    /// Ends the scope when dropped.
    type Guard<'a>
    where
        Self: 'a;

    /// Begins the scope with `value`, until the guard is dropped.
    #[must_use = "the scope ends when the guard is dropped"]
    #[track_caller]
    fn scope_guard_with(&mut self, value: &T) -> Self::Guard<'_>;

    /// Runs `f` in the scope of `value`, with the guard. The scope ends after `f`, even if `f` panics.
    #[track_caller]
    fn scope_with<'s, F, R>(&'s mut self, value: T, f: F) -> R
    where
        F: FnOnce(&mut Self::Guard<'s>) -> R,
    {
        let mut guard = self.scope_guard_with(&value);
        f(&mut guard)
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
