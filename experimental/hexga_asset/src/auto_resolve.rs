use super::*;

/// 🔎 Resolving the paths: add the missing extension (`notes` is `notes.txt` if it is the only file named `notes`),
/// or use the paths as they are.
///
/// When resolving, the portable paths have no extension (see [`GetPath`]): `notes.txt` and `notes.ron` are the same file.
/// Otherwise they keep it, and they are different files.
///
/// The value is inherited when it is not set (see [`SetAutoResolve`]):
/// [`Asset`] -> [`AssetsOfType`] -> [`Assets`] -> [`RESOLVE`] (`true`, unless the feature `io_no_resolve` is enabled).
/// [`File`] -> [`Assets`].
///
/// The value used to load an asset / file is the one it inherits: it doesn't exist yet.
/// Its own value is used after (ex: to change its path, or to get its portable path).
pub trait GetAutoResolve {
    /// Resolve the paths? Its own value, otherwise the inherited one.
    fn auto_resolve(&self) -> bool;
}

/// Change if the paths are resolved (see [`GetAutoResolve`]).
pub trait SetAutoResolve {
    /// `None`: inherit it.
    fn set_auto_resolve(&mut self, resolve: Option<bool>);
}
