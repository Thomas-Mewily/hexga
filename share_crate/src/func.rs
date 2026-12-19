use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

/// How long to wait before retrying when crates.io rate limits us (429).
const RATE_LIMIT_DELAY: Duration = Duration::from_secs(610);

pub enum PublishResult {
    Published,
    AlreadyPublished,
    RateLimited,
    Failed,
}

/// Publishes every crate of `name_2_share.md`, in order.
///
/// Already published versions are skipped, and on a rate limit it waits then retries the same crate.
/// Stops at the first other failure, since the next crates may depend on it.
pub fn publish_all_crate() {
    let crates = include_str!("../name_2_share.md")
        .lines()
        .map(str::trim)
        .filter(|name| !(name.is_empty() || name.starts_with("//") || name.starts_with('#')));

    for name in crates {
        loop {
            match publish_crate(name) {
                PublishResult::Published => println!("Published {name}\n"),
                PublishResult::AlreadyPublished => println!("{name} is already published, skipped\n"),
                PublishResult::RateLimited => {
                    println!("Rate limited by crates.io, retrying {name} in {}s...\n", RATE_LIMIT_DELAY.as_secs());
                    std::thread::sleep(RATE_LIMIT_DELAY);
                    continue;
                }
                PublishResult::Failed => {
                    eprintln!("Failed to publish {name}, stopping");
                    std::process::exit(1);
                }
            }
            break;
        }
    }
    println!("All crates are published");
}

/// Runs `cargo publish -p <name>` from the workspace root, echoing its output.
pub fn publish_crate(name: &str) -> PublishResult {
    println!("Publishing {name}...");

    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut child = Command::new("cargo")
        .args(["publish", "-p", name])
        .current_dir(workspace)
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to execute cargo publish");

    // cargo writes its progress and errors to stderr: echo it live, and keep it to know why it failed.
    let mut log = String::new();
    for line in BufReader::new(child.stderr.take().unwrap()).lines() {
        let line = line.unwrap_or_default();
        eprintln!("{line}");
        log.push_str(&line);
        log.push('\n');
    }

    let status = child.wait().expect("Failed to wait for cargo publish");
    if status.success() {
        PublishResult::Published
    } else if log.contains("already exists") {
        PublishResult::AlreadyPublished
    } else if log.contains("429") || log.contains("Too Many Requests") {
        PublishResult::RateLimited
    } else {
        PublishResult::Failed
    }
}
