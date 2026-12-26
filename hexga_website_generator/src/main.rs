//! Generates the static website of the Hexga crates, in `docs/` (see [`config`]).
//!
//! ```text
//! cargo run -p hexga_website_generator [-- [OPTIONS] [CRATE...]]
//!
//! CRATE...    Only runs the examples of these crates: the others keep what was captured before.
//! --no-run    Runs no example: only writes the pages again, with what was captured before.
//! --no-wasm   Doesn't build the examples for the browser (faster).
//! --no-thumbnail  Doesn't run the visual examples to take their screenshot: only builds them for the browser. The ones that
//!             already have a screenshot keep it. The console examples still run, to show their output.
//! --edited    Only runs the examples whose file changed since they were last run (or never run).
//! --example NAME  Only runs the examples with this name, the others keep what was captured before. Can be repeated.
//! --out DIR   Where to write the website, from the root of the workspace (default: `docs`).
//! --publish   Then pushes it to the branch `gh-pages` of GitHub, replacing it (see [`publish`]).
//! --force     With --publish: replaces the branch even if it is not a website published by this generator.
//! --background  Opens the windows of the visual examples behind the other ones, without taking the focus: to keep
//!             using the computer meanwhile.
//! ```
mod build_info;
mod config;
mod graph;
mod html;
mod markdown;
mod publish;
mod run;
mod workspace;

use std::path::Path;
use workspace::Workspace;

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

struct Args {
    run: bool,
    wasm: bool,
    thumbnail: bool,
    edited: bool,
    out: String,
    publish: bool,
    force: bool,
    background: bool,
    /// The crates whose examples are run. Empty: all of them.
    crates: Vec<String>,
    /// The names of the examples to run. Empty: all the ones of the crates.
    examples: Vec<String>,
}

impl Args {
    fn parse() -> Result<Self> {
        let mut args = Args {
            run: true,
            wasm: true,
            thumbnail: true,
            edited: false,
            out: config::OUTPUT_DIR.to_owned(),
            publish: false,
            force: false,
            background: false,
            crates: Vec::new(),
            examples: Vec::new(),
        };
        let mut iter = std::env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--no-run" => args.run = false,
                "--no-wasm" => args.wasm = false,
                "--no-thumbnail" => args.thumbnail = false,
                "--edited" => args.edited = true,
                "--example" => args.examples.push(iter.next().ok_or("--example needs a name")?),
                "--out" => args.out = iter.next().ok_or("--out needs a folder")?,
                "--publish" => args.publish = true,
                "--force" => args.force = true,
                "--background" => args.background = true,
                "-h" | "--help" => {
                    println!("cargo run -p hexga_website_generator [-- [--no-run] [--no-wasm] [--no-thumbnail] [--edited] [--example NAME] [--out DIR] [--publish [--force]] [--background] [CRATE...]]");
                    std::process::exit(0);
                }
                arg if arg.starts_with('-') => return Err(format!("unknown option `{arg}`").into()),
                name => args.crates.push(name.to_owned()),
            }
        }
        Ok(args)
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result {
    let start = std::time::Instant::now();
    let args = Args::parse()?;
    let workspace = Workspace::load()?;
    let out = workspace.root.join(&args.out);
    std::fs::create_dir_all(&out)?;

    if args.run {
        let mut to_run = Vec::new();
        for name in &args.crates {
            to_run.push(workspace.get(name).ok_or_else(|| format!("the crate `{name}` is not shown on the website (see `config::CRATE_PREFIX`)"))?);
        }
        if to_run.is_empty() {
            to_run = workspace.crates.iter().collect();
        }
        let mut examples: Vec<_> = to_run.iter().flat_map(|&krate| krate.examples.iter().map(move |example| (krate, example))).collect();
        if let Some(name) = args.examples.iter().find(|name| !examples.iter().any(|(_, example)| example.name == **name)) {
            return Err(format!("no example is named `{name}`").into());
        }
        if !args.examples.is_empty() {
            examples.retain(|(_, example)| args.examples.contains(&example.name));
        }
        if args.edited {
            examples.retain(|&(krate, example)| run::is_edited(&out, krate, example, args.thumbnail));
        }
        // Not run, and not built: there is nothing to do for them.
        if !args.thumbnail && !args.wasm {
            examples.retain(|&(krate, example)| !run::is_visual(&out, krate, example));
        }
        let browser = run::run_examples(&workspace, &examples, &out, args.background, args.thumbnail)?;
        if args.wasm {
            run::build_wasm(&workspace, &browser.visual, &out)?;
            run::build_console(&workspace, &browser.console, &out)?;
        }
    }

    write_site(&workspace, &out)?;
    println!("Website written to {}", out.join("index.html").display());
    if args.publish {
        publish::publish(&workspace, &out, args.force)?;
    }
    println!("Done in {}", duration(start.elapsed()));
    Ok(())
}

/// Like `1m 23s`, or `4.2s` under a minute.
fn duration(duration: std::time::Duration) -> String {
    let secs = duration.as_secs_f64();
    if secs < 60. { format!("{secs:.1}s") } else { format!("{}m {:02}s", duration.as_secs() / 60, duration.as_secs() % 60) }
}

fn write_site(workspace: &Workspace, out: &Path) -> Result {
    let crates: Vec<html::CrateView> = workspace
        .crates
        .iter()
        .map(|krate| html::CrateView {
            krate,
            examples: krate.examples.iter().map(|example| html::ExampleView::load(example, &run::example_dir(out, krate, example))).collect(),
        })
        .collect();

    // GitHub Pages: serve the files as they are (Jekyll would hide the ones starting with `_`).
    std::fs::write(out.join(".nojekyll"), "")?;
    // The readme of the branch of the website (see `gh-pages-README.md`, next to the `Cargo.toml` of the generator)
    let readme = include_str!("../gh-pages-README.md")
        .replace("{title}", config::SITE_TITLE)
        .replace("{url}", &workspace.pages_url())
        .replace("{repository}", &workspace.repository)
        .replace("{generator}", &workspace.source_url("hexga_website_generator"));
    std::fs::write(out.join("README.md"), readme)?;
    let (style, script, search_index) = (include_str!("style.css"), include_str!("site.js"), html::search_index(workspace));
    let console = [("console.js", include_str!("console.js")), ("console-worker.js", include_str!("console-worker.js")), ("console-sw.js", include_str!("console-sw.js"))];
    html::set_site(html::Site::new(workspace, &[style, script, &search_index, console[0].1, console[1].1]));
    for (name, content) in console {
        std::fs::write(out.join(name), content)?;
    }
    std::fs::write(out.join("favicon.svg"), html::FAVICON)?;
    let secret = out.join(html::SECRET_PAGE);
    std::fs::create_dir_all(&secret)?;
    std::fs::write(secret.join("index.html"), html::secret_page())?;
    std::fs::write(out.join("style.css"), style)?;
    std::fs::write(out.join("site.js"), script)?;
    std::fs::write(out.join("search-index.js"), &search_index)?;
    let root_readme = std::fs::read_to_string(workspace.root.join("README.md")).ok();
    std::fs::write(out.join("index.html"), html::index(workspace, &crates, root_readme.as_deref()))?;
    std::fs::create_dir_all(out.join("examples"))?;
    std::fs::write(out.join("examples").join("index.html"), html::examples_page(workspace, &crates))?;

    for view in &crates {
        let crate_dir = out.join(&view.krate.name);
        std::fs::create_dir_all(&crate_dir)?;
        if let Some(icon) = &view.krate.icon {
            std::fs::copy(icon, crate_dir.join("icon.png"))?;
        }
        std::fs::write(crate_dir.join("index.html"), html::crate_page(workspace, &crates, view))?;

        for example_view in &view.examples {
            let dir = run::example_dir(out, view.krate, example_view.example);
            std::fs::create_dir_all(&dir)?;
            std::fs::write(dir.join("index.html"), html::example_page(workspace, view, example_view))?;
            let run_page = dir.join("run.html");
            if example_view.runs_as_console {
                std::fs::write(run_page, html::console_page(view.krate, example_view.example, &workspace::example_files(&workspace.root, view.krate)))?;
            } else if example_view.runs_in_browser {
                std::fs::write(run_page, html::run_page(example_view.example))?;
            } else {
                let _ = std::fs::remove_file(run_page);
            }
        }
    }
    Ok(())
}
