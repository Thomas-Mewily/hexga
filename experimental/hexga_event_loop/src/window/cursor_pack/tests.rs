use super::*;
use hexga_image::{color::RgbaU8, image::Image};
use hexga_spatial::prelude::IGrid;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../hexga_engine/asset/cursors");

#[test]
fn the_folder_of_the_example_is_loaded() {
    let mut pack = CursorPack::load_folder(FOLDER).unwrap_or_else(|e| panic!("{e:?}"));

    assert!(pack.name_of(CursorIcon::Default).is_some());
    assert!(pack.name_of(CursorIcon::Progress).is_some(), "from animations.ron");
    assert!(pack.name_of(CursorIcon::Grab).is_none());

    assert!(!pack.show(CursorIcon::Grab));
    assert!(pack.show(CursorIcon::Crosshair));
    assert!(!pack.is_animated());
    let crosshair = pack.image_after(Duration::default()).unwrap();
    assert_eq!(crosshair.center, vec2i(16, 16), "the middle, without data file");

    assert!(pack.show(CursorIcon::Wait));
    assert!(pack.is_animated());
    let first = pack.image_after(Duration::default()).unwrap();
    assert_eq!(first.center, vec2i(16, 16));
    // Another frame, then the first one again: the same image, so the same cursor of the system.
    let second = pack.image_after(Duration::from_secs(0.11)).unwrap();
    assert!(!Arc::ptr_eq(&first, &second));
    let again = pack.image_after(Duration::from_secs(0.71)).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
}

#[test]
fn the_last_source_is_over_the_others() {
    let mut over = FsSource::from("over");
    Fs.scope_fn_with(FileSystem::new(hexga_io::FsMemory::default()), |_| {
        let image = Image::from_fn(vec2i(4, 4), |_: Vec2i| RgbaU8::rgba(255, 0, 0, 255));
        image.save_to_fs("over/crosshair.png").unwrap();
        over = FsSource::from("over");
    });
    let size = |packs: &mut CursorPacks, icon| packs.show(icon).then(|| packs.image_after(Duration::default()).unwrap().image.size());
    let sources = [FsSource::from(FOLDER), over.clone(), FsSource::from("not/a/folder")];
    let mut packs = CursorPacks::load(&sources);
    assert_eq!(size(&mut packs, CursorIcon::Crosshair), Some(vec2i(4, 4)));
    assert_eq!(size(&mut packs, CursorIcon::Wait), Some(vec2i(32, 32)));
    assert_eq!(size(&mut packs, CursorIcon::Grab), None);
    let mut packs = CursorPacks::load(&[over, FsSource::from(FOLDER)]);
    assert_eq!(size(&mut packs, CursorIcon::Crosshair), Some(vec2i(32, 32)));
}

#[test]
fn the_center_is_the_middle_unless_a_data_file_gives_it() {
    let dir = std::env::temp_dir().join(format!("hexga_cursor_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let image = Image::from_fn(vec2i(10, 6), |_: Vec2i| RgbaU8::rgba(255, 0, 0, 255));
    image.save_to_fs(dir.join("hand.png")).unwrap();
    std::fs::write(dir.join("moved.ron"), "(image: \"hand.png\", center: (1, 2))").unwrap();
    std::fs::write(dir.join("kept.ron"), "(image: \"hand.png\")").unwrap();

    let center = |name: &str| CursorAnimation::load_from_fs_at(dir.join(name)).map(|cursor| cursor.model().frames()[0].value.center);
    let centers = (center("hand.png"), center("moved.ron"), center("kept.ron"));
    std::fs::remove_dir_all(&dir).unwrap();

    assert_eq!(centers.0.unwrap(), vec2i(5, 3));
    assert_eq!(centers.1.unwrap(), vec2i(1, 2));
    assert_eq!(centers.2.unwrap(), vec2i(5, 3));
}
