# hexga_easing

Easing functions, generic over the float (`f32`, `f64`...).

They take the progress `t` of a transition, between `0.0` (the beginning) and `1.0` (the end),
and return the eased progress, used to interpolate between the initial and the final state.

```rust
use hexga_easing::{*, prelude::*};

let eased: f32 = cubic_in_out(0.25);
assert!(eased < 0.25);

// An easing to store (in a file, in a struct...): the `Easing` enum.
let easing = Easing::<f32>::BounceOut;
assert_eq!(easing.eval(1.0), 1.0);

// Interpolate with an easing.
let x = 10.0f32.ease(20.0, 0.5, Easing::QuadIn);
assert_eq!(x, 12.5);
```

Visit [easings.net](https://easings.net/) to see the visualisations of the easing functions.
Most functions come from [simple-easing](https://crates.io/crates/simple-easing), made generic over the float.
