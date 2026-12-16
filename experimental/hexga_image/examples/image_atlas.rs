//! An image atlas: images packed in one image (`texture.png`), each one in a named region (`texture.ron`).
//!
//! `texture/grass` is the region `grass` of the atlas `texture` (a composite file), or the file `texture/grass.png`
//! (flattened: one file per image). The same code loads, edits and saves an `ImagePortion` in both layouts: in the
//! atlas, only its region changes.
//!
//! In an atlas, an image can't get bigger than its region: the images are not packed again.
//!
//! Run with `cargo run -p hexga_image --example image_atlas`
use hexga_encoding::prelude::*;
use hexga_image::prelude::*;
use hexga_io::prelude::*;
use hexga_math::prelude::*;
use hexga_packing::NamedRectanglePacker;
use hexga_spatial::prelude::*;
use hexga_spatial::GridView;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/image_atlas");

/// A path, with `/` on every platform.
fn show(path: &std::path::Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// Where an image was found.
fn found_in(image: &ImagePortion) -> String {
    match image.index() {
        Some(name) => format!("the region {name:?} of the atlas {}", show(&image.file().unwrap())),
        None => format!("its own file {}", show(&image.file().unwrap())),
    }
}

/// A square of 16x16 pixels of one color, with a darker checkerboard.
fn tile(color: RgbaU8) -> Image {
    Image::from_fn(vec2i(16, 16), |position: Vec2i| {
        let dark = (position.x / 4 + position.y / 4) % 2 == 0;
        let shade = |value: u8| if dark { value / 2 } else { value };
        RgbaU8::rgba(shade(color.r), shade(color.g), shade(color.b), color.a)
    })
}

/// The average color of an image.
fn average(image: &Image) -> [u32; 3] {
    let pixels = image.pixels();
    let sum = |channel: fn(&ColorU8) -> u8| pixels.iter().map(|pixel| channel(pixel) as u32).sum::<u32>() / pixels.len() as u32;
    [sum(|pixel| pixel.r), sum(|pixel| pixel.g), sum(|pixel| pixel.b)]
}

fn main() -> FileResult {
    Fs.remove_at(FOLDER).map_err(FileError::new)?;
    let grass = tile(RgbaU8::rgb(60, 200, 60));
    let stone = tile(RgbaU8::rgb(150, 150, 150));

    // Composite: both images in one atlas of 32x16 pixels (texture.png + texture.ron)
    let mut regions = NamedRectanglePacker::new(rect2i(0, 0, 32, 16));
    regions.insert("grass".to_owned(), rect2i(0, 0, 16, 16));
    regions.insert("stone".to_owned(), rect2i(16, 0, 16, 16));
    let mut atlas = ImageAtlas { image: Image::new(vec2i(32, 16)), regions };
    atlas.get_mut("grass").unwrap().update_from(&GridView::new(&grass)).unwrap();
    atlas.get_mut("stone").unwrap().update_from(&GridView::new(&stone)).unwrap();
    atlas.save(format!("{FOLDER}/composite/texture"))?;
    // Flattened: one file per image
    grass.save(format!("{FOLDER}/flatten/texture/grass.png"))?;
    stone.save(format!("{FOLDER}/flatten/texture/stone.png"))?;

    for layout in ["composite", "flatten"] {
        let root = format!("{FOLDER}/{layout}");
        println!("--- {layout} ---");

        // Load, edit, save: the grass turns yellow
        let mut grass = ImagePortion::load(format!("{root}/texture/grass.png"))?;
        println!("[load]  grass: {}x{}, average color {:?}, in {}", grass.size().x, grass.size().y, average(&grass), found_in(&grass));
        for pixel in grass.pixels_mut() {
            pixel.r = pixel.g;
        }
        ImageSheet::save(&mut grass)?;

        // Loaded again: only the grass changed
        let grass = ImagePortion::load(format!("{root}/texture/grass"))?;
        let stone = ImagePortion::load(format!("{root}/texture/stone"))?;
        println!("[save]  grass: average color {:?}, stone: average color {:?}", average(&grass), average(&stone));
        assert_eq!(*stone, tile(RgbaU8::rgb(150, 150, 150)));

        // Bigger than its region: only in its own file
        let mut bigger = stone.clone();
        match bigger.replace(Image::new_uniform(vec2i(24, 24), ColorU8::rgba(150, 150, 150, 255))) {
            Ok(()) => {
                ImageSheet::save(&mut bigger)?;
                println!("[grow]  stone: 24x24, saved in its own file");
            }
            Err(error) => println!("[grow]  stone: 24x24, not saved in the atlas: {error:?}"),
        }
    }

    // The atlas after the edits
    let atlas: ImageAtlas = ImageAtlas::load(format!("{FOLDER}/composite/texture"))?;
    println!("--- the atlas ---");
    println!("texture.png: {}x{}, texture.ron: {:?}", atlas.image.size().x, atlas.image.size().y, atlas.regions);
    Ok(())
}
