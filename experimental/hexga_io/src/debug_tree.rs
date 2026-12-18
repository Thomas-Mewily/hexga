use super::*;

/// Options for [`FsDebugTree::debug_tree_with`].
#[derive(Clone, Copy, Debug, Default)]
pub struct FsDebugTreeConfig {
    /// Maximum number of directory levels below the root. `None` includes every level.
    pub max_depth: Option<usize>,
    /// Append the size of each file in bytes.
    pub show_size: bool,
}

/// Format a file system as a Unix-style tree.
pub trait FsDebugTree: FileSystemRead {
    /// Include every subdirectory, without file sizes.
    fn debug_tree<P: AsRef<Path>>(&self, path: P) -> IoResult<String> {
        self.debug_tree_with(path, FsDebugTreeConfig::default())
    }

    /// Format the tree with the given options. Symbolic links are shown without following them.
    fn debug_tree_with<P: AsRef<Path>>(&self, path: P, config: FsDebugTreeConfig) -> IoResult<String> {
        let path = path.as_ref();
        let kind = self.file_type_at(path)?;
        let mut output = format!("{}", path.display());
        if kind == Some(FileKind::Dir) {
            output.push('/');
        }
        output.push('\n');
        if kind == Some(FileKind::Dir) {
            write_children(self, path, "", 0, config, &mut output)?;
        }
        Ok(output)
    }
}

impl<T: FileSystemRead + ?Sized> FsDebugTree for T {}

fn write_children<F: FileSystemRead + ?Sized>(fs: &F, dir: &Path, prefix: &str, depth: usize, config: FsDebugTreeConfig, output: &mut String) -> IoResult {
    if config.max_depth.is_some_and(|max| depth >= max) {
        return Ok(());
    }
    let mut entries = fs.read_dir_at(dir)?.collect::<IoResult<Vec<_>>>()?;
    entries.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    let count = entries.len();
    for (index, path) in entries.into_iter().enumerate() {
        let last = index + 1 == count;
        output.push_str(prefix);
        output.push_str(if last { "└── " } else { "├── " });
        output.push_str(&path.file_name().unwrap_or(path.as_os_str()).to_string_lossy());
        let metadata = fs.metadata_at(&path)?;
        if metadata.file_type() == Some(FileKind::Dir) {
            output.push('/');
        } else if metadata.file_type() == Some(FileKind::Symlink) {
            output.push_str(" -> ");
            output.push_str(&fs.read_link_at(&path)?.display().to_string());
        } else if config.show_size {
            output.push_str(&format!(" ({} bytes)", metadata.len()));
        }
        output.push('\n');
        if metadata.file_type() == Some(FileKind::Dir) {
            let next_prefix = format!("{prefix}{}", if last { "    " } else { "│   " });
            write_children(fs, &path, &next_prefix, depth + 1, config, output)?;
        }
    }
    Ok(())
}
