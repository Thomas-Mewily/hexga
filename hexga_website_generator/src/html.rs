//! The pages of the website.
//!
//! ```text
//! index.html                          the crates
//! examples/index.html                 the examples of every crate (a gallery)
//! <crate>/index.html                  its readme, its website.md, its examples
//! <crate>/#example=<example>          the same, with the page of an example opened over it
//! <crate>/examples/<example>/
//!     index.html                      the source on the left, the example on the right
//!     run.html                        the example running in the browser (when it was built for it)
//!     cover.png                       its screenshot (a visual example)
//! ```
use crate::build_info::BuildInfo;
use crate::config;
use crate::graph;
use crate::markdown::{escape, to_html, Links};
use crate::run::{Capture, RunStatus, CONSOLE_WASM, COVER, WASM_BG, WASM_JS};
use crate::workspace::{format_count, source_without_module_doc, Crate, Dependency, Example, Workspace};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

/// What every page needs to know about the website: see [`set_site`].
pub struct Site {
    /// Where the website is served, with a trailing `/` (like `https://owner.github.io/repo/`): the link
    /// previews need absolute urls.
    pub url: String,
    /// Added to the urls of `style.css`, `site.js` and `search-index.js`: changes with their content, so a browser
    /// doesn't keep an old version in its cache.
    pub files_version: String,
    /// The license of the workspace, for the footer.
    pub license: Option<String>,
    pub repository: String,
    pub build: BuildInfo,
}

static SITE: OnceLock<Site> = OnceLock::new();

impl Site {
    /// `files`: the content of `style.css`, `site.js` and `search-index.js`, for [`Site::files_version`].
    pub fn new(workspace: &Workspace, files: &[&str]) -> Self {
        // FNV-1a.
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in files.iter().flat_map(|file| file.bytes()) {
            hash = (hash ^ byte as u64).wrapping_mul(0x100000001b3);
        }
        let license = workspace.get(config::CRATE_PREFIX).or(workspace.crates.first()).and_then(|krate| krate.license.clone());
        Self {
            url: workspace.pages_url(),
            files_version: format!("{:x}", hash & 0xffff_ffff),
            license,
            repository: workspace.repository.clone(),
            build: BuildInfo::now(&workspace.root),
        }
    }
}

/// Call it before writing the pages.
pub fn set_site(site: Site) {
    let _ = SITE.set(site);
}

fn site() -> &'static Site {
    SITE.get().expect("html::set_site was not called")
}

/// What is known about an example on the website.
pub struct ExampleView<'a> {
    pub example: &'a Example,
    pub capture: Capture,
    pub has_cover: bool,
    pub runs_in_browser: bool,
    /// In a terminal (see [`console_page`]).
    pub runs_as_console: bool,
}

impl<'a> ExampleView<'a> {
    pub fn load(example: &'a Example, dir: &Path) -> Self {
        let runs_as_console = dir.join(CONSOLE_WASM).is_file();
        Self {
            example,
            capture: Capture::load(dir),
            has_cover: dir.join(COVER).is_file(),
            runs_in_browser: runs_as_console || (dir.join(WASM_JS).is_file() && dir.join(WASM_BG).is_file()),
            runs_as_console,
        }
    }

    /// It has a window: also without a screenshot (`--no-thumbnail`).
    fn is_visual(&self) -> bool {
        self.has_cover || self.capture.no_thumbnail
    }

    /// The first lines of its output, instead of a screenshot.
    fn text_preview(&self, lines: usize) -> String {
        let preview: Vec<&str> = self.capture.output.lines().take(lines).collect();
        match () {
            _ if self.is_visual() => "(no screenshot yet)".to_owned(),
            _ if preview.is_empty() => "(no output)".to_owned(),
            _ => preview.join("\n"),
        }
    }

    fn badge(&self) -> (&'static str, &'static str) {
        match self.capture.status {
            _ if self.runs_in_browser => ("Runs in the browser", "live"),
            _ if self.is_visual() => ("Visual", "visual"),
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

/// What a link to a page shows in a chat or on a social network (its Open Graph tags).
struct Preview<'a> {
    description: &'a str,
    /// The page, from the root of the website (`hexga_math/`).
    path: String,
    /// An image, from the root of the website.
    image: Option<String>,
    /// The icon in its tab, from the root of the website. `None`: the one of the website.
    icon: Option<String>,
}

/// The icon of a crate, from the root of the website (copied there by `main`): in the tabs of its pages.
fn crate_icon(krate: &Crate) -> Option<String> {
    krate.icon.as_ref().map(|_| format!("{}/icon.png", krate.name))
}

/// The icon of the website, in its tabs.
pub const FAVICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" fill="#7c3aed"/><path d="M10 8v16M22 8v16M10 16h12" stroke="#fff" stroke-width="4" fill="none"/></svg>"##;

/// A whole page. `root`: the url of the root of the website from this page (`../`...).
fn page(title: &str, root: &str, body_class: &str, preview: &Preview<'_>, body: &str) -> String {
    let site = site();
    let url = format!("{}{}", site.url, preview.path);
    let mut meta = format!(
        r#"<meta name="description" content="{description}">
<meta property="og:site_name" content="{site_title}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:type" content="website">
<meta property="og:url" content="{url}">
<link rel="canonical" href="{url}">"#,
        title = escape(title),
        description = escape(preview.description),
        site_title = escape(config::SITE_TITLE),
        url = escape(&url),
    );
    meta += &match &preview.image {
        Some(image) => format!(
            r#"
<meta property="og:image" content="{0}">
<meta property="og:image:width" content="{1}">
<meta property="og:image:height" content="{2}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:image" content="{0}">"#,
            escape(&format!("{}{image}", site.url)),
            config::SCREENSHOT_SIZE.0,
            config::SCREENSHOT_SIZE.1,
        ),
        None => "\n<meta name=\"twitter:card\" content=\"summary\">".to_owned(),
    };
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
{meta}
<meta name="theme-color" content="#7c3aed">
{favicon}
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
"##,
        title = escape(title),
        version = site.files_version,
        favicon = match &preview.icon {
            Some(icon) => format!(r#"<link rel="icon" href="{root}{}" type="image/png">"#, escape(icon)),
            None => format!(r#"<link rel="icon" href="{root}favicon.svg" type="image/svg+xml">"#),
        },
    )
}

/// At the bottom of a page: the license, and when and from what the website was built.
/// `root`: the path to the root of the website from the page.
fn footer(root: &str, license: Option<&str>) -> String {
    let site = site();
    let build = &site.build;
    let mut parts = Vec::new();
    if let Some(license) = license.or(site.license.as_deref()) {
        parts.push(format!(r#"License: <a href="{}/tree/{}#license">{}</a>"#, escape(&site.repository), config::BRANCH, escape(license)));
    }
    let mut built = format!("Built on {}", escape(&build.date));
    if let (Some(commit), Some(short)) = (&build.commit, build.short_commit()) {
        built += &format!(r#" from <a href="{}/commit/{commit}"><code>{short}</code></a>"#, escape(&site.repository));
        if let Some(branch) = &build.branch {
            built += &format!(" ({})", escape(branch));
        }
        if build.local_changes {
            built += r#" <span title="The workspace had changes that were not committed">with local changes</span>"#;
        }
    }
    parts.push(built);
    parts.push(format!(r#"<a href="{}/tree/{}/hexga_website_generator">Made by hexga_website_generator</a>"#, escape(&site.repository), config::BRANCH));
    let mut parts: Vec<String> = parts.into_iter().map(|part| format!("<span>{part}</span>")).collect();
    // The secret page (see `secret_page`).
    parts.push(format!(r#"<a class="lenny" href="{root}{}/" title="?">( ͡° ͜ʖ ͡°)</a>"#, SECRET_PAGE));
    format!(r#"<footer class="site-footer">{}</footer>"#, parts.join(r#"<span class="dot">·</span>"#))
}

/// The folder of the secret page, from the root of the website.
pub const SECRET_PAGE: &str = "test_subject_sample_focus";

/// A secret page: it looks like a test of the engine, with a button to start it. Its click is the interaction that browsers
/// need before a sound: the video, loaded hidden behind, then plays with the sound, the whole window.
pub fn secret_page() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>Test subject · sample focus · Hexga</title>
<link rel="icon" href="../favicon.svg">
<style>
html, body { margin: 0; height: 100%; background: #181818; color: #ccc; font: 14px/1.5 system-ui, sans-serif }
main { display: grid; place-items: center; height: 100% }
.card { width: min(440px, 90vw); padding: 28px; border: 1px solid #3c3c3c; background: #1f1f1f }
h1 { margin: 0 0 4px; font-size: 18px; color: #fff }
.id { margin: 0 0 18px; color: #888; font: 12px monospace }
ul { margin: 0 0 22px; padding-left: 18px; color: #aaa }
button { width: 100%; padding: 10px; border: 0; background: #8a5cf5; color: #fff; font: inherit; font-weight: 700; cursor: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='24' height='30' viewBox='0 0 24 30'%3E%3Cg fill='white' stroke='black' stroke-width='1.2' stroke-linejoin='round' stroke-linecap='round'%3E%3Cpath d='M11 3Q11 1 13 1Q15 1 15 3L15 10Q15 9 17 9Q19 9 19 11L19 12Q19 11 20.5 11Q22 11 22 13L22 20Q22 24 19 26L19 29L9 29L9 26Q6 24 4 19L2.5 16Q2 14 3.5 14Q5 14 6 16L7 18L7 11Q7 9 9 9Q11 9 11 11Z'/%3E%3Cpath fill='none' d='M11 11L11 15M15 10L15 15M19 12L19 16'/%3E%3C/g%3E%3C/svg%3E") 13 1, pointer }
button:hover { background: #9d74ff }
button:disabled { background: #3c3c3c; color: #888; cursor: wait }
.note { margin: 12px 0 0; color: #777; font-size: 12px; text-align: center }
#player, #player iframe { position: fixed; inset: 0; width: 100%; height: 100%; border: 0; visibility: hidden }
body.playing #player, body.playing #player iframe { visibility: visible }
body.playing main { display: none }
</style>
</head>
<body>
<main>
  <div class="card">
    <h1>Sample focus test</h1>
    <p class="id">subject #<span id="subject">0000</span><br>game_engine: hexga_engine · renderer: wgpu · window: winit · audio: on</p>
    <ul>
      <li>Calibrates the render loop and the audio latency.</li>
      <li>Takes about 1 minute. Keep the window focused.</li>
    </ul>
    <button id="start" disabled>Loading…</button>
    <p class="note">Your results stay in your browser. No data is stored or saved.</p>
  </div>
</main>
<div id="player"></div>
<script>
document.getElementById("subject").textContent = String(Math.floor(Math.random() * 9000) + 1000);
const start = document.getElementById("start");
let player;
// Loaded hidden and paused: the click only has to play it, while it is still an interaction of the visitor.
function onYouTubeIframeAPIReady() {
  player = new YT.Player("player", {
    host: "https://www.youtube-nocookie.com",
    videoId: "dQw4w9WgXcQ",
    playerVars: { controls: 0, loop: 1, playlist: "dQw4w9WgXcQ", rel: 0, playsinline: 1 },
    events: {
      onReady: () => {
        start.disabled = false;
        start.textContent = "Run the example";
      },
    },
  });
}
start.addEventListener("click", () => {
  player.unMute();
  player.setVolume(100);
  player.playVideo();
  document.body.classList.add("playing");
  document.documentElement.requestFullscreen?.().catch(() => {});
});
</script>
<script src="https://www.youtube.com/iframe_api"></script>
</body>
</html>
"#
    .to_owned()
}

/// `links`: the buttons at the top right (label, url), before the theme button.
fn header(root: &str, links: &[(&str, String)]) -> String {
    let links: String = links.iter().map(|(label, url)| format!(r#"<a class="button" href="{}">{}</a>"#, escape(url), escape(label))).collect();
    format!(
        r#"<header class="site-header">
<div class="header-start"><a class="brand" href="{root}">{site}{status}</a><a class="header-link" href="{root}examples/">Examples</a></div>
{search}
<nav class="actions">{links}{theme}</nav>
</header>"#,
        site = escape(config::SITE_TITLE),
        status = status_badge(),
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
<svg class="search-icon" viewBox="0 0 16 16" aria-hidden="true"><circle cx="6.5" cy="6.5" r="4.75"/><path d="M10 10l4.5 4.5"/></svg>
<input type="search" id="search-input" placeholder="Search" title="Search crates, examples, mods, traits, types, functions… (shortcut: / or Ctrl+K)" autocomplete="off" spellcheck="false" aria-label="Search">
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
        r#"<section class="hero"><h1>{}{}</h1><p class="lead">{} crates · {} examples · {} lines of code</p></section>"#,
        escape(config::SITE_TITLE),
        status_badge(),
        crates.len(),
        example_count,
        format_count(total_loc),
    );
    body += r#"<div class="tag-filter" id="tag-filter" hidden>Crates tagged <span class="tag" id="tag-filter-name"></span><span id="tag-filter-count"></span><a class="button small" href="./">✕ Show all the crates</a></div>
<div class="sort-bar" id="sort-bar"><span>Sort by</span><button class="button small active" data-sort="examples">Examples</button><button class="button small" data-sort="locDeps" title="With the lines of the hexga crates it uses">Lines of code with dependencies</button><button class="button small" data-sort="loc">Lines of code</button><button class="button small" data-sort="name">Name</button><button class="button small" data-sort="random" title="Click again to shuffle again">Random</button><button class="button small" id="sort-direction" title="Ascending or descending">↓ Descending</button></div>"#;

    // All the crates in one section, the experimental ones too. The default order, also without JavaScript: the most
    // examples first (see `site.js` for the others).
    let mut list: Vec<(&CrateView, (usize, usize))> = crates.iter().map(|view| (view, loc_with_dependencies(workspace, view.krate))).collect();
    list.sort_by(|(a, _), (b, _)| b.examples.len().cmp(&a.examples.len()).then_with(|| a.krate.name.cmp(&b.krate.name)));
    body += r#"<details class="fold" data-fold="Crates" open><summary class="group-title"><h2>Crates</h2></summary><div class="grid sortable">"#;
    for (view, (loc_deps, used)) in list {
        let krate = view.krate;
        // Its icon first (on its color), else the first screenshot of its examples, else its name on its color.
        let thumb = match view.cover().filter(|_| krate.icon.is_none()) {
            Some(cover) => format!(r#"<img class="thumb" src="{}/{cover}" alt="" loading="lazy">"#, krate.name),
            None => format!(
                r#"<div class="thumb thumb-name"{}><span>{}</span>{}</div>"#,
                krate.keywords.first().map_or(String::new(), |tag| hue_style(tag)),
                escape(krate.name.trim_start_matches("hexga_")),
                if krate.icon.is_some() { format!(r#"<img class="crate-icon" src="{}/icon.png" alt="" loading="lazy">"#, krate.name) } else { String::new() },
            ),
        };
        body += &format!(
            r#"<a class="card" href="{name}/" title="{name}: {description}" data-name="{name}" data-loc="{loc}" data-loc-deps="{loc_deps}" data-examples="{examples}" data-tags="{tags}">{thumb}<div class="card-body"><h3>{name}</h3><p>{description}</p><div class="meta">v{version}{beta} · {examples} example{s}<br>{loc_text}{loc_deps_text}</div></div></a>"#,
            name = escape(&krate.name),
            loc = krate.loc,
            loc_deps_text = if used == 0 {
                String::new()
            } else {
                format!(
                    r#" · <span class="loc" title="{loc_deps} lines of Rust code, with the ones of the {used} hexga crate{s} it uses">{} with dependencies</span>"#,
                    format_count(loc_deps),
                    s = if used == 1 { "" } else { "s" },
                )
            },
            tags = escape(&krate.keywords.join("|")),
            loc_text = loc_text(krate.loc),
            description = escape(&krate.description),
            version = escape(&krate.version),
            beta = beta_badge(&krate.version),
            examples = view.examples.len(),
            s = if view.examples.len() == 1 { "" } else { "s" },
        );
    }
    body += "</div></details>";

    body += &format!(
        r#"<details class="fold relations-graph" id="graph" data-fold="graph" open><summary class="group-title"><h2>Dependency</h2></summary><p class="muted">Each crate uses the crates below it (without its <code>[dev-dependencies]</code>, and without the dependencies implied by another one). Point at a crate to see <span class="legend-uses">what it uses</span> and <span class="legend-used">what uses it</span>.</p><label class="graph-option"><input type="checkbox" id="graph-external-toggle"> Show the external dependencies (<code>serde</code>, <code>wgpu</code>...)</label><div class="graph-scroll">{}</div><template id="graph-external">{}</template></details>"#,
        graph::svg(workspace, "", false, hue_style),
        graph::svg(workspace, "", true, hue_style)
    );

    if let Some(readme) = root_readme {
        let local = |path: &str| local_link(workspace, "", path);
        let links = Links { workspace, base_dir: "", local: &local };
        body += &format!(r#"<section class="markdown readme">{}</section>"#, to_html(readme, &links));
    }
    body += "</main>";
    body += &footer("", None);
    let description = workspace.get(config::CRATE_PREFIX).map_or(String::new(), |krate| krate.description.clone());
    let description = format!("{} crates, {} examples. {description}", crates.len(), example_count);
    let image = crates.iter().find_map(|view| view.cover().map(|cover| format!("{}/{cover}", view.krate.name)));
    page(config::SITE_TITLE, "", "index-page", &Preview { description: description.trim(), path: String::new(), image, icon: None }, &body)
}

/// The page of the examples of every crate (a gallery), at `examples/`.
pub fn examples_page(workspace: &Workspace, crates: &[CrateView<'_>]) -> String {
    let root = "../";
    let example_count: usize = crates.iter().map(|view| view.examples.len()).sum();
    let mut body = header(root, &[("GitHub", workspace.repository.clone())]);
    body += r#"<main class="wide">"#;
    body += &example_gallery(crates, root);
    body += "</main>";
    body += &footer(root, None);
    // The page of an example of the gallery, opened over this one (see `site.js`).
    body += EXAMPLE_MODAL;
    let description = format!("The {example_count} examples of the {} crates.", crates.len());
    let image = crates.iter().find_map(|view| view.cover().map(|cover| format!("{}/{cover}", view.krate.name)));
    let title = format!("Examples - {}", config::SITE_TITLE);
    page(&title, root, "index-page examples-page", &Preview { description: &description, path: "examples/".to_owned(), image, icon: None }, &body)
}

/// The popup where the page of an example opens, over a crate page or the examples page (see `site.js`).
const EXAMPLE_MODAL: &str = r#"<div id="example-modal" class="modal" hidden><div class="modal-backdrop"></div><div class="modal-window"><iframe id="example-frame" title="Example" allow="fullscreen; gamepad; autoplay; clipboard-write" allowfullscreen></iframe></div></div>"#;

/// The examples of every crate, to see them all at a glance: the ones that run in the browser first, then the other
/// visual ones, then the console ones. A click opens one over the page (`#example=<crate>/<name>`).
fn example_gallery(crates: &[CrateView<'_>], root: &str) -> String {
    let rank = |view: &ExampleView<'_>| match () {
        _ if view.runs_in_browser && view.has_cover => 0,
        _ if view.has_cover => 1,
        _ if view.runs_in_browser => 2,
        _ if view.capture.status == RunStatus::Success => 3,
        _ => 4,
    };
    let mut examples: Vec<(&Crate, &ExampleView<'_>)> = crates.iter().flat_map(|view| view.examples.iter().map(move |example| (view.krate, example))).collect();
    examples.sort_by(|(a_crate, a), (b_crate, b)| rank(a).cmp(&rank(b)).then_with(|| a_crate.name.cmp(&b_crate.name)).then_with(|| a.example.name.cmp(&b.example.name)));
    if examples.is_empty() {
        return String::new();
    }
    let count = |keep: fn(&ExampleView<'_>) -> bool| examples.iter().filter(|(_, view)| keep(view)).count();
    let console = |view: &ExampleView<'_>| view.runs_as_console || (!view.is_visual() && view.capture.status == RunStatus::Success);

    let mut html = format!(
        r#"<details class="fold gallery" id="examples" data-fold="examples" open><summary class="group-title"><h2>Examples</h2></summary><div class="gallery-bar"><div class="gallery-filters"><button class="button small active" data-gallery="all">All <span class="count">{}</span></button><button class="button small" data-gallery="live" title="Run them here, without installing anything">Runs in the browser <span class="count">{}</span></button><button class="button small" data-gallery="visual" title="The ones with a window">Visual <span class="count">{}</span></button><button class="button small" data-gallery="console" title="The ones that write in a terminal">Console <span class="count">{}</span></button></div><input class="gallery-search" id="gallery-search" type="search" placeholder="Filter by name or crate" aria-label="Filter the examples by name or crate"></div><div class="grid gallery-grid" id="gallery-grid">"#,
        examples.len(),
        count(|view| view.runs_in_browser),
        count(|view| view.is_visual()),
        count(console),
    );
    for (krate, view) in &examples {
        let (crate_name, name) = (&krate.name, &view.example.name);
        let thumb = if view.has_cover {
            format!(r#"<img class="thumb" src="{root}{crate_name}/examples/{name}/{COVER}" alt="" loading="lazy">"#)
        } else {
            format!(r#"<pre class="thumb thumb-console">{}</pre>"#, escape(&view.text_preview(10)))
        };
        // Shorter than on the crate pages: the cards are smaller.
        let (badge, badge_class) = match view.badge() {
            (_, "live") => ("Live", "live"),
            badge => badge,
        };
        let mut kinds = Vec::new();
        if view.runs_in_browser {
            kinds.push("live");
        }
        if view.is_visual() {
            kinds.push("visual");
        }
        if console(view) {
            kinds.push("console");
        }
        html += &format!(
            r##"<a class="card gallery-card" href="#example={crate_name}/{name}" title="{name} ({crate_name}): {summary}" data-search="{search}" data-kinds="{kinds}">{thumb}<div class="card-body"><h3>{name}</h3><div class="meta"><span class="gallery-crate">{short_crate}</span><span class="badge {badge_class}" title="{badge_title}">{badge}</span></div></div></a>"##,
            crate_name = escape(crate_name),
            short_crate = escape(crate_name.strip_prefix("hexga_").unwrap_or(crate_name)),
            badge_title = escape(view.badge().0),
            name = escape(name),
            summary = escape(&view.example.summary()),
            search = escape(&format!("{name} {crate_name}").to_lowercase()),
            kinds = kinds.join(" "),
        );
    }
    html += r#"</div><p class="muted gallery-empty" id="gallery-empty" hidden>No example matches.</p></details>"#;
    html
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
/// The lines of code of a crate, with the ones of the crates of the website it uses (not its `[dev-dependencies]`), also
/// through another one, each counted once. And how many crates it uses.
fn loc_with_dependencies<'a>(workspace: &'a Workspace, krate: &'a Crate) -> (usize, usize) {
    let mut seen = vec![krate.name.as_str()];
    let mut stack = vec![krate];
    let mut loc = 0;
    while let Some(krate) = stack.pop() {
        loc += krate.loc;
        for dependency in krate.dependencies.iter().filter(|dependency| !dependency.dev) {
            if let Some(other) = workspace.get(&dependency.name)
                && !seen.contains(&other.name.as_str())
            {
                seen.push(&other.name);
                stack.push(other);
            }
        }
    }
    (loc, seen.len() - 1)
}

fn loc_text(loc: usize) -> String {
    format!(r#"<span class="loc" title="{loc} lines of Rust code, without the blank lines and the comments">{} LoC</span>"#, format_count(loc))
}

pub fn crate_page(workspace: &Workspace, crates: &[CrateView<'_>], view: &CrateView<'_>) -> String {
    let krate = view.krate;
    let mut body = header("../", &crate_links(workspace, krate));
    body += r#"<div class="layout"><aside class="sidebar">"#;
    body += "<h4>Crates</h4><ul>";
    let mut sidebar_crates: Vec<_> = crates.iter().collect();
    sidebar_crates.sort_by(|a, b| b.examples.len().cmp(&a.examples.len()).then_with(|| a.krate.name.cmp(&b.krate.name)));
    for other in sidebar_crates {
        let current = if other.krate.name == krate.name { r#" class="current""# } else { "" };
        body += &format!(r#"<li><a href="../{0}/"{current}>{0}</a></li>"#, escape(&other.krate.name));
    }
    body += "</ul>";
    body += r#"</aside><main class="content">"#;

    // The head: what it is, where to find it.
    body += &format!(
        r#"<div class="crate-head"><div class="crate-title">{icon}<div><h1>{name} {beta}<span class="version">v{version}<br>{loc}</span></h1><p class="lead">{description}</p></div></div>
<div class="crate-get">{add}<a class="button primary crate-link" href="https://docs.rs/{name}" target="_blank" rel="noopener" title="The documentation of {name} on docs.rs">docs.rs ↗</a><a class="button crate-link" href="https://crates.io/crates/{name}" target="_blank" rel="noopener" title="{name} on crates.io: its versions and downloads">crates.io ↗</a></div>"#,
        // Its icon, on the color of its card (see `index`).
        icon = if krate.icon.is_some() {
            format!(
                r#"<div class="crate-head-icon thumb-name"{}><img class="crate-icon" src="icon.png" alt=""></div>"#,
                krate.keywords.first().map_or(String::new(), |tag| hue_style(tag)),
            )
        } else {
            String::new()
        },
        name = escape(&krate.name),
        version = escape(&krate.version),
        beta = beta_badge(&krate.version),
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
    let dependents = workspace.dependents(&krate.name);
    if !krate.dependencies.is_empty() || !dependents.is_empty() {
        tabs.push(("relations", "Relations".to_owned()));
    }
    body += r#"<nav class="tabs">"#;
    for (id, label) in &tabs {
        body += &format!(r##"<a href="#{id}">{label}</a>"##);
    }
    body += "</nav>";

    if !view.examples.is_empty() {
        body += r#"<section id="examples"><h2>Examples</h2>"#;
        // The examples of a folder are a group, which folds: click its title. Kept between visits (see `site.js`).
        let close = |body: &mut String, group: &str| {
            *body += "</div>";
            if !group.is_empty() {
                *body += "</details>";
            }
        };
        let mut current_group: Option<String> = None;
        for example in &view.examples {
            let group = example.example.rel_src.rsplit_once("/examples/").and_then(|(_, path)| path.split_once('/')).map(|(folder, _)| folder).unwrap_or("");
            if current_group.as_deref() != Some(group) {
                if let Some(previous) = &current_group {
                    close(&mut body, previous);
                }
                if !group.is_empty() {
                    body += &format!(
                        r#"<details class="fold" data-fold="{}" open><summary class="group-title"><h3>{}</h3></summary>"#,
                        escape(&format!("examples-{}-{group}", krate.name)),
                        escape(group)
                    );
                }
                body += r#"<div class="grid">"#;
                current_group = Some(group.to_owned());
            }
            body += &example_card(example);
        }
        if let Some(previous) = &current_group {
            close(&mut body, previous);
        }
        body += "</section>";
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
    if !krate.dependencies.is_empty() || !dependents.is_empty() {
        body += &relations(workspace, krate, &dependents);
    }
    body += &footer("../", krate.license.as_deref());
    body += "</main></div>";

    // The page of an example, opened over this one (see `site.js`).
    body += EXAMPLE_MODAL;
    let preview = Preview { description: &krate.description, path: format!("{}/", krate.name), image: view.cover().map(|cover| format!("{}/{cover}", krate.name)), icon: crate_icon(krate) };
    page(&format!("{} · {}", krate.name, config::SITE_TITLE), "../", "crate-page", &preview, &body)
}

/// The crates of the website a crate uses, and the ones that use it.
fn relations(workspace: &Workspace, krate: &Crate, dependents: &[(&Crate, &Dependency)]) -> String {
    let item = |other: &Crate, dependency: &Dependency| {
        let mut notes = String::new();
        if dependency.optional {
            notes += r#"<span class="badge muted" title="Behind a feature">optional</span>"#;
        }
        format!(
            r#"<a class="tag-crate" href="../{name}/"{hue}><span><b>{name}</b>{notes}</span>{loc}<span class="description">{description}</span></a>"#,
            name = escape(&other.name),
            hue = other.keywords.first().map_or(String::new(), |tag| hue_style(tag)),
            loc = loc_text(other.loc),
            description = escape(&other.description),
        )
    };
    let list = |title: &str, help: &str, items: Vec<String>| {
        if items.is_empty() {
            return String::new();
        }
        format!(r#"<h3>{title} <span class="count">{}</span></h3><p class="muted">{help}</p><div class="tag-crates">{}</div>"#, items.len(), items.concat())
    };
    let uses = |dev: bool| -> Vec<String> {
        krate.dependencies.iter().filter(|dependency| dependency.dev == dev).filter_map(|dependency| workspace.get(&dependency.name).map(|other| item(other, dependency))).collect()
    };
    let used_by = |dev: bool| -> Vec<String> { dependents.iter().filter(|(_, dependency)| dependency.dev == dev).map(|(other, dependency)| item(other, dependency)).collect() };

    let mut html = r#"<section id="relations"><h2>Relations</h2>"#.to_owned();
    html += &list("Uses", "The crates of Hexga it depends on.", uses(false));
    html += &list("Used by", "The crates of Hexga that depend on it.", used_by(false));
    html += &list("Uses in its examples and tests", "Its <code>[dev-dependencies]</code>.", uses(true));
    html += &list("Used in the examples and tests of", "The crates that have it in their <code>[dev-dependencies]</code>.", used_by(true));
    html += &format!(r#"<p><a href="../?graph={}#graph">See how all the crates relate</a></p></section>"#, url_encode(&krate.name));
    html
}

fn example_card(view: &ExampleView<'_>) -> String {
    let name = &view.example.name;
    let thumb = if view.has_cover {
        format!(r#"<img class="thumb" src="examples/{name}/{COVER}" alt="" loading="lazy">"#)
    } else {
        format!(r#"<pre class="thumb thumb-console">{}</pre>"#, escape(&view.text_preview(14)))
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
        (r#"<div class="actions tools"><button class="button" id="log-toggle">Log</button><button class="button" id="profiler-toggle">Profiler</button><button class="button" id="files-toggle" title="The files of the example: in memory, on the web">Files</button><button class="button" id="textures-toggle" title="The textures of the example on the gpu, and how they are packed">Textures</button><button class="button" id="resize-toggle" title="Resize the example by dragging its corner, like a window">Resize</button><button class="button" id="fps-toggle" title="Show the frames per second, and the time to make a frame">FPS</button><span class="fps-stats" id="fps-stats" hidden></span></div>"#, r##"<button class="button primary reveal" id="pause" aria-label="Pause"><span class="when-running"><svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden="true"><rect x="6" y="5" width="4" height="14"/><rect x="14" y="5" width="4" height="14"/></svg></span><span class="when-paused"><svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden="true"><path d="M7 5v14l12-7z"/></svg></span><span class="label">Pause</span></button><button class="button primary reveal" id="restart" aria-label="Restart"><svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden="true"><path d="M12 5V2L7 6l5 4V7a5 5 0 1 1-5 5H5a7 7 0 1 0 7-7z"/></svg><span class="label">Restart</span></button><button class="button primary reveal" id="fullscreen" aria-label="Fullscreen"><svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden="true"><path d="M4 4h6v2H6v4H4zm10 0h6v6h-2V6h-4zM4 14h2v4h4v2H4zm14 0h2v6h-6v-2h4z"/></svg><span class="label">Fullscreen</span></button><span class="separator"></span>"##)
    } else {
        ("", "")
    };
    let (tools, run_actions) = run_actions;
    let index = view.examples.iter().position(|other| other.example.name == example.name);
    let neighbor = |offset: isize| index.and_then(|index| index.checked_add_signed(offset)).and_then(|index| view.examples.get(index));
    let navigation = [example_nav_button(neighbor(-1), false), example_nav_button(neighbor(1), true)].concat();
    // Everything a console example writes is in its terminal, and it has no profiler to ask.
    let tools = if example_view.runs_as_console {
        ["log-toggle", "profiler-toggle", "files-toggle", "textures-toggle", "fps-toggle"].iter().fold(tools.to_owned(), |tools, id| tools.replace(&format!(r#"id="{id}""#), &format!(r#"id="{id}" hidden"#)))
    } else {
        tools.to_owned()
    };
    let mut body = format!(
        r##"<header class="topbar">
<nav class="crumbs"><a href="../../../" target="_top">{site}</a><span>/</span><a href="../../" target="_top">{krate}</a><span>/</span><select id="example-select" aria-label="Example">{options}</select></nav>
{search}
{tools}<div class="actions">{run_actions}<a class="button" href="{source}" target="_blank" rel="noopener">Source on GitHub</a>{navigation}{theme}<button class="button icon" id="close-example" title="Close (Escape)" aria-label="Close">✕</button></div>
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
    // Its file on GitHub, and a copy of the whole file (with its doc).
    body += &format!(
        r##"<div class="source-box"><div class="source-tools"><a class="button icon" href="{url}" target="_blank" rel="noopener" title="Open on GitHub" aria-label="Open on GitHub"><svg viewBox="0 0 16 16" width="16" height="16" fill="currentColor" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0 0 16 8c0-4.42-3.58-8-8-8z"/></svg></a><button class="button icon" id="copy-source" title="Copy the code" aria-label="Copy the code"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="9" y="9" width="12" height="12" rx="1"/><path d="M5 15H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1"/></svg></button></div><template id="full-source">{full}</template><pre class="source"><code class="language-rust">{shown}</code></pre></div>"##,
        url = escape(&workspace.source_url(&example.rel_src)),
        full = escape(&example.source),
        shown = escape(&source_without_module_doc(&example.source)),
    );
    body += r#"</section><div class="splitter" id="splitter" title="Drag to resize"></div><section class="pane run-pane" id="run-pane">"#;

    let capture = &example_view.capture;
    body += &if example_view.runs_in_browser {
        format!(
            r#"<div class="run-area"><div class="run-frame" id="run-frame"><iframe id="run" src="run.html" title="{}" allow="fullscreen; gamepad; autoplay; clipboard-read; clipboard-write" allowfullscreen></iframe><div class="run-resize" id="run-resize" title="Drag to resize the example, double-click to fill"></div></div></div>
<div class="dock" id="dock" hidden><div class="dock-resize" id="dock-resize" title="Drag to resize, double-click for the default height"></div>
<div class="panel" id="log-panel" hidden><div class="panel-split" title="Drag to share the width"></div><div class="panel-head"><span class="panel-title">Log</span><span class="spacer"></span><button class="button small" id="log-clear">Clear</button><button class="button small icon" data-close-panel aria-label="Close">✕</button></div><div class="log" id="log"></div></div>
<div class="panel" id="profiler-panel" hidden><div class="panel-split" title="Drag to share the width"></div><div class="panel-head"><span class="panel-title">Profiler</span><span class="spacer"></span><label class="panel-check" title="Show the memory allocated by the example"><input type="checkbox" id="profiler-alloc-stats" checked> CPU stats</label><label class="panel-check" title="Show the buffers and textures of the example on the gpu, and the bytes sent to it"><input type="checkbox" id="profiler-gpu-stats" checked> GPU stats</label><label class="panel-check" title="Show what the example draws: its draw calls, vertices, indices, shaders, textures and targets"><input type="checkbox" id="profiler-draw-stats" checked> Draw stats</label><label class="panel-check" title="Also show the cumulative allocations: all the ones made since the example started, freed or not"><input type="checkbox" id="profiler-alloc-cumulative"> Cumulative</label><label class="panel-check" title="Show the timeline of the profiler. Off: the example is not asked for it, which takes memory and time"><input type="checkbox" id="profiler-timeline" checked> Timeline</label><button class="button small active" id="profiler-live" title="Show the new samples of the example while the profiler is open">Live</button><a class="button small" id="profiler-open" target="_blank" rel="noopener">Open in a new tab</a><button class="button small icon" data-close-panel aria-label="Close">✕</button></div><div class="alloc-columns"><span class="alloc-stats" id="alloc-stats" hidden></span><span class="alloc-stats" id="gpu-stats" hidden></span><span class="alloc-stats" id="draw-stats" hidden></span></div><div class="alloc-note">ⓘ The CPU figures are much higher while the timeline is shown: at each refresh, the example copies the samples of its profiler and writes them as text, in its own memory. Untick Timeline to see what the example itself uses.</div><iframe id="profiler-frame" title="Profiler"></iframe></div>
{files}
{textures}
</div>"#,
            escape(&example.name),
            files = viewer_panel("files", "Files", "Show the new files of the example while the panel is open"),
            textures = viewer_panel("textures", "Textures", "Show the new textures of the example while the panel is open (their pixels: with Reload pixels)"),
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
    let summary = example.summary();
    let description = if summary.is_empty() { format!("An example of {}.", krate.name) } else { summary };
    let path = format!("{}/examples/{}/", krate.name, example.name);
    let image = example_view.has_cover.then(|| format!("{path}{COVER}"));
    let preview = Preview { description: &description, path, image, icon: crate_icon(krate) };
    page(&format!("{} · {} · {}", example.name, krate.name, config::SITE_TITLE), "../../../", "example-page", &preview, &body)
}

/// The button going to the previous or the next example of the crate, in the order of its page. Still there without one, but
/// disabled.
fn example_nav_button(other: Option<&ExampleView<'_>>, next: bool) -> String {
    let (id, direction, arrow) = match next {
        true => ("next-example", "next", "M9 5l7 7-7 7"),
        false => ("previous-example", "previous", "M15 5l-7 7 7 7"),
    };
    let (target, label, disabled) = match other {
        Some(other) => (format!(r#" data-example="{}""#, escape(&other.example.name)), format!("Go to the {direction} example: {}", escape(&other.example.name)), ""),
        None => (String::new(), format!("No {direction} example"), r#" aria-disabled="true""#),
    };
    format!(
        r#"<button class="button reveal nav-example" id="{id}"{target}{disabled} aria-label="{label}"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="{arrow}"/></svg><span class="label">{label}</span></button>"#
    )
}

/// A panel of the dock showing a page made by the example (its files, its textures), see `viewer` in `site.js`.
fn viewer_panel(id: &str, title: &str, live: &str) -> String {
    format!(
        r#"<div class="panel viewer-panel" id="{id}-panel" hidden><div class="panel-split" title="Drag to share the width"></div><div class="panel-head"><span class="panel-title">{title}</span><span class="spacer"></span><button class="button small active" id="{id}-live" title="{live}">Live</button><button class="button small" id="{id}-refresh" title="Ask the example again">Refresh</button><button class="button small" id="{id}-open" title="What the example has now, in a new tab">Open in a new tab</button><button class="button small icon" data-close-panel aria-label="Close">✕</button></div><iframe id="{id}-frame" title="{title}"></iframe></div>"#
    )
}

/// The page that runs an example built for the browser, shown in the example page.
///
/// Shows the title and log, and can pause the example. Browser console examples also get text input and output.
pub fn run_page(example: &Example) -> String {
    let console_style = if example.browser_console() {
        r#"#console-app { position: fixed; inset: 0; display: flex; flex-direction: column; background: #16181d; color: #d8dce4; font: 13px ui-monospace, monospace }
  #paused { z-index: 2 }
  #error { z-index: 3 }
  #console-output { flex: 1; overflow: auto; margin: 0; padding: 16px; white-space: pre-wrap; overflow-wrap: anywhere }
  #console-form { display: flex; gap: 8px; padding: 10px; border-top: 1px solid #3a3f4b }
  #console-input { flex: 1; min-width: 0; padding: 8px; border: 1px solid #3a3f4b; border-radius: 4px; background: #0d0e11; color: inherit; font: inherit }
  #console-form button { padding: 8px 14px; border: 0; border-radius: 4px; background: #7c3aed; color: white; cursor: pointer }"#
    } else {
        ""
    };
    let console_body = if example.browser_console() {
        r#"<div id="console-app"><pre id="console-output" aria-live="polite"></pre><form id="console-form"><input id="console-input" aria-label="Console command" placeholder="run 8, stats, stop, help" autocomplete="off"><button type="submit">Send</button></form></div>"#
    } else {
        ""
    };
    let console_start = if example.browser_console() {
        r#"window.hexga_profiler_html = module.hexga_profiler_html;
      window.hexga_profiler_json = module.hexga_profiler_json;
      const form = document.getElementById("console-form"), input = document.getElementById("console-input");
      form.addEventListener("submit", (event) => {
        event.preventDefault();
        const command = input.value.trim();
        if (!command) { return; }
        console.log(`> ${command}`);
        module.hexga_input(command);
        input.value = "";
        input.focus();
      });
      input.focus();
      setInterval(() => { if (!paused) { module.hexga_tick(); } }, 120);"#
    } else {
        ""
    };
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
  #paused {{ display: none; position: fixed; right: 8px; top: 8px; padding: 4px 10px; font: 600 12px system-ui, sans-serif; letter-spacing: .08em; color: #fff; background: #7c3aed; cursor: pointer; user-select: none }}
  #paused:hover {{ background: #8b4cf6 }}
  body.paused #paused {{ display: block }}
  #error {{ display: none; position: fixed; inset: 0; align-items: center; justify-content: center; flex-direction: column; gap: 12px; padding: 24px; color: #ccc; font: 14px system-ui, sans-serif; text-align: center; background: #181818 }}
  #error img {{ max-width: 80%; max-height: 60%; opacity: .4 }}
  #error code {{ color: #f48771; white-space: pre-wrap; max-width: 90% }}
  {console_style}
</style>
</head>
<body>
  <div id="title"></div>
  <div id="paused" title="Click to resume">PAUSED ▶</div>
  <div id="error"><img src="{COVER}" alt=""><p>This example stopped in the browser.</p><code id="error-message"></code></div>
  {console_body}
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
    const consoleOutput = document.getElementById("console-output");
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
        if (consoleOutput) {{
          consoleOutput.textContent += entry.text + "\n";
          consoleOutput.scrollTop = consoleOutput.scrollHeight;
        }}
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
    // Paused and resized: the held frames are drawn once, at the new size, without the time going on (`performance.now`
    // stays where it was paused). They ask for the next frame, which is held again.
    window.addEventListener("resize", () => {{
      if (!paused || !held.size) return;
      realRequest(() => {{
        const callbacks = [...held.values()];
        held.clear();
        callbacks.forEach((callback) => callback(pausedAt - pausedTotal));
      }});
    }});
    // A click on the label resumes: the page of the example is told, to update its Pause button.
    document.getElementById("paused").addEventListener("click", () => {{
      window.hexgaSetPaused(false);
      window.dispatchEvent(new CustomEvent("hexga-resume"));
    }});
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

    import("./{WASM_JS}").then(async (module) => {{
      await module.default();
      {console_start}
    }}).catch(hexgaFail);
  </script>
</body>
</html>
"#,
        name = escape(&example.name),
        console_style = console_style,
        console_body = console_body,
        console_start = console_start,
    )
}

/// The page that runs a console example in a terminal, shown in the example page (see `console.js`).
///
/// `files`: what it finds on its disk, from the folder of the crate.
pub fn console_page(krate: &Crate, example: &Example, files: &BTreeMap<String, Vec<u8>>) -> String {
    let version = &site().files_version;
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{name}</title>
<style>
  html, body {{ margin: 0; height: 100%; overflow: hidden }}
  body {{ display: flex; flex-direction: column; background: #16181d; color: #d8dce4; font: 14px/1.5 "Cascadia Code", ui-monospace, SFMono-Regular, Consolas, monospace }}
  #terminal {{ flex: 1; min-height: 0; overflow: auto; padding: 14px 16px; white-space: pre-wrap; overflow-wrap: anywhere; font-variant-ligatures: none }}
  #terminal div {{ min-height: 1.5em }}
  #input {{ width: 60%; min-width: 8em; padding: 0 4px; border: 0; border-bottom: 1px solid #a78bfa; outline: none; background: #7c3aed26; color: #fff; font: inherit }}
  #bar {{ flex: none; display: flex; align-items: center; gap: 12px; min-height: 30px; padding: 0 16px; border-top: 1px solid #2b2f38; color: #8b93a3; font: 13px system-ui, sans-serif }}
  .waiting #bar {{ color: #c4a5ff }}
  .failed #bar {{ color: #f48771 }}
  #again {{ padding: 2px 10px; border: 1px solid #7c3aed; border-radius: 4px; background: none; color: #c4a5ff; font: inherit; cursor: pointer }}
  #again:hover {{ background: #7c3aed; color: #fff }}
  #paused {{ display: none; position: fixed; right: 8px; top: 8px; padding: 4px 10px; font: 600 12px system-ui, sans-serif; letter-spacing: .08em; color: #fff; background: #7c3aed; cursor: pointer; user-select: none }}
  #paused:hover {{ background: #8b4cf6 }}
  .paused #paused {{ display: block }}
</style>
</head>
<body>
  <div id="paused" title="Click to resume">PAUSED ▶</div>
  <div id="terminal" aria-live="polite"></div>
  <div id="bar"><span id="status"></span><button id="again" hidden>Run again</button></div>
  <script type="application/json" id="settings">{settings}</script>
  <script src="../../../console.js?v={version}"></script>
</body>
</html>
"#,
        name = escape(&example.name),
        settings = console_settings(&example.name, &krate.rel_dir, version, files),
    )
}

/// What `console.js` reads, as JSON that can be in a `<script>`.
fn console_settings(name: &str, crate_dir: &str, version: &str, files: &BTreeMap<String, Vec<u8>>) -> String {
    let settings = serde_json::json!({ "name": name, "root": "../../../", "wasm": CONSOLE_WASM, "version": version, "crate_dir": crate_dir, "files": files });
    settings.to_string().replace('<', "\\u003c")
}

/// The state of the whole website next to its title (`WIP BETA`, see [`config::SITE_STATUS`]).
fn status_badge() -> String {
    if config::SITE_STATUS.is_empty() { String::new() } else { format!(r#" <span class="badge beta">{}</span>"#, escape(config::SITE_STATUS)) }
}

/// A beta tag for a crate before its `1.0.0`, or with a `-beta` version.
fn beta_badge(version: &str) -> &'static str {
    if version.starts_with("0.") || version.contains("beta") { r#" <span class="badge beta" title="Not stable yet: it can change at any time">beta</span>"# } else { "" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_console_runner_has_input_ticking_and_profiler() {
        let example = Example {
            name: "console".into(),
            src_path: Default::default(),
            rel_src: String::new(),
            required_features: Vec::new(),
            source: "// hexga-website: browser-console".into(),
            doc: String::new(),
        };
        assert!(example.browser_console());
        let page = run_page(&example);
        assert!(page.contains("id=\"console-input\""));
        assert!(page.contains("module.hexga_input(command)"));
        assert!(page.contains("if (!paused) { module.hexga_tick(); }"));
        assert!(page.contains("window.hexga_profiler_html = module.hexga_profiler_html"));
        assert!(page.contains("window.hexga_profiler_json = module.hexga_profiler_json"));
        assert!(page.contains("window.hexgaSetPaused = (pause)"));
    }

    #[test]
    fn a_viewer_panel_has_what_the_site_script_looks_for() {
        let panel = viewer_panel("files", "Files", "live");
        // See `viewer` in `site.js`: the panel, its toggle (in the tools), its buttons and its frame.
        for id in ["files-panel", "files-live", "files-refresh", "files-open", "files-frame"] {
            assert!(panel.contains(&format!(r#"id="{id}""#)), "{id}");
        }
        assert!(panel.contains("data-close-panel") && panel.contains(r#"class="panel-split""#));
        let script = include_str!("site.js");
        assert!(script.contains(r#"viewer("files", { html: "hexga_fs_html""#) && script.contains(r#"viewer("textures", { html: "hexga_texture_packer_html""#));
    }

    #[test]
    fn console_page_files_cannot_close_the_script() {
        let files = BTreeMap::from([("examples/</script>.txt".to_owned(), vec![1, 2])]);
        let settings = console_settings("name", "crates/hexga", "1", &files);
        assert!(!settings.contains('<'));
        let settings: serde_json::Value = serde_json::from_str(&settings).unwrap();
        assert_eq!(settings["files"]["examples/</script>.txt"], serde_json::json!([1, 2]));
    }
}
