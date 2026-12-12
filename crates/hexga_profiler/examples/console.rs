//! Records zones in a local [`ProfilerZones`] and prints their history.
use hexga_profiler::{prelude::*, ZoneName};
use hexga_time::{ThreadTimeSleep, Time, ToTimeComposite};

fn one_shot(profiler: &ProfilerZones) {
    // The closure form is convenient when a scope wraps a block of work.
    let mut scopes = profiler;
    scopes.scope_with(ZoneName::Borrowed("one_shot"), |_| {
        Time::from_millis(2.0).sleep();
    });
}

fn frame(profiler: &ProfilerZones) {
    let mut scopes = profiler;
    // `game/update` begins 2 nested zones: `game`, then `update` inside it.
    scopes.scope_with(ZoneName::Borrowed("game/update"), |_| {
        Time::from_millis(1.0).sleep();
    });
    // The guard form is useful when the scope should follow a local variable's lifetime.
    let _zone = scopes.scope_guard_with(&ZoneName::Borrowed("game/draw"));
    Time::from_millis(1.0).sleep();
}

fn print_history(profiler: &ProfilerZones, path: &str) {
    let history = profiler.get(path).expect("configured profiler path");
    println!("{path}: {} samples, max age {:?}", history.len(), history.max_age());
    for (index, zone) in history.iter().enumerate() {
        println!("  {index}: {}", zone.duration());
    }
}

fn main() {
    let profiler = ProfilerZones::default();

    one_shot(&profiler);
    println!("one_shot: {}", profiler.get("one_shot").expect("one-shot measurement").last().expect("one sample").duration());

    profiler.configure_history("game/update", 10, None);
    profiler.configure_history("game/draw", 10_000, Some(ZoneTime::from_secs(0.5)));

    for _ in 0..60 {
        frame(&profiler);
        (1.0 / 30.0f64).secs().sleep();
    }

    // Display the 10 most recent update measurements.
    print_history(&profiler, "game/update");
    // Display only draw measurements collected during the last 0.5 seconds.
    print_history(&profiler, "game/draw");
}
