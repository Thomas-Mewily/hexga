Run from the workspace root to generate one SVG for the workspace. Each labeled cluster contains the symbols from one crate. The graph includes library, proc-macro, and binary targets with default features and all visibility levels. Test, example, and benchmark targets are excluded.

The command uses Python 3 to combine the DOT graphs because `cargo-modules` analyzes one target at a time. The layout packs crates into separate blocks and places edges behind nodes. Graphviz needs its `neato` layout plugin, available on Ubuntu as `libgvplugin-neato-layout8`. The full graph can produce a large SVG.

```bash
(
  set -e
  graph_dir="$(mktemp -d)"
  trap 'rm -rf -- "$graph_dir"' EXIT
  python3 - "$graph_dir/workspace.dot" <<'PYTHON'
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--no-deps"], text=True
))
members = set(metadata["workspace_members"])
nodes = {}
edges = set()
node_pattern = re.compile(r'^\s*"([^"]+)" \[label="([^"|]+)\|.*// "[^"]+" node$')
edge_pattern = re.compile(r'^\s*"([^"]+)" -> "([^"]+)" \[label="(owns|uses)"')

for package in metadata["packages"]:
    if package["id"] not in members:
        continue
    for target in package["targets"]:
        kinds = set(target["kind"])
        if kinds & {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}:
            selector = ["--lib"]
        elif "bin" in kinds:
            selector = ["--bin", target["name"]]
        else:
            continue
        command = ["cargo", "modules", "dependencies", "-p", package["name"],
                   *selector, "--layout", "fdp"]
        print(f'Analyzing {package["name"]} ({target["name"]})', file=sys.stderr)
        graph = subprocess.check_output(command, text=True)
        for line in graph.splitlines():
            node = node_pattern.match(line)
            if node:
                name, kind = node.groups()
                if name not in nodes or not kind.startswith("external "):
                    nodes[name] = line.strip()
            edge = edge_pattern.match(line)
            if edge:
                edges.add(edge.groups())

groups = defaultdict(list)
for name, declaration in sorted(nodes.items()):
    groups[name.partition("::")[0]].append(declaration)
palette = ["#dbeafe", "#dcfce7", "#fef3c7", "#fce7f3", "#ede9fe",
           "#cffafe", "#ffedd5", "#ecfccb", "#e0e7ff", "#fee2e2"]
lines = [
    "digraph {",
    'graph [layout=fdp, overlap=false, sep="+12", outputorder=edgesfirst,'
    ' splines=line, bgcolor="white", label="hexga workspace", labelloc=t, fontsize=28];',
    'node [shape=record, style=filled, fontname="monospace", fontsize=10, color="#475569"];',
    "edge [arrowsize=.45];",
]
for index, (crate, declarations) in enumerate(sorted(groups.items())):
    color = palette[index % len(palette)]
    lines.append(f'subgraph cluster_{index} {{ label={json.dumps(crate)}; '
                 f'style="rounded,filled"; fillcolor="{color}70"; color="{color}"; fontsize=24; margin=18;')
    for declaration in declarations:
        lines.append(re.sub(r'fillcolor="#[0-9a-fA-F]+"', f'fillcolor="{color}"', declaration))
    lines.append("}")
for origin, target, relation in sorted(edges):
    if origin not in nodes or target not in nodes:
        raise ValueError(f"Edge references an undeclared node: {origin} -> {target}")
    style = 'color="#33415580"' if relation == "owns" else 'style=dashed,color="#64748b45"'
    lines.append(f'{json.dumps(origin)} -> {json.dumps(target)} [{style}];')
lines.append("}")
Path(sys.argv[1]).write_text("\n".join(lines))
PYTHON
  python3 - "$graph_dir/workspace.dot" "$graph_dir/layout.dot" <<'PYTHON'
from math import ceil, sqrt
from pathlib import Path
import re
import sys

source = Path(sys.argv[1]).read_text()
groups = list(re.finditer(r'^(subgraph cluster_[^\n]*)\n(.*?)\n^}', source, re.M | re.S))
boxes = []
for group in groups:
    declarations = group[2].splitlines()
    max_label = max(len(line.split('|', 1)[-1].split('"', 1)[0]) for line in declarations)
    step_x, step_y = max(130, 7 * max_label + 32), 52
    columns = max(1, ceil(sqrt(len(declarations) * step_y / step_x)))
    width = columns * step_x + 36
    height = ceil(len(declarations) / columns) * step_y + 65
    boxes.append((group, declarations, step_x, step_y, columns, width, height))

shelf_width = sqrt(sum(width * height for *_, width, height in boxes)) * 1.4
x = y = row_height = 0
parts = {}
for group, declarations, step_x, step_y, columns, width, height in sorted(boxes, key=lambda box: -box[-1]):
    if x and x + width > shelf_width:
        x, y, row_height = 0, y + row_height + 56, 0
    header = group[1] + f' bb="{x},{y},{x+width},{y+height}"; lp="{x+width/2},{y+height-18}";'
    placed = [header]
    for index, declaration in enumerate(declarations):
        px = x + 18 + (index % columns + .5) * step_x
        py = y + height - 58 - (index // columns) * step_y
        placed.append(declaration.replace(']; //', f', pos="{px},{py}!"]; //', 1))
    parts[group.start()] = "\n".join(placed + ["}"])
    x += width + 56
    row_height = max(row_height, height)

result = []
cursor = 0
for group in groups:
    result.extend((source[cursor:group.start()], parts[group.start()]))
    cursor = group.end()
result.append(source[cursor:])
Path(sys.argv[2]).write_text("".join(result).replace("layout=fdp", "layout=nop2").replace("overlap=false", "overlap=true"))
PYTHON
  neato -n2 -Tsvg "$graph_dir/layout.dot" -o hexga-workspace.svg
)
```
