use super::*;

/// The example of the documentation of [`SpriteSheetFile`].
const SHEET: &str = r#"(
    texture: "characters.png",
    frames: [
        (rect: ((0, 0), (16, 16)), duration: 0.1),
        (rect: ((16, 0), (16, 16)), duration: 0.1),
        (texture: "walk_end.png", duration: 0.2),
    ],
    repeat: false,
)"#;

/// The frames of a file that lists them.
fn listed(file: &SpriteSheetFile) -> &[SpriteFrame] {
    match &file.frames {
        SpriteFrames::List(frames) => frames,
        SpriteFrames::Grid(_) => panic!("a grid"),
    }
}
/// The grid of a file that has one.
fn grid(file: &SpriteSheetFile) -> &SpriteGrid {
    match &file.frames {
        SpriteFrames::Grid(grid) => grid,
        SpriteFrames::List(_) => panic!("a list"),
    }
}

#[test]
fn a_file_goes_through_a_binary_format() {
    let listed = SpriteSheetFile::from_ron(SHEET).unwrap();
    let grid = SpriteGrid { count: Some(3), layout: Some(vec2i(2, 2)), origin: vec2i(1, 2), padding: 1, ..SpriteGrid::new(vec2i(4, 5), FrameDuration::Fract(2., 60.)) };
    let defaults = SpriteGrid::new(vec2i(4, 5), 0.5);
    let file = |frames: SpriteFrames| SpriteSheetFile { texture: None, frames, repeat: true, ping_pong: false };
    for file in [listed, file(grid.into()), file(defaults.into()), file(Vec::new().into())] {
        let bytes = postcard::to_stdvec(&file).unwrap();
        assert_eq!(postcard::from_bytes::<SpriteSheetFile>(&bytes).unwrap(), file);
        // And through a format made to be read, unchanged.
        assert_eq!(SpriteSheetFile::from_ron(&file.to_ron().unwrap()).unwrap(), file);
        assert_eq!(SpriteSheetFile::from_json_bytes(file.to_json().unwrap().as_bytes()).unwrap(), file);
    }
}

#[test]
fn a_file_with_frames_and_a_grid_is_an_error() {
    assert!(SpriteSheetFile::from_ron("(frames: [(duration: 1)], grid: (size: (1, 1), duration: 1))").is_err());
}

#[test]
fn sprite_sheet_file_is_written_without_options() {
    let file = SpriteSheetFile::from_ron(SHEET).unwrap();
    assert_eq!(file.texture.as_deref(), Some("characters.png"));
    let frames = listed(&file);
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[1].rect, Some(Rect2i::new(vec2i(16, 0), vec2i(16, 16))));
    assert_eq!(frames[2].texture.as_deref(), Some("walk_end.png"));
    assert_eq!(frames[2].rect, None);
    assert_eq!(frames[2].duration, FrameDuration::Secs(0.2));
    assert!(!file.repeat);

    let ron = file.to_ron().unwrap();
    assert!(!str::contains(&ron, "Some") && !str::contains(&ron, "None"), "{ron}");
    assert_eq!(SpriteSheetFile::from_ron(&ron).unwrap(), file);
}

#[test]
fn sprite_sheet_file_repeats_by_default() {
    let file = SpriteSheetFile::from_ron("(frames: [(duration: 0.5)])").unwrap();
    assert!(file.repeat);
    assert_eq!(file.texture, None);
    assert!(!str::contains(&file.to_ron().unwrap(), "repeat"));
}

fn rect(x: int, y: int, width: int, height: int) -> Rect2i {
    Rect2i::new(vec2i(x, y), vec2i(width, height))
}

#[test]
fn a_grid_goes_left_to_right_then_on_the_next_line() {
    let grid = SpriteGrid::new(vec2i(24, 24), 0.1);
    let rects = grid.rects(vec2i(80, 48)).unwrap();
    // 3 columns fit, and 2 lines: the first one is at the top (y goes up).
    assert_eq!(rects, [rect(0, 24, 24, 24), rect(24, 24, 24, 24), rect(48, 24, 24, 24), rect(0, 0, 24, 24), rect(24, 0, 24, 24), rect(48, 0, 24, 24)]);
}

#[test]
fn a_grid_has_an_origin_a_padding_a_layout_and_a_count() {
    let grid = SpriteGrid { origin: vec2i(1, 1), padding: 1, layout: Some(vec2i(2, 2)), count: Some(3), ..SpriteGrid::new(vec2i(2, 2), 0.1) };
    assert_eq!(grid.rects(vec2i(20, 6)).unwrap(), [rect(1, 3, 2, 2), rect(4, 3, 2, 2), rect(1, 0, 2, 2)]);

    assert!(SpriteGrid { count: Some(5), ..grid.clone() }.rects(vec2i(20, 6)).is_err());
    assert!(grid.rects(vec2i(4, 6)).is_err());
    assert!(SpriteGrid::new(vec2i(8, 8), 0.1).rects(vec2i(4, 4)).is_err());
}

#[test]
fn a_duration_is_in_seconds_or_in_frames_at_an_fps() {
    let file = SpriteSheetFile::from_ron("(grid: (size: (24, 24), duration: (2, 60), layout: (4, 2), margin: 1))").unwrap();
    let grid = grid(&file).clone();
    assert_eq!(grid.duration, FrameDuration::Fract(2., 60.));
    assert!((Duration::from(grid.duration).secs() - 1. / 30.).abs() < 0.0001);
    assert_eq!((grid.layout, grid.padding, grid.origin, grid.count), (Some(vec2i(4, 2)), 1, Vec2i::ZERO, None));
    assert_eq!(SpriteSheetFile::from_ron(&file.to_ron().unwrap()).unwrap(), file);

    let json = r#"{ "grid": { "size": [24, 24], "duration": [2, 60], "layout": [4, 2], "padding": 1 } }"#;
    assert_eq!(SpriteSheetFile::from_json_bytes(json.as_bytes()).unwrap(), file);
    let json = r#"{ "frames": [{ "duration": 1 }] }"#;
    assert_eq!(listed(&SpriteSheetFile::from_json_bytes(json.as_bytes()).unwrap())[0].duration, FrameDuration::Secs(1.));
    // A typo is not ignored.
    assert!(SpriteSheetFile::from_ron("(grid: (size: (24, 24), duration: 0.1, colums: 2))").is_err());
}

/// The conversions need the textures of a real gpu.
mod gpu {
    use super::*;
    use hexga::animation::Gif;
    use hexga::io::FsMemory;

    fn color(frame: int, p: Vec2i) -> ColorU8 {
        ColorU8::rgba(50 * frame as u8 + 10, 100 * p.x as u8 + 10, 100 * p.y as u8 + 10, 255)
    }
    /// 3 frames of different sizes... or not: each pixel tells its frame and its position.
    fn images() -> AnimationModel<Image> {
        let mut images = AnimationModel::new().with_repeat(false);
        for frame in 0..3 {
            images.push_value(Image::from_fn(vec2i(2, 2), |p: Vec2i| color(frame, p)), Duration::from_millis(100.));
        }
        images
    }
    fn in_memory<R>(f: impl FnOnce() -> R) -> R {
        Fs.scope_fn_with(FileSystem::new(FsMemory::default()), |_| f())
    }

    #[test]
    fn a_gif_converts_to_a_sprite_sheet_and_back() {
        if !crate::graphics::init_gpu() {
            return;
        }
        let animation = TextureAnimation::from(Gif(images()));
        let sheet = animation.converted(TextureAnimationFormat::SpriteSheet).unwrap();
        assert_eq!(AnimationModel::<Image>::try_from(&sheet).unwrap(), images());
        let TextureAnimation::SpriteSheet(file) = &sheet else { panic!("not a sprite sheet") };
        assert_eq!((grid(file.file()).layout, grid(file.file()).count), (Some(vec2i(2, 2)), Some(3)));

        // On its own, the texture goes in the file.
        let back = SpriteSheet::from_ron(&file.to_ron().unwrap()).unwrap();
        assert_eq!(AnimationModel::<Image>::try_from(&TextureAnimation::from(back)).unwrap(), images());

        in_memory(|| {
            // Saved in a data file, any format is a sprite sheet: the data file, and the image with the same name.
            animation.save_to_fs_at("converted/walk.ron").unwrap();
            assert!(Fs.read_bytes_at("converted/walk.png").is_ok());
            let loaded = TextureAnimation::load_from_fs_at("converted/walk.ron").unwrap();
            assert_eq!(AnimationModel::<Image>::try_from(&loaded).unwrap(), images());
            // Saved elsewhere, its image follows.
            loaded.save_to_fs_at("copy/run.ron").unwrap();
            let copy = TextureAnimation::load_from_fs_at("copy/run.ron").unwrap();
            assert_eq!(AnimationModel::<Image>::try_from(&copy).unwrap(), images());
        });
    }

    #[test]
    fn frames_of_different_sizes_are_listed() {
        if !crate::graphics::init_gpu() {
            return;
        }
        let mut images = images();
        images.push_value(Image::from_fn(vec2i(3, 1), |p: Vec2i| color(3, p)), Duration::from_millis(50.));
        let sheet = SpriteSheet::from(&images);
        assert_eq!(listed(sheet.file()).len(), 4);
        assert_eq!(AnimationModel::<Image>::try_from(&TextureAnimation::from(sheet)).unwrap(), images);
    }

    #[test]
    fn a_conversion_to_a_texture_keeps_the_first_frame() {
        if !crate::graphics::init_gpu() {
            return;
        }
        let animation = TextureAnimation::from(Gif(images()));
        let texture = animation.converted(TextureAnimationFormat::Texture).unwrap();
        let back = AnimationModel::<Image>::try_from(&texture).unwrap();
        assert_eq!(back.values().collect::<Vec<_>>(), images().values().take(1).collect::<Vec<_>>());
        // One frame, of one second.
        assert_eq!(texture.converted(TextureAnimationFormat::Gif).unwrap().duration(), Duration::from_secs(1.));
    }

    #[test]
    fn a_grid_reads_the_texture_from_its_top_left() {
        if !crate::graphics::init_gpu() {
            return;
        }
        in_memory(|| {
            // 2 columns and 2 lines of 2x2 frames: the frame 0 at the top left (y goes up in an image).
            let atlas = Image::from_fn(vec2i(4, 4), |p: Vec2i| color((1 - p.y / 2) * 2 + p.x / 2, vec2i(p.x % 2, p.y % 2)));
            atlas.save_to_fs_at("grid.png").unwrap();
            Fs.write_bytes_at("grid.ron", b"(grid: (size: (2, 2), count: 3, duration: (6, 60)))").unwrap();
            let loaded = TextureAnimation::load_from_fs_at("grid.ron").unwrap();
            assert_eq!(AnimationModel::<Image>::try_from(&loaded).unwrap().with_repeat(false), images());
            // Each frame has its own texture, so the atlas repeats its edges around it: no pixel of its neighbors.
            for frame in AnimationModel::<TextureRegion>::from(&loaded).values() {
                assert_eq!((frame.texture.size(), frame.texture.is_atlased()), (vec2i(2, 2), true));
                assert_eq!(frame.rect.pos, Vec2::ZERO);
            }
        });
    }

    #[test]
    fn a_rect_outside_the_image_is_an_error() {
        if !crate::graphics::init_gpu() {
            return;
        }
        in_memory(|| {
            Image::from_fn(vec2i(4, 4), |_: Vec2i| ColorU8::RED).save_to_fs_at("out.png").unwrap();
            Fs.write_bytes_at("out.ron", b"(frames: [(rect: ((2, 0), (4, 4)), duration: 0.1)])").unwrap();
            assert!(SpriteSheet::load_from_fs_at("out.ron").is_err());
        });
    }

    /// The frames of an animation of the pack, read back from the gpu.
    fn frames_of(pack: &SpriteAnimations, name: &str) -> AnimationModel<Image> {
        match pack.get(name) {
            Some(AnimationNode::Model(model)) => AnimationModel::<Image>::try_from(model).unwrap(),
            node => panic!("{name}: {node:?}"),
        }
    }

    #[test]
    fn a_sprite_pack_goes_through_a_binary_format() {
        if !crate::graphics::init_gpu() {
            return;
        }
        let gif = TextureAnimation::from(Gif(images()));
        let pack = SpriteAnimations::new()
            .with("texture", gif.converted(TextureAnimationFormat::Texture).unwrap())
            .with("sheet", gif.converted(TextureAnimationFormat::SpriteSheet).unwrap())
            .with("gif", gif)
            .with("all", AnimationNode::sequence(["gif", "sheet", "texture"]));

        let bytes = postcard::to_stdvec(&pack).unwrap();
        let binary = postcard::from_bytes::<SpriteAnimations>(&bytes).unwrap();
        let text = SpriteAnimations::from_ron(&pack.to_ron().unwrap()).unwrap();
        for read in [binary, text] {
            for name in ["gif", "sheet", "texture"] {
                assert_eq!(frames_of(&read, name), frames_of(&pack, name), "{name}");
            }
            assert_eq!(read.get("all"), pack.get("all"));
        }
    }
}
