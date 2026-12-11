use super::*;

/// 🔥 Hot Reloading.
///
/// Implemented by:
/// - [`Asset`] / [`File`]: reload this value (shared with the other assets at the same path),
///   (not [`AssetCow`]: a clone can't see the change of another one),
/// - [`AssetsOfType`]: reload all the loaded assets of the same type,
/// - [`Assets`]: reload all the loaded assets of all types.
pub trait HotReload {
    type Ok;
    type Error;
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error>;
    fn hot_reload(&mut self) -> bool {
        self.try_hot_reload().is_ok()
    }
}
