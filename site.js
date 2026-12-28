// Shared by all the pages: theme, search, copy buttons, code colors, the popup of the examples, and the actions of an example page.

/// Shows a page in a frame without adding it to the history: Back must not go through the pages of the frames.
const replaceFrame = (frame, url) => {
  try {
    frame.contentWindow.location.replace(url);
  } catch {
    frame.src = url; // Another origin (a page opened from the disk).
  }
};

const escapeHtml = (text) => text.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

// --- Theme: dark or light, the same for all the pages (and the example opened in a popup) ---
{
  const button = document.getElementById("theme-toggle");
  const apply = (theme) => {
    document.documentElement.dataset.theme = theme;
    if (button) button.textContent = theme === "dark" ? "☀" : "☾";
  };
  apply(localStorage.getItem("hexga-theme") ?? "dark");
  button?.addEventListener("click", () => {
    const theme = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
    localStorage.setItem("hexga-theme", theme);
    apply(theme);
  });
  // Changed in another page (the crate page, around the popup).
  addEventListener("storage", (event) => event.key === "hexga-theme" && apply(event.newValue ?? "dark"));
}

// --- Search: crates, examples, mods, traits, types. Each kind can be filtered out. ---
{
  const search = document.getElementById("search");
  if (search && window.HEXGA_SEARCH) {
    const input = document.getElementById("search-input");
    const panel = document.getElementById("search-panel");
    const filters = document.getElementById("search-filters");
    const results = document.getElementById("search-results");
    const root = document.body.dataset.root ?? "";
    const kinds = [
      ["crate", "Crates"],
      ["example", "Examples"],
      ["mod", "Mods"],
      ["trait", "Traits"],
      ["type", "Types"],
      ["fn", "Functions"],
    ];
    const labels = Object.fromEntries(kinds);
    const enabled = new Set(kinds.map(([kind]) => kind));
    const MAX_RESULTS = 80;
    let shown = [];
    let selected = 0;

    const buttons = kinds.map(([kind, label]) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = `filter kind-${kind} active`;
      button.innerHTML = `<span class="check"></span>${label}<span class="count"></span>`;
      // Keeps the focus in the search.
      button.addEventListener("mousedown", (event) => event.preventDefault());
      button.addEventListener("click", () => {
        enabled.has(kind) ? enabled.delete(kind) : enabled.add(kind);
        button.classList.toggle("active", enabled.has(kind));
        update();
      });
      filters.append(button);
      return [kind, button];
    });

    // Case sensitive or not (kept between pages): a check after the kinds.
    let caseSensitive = localStorage.getItem("hexga-search-case") === "1";
    const fold = (text) => (caseSensitive ? text : text.toLowerCase());
    const caseButton = document.createElement("button");
    caseButton.type = "button";
    caseButton.className = "filter filter-case" + (caseSensitive ? " active" : "");
    caseButton.title = "Match the upper and lower case letters";
    caseButton.innerHTML = `<span class="check"></span>Case sensitive`;
    caseButton.addEventListener("mousedown", (event) => event.preventDefault());
    caseButton.addEventListener("click", () => {
      caseSensitive = !caseSensitive;
      caseButton.classList.toggle("active", caseSensitive);
      localStorage.setItem("hexga-search-case", caseSensitive ? "1" : "0");
      update();
    });
    filters.append(caseButton);

    // Lower is better, -1: no match.
    const score = (name, query) => {
      const lower = fold(name);
      if (lower === query) return 0;
      if (lower.startsWith(query)) return 1;
      const index = lower.indexOf(query);
      if (index < 0) return -1;
      // At the start of a word: `snake_case`, or `CamelCase`.
      const wordStart = name[index - 1] === "_" || (name[index] !== name[index].toLowerCase() && name[index - 1] === name[index - 1].toLowerCase());
      return wordStart ? 2 : 3;
    };
    const urlOf = (url) => (/^https?:/.test(url) ? url : root + url);
    const highlight = (name, query) => {
      const index = fold(name).indexOf(query);
      if (!query || index < 0) return escapeHtml(name);
      return escapeHtml(name.slice(0, index)) + "<mark>" + escapeHtml(name.slice(index, index + query.length)) + "</mark>" + escapeHtml(name.slice(index + query.length));
    };

    const select = (index) => {
      selected = Math.max(0, Math.min(index, shown.length - 1));
      results.querySelectorAll(".result").forEach((result, i) => result.classList.toggle("selected", i === selected));
      results.querySelector(".result.selected")?.scrollIntoView({ block: "nearest" });
    };

    const update = () => {
      const query = fold(input.value.trim());
      const counts = {};
      const matches = [];
      if (query) {
        for (const entry of HEXGA_SEARCH) {
          const value = score(entry[1], query);
          if (value < 0) continue;
          counts[entry[0]] = (counts[entry[0]] ?? 0) + 1;
          if (enabled.has(entry[0])) matches.push([value, entry]);
        }
      }
      for (const [kind, button] of buttons) button.querySelector(".count").textContent = query ? counts[kind] ?? 0 : "";
      matches.sort((a, b) => a[0] - b[0] || a[1][1].length - b[1][1].length || a[1][1].localeCompare(b[1][1]));
      shown = matches.slice(0, MAX_RESULTS).map(([, entry]) => entry);

      if (!query) {
        results.innerHTML = `<div class="search-hint">Type the name of a crate, an example, a mod, a trait or a type.</div>`;
      } else if (shown.length === 0) {
        results.innerHTML = `<div class="search-hint">Nothing found${enabled.size < kinds.length ? " in the kinds ticked" : ""}.</div>`;
      } else {
        results.innerHTML = shown
          .map(([kind, name, krate, url, detail]) => {
            const external = /^https?:/.test(url);
            const where = [krate, detail].filter(Boolean).map(escapeHtml).join(" · ");
            return `<a class="result" href="${escapeHtml(urlOf(url))}" target="${external ? "_blank" : "_top"}"${external ? ' rel="noopener"' : ""}>` + `<span class="kind kind-${kind}">${labels[kind].replace(/s$/, "")}</span>` + `<span class="name">${highlight(name, query)}</span>` + `<span class="where">${where}</span></a>`;
          })
          .join("");
        if (matches.length > MAX_RESULTS) results.insertAdjacentHTML("beforeend", `<div class="search-hint">${matches.length - MAX_RESULTS} more: type more of the name.</div>`);
      }
      select(0);
    };

    const open = () => {
      panel.hidden = false;
      update();
    };
    const close = () => (panel.hidden = true);
    input.addEventListener("focus", open);
    input.addEventListener("input", open);
    input.addEventListener("keydown", (event) => {
      if (event.key === "ArrowDown") select(selected + 1);
      else if (event.key === "ArrowUp") select(selected - 1);
      else if (event.key === "Enter") results.querySelectorAll(".result")[selected]?.click();
      else if (event.key === "Escape") {
        input.value ? (input.value = "") : input.blur();
        input.value ? update() : close();
      } else return;
      event.preventDefault();
      // Escape in the search doesn't close the example.
      event.stopPropagation();
    });
    addEventListener("pointerdown", (event) => !search.contains(event.target) && close());
    addEventListener("keydown", (event) => {
      const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName);
      if ((event.key === "/" && !typing) || (event.key === "k" && (event.ctrlKey || event.metaKey))) {
        event.preventDefault();
        input.focus();
        input.select();
      }
    });
  }
}

// --- Index: only the crates of a tag, with `?tag=<tag>` ---
{
  const filter = document.getElementById("tag-filter");
  const tag = new URLSearchParams(location.search).get("tag");
  if (filter && tag) {
    let count = 0;
    for (const grid of document.querySelectorAll(".grid.sortable")) {
      let shown = 0;
      for (const card of grid.children) {
        const has = card.dataset.tags.split("|").includes(tag);
        card.hidden = !has;
        shown += has;
      }
      // A group without a crate of the tag is hidden, with its title.
      grid.hidden = shown === 0;
      const fold = grid.closest("details.fold");
      if (fold) fold.hidden = shown === 0;
      count += shown;
    }
    document.getElementById("tag-filter-name").textContent = tag;
    document.getElementById("tag-filter-count").textContent = `${count} crate${count === 1 ? "" : "s"}`;
    filter.hidden = false;
  }
}

// --- Crate page: a click on a tag shows the other crates of this tag ---
document.querySelectorAll("button.tag[data-tag]").forEach((button) =>
  button.addEventListener("click", () => {
    const panel = [...document.querySelectorAll("[data-tag-panel]")].find((panel) => panel.dataset.tagPanel === button.dataset.tag);
    const show = panel.hidden;
    document.querySelectorAll("[data-tag-panel]").forEach((other) => (other.hidden = true));
    document.querySelectorAll("button.tag[data-tag]").forEach((other) => other.classList.remove("active"));
    panel.hidden = !show;
    button.classList.toggle("active", show);
  })
);

// --- Index: sort the crates by examples (by default), lines of code (with the crates they use or not), name or randomly ---
{
  const bar = document.getElementById("sort-bar");
  if (bar) {
    let key = "examples";
    let descending = true;
    const direction = document.getElementById("sort-direction");
    const sort = () => {
      const byName = (a, b) => a.dataset.name.localeCompare(b.dataset.name);
      const compare = (a, b) => (key === "name" ? byName(a, b) : a.dataset[key] - b.dataset[key]);
      // The ties from A to Z, in both directions (like the order of the page).
      for (const grid of document.querySelectorAll(".grid.sortable")) {
        const cards = [...grid.children].sort((a, b) => (descending ? -compare(a, b) : compare(a, b)) || byName(a, b));
        grid.append(...cards);
      }
      bar.querySelectorAll("[data-sort]").forEach((button) => button.classList.toggle("active", button.dataset.sort === key));
      direction.textContent = descending ? "↓ Descending" : "↑ Ascending";
    };
    bar.querySelectorAll("[data-sort]").forEach((button) =>
      button.addEventListener("click", () => {
        // A new key starts with its natural order: the biggest first, or A to Z.
        if (button.dataset.sort !== key) descending = button.dataset.sort !== "name";
        key = button.dataset.sort;
        // Random: a new order on every click.
        if (key === "random") document.querySelectorAll(".grid.sortable > *").forEach((card) => (card.dataset.random = Math.random()));
        sort();
      })
    );
    direction.addEventListener("click", () => {
      descending = !descending;
      sort();
    });
  }
}

// --- Index: the gallery of the examples, filtered by kind (`data-kinds`) and by a text on their name and crate, sorted by release date ---
{
  const grid = document.getElementById("gallery-grid");
  if (grid) {
    const search = document.getElementById("gallery-search");
    const empty = document.getElementById("gallery-empty");
    const buttons = document.querySelectorAll("[data-gallery]");
    let kind = "all";
    const filter = () => {
      const words = search.value.toLowerCase().split(/\s+/).filter(Boolean);
      let shown = 0;
      for (const card of grid.children) {
        const show = (kind === "all" || card.dataset.kinds.split(" ").includes(kind)) && words.every((word) => card.dataset.search.includes(word));
        card.hidden = !show;
        shown += show;
      }
      empty.hidden = shown > 0;
      buttons.forEach((button) => button.classList.toggle("active", button.dataset.gallery === kind));
    };
    buttons.forEach((button) => button.addEventListener("click", () => ((kind = button.dataset.gallery), filter())));
    search.addEventListener("input", filter);
    // Kept by the browser when coming back to the page.
    filter();

    // The examples released together stay in the order of the page. The date is only shown when sorting by it.
    const cards = [...grid.children];
    const added = (card) => (card.dataset.added ? Number(card.dataset.added) : Number.MAX_SAFE_INTEGER);
    const sorts = document.querySelectorAll("[data-gallery-sort]");
    sorts.forEach((button) =>
      button.addEventListener("click", () => {
        const order = button.dataset.gallerySort;
        const direction = { newest: -1, oldest: 1 }[order] ?? 0;
        grid.append(...[...cards].sort((a, b) => direction * (added(a) - added(b))));
        grid.classList.toggle("dated", direction !== 0);
        sorts.forEach((other) => other.classList.toggle("active", other === button));
      })
    );
  }
}

document.querySelectorAll("[data-copy]").forEach((button) =>
  button.addEventListener("click", async () => {
    await navigator.clipboard.writeText(button.dataset.copy);
    const text = button.textContent;
    button.textContent = "Copied";
    setTimeout(() => (button.textContent = text), 1200);
  })
);

// --- Index: the graph of the crates. Pointing at a crate shows what it uses and what uses it, directly or not ---
const setupGraph = (graph) => {
  const paths = [...graph.querySelectorAll(".graph-edges path")];
  const nodes = [...graph.querySelectorAll(".graph-node")];
  const uses = new Map();
  const usedBy = new Map();
  const add = (map, key, value) => { if (!map.has(key)) map.set(key, []); map.get(key).push(value); };
  for (const path of paths) {
    add(uses, path.dataset.from, path.dataset.to);
    add(usedBy, path.dataset.to, path.dataset.from);
  }
  const closure = (start, map) => {
    const seen = new Set();
    const stack = [start];
    while (stack.length) {
      for (const next of map.get(stack.pop()) ?? []) {
        if (!seen.has(next)) { seen.add(next); stack.push(next); }
      }
    }
    return seen;
  };
  const marks = ["on", "current", "dep", "dependent", "uses", "used"];
  const clear = () => {
    graph.classList.remove("focus");
    for (const element of [...nodes, ...paths]) element.classList.remove(...marks);
  };
  const focus = name => {
    clear();
    const deps = closure(name, uses);
    const dependents = closure(name, usedBy);
    graph.classList.add("focus");
    for (const node of nodes) {
      const other = node.dataset.crate;
      if (other === name) node.classList.add("on", "current");
      else if (deps.has(other)) node.classList.add("on", "dep");
      else if (dependents.has(other)) node.classList.add("on", "dependent");
    }
    for (const path of paths) {
      const { from, to } = path.dataset;
      if ((from === name || deps.has(from)) && deps.has(to)) path.classList.add("on", "uses");
      else if ((to === name || dependents.has(to)) && dependents.has(from)) path.classList.add("on", "used");
    }
  };
  for (const node of nodes) {
    node.addEventListener("mouseenter", () => focus(node.dataset.crate));
    node.addEventListener("focus", () => focus(node.dataset.crate));
    node.addEventListener("blur", () => rest());
  }
  // `?graph=<crate>`: that crate is shown when no crate is pointed at.
  const pinned = new URLSearchParams(location.search).get("graph");
  const rest = () => (pinned ? focus(pinned) : clear());
  graph.addEventListener("mouseleave", rest);
  rest();
};
document.querySelectorAll("svg.graph").forEach(setupGraph);

// --- Index: the external dependencies (`serde`...) in the graph, hidden by default: a single graph, swapped with the
// one in the template when the box is checked ---
{
  const toggle = document.getElementById("graph-external-toggle");
  const template = document.getElementById("graph-external");
  if (toggle && template) {
    // Untouched copies of both graphs: each swap sets up a fresh one.
    const graphs = [document.querySelector("svg.graph").cloneNode(true), template.content.firstElementChild];
    toggle.checked = false;
    toggle.addEventListener("change", () => {
      const next = document.importNode(graphs[+toggle.checked], true);
      document.querySelector("svg.graph").replaceWith(next);
      setupGraph(next);
    });
  }
}

// Code colors, like VS Code (Dark Modern, Light Modern): the keywords that change the flow have their own color.
if (window.hljs) {
  hljs.highlightAll();
  const flow = new Set(["if", "else", "match", "for", "while", "loop", "return", "break", "continue", "in", "await", "yield", "try"]);
  document.querySelectorAll(".hljs-keyword").forEach((keyword) => {
    if (flow.has(keyword.textContent)) keyword.classList.add("hljs-flow");
  });
}

// --- Crate page and examples page: an example opens over the page, at `#example=<name>` (a crate page) or
// `#example=<crate>/<name>` (the examples page) ---
const modal = document.getElementById("example-modal");
if (modal) {
  const frame = document.getElementById("example-frame");
  const exampleOfHash = () => {
    const match = location.hash.match(/^#example=(.+)$/);
    return match ? decodeURIComponent(match[1]) : null;
  };
  const urlOf = (name) => {
    const [crate, example] = name.includes("/") ? name.split("/") : [null, name];
    const path = `examples/${encodeURIComponent(example)}/`;
    return new URL(crate ? `${document.body.dataset.root ?? ""}${encodeURIComponent(crate)}/${path}` : path, location.href).href;
  };
  // Another example of the same crate, chosen in the popup: with the crate of the current one on the examples page.
  const sibling = (name) => (current?.includes("/") ? current.split("/")[0] + "/" + name : name);
  // The example shown in the frame.
  let current = null;
  // Whether the popup was opened from this page: closing it goes back in the history.
  let openedHere = false;

  const show = () => {
    const name = exampleOfHash();
    if (name === null) {
      modal.hidden = true;
      document.body.classList.remove("modal-open");
      if (current !== null) replaceFrame(frame, "about:blank"); // Stops the example.
      current = null;
      return;
    }
    if (name !== current) replaceFrame(frame, urlOf(name));
    current = name;
    modal.hidden = false;
    document.body.classList.add("modal-open");
    frame.focus();
  };
  const closeWithoutHistory = () => {
    history.pushState(null, "", location.pathname + location.search);
    show();
  };
  const close = () => {
    if (!openedHere) return closeWithoutHistory();
    openedHere = false;
    history.back();
    // In case the previous page of the history isn't this page without the popup.
    setTimeout(() => !modal.hidden && closeWithoutHistory(), 300);
  };

  document.addEventListener("click", (event) => {
    if (event.target.closest('a[href^="#example="]')) openedHere = true;
  });
  addEventListener("hashchange", show);
  modal.querySelector(".modal-backdrop").addEventListener("click", close);
  addEventListener("keydown", (event) => event.key === "Escape" && !modal.hidden && close());
  addEventListener("message", (event) => {
    if (event.source !== frame.contentWindow) return;
    if (event.data?.hexga === "close") close();
    // Another example chosen in the popup: the url follows, without a new page in the history.
    if (event.data?.hexga === "example" && sibling(event.data.name) !== current) {
      history.replaceState(null, "", "#example=" + encodeURIComponent(sibling(event.data.name)).replace("%2F", "/"));
      show();
    }
  });
  show();
}

// --- Example page ---
if (document.body.classList.contains("example-page")) {
  const embedded = window.parent !== window;
  document.body.classList.toggle("embedded", embedded);
  const toParent = (message) => window.parent.postMessage({ hexga: message.type, ...message }, "*");

  document.getElementById("close-example")?.addEventListener("click", () => (embedded ? toParent({ type: "close" }) : (location.href = "../../")));
  addEventListener("keydown", (event) => event.key === "Escape" && embedded && toParent({ type: "close" }));

  const openExample = (name) => {
    if (embedded) toParent({ type: "example", name });
    else location.href = "../" + encodeURIComponent(name) + "/";
  };
  document.getElementById("example-select")?.addEventListener("change", (event) => openExample(event.target.value));
  // The previous and the next example: disabled (`aria-disabled`, so its tooltip still shows) when there is none.
  for (const button of document.querySelectorAll(".nav-example")) {
    button.addEventListener("click", () => button.dataset.example && openExample(button.dataset.example));
  }

  // The splitter between the source and the example: drag it to resize the example.
  const split = document.getElementById("split");
  const splitter = document.getElementById("splitter");
  const saved = localStorage.getItem("hexga-split");
  if (saved) split.style.setProperty("--left", saved);
  splitter?.addEventListener("pointerdown", (event) => {
    splitter.setPointerCapture(event.pointerId);
    document.body.classList.add("resizing");
    const move = (event) => {
      const rect = split.getBoundingClientRect();
      const left = Math.min(Math.max(event.clientX - rect.left, 160), rect.width - 160);
      split.style.setProperty("--left", `${left}px`);
    };
    const up = () => {
      document.body.classList.remove("resizing");
      splitter.removeEventListener("pointermove", move);
      localStorage.setItem("hexga-split", split.style.getPropertyValue("--left"));
    };
    splitter.addEventListener("pointermove", move);
    splitter.addEventListener("pointerup", up, { once: true });
  });

  const run = document.getElementById("run");
  if (run) {
    // The size of the example: it fills the pane, or has the size the corner was dragged to (like a window), kept between
    // pages. Double-click the corner to fill the pane again.
    const runPane = document.getElementById("run-pane");
    const runFrame = document.getElementById("run-frame");
    const runResize = document.getElementById("run-resize");
    const setRunSize = (size) => {
      runPane.classList.toggle("sized", !!size);
      if (size) {
        runFrame.style.setProperty("--run-width", size[0] + "px");
        runFrame.style.setProperty("--run-height", size[1] + "px");
        runResize.title = `${size[0]} × ${size[1]}: drag to resize the example, double-click to fill`;
      } else {
        runResize.title = "Drag to resize the example, double-click to fill";
      }
      localStorage.setItem("hexga-run-size", size ? size.join("x") : "fill");
    };
    if (runPane && runFrame && runResize) {
      const saved = /^(\d+)x(\d+)$/.exec(localStorage.getItem("hexga-run-size") ?? "");
      // Not resizable by default: the button next to the profiler turns it on (and fills the pane again when off).
      const resizeToggle = document.getElementById("resize-toggle");
      const setResizable = (on) => {
        runPane.classList.toggle("resizable", on);
        resizeToggle?.classList.toggle("active", on);
        localStorage.setItem("hexga-run-resizable", on ? "1" : "0");
        if (!on) runPane.classList.remove("sized");
        else if (saved) setRunSize([+saved[1], +saved[2]]);
      };
      resizeToggle?.addEventListener("click", () => setResizable(!runPane.classList.contains("resizable")));
      setResizable(localStorage.getItem("hexga-run-resizable") === "1");
      runResize.addEventListener("pointerdown", (event) => {
        event.preventDefault();
        runResize.setPointerCapture(event.pointerId);
        const start = runFrame.getBoundingClientRect();
        const [x, y] = [event.clientX, event.clientY];
        // The example doesn't take the pointer while resizing.
        runPane.classList.add("resizing-run");
        const move = (event) => setRunSize([Math.max(160, Math.round(start.width + event.clientX - x)), Math.max(120, Math.round(start.height + event.clientY - y))]);
        runResize.addEventListener("pointermove", move);
        runResize.addEventListener("pointerup", () => {
          runResize.removeEventListener("pointermove", move);
          runPane.classList.remove("resizing-run");
          run.focus();
        }, { once: true });
      });
      runResize.addEventListener("dblclick", () => setRunSize(null));
    }
    // The frames per second of the example and the time of the work of a frame (`hexga_frame_stats` in `hexga_engine`), in the
    // bar of the tools, when its button is on.
    const fpsToggle = document.getElementById("fps-toggle"), fpsStats = document.getElementById("fps-stats");
    if (fpsToggle && fpsStats) {
      const ms = (value) => `${(value ?? 0).toFixed(2)} ms`;
      const refreshFps = () => {
        if (fpsStats.hidden) return;
        let stats = null;
        try { stats = JSON.parse(run.contentWindow?.hexga_frame_stats?.() ?? "null"); } catch {}
        let text = "… fps", about = "Measured over a whole second: wait for it, or the example is paused";
        if (!stats) [text, about] = ["no stats", "The example gives no frame stats: it has not started, or doesn't use hexga_engine"];
        else if (stats.fps) {
          text = `${stats.fps} fps · ${ms(stats.total_ms)}`;
          about = `${stats.fps} frames per second (${stats.ups} updates per second), over the last second.\nThe work of a frame: ${ms(stats.total_ms)} on average, with the engine: draw ${ms(stats.draw_ms)}, update ${ms(stats.update_ms)}, events ${ms(stats.event_ms)}, engine ${ms(stats.engine_ms)}. Without the waits (for the screen, the gpu, the browser).`
            + (stats.interval_ms ? `\nA frame every ${ms(stats.interval_ms)}, for a screen that refreshes every ${ms(stats.budget_ms)}.` : "");
        }
        const slow = !!stats?.fps && stats.interval_ms > stats.budget_ms * 1.05;
        fpsStats.classList.toggle("slow", slow);
        if (slow) about += "\nFrames are missed: they come later than the refresh of the screen.";
        if (fpsStats.textContent !== text) fpsStats.textContent = text;
        if (fpsStats.title !== about) fpsStats.title = about;
      };
      const setFps = (on) => {
        fpsStats.hidden = !on;
        fpsToggle.classList.toggle("active", on);
        fpsToggle.setAttribute("aria-pressed", on);
        localStorage.setItem("hexga-fps", on ? "1" : "0");
        refreshFps();
      };
      fpsToggle.addEventListener("click", () => setFps(fpsStats.hidden));
      setFps(!fpsToggle.hidden && localStorage.getItem("hexga-fps") === "1");
      // In fullscreen (the frame of the example, see `fullscreen`), the bar of the tools is not shown: the fps go over the
      // example meanwhile, then back in the bar.
      const fpsPlace = [fpsStats.parentElement, fpsStats.nextSibling];
      document.addEventListener("fullscreenchange", () => {
        const fullscreen = !!runFrame && document.fullscreenElement === runFrame;
        if (fullscreen) runFrame.append(fpsStats);
        else fpsPlace[0].insertBefore(fpsStats, fpsPlace[1]);
        fpsStats.classList.toggle("over-example", fullscreen);
      });
      setInterval(refreshFps, 500);
    }
    const pause = document.getElementById("pause");
    const logToggle = document.getElementById("log-toggle");
    const profilerToggle = document.getElementById("profiler-toggle");
    const logPanel = document.getElementById("log-panel");
    const log = document.getElementById("log");
    const profilerPanel = document.getElementById("profiler-panel");
    const dock = document.getElementById("dock");
    const profilerFrame = document.getElementById("profiler-frame");
    const profilerOpen = document.getElementById("profiler-open");
    const profilerLive = document.getElementById("profiler-live");
    // The panels of the dock, from the left, and the button that shows each.
    const viewerPanels = ["files", "textures"].map((id) => document.getElementById(`${id}-panel`));
    const dockPanels = [logPanel, profilerPanel, ...viewerPanels];
    const panelToggle = (panel) => document.getElementById(panel.id.replace(/-panel$/, "-toggle"));
    let paused = false;
    let logCount = 0;

    const setPaused = (value) => {
      paused = value;
      run.contentWindow?.hexgaSetPaused?.(paused);
      pause.querySelector(".label").textContent = paused ? "Resume" : "Pause";
      pause.setAttribute("aria-label", paused ? "Resume" : "Pause");
      pause.classList.toggle("active", paused);
    };
    const setLogCount = (count) => {
      logCount = count;
      logToggle.textContent = count ? `Log (${count})` : "Log";
    };
    const appendLog = (entry) => {
      const line = document.createElement("div");
      line.className = `log-${entry.level}`;
      line.textContent = entry.text;
      const atBottom = log.scrollTop + log.clientHeight >= log.scrollHeight - 4;
      log.append(line);
      if (atBottom) log.scrollTop = log.scrollHeight;
      setLogCount(logCount + 1);
    };
    // Each panel shown or hidden on its own, side by side in the dock.
    const showPanel = (panel, show) => {
      panel.hidden = !show;
      let first = true;
      for (const other of dockPanels) {
        panelToggle(other)?.classList.toggle("active", !other.hidden);
        other.classList.toggle("first", first && !other.hidden);
        if (!other.hidden) first = false;
      }
      dock.hidden = dockPanels.every((other) => other.hidden);
      if (panel === profilerPanel && show) refreshAlloc();
      if (show) panel.dispatchEvent(new Event("panel-shown"));
      if (!show) run.focus();
    };

    // A new run of the example: its log, and not paused.
    run.addEventListener("load", () => {
      log.textContent = "";
      setLogCount(0);
      const page = run.contentWindow;
      (page.hexgaLogs ?? []).forEach(appendLog);
      page.addEventListener("hexga-log", (event) => appendLog(event.detail));
      // A click on the PAUSED label of the example resumes it.
      page.addEventListener("hexga-resume", () => setPaused(false));
      setPaused(false);
      run.focus();
    });

    pause.addEventListener("click", () => {
      setPaused(!paused);
      run.focus();
    });
    document.getElementById("restart").addEventListener("click", () => run.contentWindow.location.reload());
    // The frame of the example, not only the example: what goes over it (the fps) is shown too.
    document.getElementById("fullscreen").addEventListener("click", () => (runFrame ?? run).requestFullscreen().then(() => run.focus()));

    logToggle.addEventListener("click", () => showPanel(logPanel, logPanel.hidden));
    document.getElementById("log-clear").addEventListener("click", () => {
      log.textContent = "";
      setLogCount(0);
    });

    // The profiler of the example (see `hexga_profiler_html` in `hexga_engine`), live while its panel is open: the example
    // exports it only then. Its timeline page is loaded once, then only gets the new data (`hexga_profiler_json`): it isn't
    // reloaded, even when the example restarts.
    const profilerUnavailable = "<body style='background:#16181d;color:#ccc;font:14px system-ui;padding:24px'>The profiler is not available: the example has not started.</body>";
    const profilerPage = (html) => URL.createObjectURL(new Blob([html], { type: "text/html" }));
    // What the frame shows: "timeline", "unavailable", or nothing yet.
    let profilerShows = null;
    let profilerUrl = null;
    // Shown or not, kept between pages: shown by default. Off, nothing is asked to the profiler of the example.
    const timelineShow = document.getElementById("profiler-timeline");
    timelineShow.checked = localStorage.getItem("hexga-profiler-timeline") !== "false";
    const updateProfiler = () => {
      if (!timelineShow.checked) return;
      const example = run.contentWindow;
      if (profilerShows === "timeline") {
        // Nothing while the example (re)starts, or while the timeline loads. Only what the timeline shows.
        const timeline = profilerFrame.contentWindow;
        const range = timeline?.hexga_profiler_range?.();
        if (!range) return;
        const json = example?.hexga_profiler_json?.(range[0] ?? undefined, range[1] ?? undefined);
        if (json) timeline.hexga_profiler_update(json);
        return;
      }
      const html = example?.hexga_profiler_html?.();
      if (!html && profilerShows) return;
      if (profilerUrl) URL.revokeObjectURL(profilerUrl);
      profilerUrl = profilerPage(html ?? profilerUnavailable);
      replaceFrame(profilerFrame, profilerUrl);
      profilerShows = html ? "timeline" : "unavailable";
    };
    const setProfilerLive = (live) => {
      profilerLive.classList.toggle("active", live);
      profilerLive.setAttribute("aria-pressed", live);
    };
    const showTimeline = () => {
      profilerPanel.classList.toggle("no-timeline", !timelineShow.checked);
      if (timelineShow.checked) {
        if (!profilerPanel.hidden) updateProfiler();
        return;
      }
      // Frees the page of the timeline, and its samples: loaded again when shown.
      if (profilerUrl) URL.revokeObjectURL(profilerUrl);
      profilerUrl = profilerShows = null;
      replaceFrame(profilerFrame, "about:blank");
    };
    timelineShow.addEventListener("change", () => {
      localStorage.setItem("hexga-profiler-timeline", timelineShow.checked);
      showTimeline();
    });
    showTimeline();
    profilerToggle.addEventListener("click", () => {
      showPanel(profilerPanel, profilerPanel.hidden);
      if (!profilerPanel.hidden) updateProfiler();
    });
    profilerLive.addEventListener("click", () => {
      setProfilerLive(!profilerLive.classList.contains("active"));
      updateProfiler();
    });
    setProfilerLive(true);
    // Every frame of the page while its panel is open, unless it is slow: after an update of `d` ms, none for `9 d` ms (at
    // most a tenth of the time: the example runs on the same thread, and exporting a big profiler takes long).
    let profilerNext = 0;
    const liveProfiler = () => {
      const now = performance.now();
      if (!profilerPanel.hidden && profilerLive.classList.contains("active") && now >= profilerNext) {
        updateProfiler();
        profilerNext = now + 9 * (performance.now() - now);
      }
      requestAnimationFrame(liveProfiler);
    };
    requestAnimationFrame(liveProfiler);
    // A new tab: what the profiler has now, made when it is opened.
    let profilerOpenUrl = null;
    const openProfiler = () => {
      if (profilerOpenUrl) URL.revokeObjectURL(profilerOpenUrl);
      profilerOpenUrl = profilerPage(run.contentWindow?.hexga_profiler_html?.() ?? profilerUnavailable);
      profilerOpen.href = profilerOpenUrl;
    };
    profilerOpen.href = "#";
    profilerOpen.addEventListener("click", openProfiler);
    profilerOpen.addEventListener("auxclick", openProfiler);
    // The allocations of the example under the title of the profiler, in two columns: the cpu (its memory, `hexga_alloc_stats`
    // in `hexga_engine`) and the gpu (`hexga_gpu_stats`). Cumulative (since it started), not freed yet (active), per second and per frame (since the last
    // refresh). The figures are short, to fit on few lines: the exact ones are in the description of each.
    // 1 KB = 1024 bytes.
    const bytes = (count) => {
      const units = ["bytes", "KB", "MB", "GB", "TB"];
      const power = Math.min(units.length - 1, Math.floor(Math.log(Math.max(count, 1)) / Math.log(1024)));
      return power ? `${(count / 1024 ** power).toFixed(2)} ${units[power]}` : `${Math.round(count)} bytes`;
    };
    const count = (value) => value.toLocaleString("en-US");
    const whole = (value) => count(Math.round(value));
    // Few per frame: with a decimal.
    const few = (value) => count(value < 100 ? Math.round(value * 10) / 10 : Math.round(value));
    const percent = (part, whole) => whole ? `${(100 * part / whole).toFixed(1)}%` : "…";
    // 3 digits at most: `7`, `2.5`, `11.5k`, `2.66M`.
    const digits = (value) => value < 10 ? (Math.round(value * 100) / 100).toString() : value < 100 ? (Math.round(value * 10) / 10).toString() : Math.round(value).toString();
    const short = (value) => {
      for (const [unit, size] of [["G", 1e9], ["M", 1e6], ["k", 1e3]]) if (value >= size) return digits(value / size) + unit;
      return value < 10 ? (Math.round(value * 10) / 10).toString() : Math.round(value).toString();
    };
    // `520 B`, `30.8 MB`.
    const size = (count) => {
      const units = ["B", "KB", "MB", "GB", "TB"];
      const power = Math.min(units.length - 1, Math.floor(Math.log(Math.max(count, 1)) / Math.log(1024)));
      return power ? `${digits(count / 1024 ** power)} ${units[power]}` : `${Math.round(count)} B`;
    };
    const ratio = (part, whole) => {
      if (!whole) return "…";
      const value = 100 * part / whole;
      return `${value < 9.95 ? value.toFixed(1) : Math.round(value)}%`;
    };
    // The rates of counts that only grow (`keys`, ex: `cumulative_bytes`): per second and per frame since the last refresh, and
    // their maximums since the panel opened (the most in one second, and per frame on average over one second). None after a
    // restart of the example: its totals start again.
    const rates = (keys) => {
      let last = null, maxSecond = null, maxFrame = null;
      const most = (max, now) => Object.fromEntries(keys.map((key) => [key, Math.max(max?.[key] ?? 0, now[key])]));
      return (stats) => {
        const time = performance.now() / 1000;
        let second = null, frame = null;
        if (last && keys.every((key) => (stats[key] ?? 0) >= last[key]) && time > last.time) {
          const elapsed = time - last.time;
          second = Object.fromEntries(keys.map((key) => [key, ((stats[key] ?? 0) - last[key]) / elapsed]));
          // None when nothing was drawn (paused).
          const frames = (stats.total_frames ?? 0) - last.frames;
          if (frames > 0) frame = { frames, ...Object.fromEntries(keys.map((key) => [key, ((stats[key] ?? 0) - last[key]) / frames])) };
        }
        if (frame) maxFrame = most(maxFrame, frame);
        else if (last && !second) maxFrame = null;
        if (second) maxSecond = most(maxSecond, second);
        else if (last) maxSecond = null;
        last = { time, frames: stats.total_frames ?? 0, ...Object.fromEntries(keys.map((key) => [key, stats[key] ?? 0])) };
        return { second, frame, maxSecond, maxFrame };
      };
    };
    // A part, or a column, that begins a line has no separator before it.
    const markLineStarts = () => {
      for (const parent of document.querySelectorAll(".alloc-parts, .alloc-columns")) {
        let previous = null;
        for (const child of parent.children) {
          if (!child.offsetParent) continue;
          child.classList.toggle("line-start", !previous || child.offsetTop !== previous.offsetTop);
          previous = child;
        }
      }
    };
    // A column of figures, after its `label`. Its parts are made once: only their texts change after (a part replaced each
    // second would lose its tooltip while hovered). Each part says what it is when hovered, in its popup: the description of
    // the part (or of the hovered number), what each of its numbers is (`legend`, by their class: `count`, `bytes`..., or
    // the one of the part, in the order of its keys), then its maximum (all but Cumulative). Not a `title`: the browser
    // closes and opens it again each time its text changes. Returns what shows the figures: `{ key: [text, about] }`.
    const statsColumn = (column, label, about, legend, parts) => {
      // Each number, and its copies in the popup.
      const values = {}, abouts = {};
      // What is hovered, and where its description is shown.
      let hovered = null;
      const showAbout = () => {
        if (!hovered) return;
        const { popup, line, key, about } = hovered;
        const text = abouts[key] ?? about;
        if (line.textContent !== text) line.textContent = text;
        // Kept inside the dock.
        popup.style.marginLeft = "0";
        popup.style.marginLeft = Math.min(0, dock.getBoundingClientRect().right - 8 - popup.getBoundingClientRect().right) + "px";
      };
      const name = document.createElement("span");
      name.className = "alloc-label";
      name.textContent = label;
      name.title = about;
      const partsBox = document.createElement("span");
      partsBox.className = "alloc-parts";
      column.append(name, partsBox);
      for (const [partName, about, keys, max, maxAbout, partLegend] of parts) {
        const part = document.createElement("span");
        part.className = "alloc-stat";
        // `cumulative`, `active`, `second`...: the cumulative part is only shown when asked.
        part.dataset.part = keys[0].split("-")[0];
        // Styled by the end of their key (`count`, `bytes`...). Only the ones of the part say what they are when hovered.
        const slot = (parent, key, hover) => {
          const slot = document.createElement("span");
          slot.className = key.split("-").at(-1);
          if (hover) slot.dataset.key = key;
          parent.append(slot);
          (values[key] ??= []).push(slot);
        };
        const partLabel = document.createElement("span");
        partLabel.className = "name";
        partLabel.textContent = partName;
        part.append(partLabel);
        keys.forEach((key) => slot(part, key, true));
        const popup = document.createElement("div");
        popup.className = "alloc-popup";
        const line = document.createElement("div");
        line.className = "about";
        popup.append(line);
        // Each number of the part, in its color, and what it is.
        const legendBox = document.createElement("div");
        legendBox.className = "legend";
        keys.forEach((key, index) => {
          const row = document.createElement("div");
          slot(row, key, false);
          row.append(` ${partLegend?.[index] ?? legend[key.split("-").at(-1)]}`);
          legendBox.append(row);
        });
        popup.append(legendBox);
        // The maximum at the bottom.
        if (max) {
          const maxLine = document.createElement("div");
          maxLine.className = "max";
          const maxLabel = document.createElement("span");
          maxLabel.className = "name";
          maxLabel.textContent = "Max";
          maxLine.append(maxLabel);
          max.forEach((key) => slot(maxLine, key, false));
          maxLine.append(`  ${maxAbout}`);
          popup.append(maxLine);
        }
        part.append(popup);
        part.addEventListener("pointerover", (event) => {
          hovered = { popup, line, about, key: event.target.closest("[data-key]")?.dataset.key };
          showAbout();
        });
        part.addEventListener("pointerleave", () => { hovered = null; });
        partsBox.append(part);
      }
      return (shown) => {
        for (const [key, [text, about]] of Object.entries(shown)) {
          for (const slot of values[key]) if (slot.textContent !== text) slot.textContent = text;
          abouts[key] = about;
        }
        showAbout();
      };
    };

    const allocStats = document.getElementById("alloc-stats");
    const showAllocValues = statsColumn(allocStats, "CPU", "The memory allocated by the example", {
      count: "the number of allocations",
      bytes: "the size of all these allocations",
      reallocs: "the reallocations, for 100 allocations",
    }, [
      ["Cumulative", "Since the example started", ["cumulative-count", "cumulative-bytes", "cumulative-reallocs"]],
      ["Active", "Allocated and not freed yet", ["active-count", "active-bytes"], ["active-max-count", "active-max-bytes"], "since the example started"],
      ["/s", "During the last second", ["second-count", "second-bytes", "second-reallocs"], ["second-max-count", "second-max-bytes"], "in one second, since the panel opened"],
      ["/frame", "Average of the frames of the last second", ["frame-count", "frame-bytes", "frame-reallocs"], ["frame-max-count", "frame-max-bytes"], "average over one second, since the panel opened"],
    ]);
    const allocRates = rates(["cumulative_allocations", "cumulative_bytes", "cumulative_reallocations"]);
    const refreshAlloc = () => {
      let stats = null;
      try { stats = JSON.parse(run.contentWindow?.hexga_alloc_stats?.() ?? "null"); } catch {}
      allocStats.hidden = !stats?.cumulative_allocations;
      if (allocStats.hidden) return;
      const { second, frame, maxSecond, maxFrame } = allocRates(stats);
      const reallocations = stats.cumulative_reallocations ?? 0;
      showAllocValues({
        "cumulative-count": [short(stats.cumulative_allocations), `${count(stats.cumulative_allocations)} allocations made since the example started`],
        "cumulative-bytes": [size(stats.cumulative_bytes), `${bytes(stats.cumulative_bytes)} allocated since the example started (a reallocation that grows counts its growth)`],
        "cumulative-reallocs": [ratio(reallocations, stats.cumulative_allocations),
          `${count(reallocations)} reallocations since the example started: ${percent(reallocations, stats.cumulative_allocations)} of the ${count(stats.cumulative_allocations)} allocations (reallocations / allocations). A reallocation grows or shrinks an allocation`],
        "active-count": [short(stats.active_allocations), `${count(stats.active_allocations)} allocations not freed yet`],
        "active-bytes": [size(stats.active_bytes), `${bytes(stats.active_bytes)} allocated and not freed yet`],
        "active-max-count": [short(stats.peak_active_allocations ?? 0)],
        "active-max-bytes": [size(stats.peak_active_bytes ?? 0)],
        "second-count": [second ? short(second.cumulative_allocations) : "…", second ? `${whole(second.cumulative_allocations)} allocations made during the last second` : "Allocations made during the last second"],
        "second-bytes": [second ? size(second.cumulative_bytes) : "…", second ? `${bytes(second.cumulative_bytes)} allocated during the last second` : "Bytes allocated during the last second"],
        "second-reallocs": [second ? ratio(second.cumulative_reallocations, second.cumulative_allocations) : "…",
          second ? `${whole(second.cumulative_reallocations)} reallocations during the last second: ${percent(second.cumulative_reallocations, second.cumulative_allocations)} of the ${whole(second.cumulative_allocations)} allocations (reallocations / allocations)` : "Reallocations during the last second, for 100 allocations"],
        "second-max-count": [maxSecond ? short(maxSecond.cumulative_allocations) : "…"],
        "second-max-bytes": [maxSecond ? size(maxSecond.cumulative_bytes) : "…"],
        "frame-count": [frame ? short(frame.cumulative_allocations) : "…", frame ? `${few(frame.cumulative_allocations)} allocations made per frame: the average of the ${count(frame.frames)} frames of the last second` : "Allocations made per frame: no frame was drawn during the last second"],
        "frame-bytes": [frame ? size(frame.cumulative_bytes) : "…", frame ? `${bytes(frame.cumulative_bytes)} allocated per frame: the average of the last second` : "Bytes allocated per frame"],
        "frame-reallocs": [frame ? ratio(frame.cumulative_reallocations, frame.cumulative_allocations) : "…",
          frame ? `${few(frame.cumulative_reallocations)} reallocations per frame: ${percent(frame.cumulative_reallocations, frame.cumulative_allocations)} of the ${few(frame.cumulative_allocations)} allocations (reallocations / allocations)` : "Reallocations per frame, for 100 allocations"],
        "frame-max-count": [maxFrame ? short(maxFrame.cumulative_allocations) : "…"],
        "frame-max-bytes": [maxFrame ? size(maxFrame.cumulative_bytes) : "…"],
      });
    };

    // The buffers and textures of the example on the gpu, and the bytes sent to it (`↑`).
    const gpuStats = document.getElementById("gpu-stats");
    const showGpuValues = statsColumn(gpuStats, "GPU", "The buffers and textures of the example on the gpu, and the bytes sent to it (↑)", {
      count: "the number of buffers and textures",
      bytes: "the size of all these buffers and textures",
      sent: "the bytes sent to the gpu",
    }, [
      ["Cumulative", "Since the example started", ["cumulative-count", "cumulative-bytes", "cumulative-sent"]],
      ["Active", "On the gpu and not freed yet", ["active-count", "active-bytes"], ["active-max-count", "active-max-bytes"], "since the example started"],
      ["/s", "During the last second", ["second-count", "second-bytes", "second-sent"], ["second-max-count", "second-max-bytes", "second-max-sent"], "in one second, since the panel opened"],
      ["/frame", "Average of the frames of the last second", ["frame-count", "frame-bytes", "frame-sent"], ["frame-max-count", "frame-max-bytes", "frame-max-sent"], "average over one second, since the panel opened"],
    ]);
    const gpuRates = rates(["cumulative_allocations", "cumulative_bytes", "cumulative_uploads", "cumulative_uploaded_bytes"]);
    const refreshGpu = () => {
      let stats = null;
      try { stats = JSON.parse(run.contentWindow?.hexga_gpu_stats?.() ?? "null"); } catch {}
      gpuStats.hidden = !stats;
      if (!stats) return;
      const { second, frame, maxSecond, maxFrame } = gpuRates(stats);
      const sent = (value) => `↑ ${size(value)}`;
      // The buffers and the textures, apart: `when` is `cumulative` or `active`.
      const kinds = (when) => ["buffers", "textures"].map((kind) => `${count(stats[kind]?.[`${when}_allocations`] ?? 0)} ${kind} (${bytes(stats[kind]?.[`${when}_bytes`] ?? 0)})`).join(" and ");
      const estimated = "The bytes of a texture are estimated from its size and format";
      showGpuValues({
        "cumulative-count": [short(stats.cumulative_allocations), `${count(stats.cumulative_allocations)} buffers and textures created on the gpu since the example started: ${kinds("cumulative")}. ${count(stats.cumulative_reallocations ?? 0)} buffers grew (reallocations)`],
        "cumulative-bytes": [size(stats.cumulative_bytes), `${bytes(stats.cumulative_bytes)} of buffers and textures created on the gpu since the example started (a buffer that grows counts its growth). ${estimated}`],
        "cumulative-sent": [sent(stats.cumulative_uploaded_bytes), `${bytes(stats.cumulative_uploaded_bytes)} sent to the gpu since the example started, in ${count(stats.cumulative_uploads)} writes (buffers created with their elements, updates of buffers, pixels written in textures). ${bytes(stats.cumulative_downloaded_bytes ?? 0)} read back from the gpu, in ${count(stats.cumulative_downloads ?? 0)} reads`],
        "active-count": [short(stats.active_allocations), `Buffers and textures on the gpu: ${kinds("active")}`],
        "active-bytes": [size(stats.active_bytes), `${bytes(stats.active_bytes)} on the gpu: ${kinds("active")}. ${estimated}`],
        "active-max-count": [short(stats.peak_active_allocations ?? 0)],
        "active-max-bytes": [size(stats.peak_active_bytes ?? 0)],
        "second-count": [second ? short(second.cumulative_allocations) : "…", second ? `${whole(second.cumulative_allocations)} buffers and textures created during the last second` : "Buffers and textures created during the last second"],
        "second-bytes": [second ? size(second.cumulative_bytes) : "…", second ? `${bytes(second.cumulative_bytes)} of buffers and textures created during the last second` : "Bytes of the buffers and textures created during the last second"],
        "second-sent": [second ? sent(second.cumulative_uploaded_bytes) : "…", second ? `${bytes(second.cumulative_uploaded_bytes)} sent to the gpu during the last second, in ${whole(second.cumulative_uploads)} writes` : "Bytes sent to the gpu during the last second"],
        "second-max-count": [maxSecond ? short(maxSecond.cumulative_allocations) : "…"],
        "second-max-bytes": [maxSecond ? size(maxSecond.cumulative_bytes) : "…"],
        "second-max-sent": [maxSecond ? sent(maxSecond.cumulative_uploaded_bytes) : "…"],
        "frame-count": [frame ? short(frame.cumulative_allocations) : "…", frame ? `${few(frame.cumulative_allocations)} buffers and textures created per frame: the average of the ${count(frame.frames)} frames of the last second` : "Buffers and textures created per frame: no frame was drawn during the last second"],
        "frame-bytes": [frame ? size(frame.cumulative_bytes) : "…", frame ? `${bytes(frame.cumulative_bytes)} of buffers and textures created per frame: the average of the last second` : "Bytes of the buffers and textures created per frame"],
        "frame-sent": [frame ? sent(frame.cumulative_uploaded_bytes) : "…", frame ? `${bytes(frame.cumulative_uploaded_bytes)} sent to the gpu per frame, in ${few(frame.cumulative_uploads)} writes: the average of the last second` : "Bytes sent to the gpu per frame"],
        "frame-max-count": [maxFrame ? short(maxFrame.cumulative_allocations) : "…"],
        "frame-max-bytes": [maxFrame ? size(maxFrame.cumulative_bytes) : "…"],
        "frame-max-sent": [maxFrame ? sent(maxFrame.cumulative_uploaded_bytes) : "…"],
      });
    };

    // What the example draws (`hexga_draw_stats` in `hexga_engine`): the last frame, and the busiest one of the last second.
    const drawStats = document.getElementById("draw-stats");
    const busiest = "the busiest frame of the last second";
    const showDrawValues = statsColumn(drawStats, "Draw", "What the example draws in a frame: its draw calls, vertices, indices, shaders, textures and targets", {
      share: "the part added during the frame",
      switch: "the changes from a draw call to the next one",
    }, [
      ["Calls", "The draw calls of the last frame: one more each time a parameter changes (shader, textures, target...). Fewer is faster", ["calls-count"], ["max-calls-count"], busiest, ["the number of draw calls"]],
      ["Vertices", "The vertices of the last frame, and the part added during the frame (sent to the gpu with it), the others are the ones of the meshes already on the gpu", ["vertices-count", "vertices-share"], ["max-vertices-count"], busiest, ["the number of vertices"]],
      ["Indices", "The indices of the last frame (3 for a triangle), and the part added during the frame", ["indices-count", "indices-share"], ["max-indices-count"], busiest, ["the number of indices"]],
      ["Shaders", "The different shaders of the last frame, and how many times the shader changes from a draw call to the next one", ["shaders-count", "shaders-switch"], ["max-shaders-count", "max-shaders-switch"], busiest, ["the number of different shaders"]],
      ["Textures", "The different sets of textures of the last frame, and how many times they change from a draw call to the next one", ["textures-count", "textures-switch"], ["max-textures-count", "max-textures-switch"], busiest, ["the number of different sets of textures"]],
      ["Targets", "The different targets of the last frame (the window is one), and how many times the target changes from a draw call to the next one", ["targets-count", "targets-switch"], ["max-targets-count", "max-targets-switch"], busiest, ["the number of different targets"]],
    ]);
    const refreshDraw = () => {
      let stats = null;
      try { stats = JSON.parse(run.contentWindow?.hexga_draw_stats?.() ?? "null"); } catch {}
      drawStats.hidden = !stats;
      if (!stats) return;
      const { frame, second_max: max } = stats;
      const switches = (value) => `↻ ${short(value)}`;
      const vertices = frame.vertices + frame.mesh_vertices, indices = frame.indices + frame.mesh_indices;
      const maxVertices = max.vertices + max.mesh_vertices, maxIndices = max.indices + max.mesh_indices;
      showDrawValues({
        "calls-count": [short(frame.draw_calls), `${count(frame.draw_calls)} draw calls in the last frame: ${count(frame.mesh_draws)} of meshes, ${count(frame.clears)} clears of a target`],
        "max-calls-count": [short(max.draw_calls)],
        "vertices-count": [short(vertices), `${count(vertices)} vertices in the last frame: ${count(frame.vertices)} added during the frame, ${count(frame.mesh_vertices)} of meshes`],
        "vertices-share": [ratio(frame.vertices, vertices), `${percent(frame.vertices, vertices)} of the vertices were added during the frame (${count(frame.vertices)} of ${count(vertices)}): sent to the gpu with it`],
        "max-vertices-count": [short(maxVertices)],
        "indices-count": [short(indices), `${count(indices)} indices in the last frame, ${count(Math.floor(indices / 3))} triangles: ${count(frame.indices)} added during the frame, ${count(frame.mesh_indices)} of meshes`],
        "indices-share": [ratio(frame.indices, indices), `${percent(frame.indices, indices)} of the indices were added during the frame (${count(frame.indices)} of ${count(indices)})`],
        "max-indices-count": [short(maxIndices)],
        "shaders-count": [short(frame.shaders), `${count(frame.shaders)} different shaders in the last frame (the default one counts)`],
        "shaders-switch": [switches(frame.shader_changes), `The shader or its parameters change ${count(frame.shader_changes)} times from a draw call to the next one`],
        "max-shaders-count": [short(max.shaders)],
        "max-shaders-switch": [switches(max.shader_changes)],
        "textures-count": [short(frame.textures), `${count(frame.textures)} different sets of textures in the last frame`],
        "textures-switch": [switches(frame.texture_changes), `The textures change ${count(frame.texture_changes)} times from a draw call to the next one`],
        "max-textures-count": [short(max.textures)],
        "max-textures-switch": [switches(max.texture_changes)],
        "targets-count": [short(frame.targets), `${count(frame.targets)} different targets in the last frame (the window is one)`],
        "targets-switch": [switches(frame.target_changes), `The target changes ${count(frame.target_changes)} times from a draw call to the next one`],
        "max-targets-count": [short(max.targets)],
        "max-targets-switch": [switches(max.target_changes)],
      });
    };

    // Each column shown or not, kept between pages: shown by default.
    const allocShow = document.getElementById("profiler-alloc-stats");
    allocShow.checked = localStorage.getItem("hexga-cpu-stats") !== "false";
    const gpuShow = document.getElementById("profiler-gpu-stats");
    gpuShow.checked = localStorage.getItem("hexga-gpu-stats") !== "false";
    const drawShow = document.getElementById("profiler-draw-stats");
    drawShow.checked = localStorage.getItem("hexga-draw-stats") !== "false";
    // The cumulative counts (since the example started): hidden by default.
    const allocCumulative = document.getElementById("profiler-alloc-cumulative");
    allocCumulative.checked = localStorage.getItem("hexga-alloc-cumulative") === "true";
    const showAllocStats = () => {
      allocStats.classList.toggle("off", !allocShow.checked);
      gpuStats.classList.toggle("off", !gpuShow.checked);
      drawStats.classList.toggle("off", !drawShow.checked);
      for (const column of [allocStats, gpuStats]) column.classList.toggle("show-cumulative", allocCumulative.checked);
      allocCumulative.disabled = !allocShow.checked && !gpuShow.checked;
      markLineStarts();
    };
    allocCumulative.addEventListener("change", () => {
      localStorage.setItem("hexga-alloc-cumulative", allocCumulative.checked);
      showAllocStats();
    });
    allocShow.addEventListener("change", () => {
      localStorage.setItem("hexga-cpu-stats", allocShow.checked);
      showAllocStats();
    });
    gpuShow.addEventListener("change", () => {
      localStorage.setItem("hexga-gpu-stats", gpuShow.checked);
      showAllocStats();
    });
    drawShow.addEventListener("change", () => {
      localStorage.setItem("hexga-draw-stats", drawShow.checked);
      showAllocStats();
    });
    showAllocStats();
    // A column that shows or hides changes the width of the other one, like the panel that changes its size.
    new ResizeObserver(markLineStarts).observe(allocStats.parentElement);
    for (const column of [allocStats, gpuStats, drawStats]) new ResizeObserver(markLineStarts).observe(column);
    setInterval(() => {
      if (profilerPanel.hidden) return;
      refreshAlloc();
      refreshGpu();
      refreshDraw();
      markLineStarts();
    }, 1000);

    // A page made by the example, in a panel (its files: `hexga_fs_html`, its textures: `hexga_texture_packer_html` in
    // `hexga_engine`). Made once when the panel opens, then it only gets the new data (`json`, given to its `update`) every
    // second while Live is on, or on Refresh. It reads what it shows from the example (`readers`), so it isn't reloaded when
    // the example restarts.
    const viewer = (id, { html, json, update, readers }) => {
      const panel = document.getElementById(`${id}-panel`), frame = document.getElementById(`${id}-frame`);
      const live = document.getElementById(`${id}-live`);
      const unavailable = `<body style='background:#16181d;color:#ccc;font:14px system-ui;padding:24px'>Not available: the example has not started, or doesn't use hexga_engine.</body>`;
      let url = null, shows = false;
      // The page reads from the example running now.
      const connect = (page) => {
        for (const name of readers) page[name] = (...args) => run.contentWindow?.[name]?.(...args);
      };
      frame.addEventListener("load", () => {
        if (!shows) return;
        connect(frame.contentWindow);
        refresh();
      });
      const refresh = () => {
        const example = run.contentWindow;
        if (shows) {
          const data = example?.[json]?.();
          if (data) frame.contentWindow?.[update]?.(data);
          return;
        }
        const page = example?.[html]?.();
        if (!page && url) return;
        if (url) URL.revokeObjectURL(url);
        url = URL.createObjectURL(new Blob([page ?? unavailable], { type: "text/html" }));
        shows = !!page;
        replaceFrame(frame, url);
      };
      document.getElementById(`${id}-toggle`).addEventListener("click", () => showPanel(panel, panel.hidden));
      panel.addEventListener("panel-shown", refresh);
      document.getElementById(`${id}-refresh`).addEventListener("click", refresh);
      live.addEventListener("click", () => {
        live.classList.toggle("active");
        live.setAttribute("aria-pressed", live.classList.contains("active"));
      });
      setInterval(() => { if (!panel.hidden && live.classList.contains("active")) refresh(); }, 1000);
      // A new tab: what the example has now. It reads from the example while this page is open.
      document.getElementById(`${id}-open`).addEventListener("click", () => {
        const page = run.contentWindow?.[html]?.(true);
        const tab = window.open(URL.createObjectURL(new Blob([page ?? unavailable], { type: "text/html" })), "_blank");
        tab?.addEventListener("load", () => connect(tab));
      });
    };
    viewer("files", { html: "hexga_fs_html", json: "hexga_fs_json", update: "hexga_fs_update", readers: ["hexga_fs_read"] });
    viewer("textures", { html: "hexga_texture_packer_html", json: "hexga_texture_packer_json", update: "hexga_textures_update", readers: ["hexga_texture_rgba"] });

    // The width shared by two panels side by side, dragged from the edge between them.
    const panels = dockPanels;
    for (const panel of panels) {
      const split = panel.querySelector(".panel-split");
      split.addEventListener("pointerdown", (event) => {
        const before = panels.slice(0, panels.indexOf(panel)).reverse().find((other) => !other.hidden);
        if (!before) return;
        event.preventDefault();
        split.setPointerCapture(event.pointerId);
        runPane.classList.add("resizing-panels");
        const start = event.clientX, width = panel.offsetWidth, beforeWidth = before.offsetWidth;
        // Each panel grows as its width: the others keep their share.
        for (const other of panels) other.style.flexGrow = other.offsetWidth;
        const move = (event) => {
          const shift = Math.max(160 - beforeWidth, Math.min(width - 160, event.clientX - start));
          before.style.flexGrow = beforeWidth + shift;
          panel.style.flexGrow = width - shift;
        };
        split.addEventListener("pointermove", move);
        split.addEventListener("pointerup", () => {
          split.removeEventListener("pointermove", move);
          runPane.classList.remove("resizing-panels");
        }, { once: true });
      });
      split.addEventListener("dblclick", () => panels.forEach((other) => other.style.removeProperty("flex-grow")));
    }

    // The height of the dock, dragged from its top edge, kept between pages. Double-click: the default height.
    const dockResize = document.getElementById("dock-resize");
    const setDockHeight = (height) => {
      if (height) dock.style.setProperty("--dock-height", height + "px"); else dock.style.removeProperty("--dock-height");
      localStorage.setItem("hexga-dock-height", height ?? "");
    };
    setDockHeight(+localStorage.getItem("hexga-dock-height") || null);
    dockResize.addEventListener("pointerdown", (event) => {
      event.preventDefault();
      dockResize.setPointerCapture(event.pointerId);
      runPane.classList.add("resizing-dock");
      const move = (event) => {
        const pane = runPane.getBoundingClientRect();
        setDockHeight(Math.round(Math.min(pane.height - 40, Math.max(60, pane.bottom - event.clientY))));
      };
      dockResize.addEventListener("pointermove", move);
      dockResize.addEventListener("pointerup", () => {
        dockResize.removeEventListener("pointermove", move);
        runPane.classList.remove("resizing-dock");
      }, { once: true });
    });
    dockResize.addEventListener("dblclick", () => setDockHeight(null));
    document.querySelectorAll("[data-close-panel]").forEach((button) => button.addEventListener("click", () => showPanel(button.closest(".panel"), false)));
  }
}

// --- The sections that fold (home page, groups of examples of a crate page): click their title. Kept between visits ---
for (const section of document.querySelectorAll("details.fold[data-fold]")) {
  // Selecting the text of the title doesn't fold the section.
  section.querySelector(":scope > summary")?.addEventListener("click", (event) => { if (String(getSelection())) event.preventDefault(); });
  const key = "hexga-fold-" + section.dataset.fold;
  if (localStorage.getItem(key) === "closed") section.open = false;
  section.addEventListener("toggle", () => localStorage.setItem(key, section.open ? "open" : "closed"));
}

// --- Example: copy its whole code (the file, with its doc) ---
{
  const button = document.getElementById("copy-source");
  const full = document.getElementById("full-source");
  if (button && full) {
    button.addEventListener("click", async () => {
      await navigator.clipboard.writeText(full.content.textContent);
      button.classList.add("done");
      button.title = "Copied";
      setTimeout(() => { button.classList.remove("done"); button.title = "Copy the code"; }, 1500);
    });
  }
}

// --- Footer: the link to the secret page shows a random face ---
{
  const faces = ["( ͡° ͜ʖ ͡°)", "˙𐃷˙", "(¬ᴗ ´¬ )", "👀", "💀", "(☞ ͡° ͜ʖ ͡°)☞", "🗿", "( ≖‿  ≖ )", "ಥoಥ", "ദ്ദി(˵ •̀ ᴗ - ˵ ) ✧",
    "(˶ˆᗜˆ˵)", "(˶˃𐃷˂˶)", "(≖⩊≖)", "ʰᵘʰ (ꐦ○_○）✧", "ヽ(°〇°)ﾉ", "( ˶°ㅁ°) !!", "(ᵕ • ᴗ •)", "ඞා", "▶︎ •၊၊||၊|။|||||||• 0:10",
    "⎛⎝ ≽  >  ⩊   < ≼ ⎠⎞", "⎛⎝( ` ᢍ ´ )⎠⎞ᵐᵘʰᵃʰᵃ", "🦀"];
  for (const link of document.querySelectorAll(".site-footer a.lenny")) {
    link.textContent = faces[Math.floor(Math.random() * faces.length)];
  }
}
