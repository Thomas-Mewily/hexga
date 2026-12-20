//! A `Vec` used as a stack: each scope pushes a value, popped when the scope ends.
//!
//! Two ways to use them: with a function (the scope ends after it), or with a guard (the scope ends when it is dropped).
//!
//! Run with `cargo run -p hexga_core --example push_scope`
use hexga_core::prelude::*;

fn main() {
    let mut stack = vec!["a"];

    // With a function
    stack.push_scope_fn("b", |b| {
        println!("{b:?}"); // ["a", "b"]
        b.push_scope_fn("c", |c| println!("{c:?}")); // ["a", "b", "c"]
    });
    println!("{stack:?}"); // ["a"]
    println!();

    // With a guard
    {
        let mut b = stack.push_scope("b");
        println!("{:?}", *b); // ["a", "b"]
        {
            // Nested: the guard derefs to the stack.
            let c = b.push_scope("c");
            println!("{:?}", *c); // ["a", "b", "c"]
        }
        println!("{:?}", *b); // ["a", "b"]

        let d = b.push_scope("d");
        println!("{:?}", *d); // ["a", "b", "d"]
        drop(d); // or drop it manually, to avoid a new block

        // b is dropped here
    }
    println!("{stack:?}"); // ["a"]
}
