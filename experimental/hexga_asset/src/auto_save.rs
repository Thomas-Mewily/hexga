use super::*;

/// 💾 Auto saving.
///
/// A dirty asset is saved by [`AutoSave::update_auto_save`] once it was not mutated for at least [`AutoSave::auto_save_duration`].
/// (Assets are also still saved when dropped).
///
/// The duration is defined for all types ([`Assets`]) and can be overridden per type ([`AssetsOfTypeIn`]), but not per asset.
///
/// For a single value (ex: [`FileIn`]), see [`SaveIfUnchanged::save_if_unchanged_for`].
///
/// Implemented by:
/// - [`AssetIn`]: auto save this asset,
/// - [`AssetsOfTypeIn`]: auto save all the loaded assets of the same type,
/// - [`Assets`]: auto save all the loaded assets of all types.
pub trait AutoSave {
    type Error;

    /// Save what need to be saved.
    fn try_update_auto_save(&mut self) -> Result<(), Self::Error>;
    /// Save what need to be saved.
    fn update_auto_save(&mut self) -> bool {
        self.try_update_auto_save().is_ok()
    }

    /// `None`: no auto save.
    fn auto_save_duration(&self) -> Option<Duration>;
    /// `None`: no auto save.
    fn set_auto_save_duration(&mut self, duration: Option<Duration>);
}

/// Save a value once it was not changed for a given duration.
pub trait SaveIfUnchanged: TimeLastChange + Saveable {
    /// Save the value if it is dirty and was not changed for at least `duration`.
    fn save_if_unchanged_for(&mut self, duration: Duration) -> FileResult {
        if self.unchanged_duration() < duration {
            return Ok(());
        }
        // Dirty check is done by .save():
        self.save()
    }
}
impl<S> SaveIfUnchanged for S where S: TimeLastChange + Saveable + ?Sized {}
