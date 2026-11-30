🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# HexGa Time

A `Time` / `Duration` unit type, that can be used as an instant or a duration,
with conversion to other time units (milliseconds, seconds, minutes, hours, days).

```rust
use hexga_time::prelude::*;

let t: Time = 90.secs();
assert_eq!(t, 1.5f32.mins());
assert_eq!(t.whole_mins(), 1);
assert_eq!(t.timer_secs(), 30);
println!("{t}"); // 1min 30s
```

Uses `float` as its underlying representation (the precision can be changed with the `float_are_*_bits` feature flags).
See `TimeOf<T>` to use your own precision.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.