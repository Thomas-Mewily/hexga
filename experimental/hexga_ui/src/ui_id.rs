//! [`UiId`]: the identity of an element, the same from one frame to the next.
use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};

/// The identity of an element of the ui, the same from one frame to the next: what the ui remembers about an element (if it is
/// hot or active, since when it is visible, its scroll, its size...) is attached to it.
///
/// Made from the id of its container, and from its index in the container, or from a hint given just before it
/// ([`UiDrawer::ui_id`]): a hint keeps the id when the elements before it change.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiId(pub u64);

impl UiId {
    /// The whole screen: the first container of a frame.
    pub const ROOT: Self = Self(0);

    /// The id of the element at `index` in the container of this id.
    pub fn child(self, index: u32) -> Self {
        self.mix(0, index as u64)
    }
    /// The id of the element of this hint ([`Self::hash_hint`]) in the container of this id.
    pub fn child_hint(self, hint: u64) -> Self {
        self.mix(1, hint)
    }
    /// The hash of a hint, ex: `"settings"`.
    pub fn hash_hint<H: Hash + ?Sized>(hint: &H) -> u64 {
        let mut hasher = DefaultHasher::new();
        hint.hash(&mut hasher);
        hasher.finish()
    }

    fn mix(self, kind: u8, value: u64) -> Self {
        let mut hasher = DefaultHasher::new();
        self.0.hash(&mut hasher);
        kind.hash(&mut hasher);
        value.hash(&mut hasher);
        Self(hasher.finish())
    }
}
