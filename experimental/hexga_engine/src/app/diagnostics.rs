use std::{
    fmt::Write as _,
    fs::{self, OpenOptions},
    io::{self, Write as _},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use hexga_profiler::{join_zone_path, Profiler, ProfilerZones};

static EXPORT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Writes a snapshot of all retained profiler histories to
/// `diagnostics/profiler` in the app's current working directory.
///
/// The TSV contains one row per sample, from oldest to newest for each zone.
/// Times are seconds since the app started.
pub fn export_profiler() -> io::Result<PathBuf> {
    let snapshot = Profiler.snapshot();
    let directory = std::env::current_dir()?.join("diagnostics/profiler");
    write_profiler_snapshot(&snapshot, &directory)
}

fn write_profiler_snapshot(profiler: &ProfilerZones, directory: &Path) -> io::Result<PathBuf> {
    let mut output = String::from("zone\tmax_history\tmax_age_s\tsample\tbegin_s\tend_s\tduration_s\n");
    for (path, history) in profiler.traverse() {
        let name = join_zone_path(&path)
            .replace('\\', "\\\\")
            .replace('\t', "\\t")
            .replace('\n', "\\n")
            .replace('\r', "\\r");
        let max_age = history.max_age().map(|age| age.secs().to_string()).unwrap_or_default();
        if history.is_empty() {
            writeln!(output, "{name}\t{}\t{max_age}\t\t\t\t", history.max_history()).expect("writing to String cannot fail");
        } else {
            for (index, zone) in history.iter().enumerate() {
                writeln!(output, "{name}\t{}\t{max_age}\t{index}\t{}\t{}\t{}", history.max_history(), zone.begin.secs(), zone.end.secs(), zone.duration().secs())
                    .expect("writing to String cannot fail");
            }
        }
    }

    fs::create_dir_all(directory)?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let sequence = EXPORT_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = directory.join(format!("profiler-{timestamp}-{sequence}.tsv"));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&path)?;
    file.write_all(output.as_bytes())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_retained_samples_to_a_file() {
        let profiler = ProfilerZones::with_max_history(2);
        {
            let _zone = profiler.scope("draw");
        }
        {
            let _zone = profiler.scope("draw");
        }

        let directory = std::env::temp_dir().join(format!("hexga-profiler-export-{}-{}", std::process::id(), EXPORT_SEQUENCE.fetch_add(1, Ordering::Relaxed)));
        let path = write_profiler_snapshot(&profiler, &directory).expect("export profiler snapshot");
        let contents = fs::read_to_string(&path).expect("read profiler snapshot");
        assert!(contents.starts_with("zone\tmax_history\tmax_age_s\tsample\tbegin_s\tend_s\tduration_s\n"));
        let samples = contents.lines().filter(|line| line.starts_with("draw\t2\t\t")).collect::<Vec<_>>();
        assert_eq!(samples.len(), 2);
        assert!(samples[0].starts_with("draw\t2\t\t0\t"));
        assert!(samples[1].starts_with("draw\t2\t\t1\t"));
        fs::remove_dir_all(directory).expect("remove profiler export directory");
    }
}
