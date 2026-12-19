use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// crates.io rate limits (https://crates.io/docs/rate-limits), per user account:
// - brand new crates: a burst of 5, then 1 every 10 minutes,
// - new versions of existing crates: a burst of 30, then 1 per minute.
// On a 429, crates.io says when to retry ("Please try again after <date> GMT"): we wait until then.
// If that date can't be read, we wait the rate limit period instead.

/// Wait used for a new crate when the retry date can't be read.
const NEW_CRATE_DELAY: Duration = Duration::from_secs(10 * 60);
/// Wait used for a new version when the retry date can't be read.
const NEW_VERSION_DELAY: Duration = Duration::from_secs(60);
/// Added to every rate limit wait, to not retry a bit too early.
const EXTRA_DELAY: Duration = Duration::from_secs(1);

pub enum PublishResult {
    Published,
    AlreadyPublished,
    /// How long to wait before retrying.
    RateLimited(Duration),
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
                PublishResult::RateLimited(delay) => {
                    println!("Rate limited by crates.io, retrying {name} in {}s...\n", delay.as_secs());
                    std::thread::sleep(delay);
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
        PublishResult::RateLimited(rate_limit_delay(&log))
    } else {
        PublishResult::Failed
    }
}

/// How long to wait after a 429: until the date crates.io gives, else the rate limit period, plus [`EXTRA_DELAY`].
fn rate_limit_delay(log: &str) -> Duration {
    let until_retry = retry_after_unix(log).map(|retry| {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        Duration::from_secs(retry.saturating_sub(now))
    });
    let fallback = if log.contains("new crates") { NEW_CRATE_DELAY } else { NEW_VERSION_DELAY };
    until_retry.unwrap_or(fallback) + EXTRA_DELAY
}

/// Reads the unix time of "Please try again after Sat, 19 Dec 2026 08:01:06 GMT".
fn retry_after_unix(log: &str) -> Option<u64> {
    let date = log.split("try again after ").nth(1)?.split(" GMT").next()?;
    // "Sat, 19 Dec 2026 08:01:06"
    let mut parts = date.split_whitespace().skip(1);
    let day: u64 = parts.next()?.parse().ok()?;
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let month_name = parts.next()?;
    let month = MONTHS.iter().position(|m| *m == month_name)? as u64 + 1;
    let year: u64 = parts.next()?.parse().ok()?;
    let mut time = parts.next()?.split(':').map(|n| n.parse::<u64>().ok());
    let (hour, minute, second) = (time.next()??, time.next()??, time.next()??);

    // Days since 1970-01-01 of a civil date (Howard Hinnant's `days_from_civil`).
    let (y, m) = if month <= 2 { (year - 1, month + 9) } else { (year, month - 3) };
    let era = y / 400;
    let year_of_era = y - era * 400;
    let day_of_year = (153 * m + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146097 + day_of_era - 719468;

    Some(days * 86400 + hour * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_retry_after_date() {
        let log = "error (status 429 Too Many Requests): You have published too many new crates in a short period of time. Please try again after Sat, 19 Dec 2026 08:01:06 GMT and see https://crates.io/docs/rate-limits";
        assert_eq!(retry_after_unix(log), Some(1797667266));
        assert_eq!(retry_after_unix("no date"), None);
    }
}
