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

// --- Index: sort the crates by lines of code, examples, name or randomly (biggest first by default), in each group ---
{
  const bar = document.getElementById("sort-bar");
  if (bar) {
    let key = "loc";
    let descending = true;
    const direction = document.getElementById("sort-direction");
    const sort = () => {
      const byName = (a, b) => a.dataset.name.localeCompare(b.dataset.name);
      const compare = (a, b) => (key === "name" ? byName(a, b) : a.dataset[key] - b.dataset[key] || byName(a, b));
      for (const grid of document.querySelectorAll(".grid.sortable")) {
        const cards = [...grid.children].sort((a, b) => (descending ? -compare(a, b) : compare(a, b)));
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

// --- Crate page: an example opens over the page, at `#example=<name>` ---
const modal = document.getElementById("example-modal");
if (modal) {
  const frame = document.getElementById("example-frame");
  const exampleOfHash = () => {
    const match = location.hash.match(/^#example=(.+)$/);
    return match ? decodeURIComponent(match[1]) : null;
  };
  const urlOf = (name) => new URL(`examples/${encodeURIComponent(name)}/`, location.href).href;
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
    if (event.data?.hexga === "example" && event.data.name !== current) {
      history.replaceState(null, "", "#example=" + encodeURIComponent(event.data.name));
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

  document.getElementById("example-select")?.addEventListener("change", (event) => {
    const name = event.target.value;
    if (embedded) toParent({ type: "example", name });
    else location.href = "../" + encodeURIComponent(name) + "/";
  });

  // The sections of the home page fold: click their title. Kept between visits.
  for (const section of document.querySelectorAll("details.fold[data-fold]")) {
    // Selecting the text of the title doesn't fold the section.
    section.querySelector(":scope > summary")?.addEventListener("click", (event) => { if (String(getSelection())) event.preventDefault(); });
    const key = "hexga-fold-" + section.dataset.fold;
    if (localStorage.getItem(key) === "closed") section.open = false;
    section.addEventListener("toggle", () => localStorage.setItem(key, section.open ? "open" : "closed"));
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
    const pause = document.getElementById("pause");
    const logToggle = document.getElementById("log-toggle");
    const profilerToggle = document.getElementById("profiler-toggle");
    const allocToggle = document.getElementById("alloc-toggle");
    const logPanel = document.getElementById("log-panel");
    const log = document.getElementById("log");
    const profilerPanel = document.getElementById("profiler-panel");
    const allocPanel = document.getElementById("alloc-panel");
    const dock = document.getElementById("dock");
    const allocStats = document.getElementById("alloc-stats");
    const profilerFrame = document.getElementById("profiler-frame");
    const profilerOpen = document.getElementById("profiler-open");
    const profilerLive = document.getElementById("profiler-live");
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
    // One panel at a time: `panel` shown or hidden, the other one hidden.
    const showPanel = (panel, show) => {
      logPanel.hidden = !(show && panel === logPanel);
      profilerPanel.hidden = !(show && panel === profilerPanel);
      allocPanel.hidden = !(show && panel === allocPanel);
      logToggle.classList.toggle("active", !logPanel.hidden);
      profilerToggle.classList.toggle("active", !profilerPanel.hidden);
      allocToggle.classList.toggle("active", !allocPanel.hidden);
      dock.hidden = logPanel.hidden && profilerPanel.hidden && allocPanel.hidden;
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
    document.getElementById("fullscreen").addEventListener("click", () => run.requestFullscreen().then(() => run.focus()));

    logToggle.addEventListener("click", () => showPanel(logPanel, logPanel.hidden));
    document.getElementById("log-clear").addEventListener("click", () => {
      log.textContent = "";
      setLogCount(0);
    });

    // The profiler of the example (see `hexga_profiler_html` in `hexga_engine`), live while its panel is open: the example
    // exports it only then. Its timeline page is loaded once, then only gets the new data (`hexga_profiler_json`): it isn't
    // reloaded, even when the example restarts.
    // Every PROFILER_LIVE_MS, only while its tab is open.
    const PROFILER_LIVE_MS = 250;
    const profilerUnavailable = "<body style='background:#16181d;color:#ccc;font:14px system-ui;padding:24px'>The profiler is not available: the example has not started.</body>";
    const profilerPage = (html) => URL.createObjectURL(new Blob([html], { type: "text/html" }));
    // What the frame shows: "timeline", "unavailable", or nothing yet.
    let profilerShows = null;
    let profilerUrl = null;
    const updateProfiler = () => {
      const example = run.contentWindow;
      if (profilerShows === "timeline") {
        // Nothing while the example (re)starts, or while the timeline loads.
        const json = example?.hexga_profiler_json?.();
        if (json) profilerFrame.contentWindow?.hexga_profiler_update?.(json);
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
    profilerToggle.addEventListener("click", () => {
      showPanel(profilerPanel, profilerPanel.hidden);
      if (!profilerPanel.hidden) updateProfiler();
    });
    profilerLive.addEventListener("click", () => {
      setProfilerLive(!profilerLive.classList.contains("active"));
      updateProfiler();
    });
    setProfilerLive(true);
    setInterval(() => { if (!profilerPanel.hidden && profilerLive.classList.contains("active")) { updateProfiler(); } }, PROFILER_LIVE_MS);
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
    const refreshAlloc = () => {
      const values = run.contentWindow?.hexga_alloc_stats?.()?.split(",").map(Number);
      allocStats.textContent = values && values[0]
        ? `${values[0]} allocations · ${values[1]} bytes requested · ${values[2]} bytes live`
        : "Allocation tracking is not enabled for this example.";
    };
    allocToggle.addEventListener("click", () => {
      if (allocPanel.hidden) { refreshAlloc(); }
      showPanel(allocPanel, allocPanel.hidden);
    });
    setInterval(() => { if (!allocPanel.hidden) { refreshAlloc(); } }, 1000);

    // A tab of the dock: as its button in the top bar.
    document.querySelectorAll("[data-tab]").forEach((tab) => tab.addEventListener("click", () => {
      if (tab.getAttribute("aria-selected") !== "true") document.getElementById(tab.dataset.tab).click();
    }));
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
