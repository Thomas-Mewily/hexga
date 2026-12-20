//! A pack in a folder ([`Animations::load_folder`], [`Animations::save_folder`]): [`AnimationFile`] loads and saves its
//! models, one file each.
use super::*;
use hexga_encoding::FormatMarkup;
use hexga_io::FileKind;

/// The file describing the animations made of the other ones, in the folder of a pack and in its sub folders.
pub const ANIMATIONS_FILE: &str = "animations.ron";

/// A model stored in its own file, in the folder of a pack (see [`Animations::load_folder`]).
///
/// The models saved with their [`Load`] and [`Save`] impls implement [`AnimationFileLoadSave`] to get it. An [`Asset`],
/// an `Rc` or an `Arc` of them implement it too.
pub trait AnimationFile: Sized {
    /// The extensions of the files it is loaded from: the other files of the folder are not animations.
    fn animation_file_extensions() -> impl Iterator<Item = &'static extension>;
    /// The extension of the file of a new animation: the format it is saved in.
    fn animation_file_extension(&self) -> &'static extension;

    fn load_animation_file(path: &Path) -> FileResult<Self>;
    fn save_animation_file(&self, path: &Path) -> FileResult;
}

/// Saved and loaded in its own file with its [`Load`] and [`Save`] impls: gives [`AnimationFile`].
///
/// Its files are the ones of its custom extensions (see [`Load::load_custom_extensions`]), and the data files (`.ron`,
/// `.json`, `.xml`).
pub trait AnimationFileLoadSave: Load + Save {}
impl<T, I> AnimationFileLoadSave for AnimationModel<T, I> where Self: Load + Save {}

impl<T> AnimationFile for T
where
    T: AnimationFileLoadSave,
{
    fn animation_file_extensions() -> impl Iterator<Item = &'static extension> {
        file_extensions::<T>()
    }
    fn animation_file_extension(&self) -> &'static extension {
        T::save_prefered_extension()
    }
    fn load_animation_file(path: &Path) -> FileResult<Self> {
        T::load_from_fs_at(path)
    }
    fn save_animation_file(&self, path: &Path) -> FileResult {
        self.save_to_fs_at(path)
    }
}

/// Loaded as an asset (with [`Load`]): shared with everything loading the same file, and hot reloaded.
impl<T> AnimationFile for Asset<T>
where
    T: AnimationFile + Load + Save + Async,
{
    fn animation_file_extensions() -> impl Iterator<Item = &'static extension> {
        T::animation_file_extensions()
    }
    fn animation_file_extension(&self) -> &'static extension {
        self.value().animation_file_extension()
    }
    fn load_animation_file(path: &Path) -> FileResult<Self> {
        <Asset<T> as FileSystemLoadSave<T>>::load(path)
    }
    /// Saves its value at this path (the asset keeps its path).
    fn save_animation_file(&self, path: &Path) -> FileResult {
        self.value().save_animation_file(path)
    }
}

macro_rules! impl_animation_file_for_pointer {
    ($($pointer:ident),*) => {
        $(
            impl<T> AnimationFile for $pointer<T>
            where
                T: AnimationFile,
            {
                fn animation_file_extensions() -> impl Iterator<Item = &'static extension> {
                    T::animation_file_extensions()
                }
                fn animation_file_extension(&self) -> &'static extension {
                    (**self).animation_file_extension()
                }
                fn load_animation_file(path: &Path) -> FileResult<Self> {
                    T::load_animation_file(path).map($pointer::new)
                }
                fn save_animation_file(&self, path: &Path) -> FileResult {
                    (**self).save_animation_file(path)
                }
            }
        )*
    };
}
impl_animation_file_for_pointer!(Rc, Arc);

/// The custom extensions, and the ones of the data files.
fn file_extensions<T: Load>() -> impl Iterator<Item = &'static extension> {
    T::load_custom_extensions().chain(FormatMarkup::ALL.iter().map(|format| format.extension()))
}

/// A data file (`.ron`, `.json`...): when files have the same name, it is the animation, and the other ones are the files
/// it refers to (like the texture of a sprite sheet).
fn is_data_extension(extension: &str) -> bool {
    FormatMarkup::ALL.iter().any(|format| format.extension() == extension)
}

fn is_dir(path: &Path) -> bool {
    matches!(Fs.file_type_at(path), Ok(Some(FileKind::Dir)))
}

fn io_error(path: &Path) -> impl FnOnce(IoError) -> FileError {
    let path = path.to_path_buf();
    move |e| FileError::new(e).with_path(Some(path))
}

fn error(path: &Path, reason: String) -> FileError {
    EncodeError::custom(reason).at_path(Some(path.to_path_buf()))
}

/// `"xmas/party"` → `("xmas/", "party")`.
fn split_name(name: &str) -> (&str, &str) {
    match name.rfind('/') {
        Some(index) => name.split_at(index + 1),
        None => ("", name),
    }
}

impl<M> Animations<M>
where
    M: AnimationFile,
{
    /// Loads the pack in this folder (also done by [`Load`] for a folder):
    ///
    /// - Every file is an animation (see [`AnimationFile`]), named after its path in the folder without its extension
    ///   (`xmas/idle.gif` is `xmas/idle`). When files have the same name, the data file (`.ron`, `.json`...) is the
    ///   animation, and the other ones are the files it refers to.
    /// - [`ANIMATIONS_FILE`] (`animations.ron`) describes the animations made of the other ones, the default one and the
    ///   transitions (in the format of a pack serialized in a file). In a sub folder, its names are the ones of the sub
    ///   folder (`xmas/animations.ron` defining `party` defines `xmas/party`), and the names it refers to are the ones of
    ///   the sub folder first: `/idle` is the `idle` at the root. Its default animation is ignored.
    pub fn load_folder(path: impl AsRef<Path>) -> FileResult<Self>
    where
        Self: for<'de> CfgDeserialize<'de>,
    {
        let mut pack = Self::new();
        pack.load_folder_in(path.as_ref(), "")?;
        Ok(pack)
    }

    fn load_folder_in(&mut self, dir: &Path, prefix: &str) -> FileResult
    where
        Self: for<'de> CfgDeserialize<'de>,
    {
        let mut entries = Vec::new();
        for entry in Fs.read_dir_at(dir).map_err(io_error(dir))? {
            let entry = entry.map_err(io_error(dir))?;
            let Some(name) = entry.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            entries.push(name.to_owned());
        }
        // The same names whatever the order of the file system
        entries.sort();

        // By name: the files of an animation
        let mut files = BTreeMap::<String, Vec<String>>::new();
        let mut definitions = false;
        for entry in entries {
            let path = dir.join(&entry);
            if is_dir(&path) {
                self.load_folder_in(&path, &format!("{prefix}{entry}/"))?;
                continue;
            }
            if entry == ANIMATIONS_FILE {
                definitions = true;
                continue;
            }
            let file = Path::new(&entry);
            let (Some(stem), Some(extension)) = (file.file_stem().and_then(|v| v.to_str()), file.extension().and_then(|v| v.to_str())) else {
                continue;
            };
            if M::animation_file_extensions().any(|e| e == extension) {
                files.entry(stem.to_owned()).or_default().push(entry.clone());
            }
        }

        for (stem, candidates) in files {
            let file = match candidates.as_slice() {
                [file] => file,
                _ => {
                    let data: Vec<&String> = candidates
                        .iter()
                        .filter(|file| Path::new(file).extension().and_then(|v| v.to_str()).is_some_and(is_data_extension))
                        .collect();
                    match data.as_slice() {
                        [file] => *file,
                        _ => return Err(error(&dir.join(&stem), format!("Many files for the animation `{prefix}{stem}`: {candidates:?}"))),
                    }
                }
            };
            let name = format!("{prefix}{stem}");
            let model = M::load_animation_file(&dir.join(file))?;
            self.animations.insert(name.clone(), AnimationNode::Model(model));
            self.files.insert(name, PathBuf::from(format!("{prefix}{file}")));
        }

        if definitions {
            self.load_definitions(dir, prefix)?;
        }
        Ok(())
    }

    /// Loads the [`ANIMATIONS_FILE`] of the folder, after the animations of the folder.
    fn load_definitions(&mut self, dir: &Path, prefix: &str) -> FileResult
    where
        Self: for<'de> CfgDeserialize<'de>,
    {
        let path = dir.join(ANIMATIONS_FILE);
        // In the folder: the paths inside are relative to it
        let definitions: Self = Fs
            .scope_current_dir_fn(dir, || {
                let file = Path::new(ANIMATIONS_FILE);
                let bytes = Fs.read_bytes_at(file).map_err(io_error(&path))?;
                Self::load_from_bytes_at(&bytes, file).map_err(|e| e.with_path(Some(path.clone())))
            })
            .map_err(io_error(dir))??;

        let Animations { mut default, animations, mut transitions, .. } = definitions;
        // The names of the folder (with the prefix): the ones it defines, and the ones of its files and sub folders
        let defined: Vec<String> = animations.keys().map(|name| format!("{prefix}{name}")).collect();
        let known = &self.animations;
        let resolve = |name: &mut String| {
            if let Some(root) = name.strip_prefix('/') {
                *name = root.to_owned();
                return;
            }
            if prefix.is_empty() {
                return;
            }
            let local = format!("{prefix}{name}");
            if defined.iter().any(|name| *name == local) || known.contains_key(&local) {
                *name = local;
            }
        };

        let mut nodes = Vec::with_capacity(animations.len());
        for (name, mut node) in animations {
            node.for_each_name_mut(&mut |name| resolve(name));
            nodes.push((format!("{prefix}{name}"), node));
        }
        for transition in &mut transitions {
            if let Some(name) = &mut transition.from {
                resolve(name);
            }
            if let Some(name) = &mut transition.to {
                resolve(name);
            }
            transition.play.for_each_name_mut(&mut |name| resolve(name));
        }
        if let Some(name) = &mut default {
            resolve(name);
        }

        for (name, node) in nodes {
            if self.animations.contains_key(&name) {
                return Err(error(&path, format!("The animation `{name}` is defined twice: by a file and by {ANIMATIONS_FILE}")));
            }
            self.animations.insert(name, node);
        }
        self.transitions.extend(transitions);
        if prefix.is_empty() && default.is_some() {
            self.default = default;
        }
        Ok(())
    }
}

impl<M> Animations<M>
where
    M: AnimationFile + Clone,
{
    /// Saves the pack in this folder (also done by [`Save`] for a folder that exists), as [`Self::load_folder`] loads it:
    ///
    /// - The animations that are models: in their own file, the one they were loaded from (so in the same format), else
    ///   a new one.
    /// - The other ones: in the [`ANIMATIONS_FILE`] of their folder. The default animation and the transitions: in the
    ///   one of the root.
    ///
    /// The files of the folder that are not saved are kept.
    pub fn save_folder(&self, path: impl AsRef<Path>) -> FileResult
    where
        Self: CfgSerialize,
    {
        let dir = path.as_ref();
        // By folder
        let mut definitions = BTreeMap::<&str, Self>::new();
        for (name, node) in &self.animations {
            if let AnimationNode::Model(model) = node {
                let file = match self.files.get(name) {
                    Some(file) => file.clone(),
                    None => PathBuf::from(format!("{name}.{}", model.animation_file_extension())),
                };
                model.save_animation_file(&dir.join(file))?;
                continue;
            }
            let (folder, local) = split_name(name);
            let mut node = node.clone();
            node.for_each_name_mut(&mut |name| *name = self.name_in(folder, name));
            definitions.entry(folder).or_default().animations.insert(local.to_owned(), node);
        }
        if self.default.is_some() || !self.transitions.is_empty() {
            let root = definitions.entry("").or_default();
            root.default = self.default.clone();
            root.transitions = self.transitions.clone();
        }

        for (folder, pack) in definitions {
            let path = dir.join(folder).join(ANIMATIONS_FILE);
            let bytes = pack.save_to_bytes_at(&path)?;
            Fs.write_bytes_at(&path, bytes).map_err(io_error(&path))?;
        }
        Ok(())
    }

    /// How `name` is written in the [`ANIMATIONS_FILE`] of `folder`.
    fn name_in(&self, folder: &str, name: &str) -> String {
        if folder.is_empty() {
            return name.to_owned();
        }
        if let Some(local) = name.strip_prefix(folder) {
            return local.to_owned();
        }
        // Hidden by an animation of the folder with the same name
        match self.animations.contains_key(&format!("{folder}{name}")) {
            true => format!("/{name}"),
            false => name.to_owned(),
        }
    }
}

impl<M> Load for Animations<M>
where
    M: AnimationFile,
    Self: for<'de> CfgDeserialize<'de>,
{
    /// A folder is loaded with [`Self::load_folder`], a file is decoded.
    fn load_from_fs_at<P: AsRef<Path>>(path: P) -> FileResult<Self> {
        let path = path.as_ref();
        if is_dir(path) {
            return Self::load_folder(path);
        }
        let bytes = Fs.read_bytes_at(path).map_err(io_error(path))?;
        Self::load_from_bytes_at(&bytes, path)
    }
}

impl<M> Save for Animations<M>
where
    M: AnimationFile + Clone,
    Self: CfgSerialize,
{
    /// In a folder that exists, saved with [`Self::save_folder`], else encoded in a file.
    fn save_to_fs_at<P: AsRef<Path>>(&self, path: P) -> FileResult {
        let path = path.as_ref();
        if is_dir(path) {
            return self.save_folder(path);
        }
        let bytes = self.save_to_bytes_at(path)?;
        Fs.write_bytes_at(path, bytes).map_err(io_error(path))
    }
}
