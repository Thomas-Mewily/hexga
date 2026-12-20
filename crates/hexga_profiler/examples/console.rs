//! Interactive console profiler: enter `run 8` to record frames, then `stats` to inspect them.
//! The website runs this example in a console with input, Pause, Restart, and a live timeline.
// hexga-website: browser-console

use hexga_profiler::prelude::*;
#[cfg(target_arch = "wasm32")]
use hexga_profiler::ProfilerExport;
use std::hint::black_box;

struct Demo {
    profiler: ProfilerZones,
    frame: usize,
    pending: usize,
}

impl Demo {
    fn new() -> Self {
        Self { profiler: ProfilerZones::with_max_history(120), frame: 0, pending: 0 }
    }

    fn input(&mut self, line: &str) -> String {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("run") => match words.next().unwrap_or("8").parse::<usize>() {
                Ok(count) if (1..=120).contains(&count) => {
                    self.pending = count;
                    format!("Recording {count} frames. Use Pause to hold the next frame.")
                }
                _ => "Enter a frame count from 1 to 120, for example: run 8".into(),
            },
            Some("stats") => {
                let summary = ["game/update", "game/draw"].map(|path| {
                    let history = self.profiler.get(path);
                    let count = history.as_ref().map_or(0, |history| history.len());
                    let last = history
                        .and_then(|history| history.last().map(|zone| format!("{:.3} ms", zone.duration().secs() * 1000.0)))
                        .unwrap_or_else(|| "none".into());
                    format!("{path}: {count} samples, last {last}")
                });
                format!("{} frames, {} separators\n{}", self.frame, self.profiler.separators().len(), summary.join("\n"))
            }
            Some("stop") => {
                self.pending = 0;
                "Stopped. Recorded samples are still available in Profiler.".into()
            }
            Some("help") | None => "Commands: run [1..120], stats, stop, help. Open Profiler to see the timeline.".into(),
            Some(_) => "Unknown command. Enter help to list commands.".into(),
        }
    }

    fn tick(&mut self) -> Option<String> {
        if self.pending == 0 {
            return None;
        }
        self.pending -= 1;
        self.frame += 1;
        self.profiler.separator("frame");
        let mut scopes = &self.profiler;
        scopes.scope_fn_with(ZoneName::Borrowed("game/update"), |_| {
            let mut value = 0_u64;
            for n in 0..12_000 {
                value = value.wrapping_add(black_box(n));
            }
            black_box(value);
        });
        scopes.scope_fn_with(ZoneName::Borrowed("game/draw"), |_| {
            let mut value = 1_u64;
            for n in 1..4_000 {
                value = value.wrapping_mul(black_box(n));
            }
            black_box(value);
        });
        self.profiler.event("log", format!("frame {} complete", self.frame));
        Some(format!("frame {} recorded ({} remaining)", self.frame, self.pending))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use std::io::{self, IsTerminal, Write};

    let mut demo = Demo::new();
    println!("{}", demo.input("help"));
    if !io::stdin().is_terminal() {
        println!("{}", demo.input("run 4"));
        while let Some(line) = demo.tick() {
            println!("{line}");
        }
        println!("{}", demo.input("stats"));
        return;
    }
    loop {
        print!("> ");
        io::stdout().flush().expect("flush prompt");
        let mut line = String::new();
        if io::stdin().read_line(&mut line).expect("read command") == 0 || line.trim() == "quit" {
            break;
        }
        println!("{}", demo.input(&line));
        while let Some(line) = demo.tick() {
            println!("{line}");
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;

    thread_local!(static DEMO: RefCell<Demo> = RefCell::new(Demo::new()));

    #[wasm_bindgen(js_namespace = console)]
    extern "C" {
        #[wasm_bindgen(js_name = log)]
        fn console_log(message: &str);
    }

    #[wasm_bindgen]
    pub fn hexga_input(line: &str) {
        DEMO.with_borrow_mut(|demo| console_log(&demo.input(line)));
    }

    #[wasm_bindgen]
    pub fn hexga_tick() {
        DEMO.with_borrow_mut(|demo| {
            if let Some(line) = demo.tick() {
                console_log(&line);
            }
        });
    }

    #[wasm_bindgen]
    pub fn hexga_profiler_html() -> String {
        DEMO.with_borrow(|demo| demo.profiler.to_timeline_html())
    }

    /// The new data of the timeline of [`hexga_profiler_html`], to show it live: only between `begin` and `end` (in
    /// seconds, each optional), what the timeline shows.
    #[wasm_bindgen]
    pub fn hexga_profiler_json(begin: Option<f64>, end: Option<f64>) -> String {
        let seconds = |time: Option<f64>| time.map(|time| Duration::from_secs(time as _));
        DEMO.with_borrow(|demo| demo.profiler.to_timeline_json_between(seconds(begin), seconds(end)))
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    browser::hexga_input("help");
    browser::hexga_input("run 60");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_record_frames_and_can_stop() {
        let mut demo = Demo::new();
        assert!(str::contains(&demo.input("run 2"), "Recording 2"));
        assert!(demo.tick().is_some());
        assert!(demo.tick().is_some());
        assert!(demo.tick().is_none());
        assert!(str::contains(&demo.input("stats"), "2 frames, 2 separators"));
        assert_eq!(demo.profiler.get("game/update").unwrap().len(), 2);
        assert!(str::contains(&demo.input("run 20"), "Recording 20"));
        demo.input("stop");
        assert!(demo.tick().is_none());
    }
}
