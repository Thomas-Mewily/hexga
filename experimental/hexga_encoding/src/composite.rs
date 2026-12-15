//! Composite files: a path that continues inside a file, to reach a resource in it (see [`FileIndexed`] and [`Portion`]).
use super::*;
use std::str::FromStr;

pub(crate) mod prelude {
    pub use super::{ByReference, ByValue, Portion};
    pub use super::traits::*;
}

pub(crate) mod traits {
    pub use super::FileIndexed;
}

/// Pass the parsed index by reference to [`Get`] and [`GetMut`].
pub struct ByReference;
/// Pass the parsed index by value to [`Get`] and [`GetMut`].
pub struct ByValue;

/// A file made of other resources (its items). The path of an item is the path of the file followed by the index of the
/// item:
///
/// | The file                      | Its content                       | The path of an item | The item              |
/// | ----------------------------- | --------------------------------- | ------------------- | --------------------- |
/// | `french.json`                 | `{"hello": "bonjour"}`            | `french/hello`      | `"bonjour"`           |
/// | `values.ron`                  | `['a', 'b', 'c']`                 | `values/1`          | `'b'`                 |
/// | `texture.png` + `texture.ron` | an image, and the regions in it   | `texture/grass`     | a region of the image |
///
/// So a path finds a resource, not always a file: a file is a resource, and it can be made of other resources.
///
/// The items can be read and changed, not added or removed: adding an item to a composite file is not supported.
///
/// Automatically implemented for collections with [`Get`] and [`GetMut`]. Use [`ByReference`] when they accept `&Index`
/// (maps), or [`ByValue`] when they accept `Index` (vectors).
pub trait FileIndexed<Index: FromStr + Clone, Item, Access = ByReference>: Load + Save {
    /// A copy of the item, if it exists.
    fn item(&self, index: &Index) -> Option<Item>;
    /// Replace an existing item. Fail if there is no item at this index: adding one is not supported.
    fn set_item(&mut self, index: &Index, item: Item) -> EncodeResult;

    /// The resource at this path: an item of a composite file, or its own file (see [`Portion::load`]).
    fn load_portion<P: AsRef<Path>>(path: P) -> FileResult<Portion<Self, Index, Item, Access>>
    where
        Item: Load,
    {
        Portion::<Self, Index, Item, Access>::load(path)
    }
}

/// A resource found with a path: its own file, or an item of a composite file (see [`FileIndexed`]).
///
/// It is used as the value it holds (with [`Deref`] and [`DerefMut`]), and saved where it was found: saving an item of a
/// composite file only changes this item.
///
/// The same path works for both layouts. `Portion::<HashMap<String, String>, String, String>::load("french/hello")` loads:
///
/// - the file `french/hello` (`french/hello.json`...) if it exists: flattened, one file per item;
/// - else the item `hello` of the composite file `french` (`french.json`...).
///
/// The composite file is looked for in each parent of the path, the closest first (`a/b/c`: the item `c` of `a/b`, then
/// the item `b/c` of `a`). The index is the rest of the path, also tried without its extension (`texture/grass.png`:
/// `grass`).
///
/// The composite file is not kept loaded: it is read again when the item is saved, so its other items are saved as they
/// are in the file.
pub struct Portion<C, Index, Item, Access = ByReference>
where
    Index: FromStr + Clone,
    C: FileIndexed<Index, Item, Access>,
{
    value: Item,
    /// Its own file, or the composite file.
    file: PathBuf,
    /// Where it is in the composite file: `None` in its own file.
    index: Option<Index>,
    marker: std::marker::PhantomData<(C, Access)>,
}

impl<C, Index, Item, Access> Portion<C, Index, Item, Access>
where
    Index: FromStr + Clone,
    C: FileIndexed<Index, Item, Access>,
{
    /// Load the resource at this path (see [`Portion`]).
    pub fn load<P: AsRef<Path>>(path: P) -> FileResult<Self>
    where
        Item: Load,
    {
        let path = path.as_ref();
        // Its own file
        if is_a_file(path) {
            let (value, resolved) = Item::load_from_fs_resolved(path)?;
            return Ok(Self { value, file: resolved.unwrap_or_else(|| path.to_path_buf()), index: None, marker: std::marker::PhantomData });
        }

        // An item of a composite file, in a parent of the path
        let mut file = path;
        while let Some(parent) = file.parent()
            && !parent.as_os_str().is_empty()
        {
            file = parent;
            if !has_a_file(file) {
                continue;
            }
            let rest: Vec<String> = path.strip_prefix(file).unwrap_or(path).iter().map(|part| part.to_string_lossy().into_owned()).collect();
            let rest = rest.join("/");
            let without_extension = Path::new(&rest).with_extension("").to_string_lossy().replace('\\', "/");
            let composite = C::load_from_fs(file)?;
            for index in [rest.as_str(), without_extension.as_str()] {
                if let Ok(index) = Index::from_str(index)
                    && let Some(value) = composite.item(&index)
                {
                    return Ok(Self { value, file: file.to_path_buf(), index: Some(index), marker: std::marker::PhantomData });
                }
            }
        }
        Err(FileError::new(IoErrorKind::NotFound).with_path(Some(path.to_path_buf())))
    }

    /// Save it where it was found: in its own file, or in its composite file (only this item changes in the file).
    pub fn save(&self) -> FileResult
    where
        Item: Save + Clone,
    {
        match &self.index {
            None => self.value.save_to_fs_at(&self.file),
            Some(index) => {
                let mut composite = C::load_from_fs(&self.file)?;
                composite.set_item(index, self.value.clone()).map_err(|e| e.at_path(Some(self.file.clone())))?;
                composite.save_to_fs(&self.file)
            }
        }
    }

    /// Its own file, or the composite file it is in.
    pub fn file(&self) -> &Path {
        &self.file
    }
    /// Where it is in its composite file: `None` if it is in its own file.
    pub fn index(&self) -> Option<&Index> {
        self.index.as_ref()
    }
    /// The value, without where it was found.
    pub fn into_inner(self) -> Item {
        self.value
    }
}

impl<C, Index, Item, Access> Deref for Portion<C, Index, Item, Access>
where
    Index: FromStr + Clone,
    C: FileIndexed<Index, Item, Access>,
{
    type Target = Item;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
impl<C, Index, Item, Access> DerefMut for Portion<C, Index, Item, Access>
where
    Index: FromStr + Clone,
    C: FileIndexed<Index, Item, Access>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}
impl<C, Index, Item, Access> Clone for Portion<C, Index, Item, Access>
where
    Index: FromStr + Clone,
    C: FileIndexed<Index, Item, Access>,
    Item: Clone,
{
    fn clone(&self) -> Self {
        Self { value: self.value.clone(), file: self.file.clone(), index: self.index.clone(), marker: std::marker::PhantomData }
    }
}
impl<C, Index, Item, Access> Debug for Portion<C, Index, Item, Access>
where
    Index: FromStr + Clone + Debug,
    C: FileIndexed<Index, Item, Access>,
    Item: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Portion").field("value", &self.value).field("file", &self.file).field("index", &self.index).finish()
    }
}

/// The path is a file (its extension can be missing).
fn is_a_file(path: &Path) -> bool {
    Fs.resolve_path(path).is_ok_and(|path| is_file_at(&path))
}
/// A file has this name, whatever its extension (a composite file can be made of multiple files, like an image and its
/// regions).
fn has_a_file(path: &Path) -> bool {
    Fs.resolve_paths(path).is_ok_and(|paths| paths.iter().any(|path| is_file_at(path)))
}
fn is_file_at(path: &Path) -> bool {
    Fs.metadata_at(path).is_ok_and(|metadata| metadata.file_type() == Some(hexga_io::FileKind::File))
}

fn no_item() -> EncodeError {
    EncodeError::custom("no item at this index: adding an item to a composite file is not supported")
}

impl<C, Index, Item> FileIndexed<Index, Item, ByReference> for C
where
    Index: FromStr + Clone,
    Item: Load + Save + Clone,
    C: Load + Save,
    for<'a> C: Get<&'a Index, Output = Item> + GetMut<&'a Index, OutputMut = Item>,
{
    fn item(&self, index: &Index) -> Option<Item> {
        Get::get(self, index).map(|item| (*item).clone())
    }

    fn set_item(&mut self, index: &Index, item: Item) -> EncodeResult {
        GetMut::replace(self, index, item).map(|_| ()).ok_or_else(no_item)
    }
}

impl<C, Index, Item> FileIndexed<Index, Item, ByValue> for C
where
    Index: FromStr + Clone,
    Item: Load + Save + Clone,
    C: Load + Save + Get<Index, Output = Item> + GetMut<Index, OutputMut = Item>,
{
    fn item(&self, index: &Index) -> Option<Item> {
        Get::get(self, index.clone()).map(|item| (*item).clone())
    }

    fn set_item(&mut self, index: &Index, item: Item) -> EncodeResult {
        GetMut::replace(self, index.clone(), item).map(|_| ()).ok_or_else(no_item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Translation = HashMap<String, String>;
    type TranslationPortion = Portion<Translation, String, String>;
    type LetterPortion = Portion<Vec<char>, usize, char, ByValue>;

    /// In memory, like on the web.
    fn in_memory<R>(f: impl FnOnce() -> R) -> R {
        Fs.scope_fs(FileSystem::new(hexga_io::FsMemory::default()), f)
    }

    #[test]
    fn a_map_composite_and_flattened() {
        in_memory(|| {
            let french = Translation::from([("hello".to_owned(), "bonjour".to_owned()), ("goodbye".to_owned(), "salut".to_owned())]);
            french.save("composite/french.json").unwrap();
            for (key, value) in &french {
                value.save(format!("flatten/french/{key}.json")).unwrap();
            }
            for root in ["composite", "flatten"] {
                let mut goodbye = TranslationPortion::load(format!("{root}/french/goodbye")).unwrap();
                assert_eq!(goodbye.index().is_some(), root == "composite");
                *goodbye = "au revoir".to_owned();
                goodbye.save().unwrap();
                assert_eq!(*TranslationPortion::load(format!("{root}/french/goodbye.json")).unwrap(), "au revoir");
                assert_eq!(*TranslationPortion::load(format!("{root}/french/hello")).unwrap(), "bonjour");
                assert!(TranslationPortion::load(format!("{root}/french/thanks")).is_err());
            }
            assert_eq!(Translation::load("composite/french").unwrap().len(), 2);
        });
    }

    #[test]
    fn a_vector_composite() {
        in_memory(|| {
            vec!['a', 'b', 'c'].save("letters.ron").unwrap();
            let mut b = LetterPortion::load("letters/1").unwrap();
            assert_eq!((*b, b.index()), ('b', Some(&1)));
            *b = 'B';
            b.save().unwrap();
            assert_eq!(Vec::<char>::load("letters").unwrap(), ['a', 'B', 'c']);
            // Adding an item is not supported
            assert!(LetterPortion::load("letters/3").is_err());
        });
    }
}
