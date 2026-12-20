use crate::{Log, ScopeWith};
use std::{cell::RefCell, fmt::Display};

thread_local! {
    static PREFIXES: RefCell<Vec<Prefix>> = const { RefCell::new(Vec::new()) };
}

struct Prefix
{
    text: String,
}

/// While it is alive, its prefix is added to the logs of this thread (see [`ScopeWith`] for [`Log`]).
///
/// When dropped (also when unwinding), its prefix is removed,
/// and the prefixes begun after it whose guard was leaked (ex: [`std::mem::forget`]) are also removed.
#[must_use = "the prefix is removed when the guard is dropped"]
pub struct LogPrefixGuard
{
    log: Log,
    depth: usize,
    /// The prefixes are local to the thread
    phantom: std::marker::PhantomData<*const ()>,
}

impl Drop for LogPrefixGuard
{
    fn drop(&mut self)
    {
        // `try_*`: never panic while unwinding
        let _ = PREFIXES.try_with(|prefixes| {
            if let Ok(mut prefixes) = prefixes.try_borrow_mut()
            {
                prefixes.truncate(self.depth);
            }
        });
    }
}

impl std::ops::Deref for LogPrefixGuard
{
    type Target = Log;
    fn deref(&self) -> &Self::Target
    {
        &self.log
    }
}
impl std::ops::DerefMut for LogPrefixGuard
{
    fn deref_mut(&mut self) -> &mut Self::Target
    {
        &mut self.log
    }
}

/// Add a prefix to the logs of this thread during the scope (ex: `request 42/database`).
impl<T: Display> ScopeWith<T> for Log
{
    type Scope<'a>
        = LogPrefixGuard
    where
        Self: 'a;

    fn scope_with(&mut self, value: &T) -> LogPrefixGuard
    {
        let text = value.to_string();
        let depth = PREFIXES.with_borrow_mut(|prefixes| {
            let depth = prefixes.len();
            prefixes.push(Prefix { text });
            depth
        });
        LogPrefixGuard {
            log: *self,
            depth,
            phantom: std::marker::PhantomData,
        }
    }
}

pub(crate) fn current_prefix() -> Option<String>
{
    PREFIXES
        .try_with(|prefixes| {
            let prefixes = prefixes.borrow();
            let (first, rest) = prefixes.split_first()?;
            let mut result = first.text.clone();
            for prefix in rest
            {
                result.push_str("/");
                result.push_str(&prefix.text);
            }
            Some(result)
        })
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn nested_prefixes_are_local_to_the_thread_and_restore_after_unwinding()
    {
        Log.scope_fn_with("request", |_| {
            assert_eq!(current_prefix().as_deref(), Some("request"));
            assert_eq!(std::thread::spawn(current_prefix).join().unwrap(), None);

            let result = std::panic::catch_unwind(|| {
                Log.scope_fn_with(42, |_| {
                    assert_eq!(current_prefix().as_deref(), Some("request/42"));
                    // Leaked: removed with the scope it was begun in
                    std::mem::forget(Log.scope_with(&"leaked"));
                    assert_eq!(current_prefix().as_deref(), Some("request/42/leaked"));
                    panic!("test unwind");
                })
            });
            assert!(result.is_err());
            assert_eq!(current_prefix().as_deref(), Some("request"));
        });
        assert_eq!(current_prefix(), None);
    }

    #[test]
    fn the_guards_remove_their_prefix()
    {
        let outer = Log.scope_with(&"outer");
        let inner = Log.scope_with(&"inner");
        assert_eq!(current_prefix().as_deref(), Some("outer/inner"));
        drop(inner);
        assert_eq!(current_prefix().as_deref(), Some("outer"));
        drop(outer);
        assert_eq!(current_prefix(), None);
    }
}
