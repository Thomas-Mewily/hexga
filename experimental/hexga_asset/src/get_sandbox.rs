use super::*;

/// Something created in a sandbox (see [`IoSandbox`]): its paths are relative to it (see [`GetPath`]),
/// its file is read / written in it, and what it contains is loaded in it.
pub trait GetSandbox {
    /// The sandbox it was created with.
    ///
    /// Owned, so it can be implemented behind a lock (ex: [`Asset`]): cloning an interned sandbox is cheap.
    fn sandbox(&self) -> IoSandboxInternedPath;
}
