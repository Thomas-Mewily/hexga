use super::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum FileKind {
    File,
    Dir,
    Symlink,
}

pub type FileType = Option<FileKind>;

/// A file or a directory (ex: an opened file or the content of a directory, see [`FileSystemDynRead::dyn_read_at`]).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum FileOrDir<F, D> {
    File(F),
    Dir(D),
}

pub trait FileTypeExt {
    fn is_file(&self) -> bool;
    fn is_dir(&self) -> bool;
    fn is_symlink(&self) -> bool;
}

impl FileTypeExt for FileKind {
    fn is_file(&self) -> bool {
        matches!(self, FileKind::File)
    }
    fn is_dir(&self) -> bool {
        matches!(self, FileKind::Dir)
    }
    fn is_symlink(&self) -> bool {
        matches!(self, FileKind::Symlink)
    }
}
impl FileTypeExt for Option<FileKind> {
    fn is_file(&self) -> bool {
        self.as_ref().map(FileTypeExt::is_file).unwrap_or(false)
    }
    fn is_dir(&self) -> bool {
        self.as_ref().map(FileTypeExt::is_dir).unwrap_or(false)
    }
    fn is_symlink(&self) -> bool {
        self.as_ref().map(FileTypeExt::is_symlink).unwrap_or(false)
    }
}
