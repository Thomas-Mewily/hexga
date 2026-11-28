//! Auto save: dirty assets are saved once they were not mutated for a given duration.
//!
//! The duration is set for all the asset types (`Assets`), and can be overridden per type (`AssetsOfType<T, FS>`).
//! `AutoSave::update_auto_save` does the saving: call it regularly (ex: once per frame).
//! Assets are also still saved when dropped.
//!
//! Run with `cargo run -p hexga_asset --example auto_save`
use hexga_asset::prelude::*;
use hexga_io::prelude::*;
use hexga_time::prelude::*;
use std::thread;

const PATH: &str = "_tmp/auto_save/settings.txt";

fn file() -> String {
    String::from_utf8_lossy(&Io.read_bytes_at(PATH).unwrap()).into_owned()
}

fn main() {
    let _ = Io.remove_at("_tmp/auto_save");
    let mut settings = Asset::<String>::load_or_create(PATH, || "volume=50".to_owned());

    // 1) No auto save by default
    assert_eq!(Assets.auto_save_duration(), None);
    *settings.value_mut() = "volume=80".to_owned();
    Assets.update_auto_save();
    println!("[none]  value: {}, file: {}", *settings.value(), file());
    assert_eq!(file(), "volume=50");

    // 2) Auto save all the assets not mutated for at least 0.2s
    Assets.set_auto_save_duration(Some(0.2f32.secs()));

    Assets.update_auto_save();
    println!("[early] value: {}, file: {} (not mutated for {:.3}ms)", *settings.value(), file(), settings.unchanged_duration().millis());
    assert_eq!(file(), "volume=50");

    thread::sleep(std::time::Duration::from_millis(300));
    Assets.update_auto_save();
    println!("[0.2s]  value: {}, file: {}", *settings.value(), file());
    assert_eq!(file(), "volume=80");

    // 3) Override the duration for one type (here, save the `String` assets right away)
    let mut texts = Assets::of::<String>();
    texts.set_auto_save_duration(Some(0f32.secs()));
    println!("[type]  duration of the `String` assets: {:?}", settings.auto_save_duration());

    // Only update the auto save of one asset (or `texts.update_auto_save()` for all the assets of this type)
    *settings.value_mut() = "volume=100".to_owned();
    settings.update_auto_save();
    println!("[type]  value: {}, file: {}", *settings.value(), file());
    assert_eq!(file(), "volume=100");

    // `None`: use the duration of all types again
    texts.set_auto_save_duration(None);
    println!("[type]  duration of the `String` assets: {:?}", settings.auto_save_duration());
}
