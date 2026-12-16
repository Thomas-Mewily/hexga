//! Asks for a duration, then counts down with `Time::sleep`.
//!
//! A normal console program: on the website, it runs in the browser, where it can also be paused.
use hexga_time::prelude::*;
use std::io::Write;

const WIDTH: usize = 30;

/// Asks a question, and waits for the answer. `None`: nobody answers (the input is closed).
fn ask(question: &str) -> Option<String> {
    print!("{question} ");
    std::io::stdout().flush().unwrap();
    let mut line = String::new();
    let read = std::io::stdin().read_line(&mut line).unwrap();
    (read > 0).then(|| line.trim().to_owned())
}

fn countdown(secs: usize) {
    // 10 steps per second, on the same line: `\r` goes back to its beginning.
    let steps = secs * 10;
    for step in 0..=steps {
        let done = WIDTH * step / steps;
        print!("\r[{}{}] {:4.1}s ", "#".repeat(done), "-".repeat(WIDTH - done), (steps - step) as f32 / 10.);
        std::io::stdout().flush().unwrap();
        if step < steps {
            Duration::from_secs(0.1).sleep();
        }
    }
    println!();
}

fn main() {
    let name = match ask("What is your name?") {
        Some(name) if !name.is_empty() => name,
        _ => "you".to_owned(),
    };
    println!("Hello {name}!");

    loop {
        let secs = match ask("How many seconds (1 to 60)?") {
            Some(answer) => match answer.parse() {
                Ok(secs @ 1..=60) => secs,
                _ => {
                    println!("`{answer}` is not a number between 1 and 60.");
                    continue;
                }
            },
            None => {
                println!();
                2
            }
        };
        countdown(secs);
        println!("Time is up, {name}!");

        match ask("Again (y/n)?") {
            Some(answer) if answer.eq_ignore_ascii_case("y") => {}
            _ => break,
        }
    }
    println!("Bye!");
}
