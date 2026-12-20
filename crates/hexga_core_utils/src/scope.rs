//! Scopes: something begun, then always ended, even after a panic. Ex: a prefix in the logs, a measured zone, a sandboxed file
//! system, a color pushed on a stack.
//!
//! | Trait | Guard: ends when dropped | Function: ends after it |
//! |---|---|---|
//! | [`Scope`] | [`scope()`](Scope::scope) | [`scope_fn(f)`](Scope::scope_fn) |
//! | [`ScopeWith<T>`](ScopeWith): begun with a value | [`scope_with(&value)`](ScopeWith::scope_with) | [`scope_fn_with(value, f)`](ScopeWith::scope_fn_with) |
//!
//! The same naming is used for the other scopes: `foo_scope` or `scope_foo` returns a guard, and with `_fn` it takes a function.
//! Ex: `push_scope(value)` and `push_scope_fn(value, f)` for the collections (in `hexga_core`).
//!
//! - The guard derefs to the value the scope was begun on, to keep using it (ex: to nest another scope).
//! - Keep the guard in a variable: `let _guard = value.scope();`. With `let _ = value.scope();` it is dropped immediately.
//! - A [`Scope`] is also a [`ScopeWith<()>`](ScopeWith).
//!
//! To add a scope to a type, write its guard, with the end of the scope in its [`Drop`], and implement one of the two traits.
//! The function version is provided:
//!
//! ```
//! use hexga_core_utils::scope::prelude::*;
//! use std::ops::{Deref, DerefMut};
//!
//! #[derive(Default)]
//! struct Indent(usize);
//!
//! struct IndentGuard<'a> {
//!     indent: &'a mut Indent,
//!     by: usize,
//! }
//! impl Drop for IndentGuard<'_> {
//!     fn drop(&mut self) { self.indent.0 -= self.by; }
//! }
//! impl Deref for IndentGuard<'_> {
//!     type Target = Indent;
//!     fn deref(&self) -> &Indent { self.indent }
//! }
//! impl DerefMut for IndentGuard<'_> {
//!     fn deref_mut(&mut self) -> &mut Indent { self.indent }
//! }
//!
//! impl ScopeWith<usize> for Indent {
//!     type Scope<'a> = IndentGuard<'a>;
//!     fn scope_with(&mut self, by: &usize) -> IndentGuard<'_> {
//!         self.0 += by;
//!         IndentGuard { indent: self, by: *by }
//!     }
//! }
//!
//! let mut indent = Indent::default();
//! // With a guard
//! {
//!     let mut outer = indent.scope_with(&4);
//!     assert_eq!(outer.0, 4);
//!     let inner = outer.scope_with(&2);
//!     assert_eq!(inner.0, 6);
//! }
//! assert_eq!(indent.0, 0);
//! // With a function
//! indent.scope_fn_with(4, |indent| assert_eq!(indent.0, 4));
//! assert_eq!(indent.0, 0);
//! ```

use core::ops::DerefMut;

pub mod prelude {
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{Scope, ScopeWith};
}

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
