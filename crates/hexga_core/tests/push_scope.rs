use hexga_core::prelude::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
fn push_scope_pops_even_if_it_panics() {
    let mut stack = vec![1];
    let result = catch_unwind(AssertUnwindSafe(|| stack.push_scope_fn(2, |_| panic!("expected"))));
    assert!(result.is_err());
    assert_eq!(stack, [1]);
}

#[test]
fn push_scope_works_on_any_push_pop() {
    let mut text = String::from("a");
    let length = text.push_scope_fn('b', |text| {
        assert_eq!(text, "ab");
        text.len()
    });
    assert_eq!(length, 2);
    assert_eq!(text, "a");

    let mut queue = VecDeque::from([1]);
    assert_eq!(*queue.push_scope(2), [1, 2]);
    assert_eq!(queue, [1]);
}

#[test]
fn replace_scope_restores() {
    let mut stack = Vec::with_capacity(2);
    stack.extend([1, 2]);
    let capacity = stack.capacity();
    stack.replace_scope_fn(3, |stack| {
        assert_eq!(*stack, [1, 3]);
        stack.replace_scope_fn(4, |stack| assert_eq!(*stack, [1, 4]));
        assert_eq!(*stack, [1, 3]);
    });
    assert_eq!(stack, [1, 2]);
    assert_eq!(stack.capacity(), capacity);

    let mut empty = Vec::new();
    empty.replace_scope_fn(1, |stack| assert_eq!(*stack, [1]));
    assert!(empty.is_empty());

    // Cleared during the scope: the replaced value is still restored.
    stack.replace_scope_fn(3, |stack| stack.clear());
    assert_eq!(stack, [2]);

    let mut queue = VecDeque::from([1, 2]);
    assert_eq!(*queue.replace_scope(3), [1, 3]);
    assert_eq!(queue, [1, 2]);

    // Pushed and popped
    let mut text = String::from("a");
    text.replace_scope_fn('b', |text| assert!(text.ends_with('b')));
    assert_eq!(text, "a");
}

#[test]
fn replace_and_swap_scope_restore_after_a_panic() {
    let mut values = vec![1, 2];
    assert!(catch_unwind(AssertUnwindSafe(|| values.replace_scope_fn(3, |_| panic!("expected")))).is_err());
    assert_eq!(values, [1, 2]);
    assert!(catch_unwind(AssertUnwindSafe(|| values.swap_scope_fn(0, 3, |_| panic!("expected")))).is_err());
    assert_eq!(values, [1, 2]);
}

#[test]
fn swap_scope_restores() {
    let mut values = vec![1, 2, 3];
    assert_eq!(values.swap_scope_fn(0, 10, |values| values.clone()), Some(vec![10, 2, 3]));
    assert_eq!(values.swap_scope_fn(3, 10, |_| unreachable!()), None::<()>);
    assert!(values.swap_scope(3, 10).is_none());

    values.swap_scope_or_panic(2, 30).swap_scope_fn_or_panic(1, 20, |values| assert_eq!(*values, [1, 20, 30]));
    assert_eq!(values, [1, 2, 3]);

    let mut map = HashMap::from([("a", 1)]);
    assert_eq!(map.swap_scope_fn(&"a", 2, |map| map["a"]), Some(2));
    assert_eq!(map["a"], 1);

    // The index is no longer valid: the old value is dropped.
    values.swap_scope_fn(2, 30, |values| values.truncate(1));
    assert_eq!(values, [1]);
}

#[test]
fn dup_uses_the_dup_version_of_push() {
    /// Doubles what is pushed, but not the copies.
    #[derive(Default)]
    struct Doubled(Vec<i32>);
    impl Push<i32> for Doubled {
        type Output = ();
        fn push(&mut self, value: i32) {
            self.0.push(value * 2);
        }
        fn push_dup(&mut self, copy: i32) {
            self.0.push(copy);
        }
    }
    // Forwarded by the wrappers.
    let mut shared = std::sync::Arc::new(std::sync::Mutex::new(Doubled::default()));
    Push::push(&mut shared, 1);
    Push::push_dup(&mut shared, 2);
    assert_eq!(shared.lock().unwrap().0, [2, 2]);

    let mut queue = VecDeque::from([1, 2]);
    assert!(DupFirstBack::dup_front(&mut queue));
    assert_eq!(queue, [1, 1, 2]);
}
