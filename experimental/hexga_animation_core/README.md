# hexga_animation_core

Animations of any value, without any rendering:

- **A model** (`IAnimationModel`): a single animation, stateless and shared. `AnimationModel` is made of keyframes
  (`AnimationFrame`: a value and its duration), and computes the values between them with `Step` or `Interpolation`
  (step, lerp with an easing, bezier).
- **A player** (`IAnimationPlayer`): the playback state of a model. `AnimationPlayer` plays one model; a stack or a
  queue of players interrupts or chains them.
- **An animation** (`IAnimation`, from `hexga_easing`): what is updated and displayed. `Animation` is a model and its
  player, `Crossfade` blends to the next one. `Tween` and `Spring` are in `hexga_easing`.

The images, the file formats (gif, Aseprite) and the packs of named animations are in `hexga_animation`, which
re-exports everything from here.

```rust
use hexga_animation_core::prelude::*;
use hexga_math::prelude::*;

let path = AnimationModel::from_values([0., 10.], Duration::from_secs(1.)).with_interpolation(Interpolation::LINEAR);
let mut animation = Animation::new(path);

animation.update(Duration::from_secs(0.5));
assert_eq!(animation.value(), Some(5.));
```
