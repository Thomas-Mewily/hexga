//! The crates of the workspace and their examples, read with `cargo metadata`.
use crate::Result;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    workspace_root: PathBuf,
}

#[derive(Debug, Deserialize)]
struct Package {
    name: String,
    version: String,
    description: Option<String>,
    manifest_path: PathBuf,
    repository: Option<String>,
    targets: Vec<Target>,
    #[serde(default)]
    keywords: Vec<String>,
    /// `Some([])` for `publish = false`.
    publish: Option<Vec<String>>,
    license: Option<String>,
    #[serde(default)]
    dependencies: Vec<PackageDependency>,
}

#[derive(Debug, Deserialize)]
struct PackageDependency {
    name: String,
    /// `None` for a normal dependency, `dev` or `build`.
    kind: Option<String>,
    #[serde(default)]
    optional: bool,
}

#[derive(Debug, Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
    src_path: PathBuf,
    #[serde(rename = "required-features", default)]
    required_features: Vec<String>,
}

#[derive(Debug)]
pub struct Workspace {
    /// Absolute.
    pub root: PathBuf,
    /// Like `https://github.com/owner/repo`, without a trailing `/`.
    pub repository: String,
    pub crates: Vec<Crate>,
    /// The descriptions of the crates outside of the workspace (`serde`...), by name.
    pub external_descriptions: std::collections::BTreeMap<String, String>,
}

#[derive(Debug)]
pub struct Crate {
    pub name: String,
    pub version: String,
    pub description: String,
    pub keywords: Vec<String>,
    /// From the root of the workspace, with `/`: `crates/hexga_math`.
    pub rel_dir: String,
    /// The folder the crate is in (`crates`, `experimental`...), to group the crates.
    pub group: String,
    pub readme: Option<String>,
    /// `website.md`: shown on the website only.
    pub website: Option<String>,
    /// `icon.png`, next to its readme: shown on its card.
    pub icon: Option<std::path::PathBuf>,
    pub examples: Vec<Example>,
    /// Its public mods, traits, types and functions, for the search.
    pub items: Vec<Item>,
    /// Its lines of Rust code (sources, examples, tests...), without the blank lines and the comments.
    pub loc: usize,
    pub license: Option<String>,
    /// The crates of the website it depends on, sorted by name.
    pub dependencies: Vec<Dependency>,
    /// The crates outside of the website it depends on (`serde`...), without the `[dev-dependencies]`, sorted by name.
    pub external: Vec<String>,
}

/// A dependency of a crate on another crate of the website.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    pub name: String,
    /// Only for its examples, tests and benches (`[dev-dependencies]`).
    pub dev: bool,
    /// Behind a feature.
    pub optional: bool,
}

/// A public mod, trait, type or function of a crate, found in its sources.
#[derive(Debug)]
pub struct Item {
    pub kind: ItemKind,
    pub name: String,
    /// From the root of the workspace, with `/`.
    pub rel_path: String,
    /// Counted from 1.
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Mod,
    Trait,
    /// A struct, an enum, a union, or a type alias.
    Type,
    /// A function, or a method.
    Fn,
}

impl ItemKind {
    /// Its name in the search of the website.
    pub fn search_name(self) -> &'static str {
        match self {
            ItemKind::Mod => "mod",
            ItemKind::Trait => "trait",
            ItemKind::Type => "type",
            ItemKind::Fn => "fn",
        }
    }
}

#[derive(Debug)]
pub struct Example {
    pub name: String,
    /// Absolute, as cargo gives it: identifies the example in the messages of `cargo build`.
    pub src_path: PathBuf,
    /// From the root of the workspace, with `/`.
    pub rel_src: String,
    pub required_features: Vec<String>,
    pub source: String,
    /// The `//!` comment at the top of the source, as markdown.
    pub doc: String,
}

impl Example {
    /// Console examples with a browser entry point opt into the interactive runner.
    pub fn browser_console(&self) -> bool {
        self.source.lines().any(|line| line.trim() == "// hexga-website: browser-console")
    }
}

/// The files next to the examples of a crate, except their code: from its folder, with `/`. On the website, a console example
/// finds them on its disk.
pub fn example_files(root: &Path, krate: &Crate) -> BTreeMap<String, Vec<u8>> {
    fn add(dir: &Path, base: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        for path in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                add(&path, base, files);
            } else if path.extension().is_none_or(|ext| ext != "rs")
                && let Ok(bytes) = std::fs::read(&path)
            {
                files.insert(relative(base, &path), bytes);
            }
        }
    }
    let mut files = BTreeMap::new();
    let dir = root.join(&krate.rel_dir);
    add(&dir.join("examples"), &dir, &mut files);
    files
}

impl Workspace {
    /// The crates shown on the website (see [`config::CRATE_PREFIX`](crate::config::CRATE_PREFIX)), sorted by folder, then by name.
    pub fn load() -> Result<Self> {
        let output = Command::new(cargo()).args(["metadata", "--format-version", "1"]).output()?;
        if !output.status.success() {
            return Err(format!("cargo metadata failed:\n{}", String::from_utf8_lossy(&output.stderr)).into());
        }
        let metadata: Metadata = serde_json::from_slice(&output.stdout)?;
        let root = metadata.workspace_root;
        // With its dependencies (for their descriptions): only the packages of the workspace are its crates.
        let (packages, others): (Vec<&Package>, Vec<&Package>) = metadata.packages.iter().partition(|package| package.manifest_path.starts_with(&root));
        let mut external_descriptions = std::collections::BTreeMap::new();
        for package in others {
            external_descriptions.entry(package.name.clone()).or_insert_with(|| package.description.clone().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" "));
        }

        let repository = packages
            .iter()
            .find_map(|package| package.repository.clone())
            .ok_or("no `repository` in the Cargo.toml of the workspace")?
            .trim_end_matches('/')
            .trim_end_matches(".git")
            .to_owned();

        let mut crates = Vec::new();
        for package in packages.iter().copied().filter(|package| is_shown(package, &root)) {
            crates.push(Crate::new(package, &root)?);
        }
        crates.sort_by(|a, b| a.rel_dir.cmp(&b.rel_dir));

        // Only the dependencies on the crates of the website.
        let shown: Vec<String> = crates.iter().map(|krate| krate.name.clone()).collect();
        for krate in &mut crates {
            krate.external = krate.dependencies.iter().filter(|dependency| !dependency.dev && !shown.contains(&dependency.name)).map(|dependency| dependency.name.clone()).collect();
            krate.dependencies.retain(|dependency| shown.contains(&dependency.name) && dependency.name != krate.name);
        }
        Ok(Self { root, repository, crates, external_descriptions })
    }

    /// The crates that depend on this one, with how (see [`Dependency`]), sorted by name.
    pub fn dependents(&self, name: &str) -> Vec<(&Crate, &Dependency)> {
        self.crates.iter().filter_map(|krate| krate.dependencies.iter().find(|dependency| dependency.name == name).map(|dependency| (krate, dependency))).collect()
    }

    pub fn get(&self, name: &str) -> Option<&Crate> {
        self.crates.iter().find(|krate| krate.name == name)
    }

    /// Where the website is served, with a trailing `/` (see [`config::SITE_URL`](crate::config::SITE_URL)).
    pub fn pages_url(&self) -> String {
        if let Some(url) = crate::config::SITE_URL {
            return format!("{}/", url.trim_end_matches('/'));
        }
        match self.repository.strip_prefix("https://github.com/").and_then(|path| path.split_once('/')) {
            Some((owner, repo)) => format!("https://{}.github.io/{repo}/", owner.to_lowercase()),
            None => format!("{}/", self.repository),
        }
    }

    /// The url of a file or folder of the repository on its website.
    pub fn source_url(&self, rel_path: &str) -> String {
        format!("{}/blob/{}/{}", self.repository, crate::config::BRANCH, rel_path)
    }

    /// The url to download a file of the repository (for an image).
    pub fn raw_url(&self, rel_path: &str) -> String {
        match self.repository.strip_prefix("https://github.com/") {
            Some(repo) => format!("https://raw.githubusercontent.com/{repo}/{}/{rel_path}", crate::config::BRANCH),
            None => format!("{}?raw=true", self.source_url(rel_path)),
        }
    }
}

/// A crate of [`config::CRATE_PREFIX`](crate::config::CRATE_PREFIX), that can be published, and outside of
/// [`config::IGNORED_FOLDERS`](crate::config::IGNORED_FOLDERS).
fn is_shown(package: &Package, root: &Path) -> bool {
    use crate::config::{CRATE_PREFIX, IGNORED_FOLDERS};
    let prefixed = package.name == CRATE_PREFIX || package.name.starts_with(&format!("{CRATE_PREFIX}_"));
    let publishable = package.publish.as_ref().is_none_or(|registries| !registries.is_empty());
    let folder = package.manifest_path.strip_prefix(root).ok().and_then(|path| path.components().next()).map(|folder| folder.as_os_str().to_string_lossy().into_owned());
    let ignored = folder.is_some_and(|folder| IGNORED_FOLDERS.contains(&folder.as_str()));
    prefixed && publishable && !ignored
}

impl Crate {
    fn new(package: &Package, root: &Path) -> Result<Self> {
        let dir = package.manifest_path.parent().ok_or("a manifest has no folder")?;
        let rel_dir = relative(root, dir);
        let group = rel_dir.split('/').next().filter(|_| rel_dir.contains('/')).unwrap_or("Crates");
        let mut group: Vec<char> = group.replace('_', " ").chars().collect();
        if let Some(first) = group.first_mut() {
            *first = first.to_ascii_uppercase();
        }

        let mut examples = Vec::new();
        for target in package.targets.iter().filter(|target| target.kind.iter().any(|kind| kind == "example")) {
            let source = std::fs::read_to_string(&target.src_path)?;
            examples.push(Example {
                name: target.name.clone(),
                src_path: target.src_path.clone(),
                rel_src: relative(root, &target.src_path),
                required_features: target.required_features.clone(),
                doc: module_doc(&source),
                source,
            });
        }
        examples.sort_by(|a, b| a.rel_src.cmp(&b.rel_src));

        Ok(Self {
            name: package.name.clone(),
            version: package.version.clone(),
            description: package.description.clone().unwrap_or_default(),
            keywords: package.keywords.clone(),
            group: group.into_iter().collect(),
            readme: read_file_ignoring_case(dir, "readme.md"),
            website: read_file_ignoring_case(dir, "website.md"),
            icon: Some(dir.join("icon.png")).filter(|icon| icon.is_file()),
            items: public_items(root, &dir.join("src")),
            license: package.license.clone(),
            dependencies: {
                let mut dependencies: Vec<Dependency> = Vec::new();
                for dependency in package.dependencies.iter().filter(|dependency| dependency.kind.as_deref() != Some("build")) {
                    let dev = dependency.kind.as_deref() == Some("dev");
                    // A crate can be a dependency and a dev-dependency: the dependency is enough.
                    match dependencies.iter_mut().find(|other| other.name == dependency.name) {
                        Some(other) => {
                            other.dev &= dev;
                            other.optional &= dependency.optional;
                        }
                        None => dependencies.push(Dependency { name: dependency.name.clone(), dev, optional: dependency.optional }),
                    }
                }
                dependencies.sort_by(|a, b| a.name.cmp(&b.name));
                dependencies
            },
            external: Vec::new(),
            loc: rust_files(dir).iter().filter_map(|file| std::fs::read_to_string(file).ok()).map(|source| lines_of_code(&source)).sum(),
            rel_dir,
            examples,
        })
    }
}

impl Example {
    /// The command to run it on a computer.
    pub fn cargo_run(&self, krate: &Crate) -> String {
        let mut command = format!("cargo run -p {} --example {}", krate.name, self.name);
        if !self.required_features.is_empty() {
            command += &format!(" --features {}", self.required_features.join(","));
        }
        command
    }

    /// The first paragraph of its documentation, as plain text.
    pub fn summary(&self) -> String {
        let paragraph: Vec<&str> = self.doc.lines().map(str::trim).skip_while(|line| line.is_empty()).take_while(|line| !line.is_empty()).collect();
        plain_text(&paragraph.join(" "))
    }
}

/// `cargo`, the one running this program when it is run with `cargo run`.
pub fn cargo() -> std::ffi::OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

/// `path` from `root`, with `/`.
fn relative(root: &Path, path: &Path) -> String {
    let path = path.strip_prefix(root).unwrap_or(path);
    path.components().map(|component| component.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

/// The file of this name in `dir`, whatever its case (`README.md`, `readme.md`...).
fn read_file_ignoring_case(dir: &Path, name: &str) -> Option<String> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(name) && entry.path().is_file())
        .and_then(|entry| std::fs::read_to_string(entry.path()).ok())
}

/// The `//!` lines at the top of a source file, without the `//!`.
fn module_doc(source: &str) -> String {
    let mut doc = String::new();
    for line in source.lines().map(str::trim_start) {
        let Some(text) = line.strip_prefix("//!") else {
            if line.is_empty() || line.starts_with("#![") {
                continue;
            }
            break;
        };
        doc += text.strip_prefix(' ').unwrap_or(text);
        doc.push('\n');
    }
    doc
}

/// The source without its `//!` comment at the top (see [`module_doc`]), and the blank lines after it: the website
/// already shows it as markdown. The `#![...]` attributes are kept.
pub fn source_without_module_doc(source: &str) -> String {
    let mut kept = Vec::new();
    let mut in_doc = true;
    for line in source.lines() {
        let trimmed = line.trim_start();
        if in_doc {
            if trimmed.starts_with("//!") || trimmed.is_empty() {
                continue;
            }
            if !trimmed.starts_with("#![") {
                in_doc = false;
            }
        }
        kept.push(line);
    }
    let mut result = kept.join("\n");
    if source.ends_with('\n') {
        result.push('\n');
    }
    result
}

/// Markdown as plain text: without the code marks and the links (`[text](url)` and `[`Item`]` keep their text).
fn plain_text(markdown: &str) -> String {
    let mut text = String::new();
    let mut chars = markdown.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '`' | '[' | '*' => {}
            ']' if chars.peek() == Some(&'(') => {
                for c in chars.by_ref() {
                    if c == ')' {
                        break;
                    }
                }
            }
            ']' => {}
            c => text.push(c),
        }
    }
    text
}

/// Without what can come between `pub` and the keyword of an item: `const fn`, `async fn`, `unsafe trait`, `extern "C" fn`...
fn without_qualifiers(mut declaration: &str) -> &str {
    loop {
        let before = declaration;
        for qualifier in ["const ", "async ", "unsafe ", "auto ", "default "] {
            if let Some(rest) = declaration.strip_prefix(qualifier)
                // `pub const NAME: T` is a constant, not a qualifier.
                && (qualifier != "const " || rest.starts_with("fn ") || rest.starts_with("unsafe ") || rest.starts_with("async ") || rest.starts_with("extern "))
            {
                declaration = rest;
            }
        }
        if let Some(rest) = declaration.strip_prefix("extern ") {
            // The ABI: `extern "C" fn`.
            declaration = rest.strip_prefix('"').and_then(|rest| rest.split_once("\" ")).map_or(rest, |(_, rest)| rest);
        }
        if declaration == before {
            return declaration;
        }
    }
}

/// The public mods, traits, types and functions declared in the `.rs` files of `dir` (and its folders), in the order found.
///
/// Read line by line, without parsing: only the `pub` items (not `pub(crate)`...) declared at the start of a line,
/// and the methods of the `pub trait`s.
fn public_items(root: &Path, dir: &Path) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    for file in rust_files(dir) {
        let Ok(source) = std::fs::read_to_string(&file) else {
            continue;
        };
        let rel_path = relative(root, &file);
        // Inside the body of a `pub trait`: the line that ends it (its `}`, at its indentation). Its methods are public.
        let mut trait_end: Option<String> = None;
        for (index, line) in source.lines().enumerate() {
            if trait_end.as_deref() == Some(line.trim_end()) {
                trait_end = None;
                continue;
            }
            let trimmed = line.trim_start();
            let declaration = match trimmed.strip_prefix("pub ") {
                Some(declaration) => declaration,
                None if trait_end.is_some() && without_qualifiers(trimmed).starts_with("fn ") => trimmed,
                None => continue,
            };
            let declaration = without_qualifiers(declaration);
            let is_trait_with_body = declaration.starts_with("trait ") && !line.trim_end().ends_with(';') && !line.trim_end().ends_with('}');
            if is_trait_with_body && trait_end.is_none() {
                trait_end = Some(format!("{}}}", &line[..line.len() - trimmed.len()]));
            }
            let (kind, rest) = if let Some(rest) = declaration.strip_prefix("mod ") {
                (ItemKind::Mod, rest)
            } else if let Some(rest) = declaration.strip_prefix("trait ") {
                (ItemKind::Trait, rest)
            } else if let Some(rest) = ["struct ", "enum ", "union ", "type "].iter().find_map(|keyword| declaration.strip_prefix(keyword)) {
                (ItemKind::Type, rest)
            } else if let Some(rest) = declaration.strip_prefix("fn ") {
                (ItemKind::Fn, rest)
            } else {
                continue;
            };
            let name: String = rest.trim_start().chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let duplicate = items.iter().any(|item| item.kind == kind && item.name == name);
            if !name.is_empty() && !duplicate {
                items.push(Item { kind, name, rel_path: rel_path.clone(), line: index + 1 });
            }
        }
    }
    items
}

/// The `.rs` files of `dir` and its folders, sorted, without the build outputs (`target`) and the hidden folders.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if path.is_dir() {
                if name != "target" && !name.starts_with('.') {
                    folders.push(path);
                }
            } else if name.ends_with(".rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// The lines of code of a Rust source: without the blank lines and the comments (`//`, `/* */` on their own lines).
fn lines_of_code(source: &str) -> usize {
    let mut in_block_comment = false;
    let mut count = 0;
    for line in source.lines().map(str::trim) {
        if in_block_comment {
            in_block_comment = !line.contains("*/");
            continue;
        }
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line.starts_with("/*") {
            in_block_comment = !line.contains("*/");
            continue;
        }
        count += 1;
    }
    count
}

/// Like `842`, `1.2K`, `12K`, `1.5M`.
pub fn format_count(count: usize) -> String {
    let short = |value: f64, unit: &str| if value < 9.95 { format!("{value:.1}{unit}") } else { format!("{value:.0}{unit}") };
    match count {
        0..1000 => count.to_string(),
        1000..999_500 => short(count as f64 / 1e3, "K"),
        _ => short(count as f64 / 1e6, "M"),
    }
}
