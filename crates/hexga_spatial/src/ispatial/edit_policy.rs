//! [`EditPolicy`]: told what changes in a spatial structure or a grid.
use super::*;

/// Told what changes in a spatial structure or a grid, to keep something up to date: the dirty region of an image, a
/// copy on the gpu, a history to undo...
///
/// The policy is stored in the structure (the last generic parameter, `()` by default: nothing is told), and never
/// serialized: it is its [`Default`] when deserialized or built again.
///
/// - `K`: the key of an entry (the position for a grid).
/// - `H`: its hitbox (the rectangle of the cell for a grid).
///
/// Every function does nothing by default. The value of an entry is told when it is handed out to be changed, before the
/// change: [`Self::edited`].
pub trait EditPolicy<K, H> {
    /// An entry was inserted.
    fn inserted(&mut self, _key: K, _hitbox: &H) {}
    /// An entry was removed.
    fn removed(&mut self, _key: K, _hitbox: &H) {}
    /// The hitbox of an entry changed.
    fn moved(&mut self, _key: K, _from: &H, _to: &H) {}
    /// The value of an entry is handed out to be changed (a mutable reference, a mutable view, an entry that can be changed...).
    fn edited(&mut self, _key: K, _hitbox: &H) {}
    /// Everything changed, or the change can't be located: all the entries removed, a grid cropped or resized, all its
    /// values handed out at once...
    fn changed_all(&mut self) {}
}

/// Nothing is told.
impl<K, H> EditPolicy<K, H> for () {}
