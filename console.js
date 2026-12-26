// The page of a console example: its terminal. The example runs in `console-worker.js`.
{
  const settings = JSON.parse(document.getElementById("settings").textContent);
  const root = new URL(settings.root, location.href).href;
  const run = String(Math.random()).slice(2) + Date.now();
  const terminal = document.getElementById("terminal"), status = document.getElementById("status"), again = document.getElementById("again");

  // --- What is written: lines of characters with their style, moved in and erased with the usual ANSI codes ---
  const MAX_LINES = 5000;
  const changed = new Set();
  const newLine = () => {
    const line = { cells: [], element: document.createElement("div") };
    terminal.append(line.element);
    changed.add(line);
    return line;
  };
  let lines = [newLine()], row = 0, column = 0, style = {}, css = "";
  // An escape code cut between two writes.
  let unfinished = "";
  const FRONT = "#d8dce4", BACK = "#16181d";
  const COLORS = ["#3b3f4a", "#f4736b", "#7ccf7c", "#e5c45c", "#6fa8ff", "#d48cff", "#5cc8d7", "#d8dce4", "#7d8595", "#ff938c", "#9ee89e", "#ffe082", "#95c0ff", "#e5b0ff", "#85e1ee", "#ffffff"];
  const color256 = (index) => {
    if (index < 16) return COLORS[index];
    if (index >= 232) return `rgb(${Array(3).fill(8 + 10 * (index - 232)).join()})`;
    return `rgb(${[36, 6, 1].map((step) => Math.floor((index - 16) / step) % 6).map((level) => (level ? 55 + 40 * level : 0)).join()})`;
  };
  const setStyle = (codes) => {
    for (let i = 0; i < codes.length; i++) {
      const code = codes[i];
      const color = () => {
        if (codes[i + 1] === 5) { i += 2; return color256(codes[i] ?? 0); }
        if (codes[i + 1] === 2) { i += 4; return `rgb(${[codes[i - 2], codes[i - 1], codes[i]].map((value) => value || 0).join()})`; }
      };
      if (code === 0) style = {};
      else if (code === 1) style.bold = true;
      else if (code === 2) style.dim = true;
      else if (code === 3) style.italic = true;
      else if (code === 4) style.underline = true;
      else if (code === 7) style.inverse = true;
      else if (code === 9) style.strike = true;
      else if (code === 22) style.bold = style.dim = false;
      else if (code === 23) style.italic = false;
      else if (code === 24) style.underline = false;
      else if (code === 27) style.inverse = false;
      else if (code === 29) style.strike = false;
      else if (code >= 30 && code <= 37) style.color = COLORS[code - 30];
      else if (code === 38) style.color = color();
      else if (code === 39) style.color = null;
      else if (code >= 40 && code <= 47) style.background = COLORS[code - 40];
      else if (code === 48) style.background = color();
      else if (code === 49) style.background = null;
      else if (code >= 90 && code <= 97) style.color = COLORS[code - 82];
      else if (code >= 100 && code <= 107) style.background = COLORS[code - 92];
    }
    const front = style.inverse ? style.background ?? BACK : style.color, back = style.inverse ? style.color ?? FRONT : style.background;
    const decoration = [style.underline && "underline", style.strike && "line-through"].filter(Boolean).join(" ");
    css = [front && `color:${front}`, back && `background:${back}`, style.bold && "font-weight:700", style.dim && "opacity:.6", style.italic && "font-style:italic", decoration && `text-decoration:${decoration}`]
      .filter(Boolean).join(";");
  };
  const goTo = (to) => {
    row = Math.max(0, to);
    while (lines.length <= row) lines.push(newLine());
    // Many at once: each time is slow.
    if (lines.length > MAX_LINES + 1000) {
      const old = lines.splice(0, lines.length - MAX_LINES);
      for (const line of old) { line.element.remove(); changed.delete(line); }
      row = Math.max(0, row - old.length);
    }
  };
  const cut = (line, length) => {
    line.cells.length = Math.min(line.cells.length, length);
    changed.add(line);
  };
  const command = (letter, values) => {
    const count = values[0] || 1;
    switch (letter) {
      case "m": setStyle(values.length ? values : [0]); break;
      case "A": goTo(row - Math.min(count, MAX_LINES)); break;
      case "B": goTo(row + Math.min(count, 100)); break;
      case "C": column += Math.min(count, 1000); break;
      case "D": column = Math.max(0, column - count); break;
      case "E": goTo(row + Math.min(count, 100)); column = 0; break;
      case "F": goTo(row - count); column = 0; break;
      case "G": column = Math.min(count, 1000) - 1; break;
      case "H": case "f": goTo(Math.min(count, 1000) - 1); column = Math.min(values[1] || 1, 1000) - 1; break;
      case "K":
        if (values[0] === 1) for (let i = 0; i <= column && i < lines[row].cells.length; i++) lines[row].cells[i] = [" ", ""];
        cut(lines[row], values[0] === 2 ? 0 : values[0] === 1 ? Infinity : column);
        break;
      case "J":
        if (values[0] >= 2) {
          // Everything: starts again with an empty terminal.
          terminal.replaceChildren();
          changed.clear();
          lines = [newLine()];
          row = 0;
        } else if (!values[0]) {
          cut(lines[row], column);
          for (const line of lines.slice(row + 1)) cut(line, 0);
        }
    }
  };
  const write = (text) => {
    text = unfinished + text;
    unfinished = "";
    // A code with its values, a title, a short code, a code not finished, a control character, a character.
    const tokens = /\x1b\[([\d;?]*)([@-~])|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[^[\]]|(\x1b[\s\S]{0,64})$|[\n\r\b\t]|[^\x00-\x1f]/gu;
    for (const [part, values, letter, rest] of text.matchAll(tokens)) {
      if (letter) command(letter, values ? values.split(/[;?]/).map(Number) : []);
      else if (rest) unfinished = rest;
      else if (part[0] === "\x1b") continue;
      else if (part === "\n") { goTo(row + 1); column = 0; }
      else if (part === "\r") column = 0;
      else if (part === "\b") column = Math.max(0, column - 1);
      else for (const char of part === "\t" ? " ".repeat(8 - (column % 8)) : [part]) {
        const line = lines[row];
        while (line.cells.length < column) line.cells.push([" ", ""]);
        line.cells[column++] = [char, css];
        changed.add(line);
      }
    }
    if (rendering) return;
    rendering = true;
    requestAnimationFrame(() => { rendering = false; render(); });
  };
  let rendering = false;
  const render = () => {
    const atBottom = followsEnd;
    for (const line of changed) {
      const runs = [];
      for (const [char, css] of line.cells) {
        if (runs.at(-1)?.css !== css) runs.push({ css, text: "" });
        runs.at(-1).text += char;
      }
      line.element.replaceChildren(...runs.map(({ css, text }) => {
        if (!css) return text;
        const span = document.createElement("span");
        span.style.cssText = css;
        span.textContent = text;
        return span;
      }));
    }
    changed.clear();
    if (atBottom) terminal.scrollTop = terminal.scrollHeight;
  };
  // Shows the new lines, unless it was scrolled up.
  let followsEnd = true;
  terminal.addEventListener("scroll", () => { followsEnd = terminal.scrollTop + terminal.clientHeight >= terminal.scrollHeight - 30; });
  addEventListener("resize", () => { if (followsEnd) terminal.scrollTop = terminal.scrollHeight; });

  // --- What is typed: a field at the end of the text, only while the example waits for it ---
  const input = document.createElement("input");
  Object.assign(input, { id: "input", autocomplete: "off", spellcheck: false, enterKeyHint: "send" });
  input.setAttribute("aria-label", "Input of the example");
  const showInput = () => {
    render();
    lines[row].element.append(input);
    // Not while something else of the page is used, like the search.
    if (document.hasFocus()) input.focus();
    terminal.scrollTop = terminal.scrollHeight;
  };
  // `null`: the end of the input.
  const submit = (line) => {
    if (paused || asked?.answer || asked?.ask !== "input") return;
    input.remove();
    input.value = "";
    write((line ?? "") + "\n");
    answer({ line });
  };
  input.addEventListener("keydown", (event) => {
    if (event.isComposing) return;
    const end = event.ctrlKey && event.key.toLowerCase() === "d";
    if (event.key !== "Enter" && !end) return;
    event.preventDefault();
    submit(end ? input.value || null : input.value);
  });
  const focusInput = () => { if (input.isConnected && String(getSelection()) === "") input.focus(); };
  addEventListener("focus", focusInput);
  terminal.addEventListener("click", focusInput);

  // --- What the example waits for, see `console-sw.js` ---
  const channel = new BroadcastChannel("hexga-console-" + run);
  let asked = null, outputs = 0, paused = false, pausedAt = 0, pausedTotal = 0, timer = 0;
  const answer = (values) => {
    asked.answer = { paused: pausedTotal, ...values };
    channel.postMessage({ call: asked.call, answer: asked.answer });
    showStatus();
  };
  // Goes on with what was asked: once everything written before is here, and not while paused.
  const proceed = () => {
    if (!asked || asked.answer || paused || outputs < asked.outputs) return;
    if (asked.ask === "input") {
      if (!input.isConnected) showInput();
      showStatus();
    } else if (asked.ask === "sleep") {
      clearTimeout(timer);
      asked.begin = performance.now();
      timer = setTimeout(() => answer({}), asked.ms);
    } else {
      answer({});
    }
  };
  channel.onmessage = ({ data }) => {
    if (!data.ask) return;
    if (asked?.call !== data.call) {
      asked = data;
      proceed();
    } else if (asked.answer) {
      // Asked again: the last request was too long for the browser.
      channel.postMessage({ call: asked.call, answer: asked.answer });
    }
  };

  let ended = null, started = false;
  const showStatus = () => {
    const waits = !paused && input.isConnected;
    const text = ended ?? (paused ? "Paused" : waits ? "Waiting for your input: type it, then Enter (Ctrl+D: no more input)" : started ? "Running" : "Loading");
    if (status.textContent !== text) status.textContent = text;
    document.body.classList.toggle("waiting", waits);
    again.hidden = ended === null;
    input.disabled = paused;
  };
  window.hexgaLogs = [];
  window.hexgaSetPaused = (pause) => {
    if (pause === paused) return;
    // Nothing to pause anymore: the button of the page goes back.
    if (pause && ended !== null) { dispatchEvent(new CustomEvent("hexga-resume")); return; }
    paused = pause;
    if (pause) {
      pausedAt = performance.now();
      if (asked?.begin && !asked.answer) {
        clearTimeout(timer);
        asked.ms = Math.max(0, asked.ms - (pausedAt - asked.begin));
      }
    } else {
      pausedTotal += performance.now() - pausedAt;
    }
    document.body.classList.toggle("paused", pause);
    showStatus();
    proceed();
    if (!pause) focusInput();
  };
  const resume = () => {
    window.hexgaSetPaused(false);
    dispatchEvent(new CustomEvent("hexga-resume"));
  };
  document.getElementById("paused").addEventListener("click", resume);
  again.addEventListener("click", () => location.reload());
  const end = (text, failed) => {
    ended = text;
    document.body.classList.toggle("failed", !!failed);
    if (paused) resume();
    showStatus();
  };

  // --- The example ---
  const prepare = async () => {
    const workers = navigator.serviceWorker;
    if (!workers) return;
    await workers.register(root + "console-sw.js", { scope: root });
    if (workers.controller) return;
    // The first visit, or a forced reload: nothing controls this page yet.
    await new Promise((resolve) => {
      workers.addEventListener("controllerchange", resolve, { once: true });
      setTimeout(resolve, 3000);
      workers.ready.then((registration) => registration.active.postMessage("claim"));
    });
  };
  showStatus();
  prepare().catch((error) => console.warn(error)).then(() => {
    const worker = new Worker(`${root}console-worker.js?v=${settings.version}`);
    worker.onerror = (event) => end(`Stopped: ${event.message ?? "the example was not loaded"}`, true);
    worker.onmessage = ({ data }) => {
      if (data.text !== undefined) {
        outputs++;
        write(data.text);
        proceed();
      } else if (data.started) {
        started = true;
        showStatus();
      } else {
        const after = data.seconds === undefined ? "" : ` after ${data.seconds.toFixed(data.seconds < 10 ? 2 : 1)} s`;
        if (data.exit === 0) end("Finished" + after);
        else if (data.exit !== undefined) end(`Failed${after} (exit code ${data.exit})`, true);
        // A panic: its message is already written.
        else end(data.stopped.includes("unreachable") ? `Stopped${after}: it panicked` : `Stopped${after}: ${data.stopped}`, true);
      }
    };
    worker.postMessage({ ...settings, root, run, wasm: new URL(settings.wasm, location.href).href });
  });
}
