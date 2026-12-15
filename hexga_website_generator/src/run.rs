//! Builds the examples, runs them to capture what they show, and builds the visual ones for the browser.
//!
//! What is captured is kept in the folder of the example on the website, so that the website can be generated again
//! without running everything (see `--no-run`).
use crate::config;
use crate::workspace::{cargo, Crate, Example, Workspace};
use crate::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// The screenshot of a visual example, in its folder.
pub const COVER: &str = "cover.png";
/// [`Capture`], in the folder of the example.
pub const CAPTURE: &str = "capture.json";
/// The example built for the browser, in its folder: the JavaScript that loads it, and the program.
pub const WASM_JS: &str = "example.js";
pub const WASM_BG: &str = "example_bg.wasm";

/// What an example did when it was run.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Capture {
    pub status: RunStatus,
    pub exit_code: Option<i32>,
    /// Its console output (stdout and stderr), without the colors.
    pub output: String,
    pub seconds: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    /// Never run: the website was generated with `--no-run`.
    #[default]
    NotRun,
    /// The example didn't compile (or needs features not enabled by default).
    NotBuilt,
    Success,
    Failure,
    /// Stopped after [`config::EXAMPLE_TIMEOUT`].
    Timeout,
}

impl Capture {
    pub fn load(dir: &Path) -> Self {
        std::fs::read(dir.join(CAPTURE)).ok().and_then(|json| serde_json::from_slice(&json).ok()).unwrap_or_default()
    }
    fn save(&self, dir: &Path) -> Result {
        std::fs::write(dir.join(CAPTURE), serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

/// The folder of an example on the website.
pub fn example_dir(out: &Path, krate: &Crate, example: &Example) -> PathBuf {
    out.join(&krate.name).join("examples").join(&example.name)
}

/// Builds and runs all the examples of the crates. Returns examples that can run in a browser.
pub fn run_examples<'a>(workspace: &Workspace, crates: &[&'a Crate], out: &Path) -> Result<Vec<(&'a Crate, &'a Example)>> {
    if crates.is_empty() {
        return Ok(Vec::new());
    }
    println!("Building the examples of {} crate(s)...", crates.len());
    let mut args: Vec<String> = vec!["--examples".into()];
    for krate in crates {
        args.extend(["-p".into(), krate.name.clone()]);
    }
    let built = cargo_build(&workspace.root, &args, None)?;

    // All the examples run at the same time (see [`config::PARALLEL_EXAMPLES`]), each in its own process
    let examples: Vec<(&'a Crate, &'a Example)> = crates.iter().flat_map(|&krate| krate.examples.iter().map(move |example| (krate, example))).collect();
    println!("Running {} example(s)...", examples.len());
    let results: Vec<Result<bool>> = pool()?.install(|| {
        examples
            .par_iter()
            .map(|&(krate, example)| -> Result<bool> {
                let dir = example_dir(out, krate, example);
                std::fs::create_dir_all(&dir)?;
                let cover = dir.join(COVER);
                let _ = std::fs::remove_file(&cover);

                let capture = match built.get(&example.src_path).and_then(|artifact| artifact.executable.as_deref()) {
                    Some(executable) => {
                        let capture = run(executable, &workspace.root, &cover)?;
                        println!("Ran {} / {}: {:?} in {:.1}s{}", krate.name, example.name, capture.status, capture.seconds, if cover.exists() { " (screenshot)" } else { "" });
                        capture
                    }
                    None => {
                        println!("Not built: {} / {}", krate.name, example.name);
                        Capture { status: RunStatus::NotBuilt, ..Default::default() }
                    }
                };
                capture.save(&dir)?;
                let visual = cover.exists();
                if !visual && !example.browser_console() {
                    remove_wasm(&dir);
                }
                Ok(visual || example.browser_console())
            })
            .collect()
    });

    let mut browser = Vec::new();
    for (&(krate, example), result) in examples.iter().zip(results) {
        if result? {
            browser.push((krate, example));
        }
    }
    Ok(browser)
}

/// Builds visual and interactive console examples for the browser, in their folder.
pub fn build_wasm(workspace: &Workspace, examples: &[(&Crate, &Example)], out: &Path) -> Result {
    if examples.is_empty() {
        return Ok(());
    }
    if !Command::new("wasm-bindgen").arg("--version").stdout(Stdio::null()).status().is_ok_and(|status| status.success()) {
        eprintln!("warning: `wasm-bindgen` was not found: the examples won't run in the browser (see `experimental/hexga_engine/how_to_compile_for_web_wasm.md`)");
        return Ok(());
    }

    // One `cargo build` for all the crates (cargo builds in parallel), unless two of them have an example with the same
    // name: `--example` would be ambiguous, so one per crate.
    let mut names: Vec<&str> = examples.iter().map(|(_, example)| example.name.as_str()).collect();
    names.sort_unstable();
    let unique = names.windows(2).all(|pair| pair[0] != pair[1]);
    // The examples without their own `#[global_allocator]` get `AllocDebug` (see `HEXGA_GLOBAL_ALLOCATOR` in `hexga_core`),
    // for the allocation statistics of the page: built apart from the others (another `RUSTFLAGS`).
    let own_allocator = |example: &Example| example.source.contains("#[global_allocator]");
    let groups = [true, false].map(|own| examples.iter().copied().filter(|(_, example)| own_allocator(example) == own).collect::<Vec<_>>());
    let batches: Vec<Vec<(&Crate, &Example)>> = if unique {
        groups.into_iter().filter(|group| !group.is_empty()).collect()
    } else {
        let mut by_crate: Vec<Vec<(&Crate, &Example)>> = Vec::new();
        for &(krate, example) in examples {
            match by_crate.iter_mut().find(|list| list[0].0.name == krate.name && own_allocator(list[0].1) == own_allocator(example)) {
                Some(list) => list.push((krate, example)),
                None => by_crate.push(vec![(krate, example)]),
            }
        }
        by_crate
    };

    for batch in batches {
        println!("Building {} example(s) for the browser...", batch.len());
        // Release: the debug `.wasm` is much bigger and slower. Its path is the one cargo gives (`target/wasm32-unknown-unknown/release/examples/`)
        let mut args: Vec<String> = ["--release", "--target", "wasm32-unknown-unknown"].map(String::from).into();
        let mut packages: Vec<&str> = batch.iter().map(|(krate, _)| krate.name.as_str()).collect();
        packages.dedup();
        for package in packages {
            args.extend(["-p".into(), package.to_owned()]);
        }
        for (_, example) in &batch {
            args.extend(["--example".into(), example.name.clone()]);
        }
        let debug_allocator = (!own_allocator(batch[0].1)).then_some("--cfg hexga_global_alloc_debug");
        let built = cargo_build(&workspace.root, &args, debug_allocator)?;

        // `wasm-bindgen` of each example, in parallel
        let results: Vec<Result> = pool()?.install(|| {
            batch
                .par_iter()
                .map(|&(krate, example)| -> Result {
                    let dir = example_dir(out, krate, example);
                    remove_wasm(&dir);
                    let wasm = built.get(&example.src_path).and_then(|artifact| artifact.filenames.iter().find(|file| file.extension().is_some_and(|ext| ext == "wasm")));
                    let Some(wasm) = wasm else {
                        println!("Not built for the browser: {} / {}", krate.name, example.name);
                        return Ok(());
                    };
                    let status = Command::new("wasm-bindgen")
                        .args(["--target", "web", "--no-typescript", "--out-name", "example", "--out-dir"])
                        .arg(&dir)
                        .arg(wasm)
                        .status()?;
                    if !status.success() {
                        eprintln!("warning: wasm-bindgen failed for {} / {}", krate.name, example.name);
                        remove_wasm(&dir);
                    }
                    Ok(())
                })
                .collect()
        });
        results.into_iter().collect::<Result<Vec<()>>>()?;
    }
    Ok(())
}

/// The threads that run the examples (see [`config::PARALLEL_EXAMPLES`]).
fn pool() -> Result<rayon::ThreadPool> {
    Ok(rayon::ThreadPoolBuilder::new().num_threads(config::PARALLEL_EXAMPLES).build()?)
}

fn remove_wasm(dir: &Path) {
    let _ = std::fs::remove_file(dir.join(WASM_JS));
    let _ = std::fs::remove_file(dir.join(WASM_BG));
}

#[derive(Debug, Default)]
struct Artifact {
    executable: Option<PathBuf>,
    filenames: Vec<PathBuf>,
}

/// `cargo build`, going on after errors. The examples built, by their source.
/// `rustflags`: added to the ones of `RUSTFLAGS`.
fn cargo_build(root: &Path, args: &[String], rustflags: Option<&str>) -> Result<HashMap<PathBuf, Artifact>> {
    let mut command = Command::new(cargo());
    if let Some(flags) = rustflags {
        let existing = std::env::var("RUSTFLAGS").unwrap_or_default();
        command.env("RUSTFLAGS", format!("{existing} {flags}").trim());
    }
    let mut child = command
        .current_dir(root)
        .arg("build")
        .args(args)
        .args(["--keep-going", "--message-format=json-render-diagnostics"])
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;

    let mut built = HashMap::new();
    for line in BufReader::new(child.stdout.take().ok_or("no stdout")?).lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(&line?) else {
            continue;
        };
        if message["reason"] != "compiler-artifact" || !message["target"]["kind"].as_array().is_some_and(|kinds| kinds.iter().any(|kind| kind == "example")) {
            continue;
        }
        let Some(src_path) = message["target"]["src_path"].as_str() else {
            continue;
        };
        let artifact = Artifact {
            executable: message["executable"].as_str().map(PathBuf::from),
            filenames: message["filenames"].as_array().into_iter().flatten().filter_map(|file| file.as_str().map(PathBuf::from)).collect(),
        };
        built.insert(PathBuf::from(src_path), artifact);
    }
    let status = child.wait()?;
    if !status.success() {
        eprintln!("warning: some examples didn't build");
    }
    Ok(built)
}

/// Runs an example from the root of the workspace (like `cargo run`), asking a visual one for a screenshot.
fn run(executable: &Path, root: &Path, cover: &Path) -> Result<Capture> {
    let (width, height) = config::SCREENSHOT_SIZE;
    let start = Instant::now();
    let mut child = Command::new(executable)
        .current_dir(root)
        .env("HEXGA_SCREENSHOT", cover)
        .env("HEXGA_SCREENSHOT_DELAY", config::SCREENSHOT_DELAY_SECS.to_string())
        .env("HEXGA_SCREENSHOT_SIZE", format!("{width}x{height}"))
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    // Both outputs in one, in the order they come.
    let output = Arc::new(Mutex::new(Vec::new()));
    let readers: Vec<_> = [child.stdout.take().map(|out| Box::new(out) as Box<dyn Read + Send>), child.stderr.take().map(|err| Box::new(err) as Box<dyn Read + Send>)]
        .into_iter()
        .flatten()
        .map(|mut reader| {
            let output = output.clone();
            std::thread::spawn(move || {
                let mut buffer = [0; 4096];
                while let Ok(read @ 1..) = reader.read(&mut buffer) {
                    output.lock().unwrap().extend_from_slice(&buffer[..read]);
                }
            })
        })
        .collect();

    let (status, exit_code) = loop {
        if let Some(exit) = child.try_wait()? {
            break (if exit.success() { RunStatus::Success } else { RunStatus::Failure }, exit.code());
        }
        if start.elapsed() > config::EXAMPLE_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            break (RunStatus::Timeout, None);
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let seconds = start.elapsed().as_secs_f64();
    for reader in readers {
        let _ = reader.join();
    }
    let output = clean_output(&String::from_utf8_lossy(&output.lock().unwrap()));
    Ok(Capture { status, exit_code, output, seconds })
}

/// Without the ansi escape codes (colors...), the carriage returns, and cut after [`config::MAX_OUTPUT_LINES`].
fn clean_output(output: &str) -> String {
    let mut text = String::with_capacity(output.len());
    let mut chars = output.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                // The parameters, until the final byte (`m` for a color).
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            continue;
        }
        text.push(c);
    }

    let lines: Vec<&str> = text.lines().map(|line| line.rsplit('\r').next().unwrap_or(line)).collect();
    let mut cleaned = lines.iter().take(config::MAX_OUTPUT_LINES).copied().collect::<Vec<_>>().join("\n");
    if lines.len() > config::MAX_OUTPUT_LINES {
        cleaned += &format!("\n… {} more lines", lines.len() - config::MAX_OUTPUT_LINES);
    }
    cleaned
}
