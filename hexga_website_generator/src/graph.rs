//! Dependency: the graph of their dependencies, drawn as a svg.
//!
//! Each crate is in a row: the crates it depends on are in the rows below it. Only the dependencies of
//! the libraries are drawn (not the `[dev-dependencies]`), and not the ones already implied by another path
//! (if `a` uses `b` that uses `c`, `a -> c` is not drawn): the graph stays readable.
use crate::markdown::escape;
use crate::workspace::Workspace;
use std::collections::BTreeSet;

const NODE_WIDTH: usize = 128;
const NODE_HEIGHT: usize = 24;
const GAP_X: usize = 10;
const GAP_Y: usize = 34;
const MARGIN: usize = 4;
/// The most crates on a row, to fit the width of the page.
const MAX_PER_ROW: usize = 7;

/// The svg of the graph, with the crate pages at `root` (see `site.js` for its highlighting).
/// With `external`: also the crates outside of the website (`serde`...), linked to crates.io.
pub fn svg(workspace: &Workspace, root: &str, external: bool, hue_style: impl Fn(&str) -> String) -> String {
    struct Node {
        name: String,
        description: String,
        keyword: Option<String>,
        href: String,
        external: bool,
    }
    let mut crates: Vec<Node> = workspace
        .crates
        .iter()
        .map(|krate| Node { name: krate.name.clone(), description: krate.description.clone(), keyword: krate.keywords.first().cloned(), href: format!("{root}{}/", krate.name), external: false })
        .collect();
    if external {
        let names: BTreeSet<&String> = workspace.crates.iter().flat_map(|krate| &krate.external).collect();
        crates.extend(names.into_iter().map(|name| Node { name: name.clone(), description: workspace.external_descriptions.get(name).cloned().filter(|description| !description.is_empty()).unwrap_or_else(|| "outside of this website".into()), keyword: None, href: format!("https://crates.io/crates/{name}"), external: true }));
    }
    let crates = &crates;
    let count = crates.len();
    let index_of = |name: &str| crates.iter().position(|krate| krate.name == name);
    let uses: Vec<Vec<usize>> = (0..count)
        .map(|node| match workspace.crates.get(node) {
            Some(krate) => krate
                .dependencies
                .iter()
                .filter(|dependency| !dependency.dev)
                .map(|dependency| &dependency.name)
                .chain(krate.external.iter().filter(|_| external))
                .filter_map(|name| index_of(name))
                .collect(),
            None => Vec::new(),
        })
        .collect();

    // What each crate uses, directly or not.
    let mut reach: Vec<Option<BTreeSet<usize>>> = vec![None; count];
    fn reach_of(node: usize, uses: &[Vec<usize>], reach: &mut Vec<Option<BTreeSet<usize>>>, visiting: &mut Vec<bool>) -> BTreeSet<usize> {
        if let Some(set) = &reach[node] {
            return set.clone();
        }
        if visiting[node] {
            // A cycle (cargo doesn't allow it between libraries).
            return BTreeSet::new();
        }
        visiting[node] = true;
        let mut set = BTreeSet::new();
        for &used in &uses[node] {
            set.insert(used);
            set.extend(reach_of(used, uses, reach, visiting));
        }
        visiting[node] = false;
        reach[node] = Some(set.clone());
        set
    }
    let mut visiting = vec![false; count];
    let reach: Vec<BTreeSet<usize>> = (0..count).map(|node| reach_of(node, &uses, &mut reach, &mut visiting)).collect();

    // Without the dependencies implied by another one.
    let edges: Vec<(usize, usize)> = (0..count)
        .flat_map(|from| uses[from].iter().map(move |&to| (from, to)))
        .filter(|&(from, to)| !uses[from].iter().any(|&other| other != to && reach[other].contains(&to)))
        .collect();

    // The column of a crate: after all the crates it uses.
    let mut column = vec![usize::MAX; count];
    fn column_of(node: usize, uses: &[Vec<usize>], column: &mut Vec<usize>, depth: usize) -> usize {
        if column[node] != usize::MAX {
            return column[node];
        }
        let value = if depth > uses.len() { 0 } else { uses[node].iter().map(|&used| column_of(used, uses, column, depth + 1) + 1).max().unwrap_or(0) };
        column[node] = value;
        value
    }
    for node in 0..count {
        column_of(node, &uses, &mut column, 0);
    }
    let column_count = column.iter().max().map_or(0, |max| max + 1);
    let mut columns: Vec<Vec<usize>> = vec![Vec::new(); column_count];
    for node in 0..count {
        columns[column[node]].push(node);
    }
    for list in &mut columns {
        list.sort_by(|&a, &b| crates[a].name.cmp(&crates[b].name));
    }

    // Fewer crossings: each crate near the crates it is linked to (the barycenter heuristic), a few times each way.
    let mut row = vec![0.0_f64; count];
    let place = |columns: &Vec<Vec<usize>>, row: &mut Vec<f64>| {
        for list in columns {
            for (position, &node) in list.iter().enumerate() {
                row[node] = position as f64;
            }
        }
    };
    place(&columns, &mut row);
    for pass in 0..8 {
        let order: Vec<usize> = if pass % 2 == 0 { (1..column_count).collect() } else { (0..column_count.saturating_sub(1)).rev().collect() };
        for index in order {
            let mut keyed: Vec<(f64, usize)> = columns[index]
                .iter()
                .map(|&node| {
                    let linked: Vec<usize> = edges
                        .iter()
                        .filter_map(|&(from, to)| if pass % 2 == 0 { (from == node).then_some(to) } else { (to == node).then_some(from) })
                        .collect();
                    let key = if linked.is_empty() { row[node] } else { linked.iter().map(|&other| row[other]).sum::<f64>() / linked.len() as f64 };
                    (key, node)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            columns[index] = keyed.into_iter().map(|(_, node)| node).collect();
            place(&columns, &mut row);
        }
    }

    // The positions: the columns are drawn as rows, the crates used the most at the bottom, each row centered. A column
    // with too many crates is wrapped on several rows: the graph never needs to scroll sideways.
    let rows: Vec<&[usize]> = columns.iter().rev().flat_map(|list| list.chunks(MAX_PER_ROW)).collect();
    let widest = rows.iter().map(|list| list.len()).max().unwrap_or(0);
    let width = widest * (NODE_WIDTH + GAP_X) - GAP_X.min(widest * GAP_X) + 2 * MARGIN;
    let height = rows.len() * (NODE_HEIGHT + GAP_Y) - GAP_Y.min(rows.len() * GAP_Y) + 2 * MARGIN;
    let mut x = vec![0; count];
    let mut y = vec![0; count];
    for (index, list) in rows.iter().enumerate() {
        let offset = (widest - list.len()) * (NODE_WIDTH + GAP_X) / 2;
        for (position, &node) in list.iter().enumerate() {
            x[node] = MARGIN + offset + position * (NODE_WIDTH + GAP_X);
            y[node] = MARGIN + index * (NODE_HEIGHT + GAP_Y);
        }
    }

    let id = if external { "crate-graph-external" } else { "crate-graph" };
    let mut svg = format!(r#"<svg class="graph" id="{id}" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="The dependencies between the crates">"#);
    svg += r#"<g class="graph-edges">"#;
    for &(from, to) in &edges {
        // From the top of the crate used, to the bottom of the crate that uses it.
        let (x1, y1) = (x[to] + NODE_WIDTH / 2, y[to]);
        let (x2, y2) = (x[from] + NODE_WIDTH / 2, y[from] + NODE_HEIGHT);
        let middle = (y1 + y2) / 2;
        svg += &format!(
            r#"<path data-from="{}" data-to="{}" d="M{x1} {y1}C{x1} {middle} {x2} {middle} {x2} {y2}"/>"#,
            escape(&crates[from].name),
            escape(&crates[to].name)
        );
    }
    svg += r#"</g><g class="graph-nodes">"#;
    for (node, krate) in crates.iter().enumerate() {
        let hue = krate.keyword.as_deref().map_or(String::new(), |tag| hue_style(tag));
        let (class, target) = if krate.external { ("graph-node external", r#" target="_blank" rel="noopener""#) } else { ("graph-node", "") };
        svg += &format!(
            r#"<a class="{class}" href="{href}"{target} data-crate="{name}"{hue}><title>{name}: {description}</title><rect x="{x}" y="{y}" width="{NODE_WIDTH}" height="{NODE_HEIGHT}"/><text x="{text_x}" y="{text_y}">{label}</text></a>"#,
            href = escape(&krate.href),
            name = escape(&krate.name),
            description = escape(&krate.description),
            x = x[node],
            y = y[node],
            label = escape(short_name(&krate.name)),
            text_x = x[node] + NODE_WIDTH / 2,
            text_y = y[node] + NODE_HEIGHT / 2 + 4,
        );
    }
    svg += "</g></svg>";
    svg
}

/// The name of a crate without the prefix of all the crates (`hexga_math` → `math`), to keep the graph narrow.
fn short_name(name: &str) -> &str {
    name.strip_prefix(crate::config::CRATE_PREFIX).and_then(|rest| rest.strip_prefix('_')).unwrap_or(name)
}
