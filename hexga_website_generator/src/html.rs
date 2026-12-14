//! The pages of the website.
//!
//! ```text
//! index.html                          the crates
//! <crate>/index.html                  its readme, its website.md, its examples
//! <crate>/#example=<example>          the same, with the page of an example opened over it
//! <crate>/examples/<example>/
//!     index.html                      the source on the left, the example on the right
//!     run.html                        the example running in the browser (when it was built for it)
//!     cover.png                       its screenshot (a visual example)
//! ```
use crate::config;
use crate::markdown::{escape, to_html, Links};
use crate::run::{Capture, RunStatus, COVER, WASM_BG, WASM_JS};
use crate::workspace::{format_count, Crate, Example, Workspace};
use std::path::Path;
use std::sync::OnceLock;

/// Added to the urls of `style.css`, `site.js` and `search-index.js`: changes with their content, so a browser
/// doesn't keep an old version in its cache.
static FILES_VERSION: OnceLock<String> = OnceLock::new();

/// See [`FILES_VERSION`]. Call it before writing the pages.
pub fn set_files_version(files: &[&str]) {
    // FNV-1a.
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in files.iter().flat_map(|file| file.bytes()) {
        hash = (hash ^ byte as u64).wrapping_mul(0x100000001b3);
    }
    let _ = FILES_VERSION.set(format!("{:x}", hash & 0xffff_ffff));
}

/// What is known about an example on the website.
pub struct ExampleView<'a> {
    pub example: &'a Example,
    pub capture: Capture,
    pub has_cover: bool,
    pub runs_in_browser: bool,
}

impl<'a> ExampleView<'a> {
    pub fn load(example: &'a Example, dir: &Path) -> Self {
        Self {
            example,
            capture: Capture::load(dir),
            has_cover: dir.join(COVER).is_file(),
            runs_in_browser: dir.join(WASM_JS).is_file() && dir.join(WASM_BG).is_file(),
        }
    }

    fn badge(&self) -> (&'static str, &'static str) {
        match self.capture.status {
            _ if self.runs_in_browser => ("Runs in the browser", "live"),
            _ if self.has_cover => ("Visual", "visual"),
            RunStatus::Success => ("Console", "console"),
            RunStatus::Failure => ("Failed", "error"),
            RunStatus::Timeout => ("Stopped (too long)", "warn"),
            RunStatus::NotBuilt => ("Not built", "error"),
            RunStatus::NotRun => ("Not run", "muted"),
        }
    }
}

pub struct CrateView<'a> {
    pub krate: &'a Crate,
    pub examples: Vec<ExampleView<'a>>,
}

impl CrateView<'_> {
    /// The first screenshot of its examples, from its folder.
    fn cover(&self) -> Option<String> {
        self.examples.iter().find(|view| view.has_cover).map(|view| format!("examples/{}/{COVER}", view.example.name))
    }
}

/// A whole page. `root`: the url of the root of the website from this page (`../`...).
fn page(title: &str, root: &str, body_class: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<script>document.documentElement.dataset.theme = localStorage.getItem("hexga-theme") ?? "dark";</script>
<link rel="stylesheet" href="{root}style.css?v={version}">
</head>
<body class="{body_class}" data-root="{root}">
{body}
<script src="{root}search-index.js?v={version}"></script>
<script src="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/highlight.min.js"></script>
<script src="{root}site.js?v={version}"></script>
</body>
</html>
"#,
        title = escape(title),
        version = FILES_VERSION.get().map_or("", String::as_str),
    )
}

/// `links`: the buttons at the top right (label, url), before the theme button.
fn header(root: &str, links: &[(&str, String)]) -> String {
    let links: String = links.iter().map(|(label, url)| format!(r#"<a class="button" href="{}">{}</a>"#, escape(url), escape(label))).collect();
    format!(
        r#"<header class="site-header">
<a class="brand" href="{root}">{site}</a>
{search}
<nav class="actions">{links}{theme}</nav>
</header>"#,
        site = escape(config::SITE_TITLE),
        search = SEARCH,
        theme = THEME_BUTTON,
    )
}

/// The docs.rs, crates.io and GitHub pages of a crate.
fn crate_links(workspace: &Workspace, krate: &Crate) -> Vec<(&'static str, String)> {
    vec![
        ("docs.rs", format!("https://docs.rs/{}", krate.name)),
        ("crates.io", format!("https://crates.io/crates/{}", krate.name)),
        ("GitHub", format!("{}/tree/{}/{}", workspace.repository, config::BRANCH, krate.rel_dir)),
    ]
}

/// The documentation of an item of a crate on docs.rs: its search, which finds it wherever the crate exports it.
fn docs_rs_search(krate: &Crate, item: &str) -> String {
    format!("https://docs.rs/{0}/latest/{1}/?search={2}", krate.name, krate.name.replace('-', "_"), url_encode(item))
}

/// The search of the crates, examples, mods, traits, types and functions (see `site.js` and `search-index.js`).
const SEARCH: &str = r#"<div class="search" id="search">
<input type="search" id="search-input" placeholder="Search crates, examples, mods, traits, types, functions…" autocomplete="off" spellcheck="false" aria-label="Search">
<kbd class="search-key">/</kbd>
<div class="search-panel" id="search-panel" hidden><div class="search-filters" id="search-filters"></div><div class="search-results" id="search-results"></div></div>
</div>"#;

/// Switches between the dark and the light theme (see `site.js`).
const THEME_BUTTON: &str = r#"<button class="button icon" id="theme-toggle" title="Dark or light theme" aria-label="Dark or light theme"></button>"#;

/// The script `search-index.js`: what the search finds. Each entry: `[kind, name, crate, url, detail]`, the url from the
/// root of the website (or absolute).
pub fn search_index(workspace: &Workspace) -> String {
    let mut entries: Vec<[String; 5]> = Vec::new();
    for krate in &workspace.crates {
        entries.push(["crate".into(), krate.name.clone(), String::new(), format!("{}/", krate.name), krate.description.clone()]);
        for example in &krate.examples {
            entries.push(["example".into(), example.name.clone(), krate.name.clone(), format!("{}/#example={}", krate.name, example.name), example.summary()]);
        }
        for item in &krate.items {
            let url = docs_rs_search(krate, &item.name);
            entries.push([item.kind.search_name().into(), item.name.clone(), krate.name.clone(), url, format!("{}:{}", item.rel_path, item.line)]);
        }
    }
    format!("window.HEXGA_SEARCH = {};\n", serde_json::to_string(&entries).unwrap_or_else(|_| "[]".into()))
}

fn copy_command(command: &str) -> String {
    format!(r#"<div class="command"><code>{0}</code><button class="button small" data-copy="{0}">Copy</button></div>"#, escape(command))
}

/// The crates, in their groups, in the order of their first crate.
fn groups<'a>(crates: &'a [CrateView<'a>]) -> Vec<(&'a str, Vec<&'a CrateView<'a>>)> {
    let mut groups: Vec<(&str, Vec<&CrateView>)> = Vec::new();
    for view in crates {
        match groups.iter_mut().find(|(group, _)| *group == view.krate.group) {
            Some((_, list)) => list.push(view),
            None => groups.push((&view.krate.group, vec![view])),
        }
    }
    groups
}

/// A link to a crate or an example of the website, from the page at `root` (or `None`).
fn local_link(workspace: &Workspace, root: &str, path: &str) -> Option<String> {
    let path = path.trim_end_matches('/');
    workspace.crates.iter().find_map(|krate| {
        if krate.rel_dir == path {
            return Some(format!("{root}{}/", krate.name));
        }
        krate.examples.iter().find(|example| example.rel_src == path).map(|example| format!("{root}{}/#example={}", krate.name, example.name))
    })
}

pub fn index(workspace: &Workspace, crates: &[CrateView<'_>], root_readme: Option<&str>) -> String {
    let example_count: usize = crates.iter().map(|view| view.examples.len()).sum();
    let main_crate = workspace.get("hexga").map(|krate| krate.name.as_str());
    let mut links = Vec::new();
    if let Some(main_crate) = main_crate {
        links.push(("crates.io", format!("https://crates.io/crates/{main_crate}")));
    }
    links.push(("GitHub", workspace.repository.clone()));
    let mut body = header("", &links);
    body += r#"<main class="wide">"#;
    let total_loc: usize = crates.iter().map(|view| view.krate.loc).sum();
    body += &format!(
        r#"<section class="hero"><h1>{}</h1><p class="lead">{} crates · {} examples · {} lines of code</p></section>
<div class="tag-filter" id="tag-filter" hidden>Crates tagged <span class="tag" id="tag-filter-name"></span><span id="tag-filter-count"></span><a class="button small" href="./">✕ Show all the crates</a></div>
<div class="sort-bar" id="sort-bar"><span>Sort by</span><button class="button small active" data-sort="loc">Lines of code</button><button class="button small" data-sort="examples">Examples</button><button class="button small" data-sort="name">Name</button><button class="button small" id="sort-direction" title="Ascending or descending">↓ Descending</button></div>"#,
        escape(config::SITE_TITLE),
        crates.len(),
        example_count,
        format_count(total_loc),
    );

    for (group, mut list) in groups(crates) {
        // The default order, also without JavaScript: the biggest first (see `site.js` for the others).
        list.sort_by(|a, b| b.krate.loc.cmp(&a.krate.loc).then_with(|| a.krate.name.cmp(&b.krate.name)));
        body += &format!(r#"<h2 class="group-title">{}</h2><div class="grid sortable">"#, escape(group));
        for view in list {
            let krate = view.krate;
            let thumb = match view.cover() {
                Some(cover) => format!(r#"<img class="thumb" src="{}/{cover}" alt="" loading="lazy">"#, krate.name),
                None => format!(r#"<div class="thumb thumb-name"{}>{}</div>"#, krate.keywords.first().map_or(String::new(), |tag| hue_style(tag)), escape(krate.name.trim_start_matches("hexga_"))),
            };
            body += &format!(
                r#"<a class="card" href="{name}/" data-name="{name}" data-loc="{loc}" data-examples="{examples}" data-tags="{tags}">{thumb}<div class="card-body"><h3>{name}</h3><p>{description}</p><div class="meta">v{version} · {examples} example{s}<br>{loc_text}</div></div></a>"#,
                name = escape(&krate.name),
                loc = krate.loc,
                tags = escape(&krate.keywords.join("|")),
                loc_text = loc_text(krate.loc),
                description = escape(&krate.description),
                version = escape(&krate.version),
                examples = view.examples.len(),
                s = if view.examples.len() == 1 { "" } else { "s" },
            );
        }
        body += "</div>";
    }

    if let Some(readme) = root_readme {
        let local = |path: &str| local_link(workspace, "", path);
        let links = Links { workspace, base_dir: "", local: &local };
        body += &format!(r#"<section class="markdown readme">{}</section>"#, to_html(readme, &links));
    }
    body += "</main>";
    page(config::SITE_TITLE, "", "index-page", &body)
}

/// The tags of a crate: a click on one shows the other crates with this tag (see `site.js`).
fn tags(crates: &[CrateView<'_>], krate: &Crate) -> String {
    let mut buttons = String::new();
    let mut panels = String::new();
    for keyword in &krate.keywords {
        let others: Vec<&Crate> = crates.iter().map(|view| view.krate).filter(|other| other.name != krate.name && other.keywords.contains(keyword)).collect();
        let tag = escape(keyword);
        buttons += &format!(r#"<button class="tag" type="button" data-tag="{tag}"{hue} title="The other crates tagged {tag}">{tag}<span class="count">{}</span></button>"#, others.len(), hue = hue_style(keyword));

        let mut list = String::new();
        for other in &others {
            list += &format!(
                r#"<a class="tag-crate" href="../{name}/"><b>{name}</b>{loc}<span class="description">{description}</span></a>"#,
                name = escape(&other.name),
                loc = loc_text(other.loc),
                description = escape(&other.description),
            );
        }
        if others.is_empty() {
            list = r#"<p class="muted">No other crate has this tag.</p>"#.to_owned();
        }
        panels += &format!(
            r#"<div class="tag-panel" data-tag-panel="{tag}" hidden><div class="tag-panel-head"><span>Other crates tagged <span class="tag">{tag}</span></span><a href="../?tag={url}">See them on the home page</a></div><div class="tag-crates">{list}</div></div>"#,
            url = escape(&url_encode(keyword)),
        );
    }
    format!(r#"<div class="tags">{buttons}</div>{panels}"#)
}

/// The hues of the tags (see [`hue_style`]): spread around the color wheel.
const TAG_HUES: [u16; 12] = [0, 25, 45, 90, 140, 170, 195, 215, 250, 285, 315, 340];

/// The color of a tag, as a css variable (`--hue`): always the same for a tag, so the crates of a tag look alike.
/// A crate is shown with the color of its first tag.
fn hue_style(tag: &str) -> String {
    // FNV-1a.
    let hash = tag.bytes().fold(0xcbf29ce484222325_u64, |hash, byte| (hash ^ byte as u64).wrapping_mul(0x100000001b3));
    format!(r#" style="--hue: {}""#, TAG_HUES[(hash % TAG_HUES.len() as u64) as usize])
}

/// For a query of an url.
fn url_encode(text: &str) -> String {
    text.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) { (byte as char).to_string() } else { format!("%{byte:02X}") }).collect()
}

/// The lines of code of a crate, rounded (`12K LoC`), with the exact count as a tooltip.
fn loc_text(loc: usize) -> String {
    format!(r#"<span class="loc" title="{loc} lines of Rust code, without the blank lines and the comments">{} LoC</span>"#, format_count(loc))
}

pub fn crate_page(workspace: &Workspace, crates: &[CrateView<'_>], view: &CrateView<'_>) -> String {
    let krate = view.krate;
    let mut body = header("../", &crate_links(workspace, krate));
    body += r#"<div class="layout"><aside class="sidebar">"#;
    for (group, list) in groups(crates) {
        body += &format!("<h4>{}</h4><ul>", escape(group));
        for other in list {
            let current = if other.krate.name == krate.name { r#" class="current""# } else { "" };
            body += &format!(r#"<li><a href="../{0}/"{current}>{0}</a></li>"#, escape(&other.krate.name));
        }
        body += "</ul>";
    }
    body += r#"</aside><main class="content">"#;

    // The head: what it is, where to find it.
    body += &format!(
        r#"<div class="crate-head"><h1>{name} <span class="version">v{version}<br>{loc}</span></h1><p class="lead">{description}</p>
{add}"#,
        name = escape(&krate.name),
        version = escape(&krate.version),
        loc = loc_text(krate.loc),
        description = escape(&krate.description),
        add = copy_command(&format!("cargo add {}", krate.name)),
    );
    if !krate.keywords.is_empty() {
        body += &tags(crates, krate);
    }
    body += "</div>";

    let mut tabs = Vec::new();
    if !view.examples.is_empty() {
        tabs.push(("examples", format!("Examples ({})", view.examples.len())));
    }
    tabs.push(("readme", "Readme".to_owned()));
    if krate.website.is_some() {
        tabs.push(("website", "More".to_owned()));
    }
    body += r#"<nav class="tabs">"#;
    for (id, label) in &tabs {
        body += &format!(r##"<a href="#{id}">{label}</a>"##);
    }
    body += "</nav>";

    if !view.examples.is_empty() {
        body += r#"<section id="examples"><h2>Examples</h2><div class="grid">"#;
        for example in &view.examples {
            body += &example_card(example);
        }
        body += "</div></section>";
    }

    let local = |path: &str| local_link(workspace, "../", path);
    let links = Links { workspace, base_dir: &krate.rel_dir, local: &local };
    body += &match &krate.readme {
        Some(readme) => format!(r#"<section id="readme" class="markdown">{}</section>"#, to_html(readme, &links)),
        None => r#"<section id="readme" class="markdown"><p class="muted">No readme.</p></section>"#.to_owned(),
    };
    if let Some(website) = &krate.website {
        body += &format!(r#"<section id="website" class="markdown">{}</section>"#, to_html(website, &links));
    }
    body += "</main></div>";

    // The page of an example, opened over this one (see `site.js`).
    body += r#"<div id="example-modal" class="modal" hidden><div class="modal-backdrop"></div><div class="modal-window"><iframe id="example-frame" title="Example" allow="fullscreen; gamepad; autoplay; clipboard-write" allowfullscreen></iframe></div></div>"#;
    page(&format!("{} · {}", krate.name, config::SITE_TITLE), "../", "crate-page", &body)
}

fn example_card(view: &ExampleView<'_>) -> String {
    let name = &view.example.name;
    let thumb = if view.has_cover {
        format!(r#"<img class="thumb" src="examples/{name}/{COVER}" alt="" loading="lazy">"#)
    } else {
        let preview: Vec<&str> = view.capture.output.lines().take(14).collect();
        let preview = if preview.is_empty() { "(no output)".to_owned() } else { preview.join("\n") };
        format!(r#"<pre class="thumb thumb-console">{}</pre>"#, escape(&preview))
    };
    let (badge, badge_class) = view.badge();
    format!(
        r##"<a class="card" href="#example={name}">{thumb}<div class="card-body"><h3>{name}</h3><p>{summary}</p><div class="meta"><span class="badge {badge_class}">{badge}</span></div></div></a>"##,
        name = escape(name),
        summary = escape(&view.example.summary()),
    )
}

pub fn example_page(workspace: &Workspace, view: &CrateView<'_>, example_view: &ExampleView<'_>) -> String {
    let krate = view.krate;
    let example = example_view.example;

    let mut options = String::new();
    for other in &view.examples {
        let selected = if other.example.name == example.name { " selected" } else { "" };
        options += &format!(r#"<option value="{0}"{selected}>{0}</option>"#, escape(&other.example.name));
    }
    let run_actions = if example_view.runs_in_browser {
        r#"<button class="button" id="pause">Pause</button><button class="button" id="restart">Restart</button><button class="button" id="log-toggle">Log</button><button class="button" id="profiler-toggle">Profiler</button><button class="button primary" id="fullscreen">Fullscreen</button><span class="separator"></span>"#
    } else {
        ""
    };
    let mut body = format!(
        r##"<header class="topbar">
<nav class="crumbs"><a href="../../../" target="_top">{site}</a><span>/</span><a href="../../" target="_top">{krate}</a><span>/</span><select id="example-select" aria-label="Example">{options}</select></nav>
{search}
<div class="actions">{run_actions}<a class="button" href="{source}" target="_blank" rel="noopener">Source on GitHub</a>{theme}<button class="button icon" id="close-example" title="Close (Escape)" aria-label="Close">✕</button></div>
</header>
<main class="split" id="split"><section class="pane code-pane">"##,
        site = escape(config::SITE_TITLE),
        krate = escape(&krate.name),
        source = escape(&workspace.source_url(&example.rel_src)),
        search = SEARCH,
        theme = THEME_BUTTON,
    );

    if !example.doc.trim().is_empty() {
        let base_dir = example.rel_src.rsplit_once('/').map_or("", |(dir, _)| dir);
        let local = |path: &str| local_link(workspace, "../../../", path);
        let links = Links { workspace, base_dir, local: &local };
        body += &format!(r#"<div class="markdown doc">{}</div>"#, to_html(&example.doc, &links));
    }
    body += &copy_command(&example.cargo_run(krate));
    body += &format!(r#"<pre class="source"><code class="language-rust">{}</code></pre>"#, escape(&example.source));
    body += r#"</section><div class="splitter" id="splitter" title="Drag to resize"></div><section class="pane run-pane" id="run-pane">"#;

    let capture = &example_view.capture;
    body += &if example_view.runs_in_browser {
        format!(
            r#"<iframe id="run" src="run.html" title="{}" allow="fullscreen; gamepad; autoplay; clipboard-read; clipboard-write" allowfullscreen></iframe>
<div class="panel" id="log-panel" hidden><div class="panel-head"><span>Log</span><span class="spacer"></span><button class="button small" id="log-clear">Clear</button><button class="button small icon" data-close-panel aria-label="Close">✕</button></div><div class="log" id="log"></div></div>
<div class="panel panel-full" id="profiler-panel" hidden><div class="panel-head"><span>Profiler</span><span class="spacer"></span><button class="button small" id="profiler-refresh">Refresh</button><a class="button small" id="profiler-open" target="_blank" rel="noopener">Open in a new tab</a><button class="button small icon" data-close-panel aria-label="Close">✕</button></div><iframe id="profiler-frame" title="Profiler"></iframe></div>"#,
            escape(&example.name)
        )
    } else if example_view.has_cover {
        format!(r#"<figure class="screenshot"><img src="{COVER}" alt="Screenshot of {}"><figcaption>Screenshot: this example doesn't run in the browser. Run it with the command on the left.</figcaption></figure>"#, escape(&example.name))
    } else {
        let status = match capture.status {
            RunStatus::Success => format!("Finished in {:.1}s", capture.seconds),
            RunStatus::Failure => match capture.exit_code {
                Some(code) => format!("Failed (exit code {code})"),
                None => "Failed".to_owned(),
            },
            RunStatus::Timeout => format!("Stopped after {}s", config::EXAMPLE_TIMEOUT.as_secs()),
            RunStatus::NotBuilt => "Didn't build".to_owned(),
            RunStatus::NotRun => "Not run yet".to_owned(),
        };
        let output = if capture.output.is_empty() { "(no output)" } else { &capture.output };
        format!(r#"<div class="console"><div class="console-head"><span>Console output</span><span>{}</span></div><pre>{}</pre></div>"#, escape(&status), escape(output))
    };
    body += "</section></main>";
    page(&format!("{} · {} · {}", example.name, krate.name, config::SITE_TITLE), "../../../", "example-page", &body)
}

/// The page that runs an example built for the browser, shown in the example page.
///
/// Shows the title of its window, keeps its log (`hexgaLogs`, and the `hexga-log` event), and can pause it (`hexgaSetPaused`).
pub fn run_page(example: &Example) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{name}</title>
<style>
  html, body {{ margin: 0; height: 100%; overflow: hidden; background: #000 }}
  canvas {{ display: block; width: 100vw; height: 100vh; outline: none }}
  #title {{ position: fixed; top: 0; left: 0; max-width: 100%; box-sizing: border-box; padding: 4px 8px; font: 13px "Cascadia Code", Consolas, monospace; color: #fff; background: #000a; pointer-events: none; white-space: nowrap; overflow: hidden; text-overflow: ellipsis }}
  #title:empty {{ display: none }}
  #paused {{ display: none; position: fixed; right: 8px; top: 8px; padding: 4px 10px; font: 600 12px system-ui, sans-serif; letter-spacing: .08em; color: #fff; background: #7c3aed; pointer-events: none }}
  body.paused #paused {{ display: block }}
  #error {{ display: none; position: fixed; inset: 0; align-items: center; justify-content: center; flex-direction: column; gap: 12px; padding: 24px; color: #ccc; font: 14px system-ui, sans-serif; text-align: center; background: #181818 }}
  #error img {{ max-width: 80%; max-height: 60%; opacity: .4 }}
  #error code {{ color: #f48771; white-space: pre-wrap; max-width: 90% }}
</style>
</head>
<body>
  <div id="title"></div>
  <div id="paused">PAUSED</div>
  <div id="error"><img src="{COVER}" alt=""><p>This example stopped in the browser.</p><code id="error-message"></code></div>
  <script>
    // Shows why the example stopped, over it.
    window.hexgaFail = (error) => {{
      const message = String(error?.message ?? error);
      // winit stops the JavaScript of `run` with an exception: it is not an error.
      if (message.includes("Using exceptions for control flow")) return;
      const shown = document.getElementById("error");
      if (shown.style.display === "flex") return; // The first error explains the next ones.
      document.getElementById("error-message").textContent = message.split("\n").slice(0, 2).join("\n");
      shown.style.display = "flex";
      document.querySelector("canvas")?.remove();
    }};
    addEventListener("error", (event) => hexgaFail(event.error ?? event.message));
    addEventListener("unhandledrejection", (event) => hexgaFail(event.reason));

    // The log: what the example writes in the console.
    window.hexgaLogs = [];
    for (const level of ["log", "info", "warn", "error", "debug"]) {{
      const original = console[level].bind(console);
      console[level] = (...args) => {{
        original(...args);
        // `%c` styles the text in the console: removed, with their css.
        if (typeof args[0] === "string" && args[0].includes("%c")) {{
          const styles = args[0].split("%c").length - 1;
          args = [args[0].replaceAll("%c", ""), ...args.slice(1 + styles)];
        }}
        const entry = {{ level, text: args.map((arg) => (typeof arg === "string" ? arg : arg instanceof Error ? arg.stack ?? String(arg) : JSON.stringify(arg) ?? String(arg))).join(" ") }};
        hexgaLogs.push(entry);
        // A panic is only written in the console (`console_error_panic_hook`): the example is stopped.
        if (level === "error" && entry.text.startsWith("panicked at")) hexgaFail(entry.text);
        dispatchEvent(new CustomEvent("hexga-log", {{ detail: entry }}));
      }};
    }}

    // Pause: holds the frames (drawn with `requestAnimationFrame`), and stops the time (`performance.now`),
    // so the example goes on where it was, without a jump.
    let paused = false, pausedAt = 0, pausedTotal = 0;
    const held = new Map();
    const realNow = performance.now.bind(performance);
    const realRequest = requestAnimationFrame.bind(window);
    const realCancel = cancelAnimationFrame.bind(window);
    performance.now = () => (paused ? pausedAt : realNow()) - pausedTotal;
    window.requestAnimationFrame = (callback) => {{
      const id = realRequest((time) => (paused ? held.set(id, callback) : callback(time - pausedTotal)));
      return id;
    }};
    window.cancelAnimationFrame = (id) => {{
      held.delete(id);
      realCancel(id);
    }};
    window.hexgaSetPaused = (pause) => {{
      if (pause === paused) return;
      if (pause) {{
        pausedAt = realNow();
      }} else {{
        pausedTotal += realNow() - pausedAt;
        const callbacks = [...held.values()];
        held.clear();
        realRequest((time) => callbacks.forEach((callback) => callback(time - pausedTotal)));
      }}
      paused = pause;
      document.body.classList.toggle("paused", pause);
    }};
  </script>
  <script type="module">
    // On the web, the window title is stored in the canvas `alt` attribute.
    const overlay = document.getElementById("title");
    new MutationObserver(() => {{
      const title = document.querySelector("canvas")?.getAttribute("alt");
      // Only write on change: writing to the overlay triggers this observer again.
      if (title && title !== overlay.textContent) {{
        document.title = overlay.textContent = title;
      }}
    }}).observe(document.body, {{ subtree: true, childList: true, attributeFilter: ["alt"] }});

    import("./{WASM_JS}").then((module) => module.default()).catch(hexgaFail);
  </script>
</body>
</html>
"#,
        name = escape(&example.name),
    )
}
