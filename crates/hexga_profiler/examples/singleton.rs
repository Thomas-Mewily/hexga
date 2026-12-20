//! Records zones in the [`Profiler`] singleton, shared by the whole program, and prints their history.
use hexga_profiler::{prelude::*, ZoneName};
use hexga_time::{ThreadTimeSleep, Time, ToTimeComposite};

fn one_shot() {
    Profiler.scope_fn_with(ZoneName::Borrowed("one_shot"), |_| {
        Time::from_millis(2.0).sleep();
    });
}

fn update() {
    Profiler.scope_fn_with(ZoneName::Borrowed("update"), |_| {
        Time::from_millis(1.0).sleep();
    });
}

fn draw() {
    let _zone = Profiler.scope_with(&ZoneName::Borrowed("draw"));
    Time::from_millis(1.0).sleep();
}

fn frame() {
    Profiler.scope_fn_with(ZoneName::Borrowed("game"), |_| {
        update();
        draw();
    });
}

fn print_history(path: &str) {
    let history = Profiler.get(path).expect("configured profiler path");
    println!("{path}: {} samples, max age {:?}", history.len(), history.max_age());
    for (index, zone) in history.iter().enumerate() {
        println!("  {index}: {}", zone.duration());
    }
}

fn main() {
    one_shot();
    println!("one_shot: {}", Profiler.get("one_shot").expect("one-shot measurement").last().expect("one sample").duration());

    Profiler.configure_history("game/update", 10, None);
    Profiler.configure_history("game/draw", 10_000, Some(Duration::from_secs(0.5)));

    for _ in 0..60 {
        frame();
        (1.0 / 30.0f64).secs().sleep();
    }

    // Display the 10 most recent update measurements.
    print_history("game/update");
    // Display only draw measurements collected during the last 0.5 seconds.
    print_history("game/draw");
}
