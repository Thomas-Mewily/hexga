//! A view of what a file system has, to debug it: especially on the web, where it is in memory and can't be seen otherwise.
use super::*;
use std::collections::VecDeque;
use std::fmt::Write as _;

/// The page of [`FsSnapshot::to_html`]: `/*FILE_SYSTEM_DATA*/` is replaced by [`FsSnapshot::to_json`].
const FILE_SYSTEM_HTML: &str = include_str!("file_system.html");

/// How much [`FileSystemProfile::snapshot_at`] reads: a directory can be huge (a `target` directory...).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FsSnapshotLimit {
    /// The most entries (files, directories and links) read: the next ones are skipped, and the snapshot is
    /// [`FsSnapshot::truncated`]. The directories are read by level, so the first levels are always there.
    pub max_entries: usize,
    /// The content of a file is kept, to preview it, up to this many bytes. `0`: no content.
    pub max_file_content: u64,
    /// The content of all the files, in bytes: the files read after it is reached have none.
    pub max_total_content: u64,
}

impl FsSnapshotLimit {
    /// Only what is in the directories: no content.
    pub const TREE: Self = Self { max_entries: 20_000, max_file_content: 0, max_total_content: 0 };
}

/// What can be exported on a page: the tree, and the content of the small files.
impl Default for FsSnapshotLimit {
    fn default() -> Self {
        Self { max_entries: 20_000, max_file_content: 256 * 1024, max_total_content: 4 * 1024 * 1024 }
    }
}

/// A file, a directory or a link, and what is inside (see [`FileSystemProfile::snapshot_at`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsEntry {
    /// Its name. For the root of a snapshot: the path that was read.
    pub name: String,
    pub kind: FileType,
    /// The size in bytes: for a directory, of all the files read inside it.
    pub len: u64,
    pub modified: Option<SystemTime>,
    /// Kept for the small files (see [`FsSnapshotLimit`]).
    pub content: Option<Cow<'static, [u8]>>,
    /// The content of a directory, the directories first, then sorted by name.
    pub children: Vec<FsEntry>,
    /// Why it, or its content, couldn't be read.
    pub error: Option<String>,
}

impl FsEntry {
    /// The entries inside it, not counting itself.
    pub fn descendant_len(&self) -> usize {
        self.children.iter().map(|child| 1 + child.descendant_len()).sum()
    }

    /// The entry at `path`, relative to it (`/`-separated, or with the separator of the platform).
    pub fn get(&self, path: impl AsRef<Path>) -> Option<&FsEntry> {
        path.as_ref().components().try_fold(self, |entry, component| match component {
            std::path::Component::Normal(name) => entry.children.iter().find(|child| *child.name == *name.to_string_lossy()),
            std::path::Component::CurDir => Some(entry),
            _ => None,
        })
    }
}

/// What [`FileSystemProfile::snapshot_at`] read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsSnapshot {
    pub root: FsEntry,
    /// Some entries were not read: [`FsSnapshotLimit::max_entries`] was reached.
    pub truncated: bool,
    /// When it was read.
    pub time: SystemTime,
}

/// Seconds since the unix epoch, for the JSON.
fn unix_secs(time: SystemTime) -> Option<f64> {
    time.std_duration_since(SystemTime::UNIX_EPOCH).map(|since| since.as_secs_f64())
}

impl FsSnapshot {
    /// As JSON: `{"root":entry,"truncated":false,"time":1700000000.5}` with each entry
    /// `[name, kind, len, modified, error, content, [children...]]`: `kind` is `"file"`, `"dir"`, `"symlink"` or `null`,
    /// `modified` and `time` are in seconds since the unix epoch, `content` is in base64. Safe inside a `<script>`.
    pub fn to_json(&self) -> String {
        let mut json = String::from("{\"root\":");
        entry_json(&mut json, &self.root);
        let _ = write!(json, ",\"truncated\":{},\"time\":{}}}", self.truncated, number(unix_secs(self.time)));
        json
    }

    /// A page showing the tree, and the content of the files that have one, to open in a browser. The data is embedded:
    /// it works offline.
    ///
    /// The page can show another snapshot without being reloaded: its `hexga_fs_update(json)` takes a [`Self::to_json`]. When
    /// `window.hexga_fs_read(path)` is set (to a function returning the bytes, or `null`), it reads the files that have no
    /// content: the path is the one of the root joined with the names, with `/` (a live view of an app, like on the website).
    pub fn to_html(&self) -> String {
        FILE_SYSTEM_HTML.replace("/*FILE_SYSTEM_DATA*/", &self.to_json())
    }
}

fn number(value: Option<f64>) -> String {
    value.map_or_else(|| "null".to_owned(), |value| value.to_string())
}

fn entry_json(json: &mut String, entry: &FsEntry) {
    json.push('[');
    json_string(json, &entry.name);
    json.push(',');
    json.push_str(match entry.kind {
        Some(FileKind::File) => "\"file\"",
        Some(FileKind::Dir) => "\"dir\"",
        Some(FileKind::Symlink) => "\"symlink\"",
        _ => "null",
    });
    let _ = write!(json, ",{},{},", entry.len, number(entry.modified.and_then(unix_secs)));
    match &entry.error {
        Some(error) => json_string(json, error),
        None => json.push_str("null"),
    }
    json.push(',');
    match &entry.content {
        Some(content) => {
            json.push('"');
            base64(json, content);
            json.push('"');
        }
        None => json.push_str("null"),
    }
    json.push_str(",[");
    for (index, child) in entry.children.iter().enumerate() {
        if index != 0 {
            json.push(',');
        }
        entry_json(json, child);
    }
    json.push_str("]]");
}

/// A JSON string, also safe inside a `<script>` (no `<`).
pub(crate) fn json_string(output: &mut String, text: &str) {
    output.push('"');
    for c in text.chars() {
        match c {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '<' => output.push_str("\\u003c"),
            c if (c as u32) < 0x20 => {
                let _ = write!(output, "\\u{:04x}", c as u32);
            }
            c => output.push(c),
        }
    }
    output.push('"');
}

/// The standard base64, with padding.
fn base64(output: &mut String, bytes: &[u8]) {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    output.reserve(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let value = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for index in 0..4 {
            match index <= chunk.len() {
                true => output.push(ALPHABET[(value >> (18 - 6 * index) & 63) as usize] as char),
                false => output.push('='),
            }
        }
    }
}

/// See what a file system has: [`Self::snapshot_at`]. Implemented for every file system.
///
/// To see what is read and written, as it happens: a [`FsLog`] (its logs are also on the timeline of the profiler of the
/// engine).
pub trait FileSystemProfile: FileSystemRead {
    /// Reads the tree under `dir` (as it is, not resolved): what is in each directory, and the content of the small files,
    /// within `limit`. A directory that can't be read has an [`FsEntry::error`]: the rest is still read.
    ///
    /// Fails only when `dir` itself doesn't exist. `dir` can be a file.
    fn snapshot_at(&self, dir: impl AsRef<Path>, limit: FsSnapshotLimit) -> IoResult<FsSnapshot> {
        snapshot(self, dir.as_ref(), limit)
    }
}
impl<FS: FileSystemRead + ?Sized> FileSystemProfile for FS {}

/// A node read, before being moved to its parent.
struct Node {
    entry: FsEntry,
    path: PathBuf,
    parent: Option<usize>,
}

fn snapshot<FS: FileSystemRead + ?Sized>(fs: &FS, dir: &Path, limit: FsSnapshotLimit) -> IoResult<FsSnapshot> {
    let time = SystemTime::now();
    let metadata = fs.metadata_at(dir)?;
    let read = |name: String, path: &Path, metadata: IoResult<IoMetadata>| match metadata {
        // The size of a directory is the one of its files: added when they are read.
        Ok(metadata) => FsEntry { name, kind: metadata.file_type(), len: if metadata.file_type() == Some(FileKind::Dir) { 0 } else { metadata.len() }, modified: metadata.modified(), content: None, children: Vec::new(), error: None },
        Err(error) => FsEntry { name, kind: fs.file_type_at(path).ok().flatten(), len: 0, modified: None, content: None, children: Vec::new(), error: Some(error.to_string()) },
    };
    let mut nodes = vec![Node { entry: read(dir.display().to_string(), dir, Ok(metadata)), path: dir.to_owned(), parent: None }];
    let mut content_left = limit.max_total_content;
    let mut truncated = false;
    // By level: the first levels are read even when there are too many entries.
    let mut pending = VecDeque::from([0]);
    while let Some(index) = pending.pop_front() {
        let path = nodes[index].path.clone();
        match nodes[index].entry.kind {
            Some(FileKind::File) => {
                let len = nodes[index].entry.len;
                if len <= limit.max_file_content && len <= content_left {
                    match fs.read_bytes_at(&path) {
                        Ok(bytes) => {
                            content_left = content_left.saturating_sub(bytes.len() as u64);
                            nodes[index].entry.content = Some(bytes);
                        }
                        Err(error) => nodes[index].entry.error = Some(error.to_string()),
                    }
                }
            }
            Some(FileKind::Dir) => {
                let children = match fs.read_dir_at(&path) {
                    Ok(children) => children,
                    Err(error) => {
                        nodes[index].entry.error = Some(error.to_string());
                        continue;
                    }
                };
                for child in children {
                    let Ok(child) = child else { continue };
                    let Some(name) = child.file_name() else { continue };
                    if nodes.len() > limit.max_entries {
                        truncated = true;
                        break;
                    }
                    // Rebuilt from the name: a file system can list the content with another root.
                    let child = path.join(name);
                    let entry = read(name.to_string_lossy().into_owned(), &child, fs.metadata_at(&child));
                    pending.push_back(nodes.len());
                    nodes.push(Node { entry, path: child, parent: Some(index) });
                }
            }
            _ => {}
        }
    }
    // From the last one: the children are moved to their parent before it is moved to its own.
    while nodes.len() > 1 {
        let node = nodes.pop().expect("more than one node");
        let parent = &mut nodes[node.parent.expect("only the root has no parent")].entry;
        // Its own files are already in its size: its children were moved before it.
        parent.len += node.entry.len;
        parent.children.push(node.entry);
    }
    let mut root = nodes.pop().expect("the root").entry;
    sort(&mut root);
    Ok(FsSnapshot { root, truncated, time })
}

/// The directories first, then by name.
fn sort(entry: &mut FsEntry) {
    entry.children.sort_by(|a, b| (a.kind != Some(FileKind::Dir)).cmp(&(b.kind != Some(FileKind::Dir))).then_with(|| a.name.cmp(&b.name)));
    entry.children.iter_mut().for_each(sort);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_is_the_standard_one() {
        let encode = |bytes: &[u8]| {
            let mut text = String::new();
            base64(&mut text, bytes);
            text
        };
        assert_eq!(encode(b""), "");
        assert_eq!(encode(b"f"), "Zg==");
        assert_eq!(encode(b"fo"), "Zm8=");
        assert_eq!(encode(b"foo"), "Zm9v");
        assert_eq!(encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(encode(&[0xff, 0xfe, 0x00]), "//4A");
    }

    #[test]
    fn a_snapshot_has_the_tree_and_the_small_files() {
        let fs = FsMemory::default();
        fs.write_bytes_at("data/b.txt", b"hello").unwrap();
        fs.write_bytes_at("data/a/deep.bin", vec![7u8; 100]).unwrap();
        fs.write_bytes_at("data/big.bin", vec![1u8; 2000]).unwrap();
        fs.write_bytes_at("other.txt", b"not in data").unwrap();

        let limit = FsSnapshotLimit { max_file_content: 1000, ..Default::default() };
        let snapshot = fs.snapshot_at("data", limit).unwrap();
        assert!(!snapshot.truncated);
        let root = &snapshot.root;
        assert_eq!(root.name, "data");
        assert_eq!(root.kind, Some(FileKind::Dir));
        // The directories first.
        assert_eq!(root.children.iter().map(|child| child.name.as_str()).collect::<Vec<_>>(), ["a", "b.txt", "big.bin"]);
        assert_eq!(root.descendant_len(), 4);
        assert_eq!(root.len, 2105);
        assert_eq!(root.get("a").unwrap().len, 100);
        assert_eq!(root.get("b.txt").unwrap().content.as_deref(), Some(&b"hello"[..]));
        assert_eq!(root.get("a/deep.bin").unwrap().content.as_ref().map(|content| content.len()), Some(100));
        // Too big to be kept.
        assert_eq!(root.get("big.bin").unwrap().content, None);
        assert!(root.get("other.txt").is_none());

        let json = snapshot.to_json();
        assert!(json.starts_with("{\"root\":[\"data\",\"dir\",2105,"));
        assert!(str::contains(&json, "[\"b.txt\",\"file\",5,"));
        assert!(str::contains(&json, ",\"aGVsbG8=\",[]]"));
        assert!(str::contains(&json, "\"truncated\":false"));
        let html = snapshot.to_html();
        assert!(!str::contains(&html, "/*FILE_SYSTEM_DATA*/") && str::contains(&html, &json));
    }

    #[test]
    fn the_limits_are_kept() {
        let fs = FsMemory::default();
        for index in 0..10 {
            fs.write_bytes_at(format!("dir/sub/{index}.txt"), b"0123456789").unwrap();
        }
        fs.write_bytes_at("dir/top.txt", b"top").unwrap();
        let snapshot = fs.snapshot_at("dir", FsSnapshotLimit { max_entries: 4, ..Default::default() }).unwrap();
        assert!(snapshot.truncated);
        // The first level is there.
        assert!(snapshot.root.get("top.txt").is_some() && snapshot.root.get("sub").is_some());
        assert_eq!(snapshot.root.descendant_len(), 4);

        let snapshot = fs.snapshot_at("dir", FsSnapshotLimit { max_total_content: 25, ..Default::default() }).unwrap();
        let with_content = snapshot.root.get("sub").unwrap().children.iter().filter(|child| child.content.is_some()).count();
        // `top.txt` first (3 bytes), then 2 files of 10 bytes.
        assert_eq!(with_content, 2);
        assert!(snapshot.root.get("top.txt").unwrap().content.is_some());

        let tree = fs.snapshot_at("dir", FsSnapshotLimit::TREE).unwrap();
        assert!(tree.root.get("top.txt").unwrap().content.is_none());
    }

    /// Like `Fs` on the web: its current directory, in memory.
    #[test]
    fn the_current_directory_of_a_memory_can_be_read() {
        let cwd = CurrentWorkingDirectory::new(FileSystem::new(FsMemory::default()));
        cwd.write_bytes_at("a/b.txt", b"x").unwrap();
        let snapshot = cwd.snapshot_at(&*cwd.current_dir(), FsSnapshotLimit::default()).unwrap();
        assert_eq!(snapshot.root.get("a/b.txt").and_then(|entry| entry.content.as_deref()), Some(&b"x"[..]));
        // The path given to read a file, as the page builds it: the root joined with the names.
        let path = format!("{}/a/b.txt", snapshot.root.name.trim_end_matches('/'));
        assert_eq!(&*cwd.read_bytes_at(path).unwrap(), b"x");
    }

    #[test]
    fn a_missing_dir_fails_and_a_file_can_be_read() {
        let fs = FsMemory::default();
        assert!(fs.snapshot_at("missing", FsSnapshotLimit::default()).is_err());
        fs.write_bytes_at("file.txt", b"alone").unwrap();
        let snapshot = fs.snapshot_at("file.txt", FsSnapshotLimit::default()).unwrap();
        assert_eq!(snapshot.root.kind, Some(FileKind::File));
        assert_eq!(snapshot.root.content.as_deref(), Some(&b"alone"[..]));
    }

    #[test]
    fn a_name_cant_end_the_script() {
        let fs = FsMemory::default();
        // Refused by the checked writes (see `CrossplatformPath`), but a file system can have it.
        fs.dyn_write_bytes_at(Path::new("dir/a<b>\".txt"), Cow::Borrowed(b"")).unwrap();
        let json = fs.snapshot_at("dir", FsSnapshotLimit::default()).unwrap().to_json();
        assert!(str::contains(&json, "\"a\\u003cb>\\\".txt\"") && !str::contains(&json, "<"));
    }
}
