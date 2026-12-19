// Runs a console example (`wasm32-wasip1`) in a worker: the part of WASI (preview 1) that the `std` of Rust uses.
//
// The program blocks for real, as on desktop: `sleep`, `stdin` and the pause are synchronous requests answered later, see
// `console-sw.js`. Its disk is in memory, and starts with the files next to the examples of the crate.
"use strict";

const ERRNO = { SUCCESS: 0, BADF: 8, EXIST: 20, INVAL: 28, ISDIR: 31, NOENT: 44, NOSYS: 52, NOTDIR: 54, NOTEMPTY: 55, SPIPE: 70 };
const TYPE = { DEVICE: 2, DIRECTORY: 3, FILE: 4 };
class Exit { constructor(code) { this.code = code; } }
class Errno { constructor(code) { this.code = code; } }
const fail = (name) => { throw new Errno(ERRNO[name]); };

// --- What blocks ---

let root, run;
// The time spent paused, in ms: the clock of the program doesn't go on meanwhile.
let paused = 0;
const now = () => performance.now() - paused;
let calls = 0, outputs = 0, lastAsk = 0;
// False when the service worker doesn't answer (ex: private windows of Firefox): no pause and no input then.
let blocking = true;

// Asks the page, and waits for its answer: "check" (held while paused), "sleep" for `ms`, or "input" (a line).
function ask(what, ms = 0) {
  if (!blocking) return null;
  const call = ++calls;
  for (let failures = 0; failures < 3;) {
    let answer = null;
    try {
      const request = new XMLHttpRequest();
      request.open("GET", `${root}__hexga-console/${run}/${call}?ask=${what}&ms=${ms}&outputs=${outputs}`, false);
      request.send();
      answer = request.status === 200 ? JSON.parse(request.responseText) : null;
    } catch {}
    if (!answer) { failures++; continue; }
    if (answer.again) continue;
    paused = answer.paused;
    lastAsk = performance.now();
    return answer;
  }
  blocking = false;
  return null;
}
// Called by what the program does outside of itself: a pause holds it there.
function check() {
  if (performance.now() - lastAsk > 100) ask("check");
}
function sleep(ms) {
  const until = now() + ms;
  for (;;) {
    const left = until - now();
    if (left <= 0) return;
    // The answer takes a few ms to come: the end is waited here, to be precise.
    if (left > 6 && blocking) ask("sleep", left - 4);
  }
}

// --- The console ---

const encoder = new TextEncoder();
const decoders = { 1: new TextDecoder(), 2: new TextDecoder() };
function print(fd, bytes) {
  const text = decoders[fd].decode(bytes, { stream: true });
  if (!text) return;
  outputs++;
  postMessage({ text });
}
let typed = new Uint8Array(0);
function readInput(length) {
  if (!typed.length) {
    const answer = ask("input");
    if (!answer) print(2, encoder.encode("\n(This browser doesn't let the example wait for an input: try outside of a private window, or another browser)\n"));
    // The end of the input.
    if (typeof answer?.line !== "string") return typed;
    typed = encoder.encode(answer.line + "\n");
  }
  const read = typed.slice(0, length);
  typed = typed.slice(length);
  return read;
}

// --- The disk ---

let inodes = 0;
const wallTime = () => BigInt(Math.round((performance.timeOrigin + performance.now()) * 1000)) * 1000n;
const newNode = (type) => ({ type, inode: ++inodes, modified: wallTime(), ...(type === TYPE.DIRECTORY ? { entries: new Map() } : { data: new Uint8Array(0), size: 0 }) });
const disk = newNode(TYPE.DIRECTORY);
// The folder of the crate, from the one of the workspace (where the example runs).
let crateDir = "";

function parts(path) {
  // An absolute path from when it was built (`env!("CARGO_MANIFEST_DIR")`): the same place on this disk.
  const unix = path.replaceAll("\\", "/"), at = crateDir ? unix.indexOf("/" + crateDir) : -1;
  if (at >= 0 && ["/", undefined].includes(unix[at + 1 + crateDir.length])) path = unix.slice(at + 1);
  return path.split("/").filter((part) => part && part !== ".");
}
// The directory that has the last part of the path, and its name (`null`: the path is a directory, like `/` or `a/..`).
function locate(base, path) {
  const stack = [...(path.startsWith("/") ? [disk] : base.stack)], names = parts(path);
  const last = names.length && names.at(-1) !== ".." ? names.pop() : null;
  for (const name of names) {
    if (name === "..") { if (stack.length > 1) stack.pop(); continue; }
    const next = stack.at(-1).entries.get(name) ?? fail("NOENT");
    if (next.type !== TYPE.DIRECTORY) fail("NOTDIR");
    stack.push(next);
  }
  return { stack, parent: stack.at(-1), name: last, node: last === null ? stack.at(-1) : stack.at(-1).entries.get(last) };
}
const find = (fd, at, length) => locate(directory(fd), textAt(at, length));
const existing = (found) => found.node ?? fail("NOENT");
function resize(node, size) {
  if (size > node.data.length) {
    const data = new Uint8Array(Math.max(size, node.data.length * 2));
    data.set(node.data.subarray(0, node.size));
    node.data = data;
  } else if (size < node.size) {
    node.data.fill(0, size, node.size);
  }
  node.size = size;
}
function addFile(path, bytes) {
  const names = path.split("/"), name = names.pop();
  let folder = disk;
  for (const part of names) {
    if (!folder.entries.has(part)) folder.entries.set(part, newNode(TYPE.DIRECTORY));
    folder = folder.entries.get(part);
  }
  folder.entries.set(name, { ...newNode(TYPE.FILE), data: Uint8Array.from(bytes), size: bytes.length });
}

const device = () => ({ node: { type: TYPE.DEVICE, inode: 0, size: 0, modified: 0n } });
// The standard input and outputs, and the root of the disk.
const files = new Map([[0, device()], [1, device()], [2, device()], [3, { node: disk, stack: [disk], position: 0 }]]);
const opened = (fd) => files.get(fd) ?? fail("BADF");
const regular = (fd) => {
  const file = opened(fd);
  if (file.node.type !== TYPE.FILE) fail(file.node.type === TYPE.DIRECTORY ? "ISDIR" : "SPIPE");
  return file;
};
const directory = (fd) => {
  const file = opened(fd);
  return file.node.type === TYPE.DIRECTORY ? file : fail("NOTDIR");
};

// --- WASI ---

let memory, args = [];
const view = () => new DataView(memory.buffer);
const bytesAt = (at, length) => new Uint8Array(memory.buffer, at, length);
const textAt = (at, length) => new TextDecoder().decode(bytesAt(at, length));
const set32 = (at, value) => view().setUint32(at, value, true);
const set64 = (at, value) => view().setBigUint64(at, BigInt(value), true);
const vectors = (at, count) => Array.from({ length: count }, (_, i) => bytesAt(view().getUint32(at + 8 * i, true), view().getUint32(at + 8 * i + 4, true)));

function writeStat(at, node) {
  bytesAt(at, 64).fill(0);
  set64(at + 8, node.inode);
  view().setUint8(at + 16, node.type);
  set64(at + 24, 1);
  set64(at + 32, node.size ?? 0);
  for (const time of [40, 48, 56]) set64(at + time, node.modified);
}
function setTimes(node, modified, flags) {
  if (flags & 4) node.modified = modified;
  if (flags & 8) node.modified = wallTime();
}
function readAt(file, at, list) {
  let read = 0;
  for (const target of list) {
    const part = file.node.data.subarray(Math.min(at + read, file.node.size), Math.min(at + read + target.length, file.node.size));
    target.set(part);
    read += part.length;
    if (part.length < target.length) break;
  }
  return read;
}
function writeAt(file, at, list) {
  let written = 0;
  for (const bytes of list) {
    if (at + written + bytes.length > file.node.size) resize(file.node, at + written + bytes.length);
    file.node.data.set(bytes, at + written);
    written += bytes.length;
  }
  file.node.modified = wallTime();
  return written;
}

const wasi = {
  args_sizes_get(count, size) { set32(count, args.length); set32(size, args.reduce((sum, bytes) => sum + bytes.length, 0)); },
  args_get(pointers, buffer) {
    for (const bytes of args) {
      set32(pointers, buffer);
      bytesAt(buffer, bytes.length).set(bytes);
      pointers += 4;
      buffer += bytes.length;
    }
  },
  environ_sizes_get(count, size) { set32(count, 0); set32(size, 0); },
  environ_get() {},
  clock_res_get(_clock, at) { set64(at, 100_000); },
  clock_time_get(clock, _precision, at) {
    check();
    set64(at, clock === 0 ? wallTime() : Math.round(now() * 1e6));
  },
  random_get(at, length) { for (let i = 0; i < length; i += 65536) crypto.getRandomValues(bytesAt(at + i, Math.min(65536, length - i))); },
  sched_yield() { check(); },
  proc_exit(code) { throw new Exit(code); },
  // `sleep` waits for a clock.
  poll_oneoff(subscriptions, events, count, done) {
    const all = Array.from({ length: count }, (_, i) => subscriptions + 48 * i);
    const isClock = (at) => view().getUint8(at + 8) === 0;
    const left = (at) => {
      const time = Number(view().getBigUint64(at + 24, true)) / 1e6, absolute = view().getUint16(at + 40, true) & 1;
      return absolute ? time - (view().getUint32(at + 16, true) === 0 ? performance.timeOrigin + performance.now() : now()) : time;
    };
    let ready = all.filter((at) => !isClock(at));
    if (!ready.length && all.length) {
      const first = all.reduce((a, b) => (left(b) < left(a) ? b : a));
      sleep(left(first));
      ready = [first];
    }
    check();
    ready.forEach((at, i) => {
      const event = events + 32 * i, user = bytesAt(at, 8).slice(), type = view().getUint8(at + 8);
      bytesAt(event, 32).fill(0);
      bytesAt(event, 8).set(user);
      view().setUint8(event + 10, type);
    });
    set32(done, ready.length);
  },

  fd_prestat_get(fd, at) {
    if (fd !== 3) fail("BADF");
    set32(at, 0);
    set32(at + 4, 1);
  },
  fd_prestat_dir_name(fd, at) {
    if (fd !== 3) fail("BADF");
    bytesAt(at, 1)[0] = 47; // "/"
  },
  fd_fdstat_get(fd, at) {
    const file = opened(fd);
    bytesAt(at, 24).fill(0);
    view().setUint8(at, file.node.type);
    view().setUint16(at + 2, file.append ? 1 : 0, true);
    // A terminal can't seek (4) nor tell (32): how `is_terminal` knows.
    const rights = BigInt.asUintN(64, file.node.type === TYPE.DEVICE ? ~36n : ~0n);
    set64(at + 8, rights);
    set64(at + 16, rights);
  },
  fd_fdstat_set_flags(fd, flags) { opened(fd).append = !!(flags & 1); },
  fd_filestat_get(fd, at) { writeStat(at, opened(fd).node); },
  fd_filestat_set_size(fd, size) {
    const { node } = regular(fd);
    resize(node, Number(size));
    node.modified = wallTime();
  },
  fd_filestat_set_times(fd, _accessed, modified, flags) { setTimes(opened(fd).node, modified, flags); },
  fd_sync(fd) { opened(fd); },
  fd_datasync(fd) { opened(fd); },
  fd_advise(fd) { opened(fd); },
  fd_close(fd) { opened(fd); files.delete(fd); },
  fd_renumber(from, to) { files.set(to, opened(from)); files.delete(from); },
  fd_seek(fd, offset, whence, at) {
    const file = regular(fd), position = ([0, file.position, file.node.size][whence] ?? fail("INVAL")) + Number(offset);
    if (position < 0) fail("INVAL");
    file.position = position;
    set64(at, position);
  },
  fd_tell(fd, at) { set64(at, regular(fd).position); },
  fd_read(fd, list, count, read) {
    const targets = vectors(list, count);
    if (fd === 0) {
      const target = targets.find((bytes) => bytes.length);
      const bytes = target ? readInput(target.length) : [];
      target?.set(bytes);
      set32(read, bytes.length);
      return;
    }
    const file = regular(fd), length = readAt(file, file.position, targets);
    file.position += length;
    set32(read, length);
  },
  fd_pread(fd, list, count, offset, read) { set32(read, readAt(regular(fd), Number(offset), vectors(list, count))); },
  fd_write(fd, list, count, written) {
    const all = vectors(list, count);
    if (fd === 1 || fd === 2) {
      check();
      let length = 0;
      for (const bytes of all) {
        print(fd, bytes);
        length += bytes.length;
      }
      set32(written, length);
      return;
    }
    const file = regular(fd);
    if (file.append) file.position = file.node.size;
    const length = writeAt(file, file.position, all);
    file.position += length;
    set32(written, length);
  },
  fd_pwrite(fd, list, count, offset, written) { set32(written, writeAt(regular(fd), Number(offset), vectors(list, count))); },
  fd_readdir(fd, at, length, cookie, used) {
    const { node, stack } = directory(fd);
    const all = [[".", node], ["..", stack.at(-2) ?? node], ...node.entries];
    let end = 0;
    for (let i = Number(cookie); i < all.length && end < length; i++) {
      const [name, child] = all[i], text = encoder.encode(name), entry = new Uint8Array(24 + text.length), data = new DataView(entry.buffer);
      data.setBigUint64(0, BigInt(i + 1), true);
      data.setBigUint64(8, BigInt(child.inode), true);
      data.setUint32(16, text.length, true);
      data.setUint8(20, child.type);
      entry.set(text, 24);
      // Cut when there is no room left: the program asks again with more.
      const part = entry.subarray(0, length - end);
      bytesAt(at + end, part.length).set(part);
      end += part.length;
    }
    set32(used, end);
  },

  path_open(fd, _follow, at, length, flags, _rights, _inherited, fdFlags, result) {
    const found = find(fd, at, length);
    const [create, mustBeDirectory, exclusive, truncate] = [1, 2, 4, 8].map((flag) => !!(flags & flag));
    let { node } = found;
    if (node && create && exclusive) fail("EXIST");
    if (!node) {
      if (!create) fail("NOENT");
      node = newNode(TYPE.FILE);
      found.parent.entries.set(found.name, node);
      found.parent.modified = wallTime();
    }
    if (mustBeDirectory && node.type !== TYPE.DIRECTORY) fail("NOTDIR");
    if (truncate) {
      if (node.type !== TYPE.FILE) fail("ISDIR");
      resize(node, 0);
      node.modified = wallTime();
    }
    let free = 4;
    while (files.has(free)) free++;
    files.set(free, { node, stack: found.name === null ? found.stack : [...found.stack, node], position: 0, append: !!(fdFlags & 1) });
    set32(result, free);
  },
  path_filestat_get(fd, _follow, at, length, result) { writeStat(result, existing(find(fd, at, length))); },
  path_filestat_set_times(fd, _follow, at, length, _accessed, modified, flags) { setTimes(existing(find(fd, at, length)), modified, flags); },
  path_create_directory(fd, at, length) {
    const { node, parent, name } = find(fd, at, length);
    if (node) fail("EXIST");
    parent.entries.set(name, newNode(TYPE.DIRECTORY));
    parent.modified = wallTime();
  },
  path_remove_directory(fd, at, length) {
    const found = find(fd, at, length), node = existing(found);
    if (node.type !== TYPE.DIRECTORY) fail("NOTDIR");
    if (found.name === null) fail("INVAL");
    if (node.entries.size) fail("NOTEMPTY");
    found.parent.entries.delete(found.name);
    found.parent.modified = wallTime();
  },
  path_unlink_file(fd, at, length) {
    const found = find(fd, at, length);
    if (existing(found).type === TYPE.DIRECTORY) fail("ISDIR");
    found.parent.entries.delete(found.name);
    found.parent.modified = wallTime();
  },
  path_rename(fd, at, length, toFd, toAt, toLength) {
    const from = find(fd, at, length), to = find(toFd, toAt, toLength), node = existing(from);
    if (from.name === null || to.name === null || to.stack.includes(node)) fail("INVAL");
    if (to.node === node) return;
    if (to.node?.type === TYPE.DIRECTORY) {
      if (node.type !== TYPE.DIRECTORY) fail("ISDIR");
      if (to.node.entries.size) fail("NOTEMPTY");
    } else if (to.node && node.type === TYPE.DIRECTORY) {
      fail("NOTDIR");
    }
    from.parent.entries.delete(from.name);
    to.parent.entries.set(to.name, node);
    from.parent.modified = to.parent.modified = wallTime();
  },
  // There are no links on this disk.
  path_readlink(fd, at, length) {
    existing(find(fd, at, length));
    fail("INVAL");
  },
};

// The errors are numbers for the program; what is missing here is "not supported".
const imports = new Proxy(wasi, {
  get: (target, name) => (...values) => {
    if (!target[name]) return ERRNO.NOSYS;
    try {
      target[name](...values);
      return ERRNO.SUCCESS;
    } catch (error) {
      if (error instanceof Errno) return error.code;
      throw error;
    }
  },
});

onmessage = async ({ data }) => {
  ({ root, run } = data);
  crateDir = data.crate_dir;
  args = [encoder.encode(data.name + "\0")];
  let start = null;
  const seconds = () => (start === null ? undefined : (now() - start) / 1000);
  try {
    for (const [path, bytes] of Object.entries(data.files)) addFile(`${crateDir}/${path}`, bytes);
    const response = await fetch(data.wasm);
    if (!response.ok) throw new Error(`the example was not loaded (${response.status})`);
    const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), { wasi_snapshot_preview1: imports });
    memory = instance.exports.memory;
    postMessage({ started: true });
    start = now();
    try {
      instance.exports._start();
    } catch (error) {
      if (!(error instanceof Exit)) throw error;
      postMessage({ exit: error.code, seconds: seconds() });
      return;
    }
    postMessage({ exit: 0, seconds: seconds() });
  } catch (error) {
    postMessage({ stopped: String(error?.message ?? error), seconds: seconds() });
  }
};
