use std::borrow::Cow;

use hexga_profiler::{join_zone_path, traits::{Clear, Get, ScopeWith}, Profiler, ZoneName};
use hexga_time::{ThreadTimeSleep, Time, ToTimeComposite};

fn one_shot() {
    let mut profiler = Profiler;
    profiler.scope_with(Cow::Borrowed("one_shot"), |_| {
        Time::from_millis(2.0).sleep();
    });
}

fn update() {
    let mut profiler = Profiler;
    profiler.scope_with(Cow::Borrowed("update"), |_| {
        Time::from_millis(1.0).sleep();
    });
}

fn draw() {
    let mut profiler = Profiler;
    let name = ZoneName::Borrowed("draw");
    let _zone = profiler.scope_guard_with(&name);
    Time::from_millis(1.0).sleep();
}

fn frame() {
    let mut profiler = Profiler;
    profiler.scope_with(Cow::Borrowed("game"), |_| {
        update();
        draw();
    });
}

fn print_history(path: &str) {
    let history = Profiler.get(path).expect("configured profiler path");
    let path = join_zone_path(&hexga_profiler::split_zone_path(path));
    println!("{path}: {} samples, max age {:?}", history.len(), history.max_age());
    for (index, zone) in history.iter().enumerate() {
        println!("  {index}: {}", zone.duration());
    }
}

fn main() {
    Profiler.clear();

    one_shot();
    let one_shot = Profiler
        .latest_path("one_shot")
        .expect("one-shot measurement");
    println!("one_shot: {}", one_shot.duration());

    Profiler.configure_history_path("game/update", 10, None);
    Profiler.configure_history_path("game/draw", 10_000, Some(0.5.secs()));

    for _ in 0..60 {
        frame();
        (1.0 / 30.0f32).secs().sleep();
    }

    // Display the 10 most recent update measurements.
    print_history("game/update");
    // Display only draw measurements collected during the last 0.5 seconds.
    print_history("game/draw");
}
