//! Draws the custom cursors of `asset/cursors`, a folder shown with `CurrentCursor.set_sources(["asset/cursors"])`: an arrow
//! (`default.cur`), a crosshair (`crosshair.png`), and the animated `wait.gif` and `pointer.gif`.
//!
//! Only the arrow needs to say where it points (at its tip, in the `.cur` file): the other ones point with their middle.
//!
//! Run with `cargo run -p hexga_engine --example custom_cursor`
use hexga_engine::prelude::*;
use std::f32::consts::TAU;
use std::path::Path;

const CURSORS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/asset/cursors");
const SIDE: int = 32;

/// The image of a shape, with a dark outline one pixel around it.
///
/// `shape` is the color at a point, `None` outside. It has its origin at the top left, and y goes down (the y of the
/// coordinates of [`Image`] goes up).
fn outlined(shape: impl Fn(f32, f32) -> Option<ColorU8>) -> Image {
    let clear = ColorU8::rgba(0, 0, 0, 0);
    let dark = ColorU8::rgba(25, 20, 40, 255);
    Image::from_fn(vec2i(SIDE, SIDE), |p: Vec2i| {
        // At the middle of the pixel.
        let at = |dx: int, dy: int| shape((p.x + dx) as f32 + 0.5, (SIDE - 1 - p.y + dy) as f32 + 0.5);
        match at(0, 0) {
            Some(color) => color,
            None if (-1..=1).any(|dy| (-1..=1).any(|dx| at(dx, dy).is_some())) => dark,
            None => clear,
        }
    })
}

/// A triangle whose tip is at (2, 2), with a tail.
fn arrow() -> Image {
    outlined(|x, y| {
        let head = x >= 2. && y >= 2. + (x - 2.) * 0.9 && y <= 24. - (x - 2.) * 0.55 && x <= 17.;
        let along = (x - 8.) * 0.45 + (y - 17.) * 0.9;
        let across = (x - 8.) * 0.9 - (y - 17.) * 0.45;
        let tail = (0.0..12.0).contains(&along) && across.abs() <= 2.6;
        (head || tail).then(|| ColorU8::rgba(255, 122 + (y * 3.) as u8, 40, 255))
    })
}

/// Four arms around a dot.
fn crosshair() -> Image {
    outlined(|x, y| {
        let (dx, dy) = ((x - 16.).abs(), (y - 16.).abs());
        let arm = (dx <= 1. && (5.0..13.0).contains(&dy)) || (dy <= 1. && (5.0..13.0).contains(&dx));
        let dot = dx * dx + dy * dy <= 3.;
        (arm || dot).then(|| ColorU8::rgba(60, 230, 120, 255))
    })
}

/// Eight dots, the bright one turning. `t` goes from 0 to 1 over the animation.
fn wait(t: f32) -> Image {
    outlined(|x, y| {
        (0..8).find_map(|dot| {
            let angle = dot as f32 / 8. * TAU;
            // How long ago the dot was the bright one: it is then smaller and darker.
            let age = (t - dot as f32 / 8.).rem_euclid(1.);
            let radius = 3.0 - age * 1.6;
            let (dx, dy) = (x - (16. + angle.cos() * 10.), y - (16. + angle.sin() * 10.));
            let light = (255. - age * 170.) as u8;
            (dx * dx + dy * dy <= radius * radius).then(|| ColorU8::rgba(light, light, 255, 255))
        })
    })
}

/// A ring around a dot, beating. `t` goes from 0 to 1 over the animation.
fn pointer(t: f32) -> Image {
    let beat = (t * TAU).sin() * 2.;
    outlined(|x, y| {
        let distance = ((x - 16.).powi(2) + (y - 16.).powi(2)).sqrt();
        let ring = (distance - (9. + beat)).abs() <= 1.5;
        (ring || distance <= 3.).then(|| ColorU8::rgba(255, 215, 50, 255))
    })
}

/// A looping gif of `frames` frames, each shown `secs` seconds.
fn gif(frames: usize, secs: float, draw: impl Fn(f32) -> Image) -> Gif {
    let mut model = AnimationModel::new().with_repeat(true);
    for index in 0..frames {
        model.push_value(draw(index as f32 / frames as f32), Duration::from_secs(secs));
    }
    Gif(model)
}

fn main() -> FileResult {
    let dir = Path::new(CURSORS);
    Fs.create_dir(dir).expect("failed to create the folder");

    CursorImage { image: arrow(), center: vec2i(2, 2) }.save_to_fs(dir.join("default.cur"))?;
    crosshair().save_to_fs(dir.join("crosshair.png"))?;
    gif(8, 0.1, wait).save_to_fs(dir.join("wait.gif"))?;
    gif(6, 0.12, pointer).save_to_fs(dir.join("pointer.gif"))?;

    println!("The cursors are in {CURSORS}");
    Ok(())
}
