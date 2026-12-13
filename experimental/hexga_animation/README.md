# hexga_animation

Animations of any value: images, textures, colors, positions, drawing commands...

The pieces, from the data to what plays it:

- **A model** ([`IAnimationModel`]): a single animation, stateless and shared. It gives the value at a time.
  - [`AnimationModel<T, I>`]: keyframes (a value and its duration), and how the values between them are computed
    ([`Step`], or [`Interpolation`]: step, lerp with an easing, bezier).
  - [`Gif`]: images, saved and loaded as a `.gif`. [`Aseprite`]: loaded from an `.aseprite` file.
  - `Rc`, `Arc`, `Box`, `&`, [`Asset`](hexga_asset::Asset) and [`File`](hexga_asset::File) of a model are models too.
- **A player** ([`IAnimationPlayer`]): the playback state of a model (time, speed, pause).
  - [`AnimationPlayer`]: plays one model.
  - [`NonEmptyStack`](hexga_utils::non_empty_stack::NonEmptyStack) of players: an interruption is pushed, and popped when it ends.
  - [`NonEmptyVecDeque`](hexga_utils::non_empty_vec_deque::NonEmptyVecDeque) of players: animations queued one after the other.
  - [`AnimationsPlayer`]: plays the named animations of a pack.
- **An animation** ([`IAnimation`]): what is updated and displayed.
  - [`Animation<M, P>`]: a model and its player. [`Crossfade`]: blends to the next animation.
  - Updating ([`Update::update`]) consumes the time, and returns what was not used (when it finished).
    Displaying is separated: [`IAnimation::value`] is the current value.
- **A pack** ([`Animations`]): named animations, made of models, or of the other animations
  (one after the other, picked at random, depending on the [`Calendar`](hexga_calendar::Calendar)...), with
  the transitions between them. Loaded from a folder.

```rust
use hexga_animation::prelude::*;
use hexga_math::prelude::*;

// A position going through 3 points, smoothly.
let path = AnimationModel::from_values([vec2(0., 0.), vec2(1., 1.), vec2(2., 0.)], Duration::from_secs(1.))
    .with_interpolation(Interpolation::BEZIER);
let mut animation = Animation::new(path);

animation.update(Duration::from_secs(0.5));
let position = animation.value().unwrap();
assert!(position.x > 0. && position.x < 1.);
```

## A pack in a folder

```text
slime/
├── animations.ron     the animations made of other ones (optional)
├── idle.gif           an animation (named `idle`), one file each
├── idle_night.gif
├── jump_start.gif
├── jump_loop.gif
├── blink_a.gif
├── blink_b.gif
└── xmas/
    └── idle.gif       named `xmas/idle`
```

Every file is an animation, named after its path in the folder, without the extension. Files with the same name are one
animation: a data file (`.ron`, `.json`...) is the animation, and the others are the files it refers to (like the
texture of a sprite sheet). `animations.ron` describes the other animations:

```ron
(
    // Played first.
    default: "main",
    animations: {
        // One after the other: the last one keeps on repeating (if it repeats).
        "jump": sequence(["jump_start", "jump_loop"]),
        // One of them, picked at random with a weight (1 by default), each time it repeats.
        "blink": random([("blink_a", 3.0), "blink_b"]),
        // The first one whose period is now (see `hexga_calendar`), checked each time it repeats.
        "main": calendar([("xmas", "xmas/idle"), ("night", "idle_night"), "idle"]),
    },
    // Played between two animations (`from` and `to` can be omitted: any).
    transitions: [
        (from: "main", to: "jump", play: "blink"),
    ],
)
```

In a sub folder, `animations.ron` names its animations from the sub folder (`xmas/animations.ron` defining `party`
defines `xmas/party`), and refers to the animations of the sub folder first.

## With `hexga_engine`

The animations of textures are `TextureAnimation` (a gif, an image, a sprite sheet, an Aseprite file), and
`SpriteAnimation` (a pack of them, loaded from a folder). Their value is a `TextureRegion` (a part of a texture), drawn
with `DrawQuad::with_texture_region`:

```rust,ignore
let mut larry = SpriteAnimation::load("asset/player")?;
// each frame
larry.transition_to("jump");
larry.update(dt);
if let Some(frame) = larry.value() {
    Draw.quad(DrawQuad::new(rect, Color::WHITE).with_texture_region(&frame));
}
```

### Sprite sheets

The data file (`.ron`, `.json`...) lists the frames, or places them on a grid: from left to right, then on the next
line. A duration is in seconds (`0.1`), or in frames at a given fps (`(2, 60)`).

```ron
(frames: [(rect: ((0, 0), (24, 24)), duration: 0.1), (rect: ((24, 0), (24, 24)), duration: (6, 60))])
```

```ron
(grid: (size: (24, 24), duration: (8, 60), count: 7, layout: (4, 2), origin: (1, 1), padding: 2))
```

Only the `size` and the `duration` of a grid are required. A rect is in pixels from the bottom left of the image; the
`origin` of a grid is from its top left.

Each frame gets its own texture, with its edge pixels repeated around it: a sheet needs no space between its frames to
avoid seeing the neighbor ones.

`TextureAnimation::converted` changes the format of an animation (gif, first frame only, sprite sheet), and saving to a
`.ron` or `.json` file writes a sprite sheet and its image.

The examples (their files are in `asset/`):

- `values`: positions and colors with each interpolation, a crossfade, interruptions (a stack) and a queue of
  animations. `cargo run -p hexga_animation --example values`
- `player`: Larry, a player moved with the keyboard. His folder mixes gifs, Aseprite files, images and sprite sheets.
  `cargo run -p hexga_animation --example player`
- `player_assets`: cuts `larry.png` into those files. `cargo run -p hexga_animation --example player_assets`
