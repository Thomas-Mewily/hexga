//! Markdown to html, with the relative links of the repository made absolute.
use crate::workspace::Workspace;
use pulldown_cmark::{CowStr, Event, Options, Parser, Tag};

/// How to rewrite the links of a markdown file.
pub struct Links<'a> {
    pub workspace: &'a Workspace,
    /// The folder of the markdown file, from the root of the workspace, with `/`.
    pub base_dir: &'a str,
    /// A link to a file of the repository that has a page on the website (like an example): its url from the current page.
    pub local: &'a dyn Fn(&str) -> Option<String>,
}

pub fn to_html(markdown: &str, links: &Links<'_>) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES | Options::ENABLE_GFM;
    let events = Parser::new_ext(markdown, options).map(|event| match event {
        Event::Start(Tag::Link { link_type, dest_url, title, id }) => Event::Start(Tag::Link {
            link_type,
            dest_url: links.rewrite(&dest_url, false).into(),
            title,
            id,
        }),
        Event::Start(Tag::Image { link_type, dest_url, title, id }) => Event::Start(Tag::Image {
            link_type,
            dest_url: links.rewrite(&dest_url, true).into(),
            title,
            id,
        }),
        Event::Html(html) => Event::Html(CowStr::from(links.rewrite_html(&html))),
        Event::InlineHtml(html) => Event::InlineHtml(CowStr::from(links.rewrite_html(&html))),
        event => event,
    });
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events);
    html
}

impl Links<'_> {
    /// `image`: the url is downloaded (not a page).
    fn rewrite(&self, url: &str, image: bool) -> String {
        let is_absolute = url.contains("://") || url.starts_with('#') || url.starts_with("mailto:") || url.starts_with("data:");
        if is_absolute || url.is_empty() {
            return url.to_owned();
        }
        // An intra doc link of rustdoc: `[Asset](hexga_asset::Asset)`.
        if url.contains("::") && !url.contains('/') {
            let crate_name = url.split("::").next().unwrap_or_default();
            let item = url.rsplit("::").next().unwrap_or_default();
            return format!("https://docs.rs/{crate_name}/latest/{}/?search={item}", crate_name.replace('-', "_"));
        }

        let end = url.find(['#', '?']).unwrap_or(url.len());
        let (path, suffix) = url.split_at(end);
        let path = match path.strip_prefix('/') {
            Some(from_root) => normalize(from_root),
            None => normalize(&format!("{}/{path}", self.base_dir)),
        };
        if !image && let Some(local) = (self.local)(&path) {
            return local;
        }
        if image { self.workspace.raw_url(&path) } else { self.workspace.source_url(&path) + suffix }
    }

    /// The `src="..."` and `href="..."` of raw html.
    fn rewrite_html(&self, html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut rest = html;
        while let Some((attribute, start)) = ["src=\"", "href=\""].iter().filter_map(|attribute| rest.find(attribute).map(|index| (*attribute, index))).min_by_key(|(_, index)| *index) {
            let value_start = start + attribute.len();
            let Some(value_len) = rest[value_start..].find('"') else {
                break;
            };
            out += &rest[..value_start];
            out += &self.rewrite(&rest[value_start..value_start + value_len], attribute == "src=\"");
            rest = &rest[value_start + value_len..];
        }
        out + rest
    }
}

/// Removes the `.` and `..` of a path with `/`.
fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// Escapes the text for html (also inside an attribute).
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            '\'' => out += "&#39;",
            c => out.push(c),
        }
    }
    out
}
