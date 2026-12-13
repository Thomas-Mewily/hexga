//! Cuts `asset/larry.png` into files of each format a pack loads, in the folder of the `player` example:
//!
//! | Animations | Format |
//! |---|---|
//! | `walk`, `walk_hold`, `spin` | `.gif` |
//! | `base`, `climb`, `lose` | `.aseprite` |
//! | `jump`, `fall`, `kick` | `.png`: a single image |
//! | `directions` | a sprite sheet: `.ron` (a grid) and its `.png` |
//! | `lose2` | a sprite sheet: `.json` (a rect for each frame) and its `.png` |
//!
//! The other ones stay parts of `larry.png`, written in `animations.ron` (as all the ones of `small/`).
//!
//! Run with `cargo run -p hexga_animation --example player_assets`
// The gpu types (wgpu) are deep: checking that they are `Sync` goes past the default recursion limit (128).
#![recursion_limit = "256"]
use hexga_engine::prelude::*;
use std::path::Path;

const SHEET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/asset/larry.png");
const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/asset/player");
/// The width and height of a frame, in pixels.
const SIDE: usize = 32;

/// `count` frames of a line of the sheet, from the one whose top left corner is at `(x, y)`, from the top left of the
/// image.
fn cut(sheet: &Image, x: usize, y: usize, count: usize) -> Vec<Image> {
    let width = sheet.width() as usize;
    (0..count)
        .map(|frame| {
            // The pixels of an image are in memory row by row, the top one first.
            let pixels = (0..SIDE * SIDE).map(|i| sheet.pixels()[(y + i / SIDE) * width + x + frame * SIDE + i % SIDE]).collect();
            Image::from_vec(vec2i(SIDE as int, SIDE as int), pixels).expect("as many pixels as the size")
        })
        .collect()
}

/// The frames side by side, in one image: the texture of a sprite sheet.
fn strip(frames: &[Image]) -> Image {
    let pixels = (0..SIDE).flat_map(|y| frames.iter().flat_map(move |frame| frame.pixels()[y * SIDE..(y + 1) * SIDE].iter().copied())).collect();
    Image::from_vec(vec2i((SIDE * frames.len()) as int, SIDE as int), pixels).expect("as many pixels as the size")
}

/// A looping gif, each frame shown `secs` seconds.
fn gif(frames: Vec<Image>, secs: float) -> Gif {
    let mut model = AnimationModel::new().with_repeat(true);
    for frame in frames {
        model.push_value(frame, Duration::from_secs(secs));
    }
    Gif(model)
}

/// The bytes of an `.aseprite` file with one layer, each frame shown `millis` milliseconds. Aseprite itself compresses
/// the pixels, but they can be written as they are.
fn aseprite(frames: &[Image], millis: u16) -> Vec<u8> {
    fn words(words: &[u16]) -> Vec<u8> {
        words.iter().flat_map(|word| word.to_le_bytes()).collect()
    }
    /// A size (of the whole chunk), a type, and the content.
    fn chunk(kind: u16, content: Vec<u8>) -> Vec<u8> {
        [(content.len() as u32 + 6).to_le_bytes().to_vec(), words(&[kind]), content].concat()
    }
    let side = SIDE as u16;

    let mut body = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let mut chunks = Vec::new();
        if index == 0 {
            // The layer: visible, normal, not in a group, blended normally, opaque, and its name.
            let layer = [words(&[1, 0, 0, 0, 0, 0]), vec![255, 0, 0, 0], words(&[5]), Vec::from(*b"Larry")].concat();
            chunks.push(chunk(0x2004, layer));
        }
        // The cel of the layer: at (0, 0), opaque, not compressed, then its size and its RGBA pixels.
        let pixels = frame.pixels().iter().flat_map(|p| [p.r, p.g, p.b, p.a]).collect();
        let cel = [words(&[0, 0, 0]), vec![255], words(&[0, 0]), vec![0; 5], words(&[side, side]), pixels].concat();
        chunks.push(chunk(0x2005, cel));

        let count = chunks.len() as u16;
        let chunks = chunks.concat();
        // The header of the frame: its size, a magic number, how many chunks (twice), its duration.
        body.extend((chunks.len() as u32 + 16).to_le_bytes());
        body.extend(words(&[0xF1FA, count, millis, 0]));
        body.extend((count as u32).to_le_bytes());
        body.extend(chunks);
    }

    // The header of the file, 128 bytes: its size, a magic number, the frames, the size, 32 bits of color...
    let mut file = (body.len() as u32 + 128).to_le_bytes().to_vec();
    file.extend(words(&[0xA5E0, frames.len() as u16, side, side, 32]));
    file.extend(1_u32.to_le_bytes());
    file.resize(128, 0);
    file.extend(body);
    file
}

fn main() -> FileResult {
    let sheet = Image::load(SHEET)?;
    let folder = Path::new(FOLDER);
    Fs.create_dir(folder).expect("failed to create the folder");
    let write = |name: &str, bytes: Vec<u8>| std::fs::write(folder.join(name), bytes).expect("failed to write the file");
    
    // The lines of the big Larry start at y = 32, one every 32 pixels.
    gif(cut(&sheet, 0, 128, 4), 0.12).save_to_fs(folder.join("walk.gif"))?;
    gif(cut(&sheet, 0, 160, 4), 0.12).save_to_fs(folder.join("walk_hold.gif"))?;
    gif(cut(&sheet, 0, 384, 8), 0.08).save_to_fs(folder.join("spin.gif"))?;

    write("base.aseprite", aseprite(&cut(&sheet, 0, 32, 2), 500));
    write("climb.aseprite", aseprite(&cut(&sheet, 128, 288, 4), 120));
    write("lose.aseprite", aseprite(&cut(&sheet, 0, 352, 2), 250));

    for (name, x, y) in [("jump", 0, 192), ("fall", 32, 192), ("kick", 0, 320)] {
        cut(&sheet, x, y, 1)[0].save_to_fs(folder.join(format!("{name}.png")))?;
    }

    // A sprite sheet: a data file, and the image with the same name.
    let data = |frames| SpriteSheetFile { texture: None, frames, repeat: true, ping_pong: false };
    let size = vec2i(SIDE as int, SIDE as int);

    strip(&cut(&sheet, 0, 256, 4)).save_to_fs(folder.join("directions.png"))?;
    data(SpriteFrames::Grid(SpriteGrid::new(size, 0.4))).save_to_fs(folder.join("directions.ron"))?;

    strip(&cut(&sheet, 96, 352, 3)).save_to_fs(folder.join("lose2.png"))?;
    let rects = (0..3).map(|i| Rect2i::new(vec2i(i * SIDE as int, 0), size));
    let frames = rects.map(|rect| SpriteFrame { texture: None, rect: Some(rect), duration: FrameDuration::Seconds(0.25) }).collect();
    data(SpriteFrames::List(frames)).save_to_fs(folder.join("lose2.json"))?;

    println!("The files are in {FOLDER}");
    Ok(())
}
