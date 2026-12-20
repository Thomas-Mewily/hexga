//! [`ScopeWith`] on a stack: each scope pushes a value, popped when the scope ends.
//!
//! Two ways to use them: with a guard (the scope ends when it is dropped), or with a function (the scope ends after it).
//!
//! Run with `cargo run -p hexga_core_utils --example scope`
use hexga_core_utils::traits::*;

/// A `Vec` used as a stack.
struct Stack(Vec<&'static str>);
impl std::ops::Deref for Stack {
    type Target = Vec<&'static str>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl std::ops::DerefMut for Stack {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Pops the last value when dropped. Derefs to the stack.
struct Popped<'a>(&'a mut Stack);
impl Drop for Popped<'_> {
    fn drop(&mut self) {
        self.0.pop();
    }
}
impl std::ops::Deref for Popped<'_> {
    type Target = Stack;
    fn deref(&self) -> &Stack {
        self.0
    }
}
impl std::ops::DerefMut for Popped<'_> {
    fn deref_mut(&mut self) -> &mut Stack {
        self.0
    }
}

/// Pushes the value for the scope.
impl ScopeWith<&'static str> for Stack {
    type Guard<'a> = Popped<'a>;
    fn scope_guard_with(&mut self, value: &&'static str) -> Popped<'_> {
        self.push(value);
        Popped(self)
    }
}

fn main() {
    let mut stack = Stack(vec!["a"]);


    // With a function
    stack.scope_with("b", |b| {
        println!("{:?}", b.as_slice()); // ["a", "b"]
        b.scope_with("c", |c| println!("{:?}", c.as_slice())); // ["a", "b", "c"]
    });
    println!("{:?}", stack.as_slice()); // ["a"]
    println!();

    
    // With a scope
    {
        let mut b = stack.scope_guard_with(&"b");
        println!("{:?}", b.as_slice()); // ["a", "b"]
        {
            // Nested: the guard derefs to the stack.
            let c = b.scope_guard_with(&"c");
            println!("{:?}", c.as_slice()); // ["a", "b", "c"]
        }
        println!("{:?}", b.as_slice()); // ["a", "b"]
        println!();

        let d = b.scope_guard_with(&"d");
        println!("{:?}", d.as_slice()); // ["a", "b", "d"]
        drop(d); // or manually drop to avoid a new bloc of code

        // b is dropped here
    }
    println!("{:?}", stack.as_slice()); // ["a"]
}