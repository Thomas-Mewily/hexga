//! A resource found either in its own file or as an entry of a loaded composite asset.
use super::*;
use std::str::FromStr;

pub struct ByReference;
pub struct ByValue;

enum Source<T: Load + Save + Async, V: Load + Save + Async> {
    Composite(Asset<T>),
    File(Asset<V>),
}

/// An editable copy of one resource. The source asset stays alive until this portion is dropped.
pub struct Portion<T: Load + Save + Async, I, V: Load + Save + Async, A = ByReference> {
    source: Source<T, V>,
    index: Option<I>,
    value: V,
    marker: PhantomData<A>,
}

impl<T, I, V, A> Portion<T, I, V, A>
where
    T: Load + Save + Async,
    I: FromStr + Clone,
    V: Load + Save + Async + Clone,
{
    fn load_with(path: impl AsRef<Path>, get: impl Fn(&T, &I) -> Option<V>) -> FileResult<Self> {
        let path = path.as_ref();
        if Fs.resolve_path(path).is_ok_and(|resolved| Fs.metadata_at(resolved).is_ok_and(|metadata| metadata.file_type() == Some(hexga_io::FileKind::File))) {
            let asset = Asset::<V>::load(path)?;
            let value = (*asset.value()).clone();
            return Ok(Self { source: Source::File(asset), index: None, value, marker: PhantomData });
        }
        let mut file = path;
        while let Some(parent) = file.parent() {
            if parent.as_os_str().is_empty() {
                break;
            }
            file = parent;
            if !Fs.resolve_paths(file).is_ok_and(|paths| paths.iter().any(|path| Fs.metadata_at(path).is_ok_and(|metadata| metadata.file_type() == Some(hexga_io::FileKind::File)))) {
                continue;
            }
            let rest = path.strip_prefix(file).unwrap_or(path).iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/");
            let without_extension = Path::new(&rest).with_extension("").to_string_lossy().replace('\\', "/");
            let asset = Asset::<T>::load(file)?;
            for name in [rest.as_str(), without_extension.as_str()] {
                if let Ok(index) = I::from_str(name) {
                    let value = {
                        let guard = asset.value();
                        get(&*guard, &index)
                    };
                    if let Some(value) = value {
                        return Ok(Self { source: Source::Composite(asset), index: Some(index), value, marker: PhantomData });
                    }
                }
            }
        }
        Err(FileError::new(IoErrorKind::NotFound).with_path(Some(path.to_path_buf())))
    }

    fn save_with(&mut self, set: impl Fn(&mut T, &I, V) -> bool) -> FileResult {
        match &mut self.source {
            Source::File(asset) => {
                *asset.value_mut() = self.value.clone();
                asset.save()
            }
            Source::Composite(asset) => {
                let index = self.index.as_ref().expect("composite portion has an index");
                if !set(&mut *asset.value_mut(), index, self.value.clone()) {
                    return Err(FileError::new(IoErrorKind::NotFound));
                }
                asset.save()
            }
        }
    }

    pub fn index(&self) -> Option<&I> {
        self.index.as_ref()
    }

    pub fn file(&self) -> Option<PathBuf> {
        match &self.source {
            Source::File(asset) => asset.get_path(),
            Source::Composite(asset) => asset.get_path(),
        }
    }

    pub fn into_inner(self) -> V {
        self.value
    }
}

impl<T, I, V> Portion<T, I, V, ByReference>
where
    T: Load + Save + Async,
    I: FromStr + Clone,
    V: Load + Save + Async + Clone,
    for<'a> T: Get<&'a I, Output = V> + GetMut<&'a I, OutputMut = V>,
{
    pub fn load(path: impl AsRef<Path>) -> FileResult<Self> {
        Self::load_with(path, |asset, index| Get::get(asset, index).map(|value| (*value).clone()))
    }

    pub fn save(&mut self) -> FileResult {
        self.save_with(|asset, index, value| GetMut::get_mut(asset, index).is_some_and(|mut slot| { *slot = value; true }))
    }
}

impl<T, I, V> Portion<T, I, V, ByValue>
where
    T: Load + Save + Async + Get<I, Output = V> + GetMut<I, OutputMut = V>,
    I: FromStr + Clone,
    V: Load + Save + Async + Clone,
{
    pub fn load(path: impl AsRef<Path>) -> FileResult<Self> {
        Self::load_with(path, |asset, index| Get::get(asset, index.clone()).map(|value| (*value).clone()))
    }

    pub fn save(&mut self) -> FileResult {
        self.save_with(|asset, index, value| GetMut::get_mut(asset, index.clone()).is_some_and(|mut slot| { *slot = value; true }))
    }
}

impl<T: Load + Save + Async, I, V: Load + Save + Async, A> Deref for Portion<T, I, V, A> {
    type Target = V;
    fn deref(&self) -> &V {
        &self.value
    }
}
impl<T: Load + Save + Async, I, V: Load + Save + Async, A> DerefMut for Portion<T, I, V, A> {
    fn deref_mut(&mut self) -> &mut V {
        &mut self.value
    }
}

impl<T, I, V, A> Debug for Portion<T, I, V, A>
where
    T: Load + Save + Async,
    I: Debug,
    V: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Portion").field("index", &self.index).field("value", &self.value).finish()
    }
}

impl<T, I, V, A> Clone for Portion<T, I, V, A>
where
    T: Load + Save + Async,
    I: Clone,
    V: Load + Save + Async + Clone,
{
    fn clone(&self) -> Self {
        Self { source: match &self.source {
            Source::Composite(asset) => Source::Composite(asset.clone_handle()),
            Source::File(asset) => Source::File(asset.clone_handle()),
        }, index: self.index.clone(), value: self.value.clone(), marker: PhantomData }
    }
}

#[cfg(feature = "serde")]
impl<T, I, V, A> Serialize for Portion<T, I, V, A>
where
    T: Load + Save + Async,
    V: Load + Save + Async + Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T, I, V, A> Deserialize<'de> for Portion<T, I, V, A>
where
    T: Load + Save + Async,
    V: Load + Save + Async + Clone,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <V as Deserialize>::deserialize(deserializer)?;
        Ok(Self { source: Source::File(Asset::from_value(value.clone())), index: None, value, marker: PhantomData })
    }
}

impl<T, I, V> Load for Portion<T, I, V, ByReference>
where
    T: Load + Save + Async,
    I: FromStr + Clone,
    V: Load + Save + Async + Clone,
    for<'a> T: Get<&'a I, Output = V> + GetMut<&'a I, OutputMut = V>,
    for<'de> Self: CfgDeserialize<'de>,
{
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        Self::load(path)
    }
}

impl<T, I, V> Load for Portion<T, I, V, ByValue>
where
    T: Load + Save + Async + Get<I, Output = V> + GetMut<I, OutputMut = V>,
    I: FromStr + Clone,
    V: Load + Save + Async + Clone,
    for<'de> Self: CfgDeserialize<'de>,
{
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        Self::load(path)
    }
}

impl<T, I, V> Save for Portion<T, I, V, ByReference>
where
    T: Load + Save + Async,
    I: FromStr + Clone,
    V: Load + Save + Async + Clone,
    for<'a> T: Get<&'a I, Output = V> + GetMut<&'a I, OutputMut = V>,
    Self: CfgSerialize,
{
    fn save_to_fs_at<P: AsRef<Path>>(&self, _path: P) -> FileResult {
        Portion::<T, I, V, ByReference>::save(&mut self.clone())
    }
}

impl<T, I, V> Save for Portion<T, I, V, ByValue>
where
    T: Load + Save + Async + Get<I, Output = V> + GetMut<I, OutputMut = V>,
    I: FromStr + Clone,
    V: Load + Save + Async + Clone,
    Self: CfgSerialize,
{
    fn save_to_fs_at<P: AsRef<Path>>(&self, _path: P) -> FileResult {
        Portion::<T, I, V, ByValue>::save(&mut self.clone())
    }
}
