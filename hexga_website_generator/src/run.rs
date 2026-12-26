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
/// A console example built for the browser (see `console-worker.js`), in its folder.
pub const CONSOLE_WASM: &str = "console.wasm";
/// The target of the console examples: `println!`, `stdin`, `sleep` and the files of `std` work.
const CONSOLE_TARGET: &str = "wasm32-wasip1";

/// The examples to build for the browser.
#[derive(Default)]
pub struct BrowserExamples<'a> {
    /// The visual ones, and the ones with their own entry point (see [`Example::browser_console`]).
    pub visual: Vec<(&'a Crate, &'a Example)>,
    /// The programs that only use the console.
    pub console: Vec<(&'a Crate, &'a Example)>,
}

/// What an example did when it was run.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Capture {
    pub status: RunStatus,
    pub exit_code: Option<i32>,
    /// Its console output (stdout and stderr), without the colors.
    pub output: String,
    pub seconds: f64,
    /// A visual example that was not run since it changed (`--no-thumbnail`): its screenshot is an old one, or it has none.
    #[serde(default)]
    pub no_thumbnail: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    /// Never run: the website was generated with `--no-run`.
    #[default]
    NotRun,
    /// The example didn't compile.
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

/// Whether the source of the example changed since it was last run (or it was never run): its file is newer than its
/// capture. Only its own file counts, not the crates it uses. `thumbnail`: an example without its new screenshot too.
pub fn is_edited(out: &Path, krate: &Crate, example: &Example, thumbnail: bool) -> bool {
    if thumbnail && Capture::load(&example_dir(out, krate, example)).no_thumbnail {
        return true;
    }
    let modified = |path: &Path| std::fs::metadata(path).and_then(|metadata| metadata.modified()).ok();
    match (modified(&example.src_path), modified(&example_dir(out, krate, example).join(CAPTURE))) {
        (Some(source), Some(capture)) => source > capture,
        _ => true,
    }
}

/// Whether the example has a window, without running it: as when it was last run. Never run: if it uses the engine.
pub fn is_visual(out: &Path, krate: &Crate, example: &Example) -> bool {
    let dir = example_dir(out, krate, example);
    let known = !matches!(Capture::load(&dir).status, RunStatus::NotRun | RunStatus::NotBuilt);
    dir.join(COVER).exists() || (!example.browser_console() && !known && example.source.contains("hexga_engine"))
}

/// Builds and runs the examples. Returns the ones that can run in a browser. `background`: their windows are opened behind
/// the other ones, without taking the focus. Without `thumbnail`, the visual ones are not built and not run (only for the browser,
/// later): they keep their screenshot.
pub fn run_examples<'a>(workspace: &Workspace, examples: &[(&'a Crate, &'a Example)], out: &Path, background: bool, thumbnail: bool) -> Result<BrowserExamples<'a>> {
    let mut browser = BrowserExamples::default();
    let examples: Vec<_> = if thumbnail {
        examples.to_vec()
    } else {
        let (visual, others): (Vec<_>, Vec<_>) = examples.iter().copied().partition(|(krate, example)| is_visual(out, krate, example));
        for (krate, example) in &visual {
            let dir = example_dir(out, krate, example);
            std::fs::create_dir_all(&dir)?;
            let capture = Capture::load(&dir);
            let status = if capture.status == RunStatus::NotBuilt { RunStatus::NotRun } else { capture.status };
            // Written again: the example isn't edited anymore.
            Capture { status, no_thumbnail: true, ..capture }.save(&dir)?;
        }
        if !visual.is_empty() {
            println!("{} visual example(s) not run (--no-thumbnail)", visual.len());
        }
        browser.visual = visual;
        others
    };
    if examples.is_empty() {
        println!("No example to run");
        return Ok(browser);
    }
    println!("Building {} example(s)...", examples.len());
    let mut built = HashMap::new();
    for batch in batches(&examples, |example| example.required_features.is_empty()) {
        built.extend(cargo_build(&workspace.root, &example_args(&batch), &[])?);
    }

    // All the examples run at the same time (see [`config::PARALLEL_EXAMPLES`]), each in its own process
    println!("Running {} example(s)...", examples.len());
    let results: Vec<Result<(bool, bool)>> = pool()?.install(|| {
        examples
            .par_iter()
            .map(|&(krate, example)| -> Result<(bool, bool)> {
                let dir = example_dir(out, krate, example);
                std::fs::create_dir_all(&dir)?;
                let cover = dir.join(COVER);

                let capture = match built.get(&example.src_path).and_then(|artifact| artifact.executable.as_deref()) {
                    Some(executable) => {
                        let capture = run(executable, &workspace.root, &cover, background)?;
                        println!("Ran {} / {}: {:?} in {:.1}s{}", krate.name, example.name, capture.status, capture.seconds, if cover.exists() { " (screenshot)" } else { "" });
                        capture
                    }
                    None => {
                        println!("Not built: {} / {}", krate.name, example.name);
                        Capture { status: RunStatus::NotBuilt, ..Default::default() }
                    }
                };
                capture.save(&dir)?;
                let visual = cover.exists() || example.browser_console();
                let console = !visual && capture.status != RunStatus::NotBuilt;
                // What it is not anymore.
                if !visual {
                    remove_wasm(&dir);
                }
                if !console {
                    let _ = std::fs::remove_file(dir.join(CONSOLE_WASM));
                }
                Ok((visual, console))
            })
            .collect()
    });

    for (&(krate, example), result) in examples.iter().zip(results) {
        let (visual, console) = result?;
        if visual {
            browser.visual.push((krate, example));
        }
        if console {
            browser.console.push((krate, example));
        }
    }
    Ok(browser)
}

/// The examples in groups that one `cargo build` can build: the ones with the same `key`, and without two examples with the
/// same name (`--example` would be ambiguous: then one group per crate).
///
/// The keys keep the examples with required features apart: their features change the build of the crates they use, it would
/// build the others again.
fn batches<'a, K: PartialEq>(examples: &[(&'a Crate, &'a Example)], key: impl Fn(&Example) -> K) -> Vec<Vec<(&'a Crate, &'a Example)>> {
    let mut names: Vec<&str> = examples.iter().map(|(_, example)| example.name.as_str()).collect();
    names.sort_unstable();
    let unique = names.windows(2).all(|pair| pair[0] != pair[1]);
    let mut batches: Vec<Vec<(&Crate, &Example)>> = Vec::new();
    for &(krate, example) in examples {
        match batches.iter_mut().find(|list| key(list[0].1) == key(example) && (unique || list[0].0.name == krate.name)) {
            Some(list) => list.push((krate, example)),
            None => batches.push(vec![(krate, example)]),
        }
    }
    batches
}

/// The arguments of `cargo build` for a batch: its packages, its examples, and their required features.
///
/// Without its required features, cargo refuses to build an example it is asked for, and with it the whole build (even with
/// `--keep-going`). A feature is written `crate/feature`: a build can have several packages.
fn example_args(batch: &[(&Crate, &Example)]) -> Vec<String> {
    let mut args = Vec::new();
    let mut packages: Vec<&str> = batch.iter().map(|(krate, _)| krate.name.as_str()).collect();
    packages.dedup();
    for package in packages {
        args.extend(["-p".into(), package.to_owned()]);
    }
    for (krate, example) in batch {
        args.extend(["--example".into(), example.name.clone()]);
        for feature in &example.required_features {
            args.extend(["--features".into(), format!("{}/{feature}", krate.name)]);
        }
    }
    args
}

/// The arguments of `cargo build` for a batch, for the browser.
fn batch_args(batch: &[(&Crate, &Example)], target: &str) -> Vec<String> {
    // Release: the debug `.wasm` is much bigger and slower. Its path is the one cargo gives (`target/<target>/release/examples/`)
    let mut args: Vec<String> = ["--release", "--target", target].map(String::from).into();
    args.extend(example_args(batch));
    args
}

/// Builds the console examples for the browser, in their folder: the same programs, without any change to them.
pub fn build_console(workspace: &Workspace, examples: &[(&Crate, &Example)], out: &Path) -> Result {
    if examples.is_empty() {
        return Ok(());
    }
    let installed = Command::new("rustup").args(["target", "list", "--installed"]).output();
    // Without rustup, the target can be installed in another way: cargo says if it is not.
    if installed.is_ok_and(|output| output.status.success() && !String::from_utf8_lossy(&output.stdout).lines().any(|line| line.trim() == CONSOLE_TARGET)) {
        eprintln!("warning: the console examples won't run in the browser: `rustup target add {CONSOLE_TARGET}`");
        return Ok(());
    }
    for batch in batches(examples, |example| example.required_features.is_empty()) {
        println!("Building {} console example(s) for the browser...", batch.len());
        let built = cargo_build(&workspace.root, &batch_args(&batch, CONSOLE_TARGET), &[("CARGO_PROFILE_RELEASE_STRIP", "symbols".to_owned())])?;
        for (krate, example) in batch {
            let to = example_dir(out, krate, example).join(CONSOLE_WASM);
            let _ = std::fs::remove_file(&to);
            match built.get(&example.src_path).and_then(Artifact::wasm) {
                Some(wasm) => drop(std::fs::copy(wasm, &to)?),
                None => println!("Not built for the browser: {} / {}", krate.name, example.name),
            }
        }
    }
    Ok(())
}

/// Builds visual and interactive console examples for the browser, in their folder.
pub fn build_wasm(workspace: &Workspace, examples: &[(&Crate, &Example)], out: &Path) -> Result {
    if examples.is_empty() {
        return Ok(());
    }
    if !Command::new("wasm-bindgen").arg("--version").stdout(Stdio::null()).status().is_ok_and(|status| status.success()) {
        return Err("`wasm-bindgen` is required to build visual examples for the browser. Install it, then rerun the generator:\n\n```sh\ncargo install --locked wasm-bindgen-cli --version 0.2.125\n```\n\nTo generate screenshot-only pages instead:\n\n```sh\ncargo run -p hexga_website_generator --release -- --no-wasm\n```".into());
    }

    // The examples without their own `#[global_allocator]` get `AllocDebug` (see `HEXGA_GLOBAL_ALLOCATOR` in `hexga_core`),
    // for the allocation statistics of the page: built apart from the others (another `RUSTFLAGS`).
    let own_allocator = |example: &Example| example.source.contains("#[global_allocator]");
    for batch in batches(examples, |example| (own_allocator(example), example.required_features.is_empty())) {
        println!("Building {} example(s) for the browser...", batch.len());
        // Added to the `RUSTFLAGS` of the user.
        let rustflags = (!own_allocator(batch[0].1)).then(|| ("RUSTFLAGS", format!("{} --cfg hexga_global_alloc_debug", std::env::var("RUSTFLAGS").unwrap_or_default()).trim().to_owned()));
        let built = cargo_build(&workspace.root, &batch_args(&batch, "wasm32-unknown-unknown"), rustflags.as_slice())?;

        // `wasm-bindgen` of each example, in parallel
        let results: Vec<Result> = pool()?.install(|| {
            batch
                .par_iter()
                .map(|&(krate, example)| -> Result {
                    let dir = example_dir(out, krate, example);
                    remove_wasm(&dir);
                    let wasm = built.get(&example.src_path).and_then(Artifact::wasm);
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

impl Artifact {
    fn wasm(&self) -> Option<&PathBuf> {
        self.filenames.iter().find(|file| file.extension().is_some_and(|ext| ext == "wasm"))
    }
}

/// `cargo build`, going on after errors. The examples built, by their source.
fn cargo_build(root: &Path, args: &[String], env: &[(&str, String)]) -> Result<HashMap<PathBuf, Artifact>> {
    let mut child = Command::new(cargo())
        .current_dir(root)
        .envs(env.iter().map(|(key, value)| (*key, value)))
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
fn run(executable: &Path, root: &Path, cover: &Path, background: bool) -> Result<Capture> {
    let (width, height) = config::SCREENSHOT_SIZE;
    let start = Instant::now();
    let mut child = Command::new(executable)
        .current_dir(root)
        .env("HEXGA_SCREENSHOT", cover)
        .env("HEXGA_SCREENSHOT_DELAY", config::SCREENSHOT_DELAY_SECS.to_string())
        .env("HEXGA_SCREENSHOT_SIZE", format!("{width}x{height}"))
        .env("HEXGA_SCREENSHOT_BACKGROUND", if background { "1" } else { "0" })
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
    Ok(Capture { status, exit_code, output, seconds, no_thumbnail: false })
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
