use std::borrow::Cow;

use hexga_profiler::{join_zone_path, traits::ScopeWith, ProfilerZones, ZoneName};
use hexga_time::{ThreadTimeSleep, Time, ToTimeComposite};

fn one_shot(profiler: &ProfilerZones) {
    // The closure form is convenient when a scope wraps a block of work.
    let mut scopes = profiler;
    scopes.scope_with(Cow::Borrowed("one_shot"), |_| {
        Time::from_millis(2.0).sleep();
    });
}

fn update(profiler: &ProfilerZones) {
    let mut scopes = profiler;
    scopes.scope_with(Cow::Borrowed("update"), |_| {
        Time::from_millis(1.0).sleep();
    });
}

fn draw(profiler: &ProfilerZones) {
    // The guard form is useful when the scope should follow a local variable's lifetime.
    let mut scopes = profiler;
    let name = ZoneName::Borrowed("draw");
    let _zone = scopes.scope_guard_with(&name);
    Time::from_millis(1.0).sleep();
}

fn frame(profiler: &ProfilerZones) {
    let mut scopes = profiler;
    scopes.scope_with(Cow::Borrowed("game"), |_| {
        update(profiler);
        draw(profiler);
    });
}

fn print_history(profiler: &ProfilerZones, path: &str) {
    let history = profiler.history_path(path).expect("configured profiler path");
    let path = join_zone_path(&hexga_profiler::split_zone_path(path));
    println!("{path}: {} samples, max age {:?}", history.len(), history.max_age());
    for (index, zone) in history.iter().enumerate() {
        println!("  {index}: {}", zone.duration());
    }
}

fn main() {
    let profiler = ProfilerZones::new();

    one_shot(&profiler);
    {
        let one_shot = profiler.latest_path("one_shot").expect("one-shot measurement");
        println!("one_shot: {}", one_shot.duration());
    }

    profiler.configure_history_path("game/update", 10, None);
    profiler.configure_history_path("game/draw", 10_000, Some(0.5.secs()));

    for _ in 0..60 {
        frame(&profiler);
        ((1./30f32).secs()).sleep();
    }

    // Display the 10 most recent update measurements.
    print_history(&profiler, "game/update");
    // Display only draw measurements collected during the last 0.5 seconds.
    print_history(&profiler, "game/draw");
}
