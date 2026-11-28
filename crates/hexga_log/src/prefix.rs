use crate::{Log, ScopedWith};
use std::{cell::RefCell, fmt::Display};

thread_local! {
    static PREFIXES: RefCell<Vec<Prefix>> = const { RefCell::new(Vec::new()) };
}

struct Prefix
{
    text: String,
}

fn push_prefix(value: &impl Display) -> usize
{
    let text = value.to_string();
    PREFIXES.with_borrow_mut(|prefixes| {
        let depth = prefixes.len();
        prefixes.push(Prefix { text });
        depth
    })
}

/// Restore the prefixes to their depth when dropped (also when unwinding).
struct PrefixGuard
{
    depth: usize,
}

impl Drop for PrefixGuard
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

impl<T: Display> ScopedWith<T> for Log
{
    fn begin_with(&mut self, value: &T) { push_prefix(value); }

    /// The prefixes are restored when the scope ends, even if `f` panics.
    /// The prefixes begun inside the scope without being ended are also removed.
    fn scope_with<F, R>(&mut self, value: T, f: F) -> R
    where
        F: FnOnce(T) -> R,
    {
        let _guard = PrefixGuard { depth: push_prefix(&value) };
        f(value)
    }

    fn end_with(&mut self)
    {
        PREFIXES.with_borrow_mut(|prefixes| {
            if prefixes.last().is_some()
            {
                prefixes.pop();
            }
        });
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
        Log.scope_with("request", |_| {
            assert_eq!(current_prefix().as_deref(), Some("request"));
            assert_eq!(std::thread::spawn(current_prefix).join().unwrap(), None);

            let result = std::panic::catch_unwind(|| {
                Log.scope_with(42, |_| {
                    assert_eq!(current_prefix().as_deref(), Some("request/42"));
                    Log.begin_with(&"manual");
                    panic!("test unwind");
                })
            });
            assert!(result.is_err());
            assert_eq!(current_prefix().as_deref(), Some("request"));
        });
        assert_eq!(current_prefix(), None);
    }

    #[test]
    fn log_handles_share_the_thread_local_prefix_stack()
    {
        Log.begin_with(&"outer");
        Log.begin_with(&"inner");
        assert_eq!(current_prefix().as_deref(), Some("outer/inner"));
        ScopedWith::<&str>::end_with(&mut Log);
        assert_eq!(current_prefix().as_deref(), Some("outer"));
        ScopedWith::<&str>::end_with(&mut Log);
        assert_eq!(current_prefix(), None);
    }
}
