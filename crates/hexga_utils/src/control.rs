//! Button actions: which buttons (keys, mouse buttons...) do an action, ex: jump.
//!
//! Like most games: a [`ButtonActions`] has a primary and a secondary button, requested if one of them is.
//!
//! ```ignore
//! let jump = KeyActions::new().with_primary(Some(KeyCode::Space)).with_secondary(Some(KeyCode::Up));
//! if jump.is_requested_in(&input) { ... }
//! ```
use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{ButtonActions, Dpad, AxisBinding};
}
pub mod traits {
    pub use super::{KeyDpadPreset, KeyDpadPresets, Requestable};
}

/// Something requested or not according to a context, ex: the keyboard state.
pub trait Requestable<Ctx: ?Sized> {
    /// What causes the request, ex: the [`ButtonAction`] that is requested.
    type Item;

    fn is_requested_in(&self, ctx: &Ctx) -> bool {
        self.requested_by_in(ctx).is_some()
    }
    /// What causes the request, `None` if not requested.
    fn requested_by_in(&self, ctx: &Ctx) -> Option<&Self::Item>;
}

/// Not bound: never requested. Ex: an optional secondary button.
impl<T: Requestable<Ctx>, Ctx: ?Sized> Requestable<Ctx> for Option<T> {
    type Item = T::Item;
    fn requested_by_in(&self, ctx: &Ctx) -> Option<&Self::Item> {
        self.as_ref()?.requested_by_in(ctx)
    }
}

/// `Err`: never requested.
impl<T: Requestable<Ctx>, E, Ctx: ?Sized> Requestable<Ctx> for Result<T, E> {
    type Item = T::Item;
    fn requested_by_in(&self, ctx: &Ctx) -> Option<&Self::Item> {
        self.as_ref().ok()?.requested_by_in(ctx)
    }
}

/// The buttons of an action: requested if the primary or the secondary is.
///
/// `T` is usually a [`ButtonAction`]. `None` leaves one unbound (never requested).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct ButtonActions<T> {
    pub primary  : Option<T>,
    pub secondary: Option<T>,
}
/// Both unbound. Manual impl: `T` doesn't need to be `Default`.
impl<T> Default for ButtonActions<T> {
    fn default() -> Self {
        Self { primary: None, secondary: None }
    }
}
impl<T> ButtonActions<T> {
    pub fn new() -> Self {
        ___()
    }
    pub fn with_primary(mut self, primary: Option<impl Into<T>>) -> Self {
        self.primary = primary.map(|v| v.into());
        self
    }
    pub fn with_secondary(mut self, secondary: Option<impl Into<T>>) -> Self {
        self.secondary = secondary.map(|v| v.into());
        self
    }
}
impl<T> ButtonActions<T> {
    /// The bound ones: the primary then the secondary, skipping the `None`.
    pub fn iter(&self) -> std::iter::Chain<std::option::Iter<'_, T>, std::option::Iter<'_, T>> {
        self.primary.iter().chain(self.secondary.iter())
    }
    /// The bound ones: the primary then the secondary, skipping the `None`.
    pub fn iter_mut(&mut self) -> std::iter::Chain<std::option::IterMut<'_, T>, std::option::IterMut<'_, T>> {
        self.primary.iter_mut().chain(self.secondary.iter_mut())
    }
}
/// The number of bound ones (0, 1 or 2).
impl<T> Length for ButtonActions<T> {
    fn len(&self) -> usize {
        self.primary.is_some() as usize + self.secondary.is_some() as usize
    }
}
impl<T> IntoIterator for ButtonActions<T> {
    type Item = T;
    type IntoIter = std::iter::Chain<std::option::IntoIter<T>, std::option::IntoIter<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.primary.into_iter().chain(self.secondary)
    }
}
impl<'a, T> IntoIterator for &'a ButtonActions<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Chain<std::option::Iter<'a, T>, std::option::Iter<'a, T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a, T> IntoIterator for &'a mut ButtonActions<T> {
    type Item = &'a mut T;
    type IntoIter = std::iter::Chain<std::option::IterMut<'a, T>, std::option::IterMut<'a, T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
impl<T> From<(Option<T>, Option<T>)> for ButtonActions<T> {
    fn from((primary, secondary): (Option<T>, Option<T>)) -> Self {
        Self { primary, secondary }
    }
}
impl<T: Requestable<Ctx>, Ctx: ?Sized> Requestable<Ctx> for ButtonActions<T> {
    type Item = T::Item;

    fn is_requested_in(&self, ctx: &Ctx) -> bool {
        self.primary.is_requested_in(ctx) || self.secondary.is_requested_in(ctx)
    }
    /// The primary if requested, else the secondary.
    fn requested_by_in(&self, ctx: &Ctx) -> Option<&Self::Item> {
        self.primary.requested_by_in(ctx).or_else(|| self.secondary.requested_by_in(ctx))
    }
}

/// 4 directions.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Dpad<T=bool> {
    pub up: T,
    pub down: T,
    pub left: T,
    pub right: T,
}

map_on_number_and_bool_and_char!(
    ($($primitive:ty),*) => {
        $(
            /// The [`Default`] of a [`Dpad`] of primitives: zero in every direction (`false` for `bool`).
            ///
            /// Not derived: a [`Dpad`] of buttons has its own default, see [`KeyDpadPreset`] and [`KeyDpadPresets`].
            impl Default for Dpad<$primitive> {
                fn default() -> Self {
                    Self { up: Default::default(), down: Default::default(), left: Default::default(), right: Default::default() }
                }
            }
        )*
    };
);

/// One button `B` for each direction. Implemented for the keys in the crate that has them.
///
/// Gives the [`Default`] of a [`Dpad`] of [`ButtonAction`]s: [`Self::wasd`].
pub trait KeyDpadPreset<B>: Sized {
    /// The arrow keys.
    fn arrows() -> Self;
    /// `WASD`.
    fn wasd() -> Self;
}

/// A primary and a secondary button `B` for each direction.
///
/// Gives the [`Default`] of a [`Dpad`] of [`ButtonActions`]: [`Self::arrows_wasd`].
pub trait KeyDpadPresets<B>: KeyDpadPreset<B> {
    /// The arrow keys (primary) or `WASD` (secondary).
    fn arrows_wasd() -> Self;
}

/// The single button presets, as primary buttons without secondary ones.
impl<B> KeyDpadPreset<B> for Dpad<ButtonActions<ButtonAction<B>>>
where Dpad<ButtonAction<B>>: KeyDpadPreset<B>
{
    fn arrows() -> Self {
        primary_only(KeyDpadPreset::arrows())
    }
    fn wasd() -> Self {
        primary_only(KeyDpadPreset::wasd())
    }
}
fn primary_only<T>(dpad: Dpad<T>) -> Dpad<ButtonActions<T>> {
    let primary = |button| ButtonActions { primary: Some(button), secondary: None };
    Dpad { up: primary(dpad.up), down: primary(dpad.down), left: primary(dpad.left), right: primary(dpad.right) }
}

impl<B> Default for Dpad<ButtonAction<B>>
where Self: KeyDpadPreset<B>
{
    fn default() -> Self {
        Self::wasd()
    }
}
impl<B> Default for Dpad<ButtonActions<ButtonAction<B>>>
where Self: KeyDpadPresets<B>
{
    fn default() -> Self {
        Self::arrows_wasd()
    }
}

/*
pub struct Axis<T>
{
    positive: T,
    negative: T,
}
*/

#[cfg(test)]
mod tests {
    use super::*;

    struct Down(&'static [u8]);
    impl ButtonActionInput<u8> for Down {
        fn button_evolution(&self, button: u8, _: ButtonRepeat) -> ButtonEvolution {
            let s = ButtonState::from(self.0.contains(&button));
            PreviousValue::new(s, s)
        }
    }

    #[test]
    fn primary_or_secondary() {
        let jump = ButtonActions::<ButtonAction<u8>>::new().with_primary(Some(1)).with_secondary(Some(2));
        assert!(jump.is_requested_in(&Down(&[1])));
        assert!(jump.is_requested_in(&Down(&[2])));
        assert!(!jump.is_requested_in(&Down(&[3])));
        assert_eq!(jump.requested_by_in(&Down(&[2])).map(|a| a.button), Some(2));

        let only_primary = ButtonActions::<ButtonAction<u8>>::new().with_primary(Some(1));
        assert!(only_primary.is_requested_in(&Down(&[1])));
        assert!(!only_primary.is_requested_in(&Down(&[2])));

        assert_eq!(jump.len(), 2);
        assert_eq!(only_primary.len(), 1);
        assert_eq!(only_primary.iter().map(|a| a.button).collect::<Vec<_>>(), [1]);
        let mut j = jump;
        for a in &mut j {
            a.button += 10;
        }
        assert_eq!(j.into_iter().map(|a| a.button).collect::<Vec<_>>(), [11, 12]);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_bounds_resolve() {
        fn is_serde<T: Serialize + for<'de> Deserialize<'de>>() {}
        is_serde::<ButtonActions<ButtonAction<u8>>>();
        is_serde::<Dpad<ButtonActions<ButtonAction<u8>>>>();
    }
}

// ---------------------------------------------------------------------------------------------
// Old version: a tree of `or` / `and` / `xor` / `not` over the buttons. Overkill: most games only
// need a primary and a secondary button. Kept for reference.
// ---------------------------------------------------------------------------------------------
// //! Input triggers: a tree of `or` / `and` / `xor` / `not` over leaves (keys, buttons...).
// //!
// //! [`Trigger`] is generic over the leaf `B`, ex: [`ButtonAction`].
// //!
// //! ```ignore
// //! let jump: KeysAction = KeyCode::Space | KeyCode::Up;
// //! let sprint: KeysAction = KeyCode::ShiftLeft & !KeyCode::ControlLeft;
// //! if let Some(key) = jump.triggered_by_in(&input).next() { ... }
// //! ```
// use super::*;
//
// pub mod prelude {
//     pub use super::traits::*;
//     pub use super::{Trigger, TriggerDpad, ButtonAction, ButtonsAction, Dpad};
// }
// pub mod traits {
//     pub use super::{Triggerable, Button, ButtonTriggerInput};
// }
//
//
// /// A leaf of a [`Trigger`]: a button (key, mouse button...) in a given state.
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
// #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
// pub struct ButtonAction<B> {
//     pub button: B,
//     pub repeat: ButtonRepeat,
//     pub state: ButtonState,
//     pub toggle: ButtonToggle,
// }
// impl<B> ButtonAction<B> {
//     /// Triggered while the button is down.
//     pub const fn new(button: B) -> Self {
//         Self {
//             button,
//             repeat: ButtonRepeat::NotRepeated,
//             state: ButtonState::Down,
//             toggle: ButtonToggle::Hold,
//         }
//     }
//     pub fn with_button(mut self, button: B) -> Self {
//         self.button = button;
//         self
//     }
//     pub const fn with_repeat(mut self, repeat: ButtonRepeat) -> Self {
//         self.repeat = repeat;
//         self
//     }
//     pub const fn with_state(mut self, state: ButtonState) -> Self {
//         self.state = state;
//         self
//     }
//     pub const fn with_toggle(mut self, toggle: ButtonToggle) -> Self {
//         self.toggle = toggle;
//         self
//     }
// }
// impl<B> Has<ButtonState> for ButtonAction<B> {
//     fn retrieve(&self) -> ButtonState {
//         self.state
//     }
// }
// impl<B> Has<ButtonRepeat> for ButtonAction<B> {
//     fn retrieve(&self) -> ButtonRepeat {
//         self.repeat
//     }
// }
// impl<B> Has<ButtonToggle> for ButtonAction<B> {
//     fn retrieve(&self) -> ButtonToggle {
//         self.toggle
//     }
// }
// impl<B> From<B> for ButtonAction<B> {
//     fn from(button: B) -> Self {
//         Self::new(button)
//     }
// }
// impl<B: Copy, Ctx: ButtonTriggerInput<B> + ?Sized> Triggerable<Ctx> for ButtonAction<B> {
//     type Item = Self;
//     type TriggeredBy<'a>
//         = std::option::IntoIter<&'a Self>
//     where
//         Self: 'a,
//         Ctx: 'a;
//
//     fn is_triggered_in(&self, ctx: &Ctx) -> bool {
//         let evo = ctx.button_evolution(self.button, self.repeat);
//         let hold = evo.value() == self.state;
//         match self.toggle {
//             ButtonToggle::Hold => hold,
//             ButtonToggle::Toggle => hold && evo.value() != evo.old_value(),
//         }
//     }
//
//     fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
//         self.is_triggered_in(ctx).then_some(self).into_iter()
//     }
// }
//
// /// Triggered if one of the children is. Empty: never triggered.
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
// #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
// pub struct TriggerOr<T>(pub Vec<T>);
//
// /// Triggered if all the children are. Empty: never triggered.
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
// #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
// pub struct TriggerAnd<T>(pub Vec<T>);
//
// /// Triggered if an odd number of the children are (for 2: one but not both). Empty: never triggered.
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
// #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
// pub struct TriggerXor<T>(pub Vec<T>);
//
// /// Triggered if the child is not.
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
// #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
// pub struct TriggerNot<T>(pub Box<T>);
//
// /// Never triggered.
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
// #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
// pub struct TriggerNone;
//
// /// A tree of `or` / `and` / `xor` / `not` over the leaves `B`, ex: [`ButtonAction<KeyCode>`].
// ///
// /// Built with [`Trigger::or`] / `|`, [`Trigger::and`] / `&`, [`Trigger::xor`] / `^` and [`Trigger::not`] / `!`,
// /// which flatten the nested `or` / `and` / `xor` and skip the duplicates.
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
// #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
// pub enum Trigger<B> {
//     Button(B),
//     Or(TriggerOr<Self>),
//     And(TriggerAnd<Self>),
//     Xor(TriggerXor<Self>),
//     Not(TriggerNot<Self>),
//     None(TriggerNone),
// }
//
// impl<B> Default for Trigger<B> {
//     fn default() -> Self {
//         Self::NONE
//     }
// }
//
// /// Only from a leaf: a `From` for the other variants would overlap with it.
// impl<B> From<B> for Trigger<B> {
//     fn from(value: B) -> Self {
//         Self::Button(value)
//     }
// }
//
// impl<B> Trigger<B> {
//     pub const NONE: Self = Self::None(TriggerNone);
//
//     pub fn not(self) -> Self {
//         match self {
//             Self::Not(n) => *n.0,
//             other => Self::Not(TriggerNot(Box::new(other))),
//         }
//     }
// }
//
// impl<B> Trigger<B> {
//     /// Never triggered: [`TriggerNone`] or an empty `or` / `and`.
//     pub fn is_none(&self) -> bool {
//         match self {
//             Self::Or(v) => v.0.is_empty(),
//             Self::And(v) => v.0.is_empty(),
//             Self::Xor(v) => v.0.is_empty(),
//             Self::None(_) => true,
//             Self::Button(_) | Self::Not(_) => false,
//         }
//     }
// }
//
// impl<B: PartialEq> Trigger<B> {
//     pub fn and(self, other: impl Into<Self>) -> Self {
//         self.merge(other.into(), MergeOp::And)
//     }
//
//     pub fn or(self, other: impl Into<Self>) -> Self {
//         self.merge(other.into(), MergeOp::Or)
//     }
//
//     /// Triggered if an odd number of the children are (for 2: one but not both).
//     /// A child present twice cancels itself (`a ^ a` is never triggered).
//     pub fn xor(self, other: impl Into<Self>) -> Self {
//         self.merge(other.into(), MergeOp::Xor)
//     }
//
//     fn merge(self, other: Self, op: MergeOp) -> Self {
//         if self.is_none() {
//             return other;
//         }
//         if other.is_none() {
//             return self;
//         }
//
//         let mut items = Vec::new();
//         for trigger in [self, other] {
//             match (trigger, op) {
//                 (Self::Or(inner), MergeOp::Or) => items.extend(inner.0),
//                 (Self::And(inner), MergeOp::And) => items.extend(inner.0),
//                 (Self::Xor(inner), MergeOp::Xor) => items.extend(inner.0),
//                 (other, _) => items.push(other),
//             }
//         }
//
//         // Few items, so a quadratic search is fine. Keeps the order.
//         let mut unique: Vec<Self> = Vec::with_capacity(items.len());
//         for item in items {
//             match unique.iter().position(|u| u == &item) {
//                 // `a ^ a` cancels, `a | a` and `a & a` are `a`.
//                 Some(idx) if op == MergeOp::Xor => {
//                     unique.remove(idx);
//                 }
//                 Some(_) => {}
//                 None => unique.push(item),
//             }
//         }
//
//         // `or` / `and` / `xor` of one child is the child, of none is never triggered.
//         if unique.len() <= 1 {
//             return unique.pop().unwrap_or_default();
//         }
//
//         let children = unique;
//         match op {
//             MergeOp::Or => Self::Or(TriggerOr(children)),
//             MergeOp::And => Self::And(TriggerAnd(children)),
//             MergeOp::Xor => Self::Xor(TriggerXor(children)),
//         }
//     }
// }
//
// #[derive(Clone, Copy, PartialEq, Eq)]
// enum MergeOp {
//     Or,
//     And,
//     Xor,
// }
//
// impl<B: PartialEq, R: Into<Self>> BitAnd<R> for Trigger<B> {
//     type Output = Self;
//     fn bitand(self, rhs: R) -> Self::Output {
//         self.and(rhs)
//     }
// }
// impl<B: PartialEq, R: Into<Self>> BitAndAssign<R> for Trigger<B> {
//     fn bitand_assign(&mut self, rhs: R) {
//         *self = std::mem::take(self).and(rhs);
//     }
// }
// impl<B: PartialEq, R: Into<Self>> BitOr<R> for Trigger<B> {
//     type Output = Self;
//     fn bitor(self, rhs: R) -> Self::Output {
//         self.or(rhs)
//     }
// }
// impl<B: PartialEq, R: Into<Self>> BitOrAssign<R> for Trigger<B> {
//     fn bitor_assign(&mut self, rhs: R) {
//         *self = std::mem::take(self).or(rhs);
//     }
// }
// impl<B: PartialEq, R: Into<Self>> BitXor<R> for Trigger<B> {
//     type Output = Self;
//     fn bitxor(self, rhs: R) -> Self::Output {
//         self.xor(rhs)
//     }
// }
// impl<B: PartialEq, R: Into<Self>> BitXorAssign<R> for Trigger<B> {
//     fn bitxor_assign(&mut self, rhs: R) {
//         *self = std::mem::take(self).xor(rhs);
//     }
// }
// impl<B> Not for Trigger<B> {
//     type Output = Self;
//     fn not(self) -> Self::Output {
//         Trigger::not(self)
//     }
// }
//
// /// Something triggered or not according to a context, ex: the keyboard state.
// pub trait Triggerable<Ctx: ?Sized> {
//     /// The leaves that can cause the trigger, ex: [`ButtonAction`].
//     type Item;
//
//     /// Iterator over the leaves that cause the trigger, returned by [`Self::triggered_by_in`].
//     type TriggeredBy<'a>: Iterator<Item = &'a Self::Item>
//     where
//         Self: 'a,
//         Ctx: 'a;
//
//     /// Default: triggered if a leaf causes the trigger. Override it if the type can be triggered
//     /// without any leaf (ex: [`Trigger`] through a `not`).
//     fn is_triggered_in(&self, ctx: &Ctx) -> bool {
//         self.triggered_by_in(ctx).next().is_some()
//     }
//
//     /// The leaves that cause the trigger. For a [`Trigger`]:
//     /// - `or`: the leaves of the first triggered child,
//     /// - `and`: the leaves of all the children,
//     /// - `xor`: the leaves of the triggered children,
//     /// - `not`: none (its leaves are not triggered).
//     ///
//     /// Empty if not triggered, but can also be empty when triggered (through a `not`):
//     /// use [`Self::is_triggered_in`] to know if it is triggered.
//     fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a>;
// }
//
// impl<B: Triggerable<Ctx>, Ctx: ?Sized> Triggerable<Ctx> for Trigger<B> {
//     type Item = B::Item;
//     type TriggeredBy<'a>
//         = TriggeredBy<'a, B, Ctx>
//     where
//         Self: 'a,
//         Ctx: 'a;
//
//     fn is_triggered_in(&self, ctx: &Ctx) -> bool {
//         match self {
//             Self::Button(k) => k.is_triggered_in(ctx),
//             Self::Or(v) => v.is_triggered_in(ctx),
//             Self::And(v) => v.is_triggered_in(ctx),
//             Self::Xor(v) => v.is_triggered_in(ctx),
//             Self::Not(v) => v.is_triggered_in(ctx),
//             Self::None(v) => Triggerable::<Ctx>::is_triggered_in(v, ctx),
//         }
//     }
//
//     fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
//         TriggeredBy { ctx, pending: vec![self], current: None }
//     }
// }
//
// /// The leaves that cause the trigger of a [`Trigger`], see [`Triggerable::triggered_by_in`].
// ///
// /// Lazy: walks the tree depth first, evaluating the nodes as it goes.
// pub struct TriggeredBy<'a, B, Ctx: ?Sized>
// where
//     B: Triggerable<Ctx> + 'a,
//     Ctx: 'a,
// {
//     ctx: &'a Ctx,
//     /// Nodes still to visit, the next one last. Each node only yields its leaves if it is triggered.
//     pending: Vec<&'a Trigger<B>>,
//     /// The leaves of the leaf being visited.
//     current: Option<B::TriggeredBy<'a>>,
// }
//
// impl<'a, B, Ctx: ?Sized> Iterator for TriggeredBy<'a, B, Ctx>
// where
//     B: Triggerable<Ctx> + 'a,
//     Ctx: 'a,
// {
//     type Item = &'a B::Item;
//
//     fn next(&mut self) -> Option<Self::Item> {
//         loop {
//             if let Some(current) = &mut self.current {
//                 if let Some(item) = current.next() {
//                     return Some(item);
//                 }
//                 self.current = None;
//             }
//
//             match self.pending.pop()? {
//                 Trigger::Button(k) => self.current = Some(k.triggered_by_in(self.ctx)),
//                 Trigger::Or(TriggerOr(children)) => {
//                     if let Some(c) = children.iter().find(|c| c.is_triggered_in(self.ctx)) {
//                         self.pending.push(c);
//                     }
//                 }
//                 node @ (Trigger::And(TriggerAnd(children)) | Trigger::Xor(TriggerXor(children))) => {
//                     if node.is_triggered_in(self.ctx) {
//                         self.pending.extend(children.iter().rev());
//                     }
//                 }
//                 Trigger::Not(_) | Trigger::None(_) => {}
//             }
//         }
//     }
// }
//
// impl<T: Triggerable<Ctx>, Ctx: ?Sized> Triggerable<Ctx> for TriggerOr<T> {
//     type Item = T::Item;
//     type TriggeredBy<'a>
//         = std::iter::Flatten<std::option::IntoIter<T::TriggeredBy<'a>>>
//     where
//         Self: 'a,
//         Ctx: 'a;
//
//     fn is_triggered_in(&self, ctx: &Ctx) -> bool {
//         self.0.iter().any(|c| c.is_triggered_in(ctx))
//     }
//
//     /// The leaves of the first triggered child.
//     fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
//         self.0.iter().find(|c| c.is_triggered_in(ctx)).map(|c| c.triggered_by_in(ctx)).into_iter().flatten()
//     }
// }
//
// impl<T: Triggerable<Ctx>, Ctx: ?Sized> Triggerable<Ctx> for TriggerAnd<T> {
//     type Item = T::Item;
//     type TriggeredBy<'a>
//         = ChildrenTriggeredBy<'a, T, Ctx>
//     where
//         Self: 'a,
//         Ctx: 'a;
//
//     fn is_triggered_in(&self, ctx: &Ctx) -> bool {
//         !self.0.is_empty() && self.0.iter().all(|c| c.is_triggered_in(ctx))
//     }
//
//     /// The leaves of all the children.
//     fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
//         ChildrenTriggeredBy::new(ctx, if self.is_triggered_in(ctx) { &self.0 } else { &[] })
//     }
// }
//
// impl<T: Triggerable<Ctx>, Ctx: ?Sized> Triggerable<Ctx> for TriggerXor<T> {
//     type Item = T::Item;
//     type TriggeredBy<'a>
//         = ChildrenTriggeredBy<'a, T, Ctx>
//     where
//         Self: 'a,
//         Ctx: 'a;
//
//     fn is_triggered_in(&self, ctx: &Ctx) -> bool {
//         self.0.iter().filter(|c| c.is_triggered_in(ctx)).count() % 2 == 1
//     }
//
//     /// The leaves of the triggered children.
//     fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
//         ChildrenTriggeredBy::new(ctx, if self.is_triggered_in(ctx) { &self.0 } else { &[] })
//     }
// }
//
// impl<T: Triggerable<Ctx>, Ctx: ?Sized> Triggerable<Ctx> for TriggerNot<T> {
//     type Item = T::Item;
//     type TriggeredBy<'a>
//         = std::iter::Empty<&'a T::Item>
//     where
//         Self: 'a,
//         Ctx: 'a;
//
//     fn is_triggered_in(&self, ctx: &Ctx) -> bool {
//         !self.0.is_triggered_in(ctx)
//     }
//
//     /// None: the leaves of the child are not triggered.
//     fn triggered_by_in<'a>(&'a self, _ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
//         std::iter::empty()
//     }
// }
//
// /// Never triggered, so no leaf: `Item` is `()`.
// impl<Ctx: ?Sized> Triggerable<Ctx> for TriggerNone {
//     type Item = ();
//     type TriggeredBy<'a>
//         = std::iter::Empty<&'a ()>
//     where
//         Self: 'a,
//         Ctx: 'a;
//
//     fn is_triggered_in(&self, _ctx: &Ctx) -> bool {
//         false
//     }
//
//     fn triggered_by_in<'a>(&'a self, _ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
//         std::iter::empty()
//     }
// }
//
// /// The leaves of the children that are triggered, see [`TriggerAnd`] / [`TriggerXor`].
// pub struct ChildrenTriggeredBy<'a, T, Ctx: ?Sized>
// where
//     T: Triggerable<Ctx> + 'a,
//     Ctx: 'a,
// {
//     ctx: &'a Ctx,
//     children: std::slice::Iter<'a, T>,
//     current: Option<T::TriggeredBy<'a>>,
// }
// impl<'a, T, Ctx: ?Sized> ChildrenTriggeredBy<'a, T, Ctx>
// where
//     T: Triggerable<Ctx> + 'a,
//     Ctx: 'a,
// {
//     fn new(ctx: &'a Ctx, children: &'a [T]) -> Self {
//         Self { ctx, children: children.iter(), current: None }
//     }
// }
// impl<'a, T, Ctx: ?Sized> Iterator for ChildrenTriggeredBy<'a, T, Ctx>
// where
//     T: Triggerable<Ctx> + 'a,
//     Ctx: 'a,
// {
//     type Item = &'a T::Item;
//
//     fn next(&mut self) -> Option<Self::Item> {
//         loop {
//             if let Some(item) = self.current.as_mut().and_then(Iterator::next) {
//                 return Some(item);
//             }
//             // Each child only yields its leaves if it is triggered itself.
//             self.current = Some(self.children.next()?.triggered_by_in(self.ctx));
//         }
//     }
// }
//
// /// Gives the evolution of a button (key, mouse button...) to evaluate a [`ButtonAction`].
// pub trait ButtonTriggerInput<B> {
//     /// `repeat`: when repeated, each auto repeated event of a held button also counts as a press.
//     fn button_evolution(&self, button: B, repeat: ButtonRepeat) -> ButtonEvolution;
// }
//
//
// /// A button: a key code, a mouse button...
// ///
// /// Combines with `|` `&` `^` `!` into a [`ButtonsAction`]. The right side can be the button,
// /// a [`ButtonAction`] of it or a [`ButtonsAction`] of it.
// ///
// /// The operators can't be implemented generically here (orphan rule):
// /// implement them with [`impl_button_trigger_ops!`](crate::impl_button_trigger_ops).
// pub trait Button:
//     Copy
//     + PartialEq
//     + BitOr<Self, Output = ButtonsAction<Self>>
//     + BitOr<ButtonAction<Self>, Output = ButtonsAction<Self>>
//     + BitOr<ButtonsAction<Self>, Output = ButtonsAction<Self>>
//     + BitAnd<Self, Output = ButtonsAction<Self>>
//     + BitAnd<ButtonAction<Self>, Output = ButtonsAction<Self>>
//     + BitAnd<ButtonsAction<Self>, Output = ButtonsAction<Self>>
//     + BitXor<Self, Output = ButtonsAction<Self>>
//     + BitXor<ButtonAction<Self>, Output = ButtonsAction<Self>>
//     + BitXor<ButtonsAction<Self>, Output = ButtonsAction<Self>>
//     + Not<Output = ButtonsAction<Self>>
// {
// }
//
// /// A [`Trigger`] over buttons. Built by combining buttons, [`ButtonAction`]s or other `ButtonsAction`s:
// ///
// /// ```ignore
// /// let jump: KeysAction = KeyCode::Space | KeyCode::Up;
// /// let mut fire: KeysAction = !KeyCode::ShiftLeft & ButtonAction::new(KeyCode::F).with_toggle(ButtonToggle::Toggle);
// /// fire |= KeyCode::Enter;
// /// ```
// pub type ButtonsAction<B> = Trigger<ButtonAction<B>>;
//
// impl<B: Button> From<B> for Trigger<ButtonAction<B>> {
//     fn from(button: B) -> Self {
//         Self::Button(ButtonAction::new(button))
//     }
// }
//
// macro_rules! impl_trigger_op {
//     ($trait:ident, $fn:ident, $method:ident) => {
//         impl<B: Button, R: Into<ButtonsAction<B>>> $trait<R> for ButtonAction<B> {
//             type Output = ButtonsAction<B>;
//             fn $fn(self, rhs: R) -> Self::Output {
//                 ButtonsAction::from(self).$method(rhs)
//             }
//         }
//     };
// }
// impl_trigger_op!(BitOr, bitor, or);
// impl_trigger_op!(BitAnd, bitand, and);
// impl_trigger_op!(BitXor, bitxor, xor);
// impl<B: Button> Not for ButtonAction<B> {
//     type Output = ButtonsAction<B>;
//     fn not(self) -> Self::Output {
//         ButtonsAction::from(self).not()
//     }
// }
//
// /// Implements `|` `&` `^` `!` on a [`Button`] type, giving a [`ButtonsAction`].
// /// The right side can be the same button type, a [`ButtonAction`] of it or a [`ButtonsAction`] of it.
// #[macro_export]
// macro_rules! impl_button_trigger_ops {
//     ($button:ty) => {
//         $crate::impl_button_trigger_ops!(@op $button, BitOr, bitor, or);
//         $crate::impl_button_trigger_ops!(@op $button, BitAnd, bitand, and);
//         $crate::impl_button_trigger_ops!(@op $button, BitXor, bitxor, xor);
//         impl ::core::ops::Not for $button {
//             type Output = $crate::trigger::ButtonsAction<$button>;
//             fn not(self) -> Self::Output {
//                 $crate::trigger::ButtonsAction::<$button>::from(self).not()
//             }
//         }
//     };
//     (@op $button:ty, $trait:ident, $fn:ident, $method:ident) => {
//         impl<R: ::core::convert::Into<$crate::trigger::ButtonsAction<$button>>> ::core::ops::$trait<R> for $button {
//             type Output = $crate::trigger::ButtonsAction<$button>;
//             fn $fn(self, rhs: R) -> Self::Output {
//                 $crate::trigger::ButtonsAction::<$button>::from(self).$method(rhs)
//             }
//         }
//     };
// }
//
// /// 4 directions.
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
// #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
// pub struct Dpad<T> {
//     pub up: T,
//     pub down: T,
//     pub left: T,
//     pub right: T,
// }
//
// pub type TriggerDpad<B> = Dpad<Trigger<B>>;
//
// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     struct Down(&'static [u8]);
//     impl ButtonTriggerInput<u8> for Down {
//         fn button_evolution(&self, button: u8, _: ButtonRepeat) -> ButtonEvolution {
//             let s = ButtonState::from(self.0.contains(&button));
//             PreviousValue::new(s, s)
//         }
//     }
//     fn b(k: u8) -> ButtonsAction<u8> {
//         Trigger::from(ButtonAction::new(k))
//     }
//
//     #[test]
//     fn combinators() {
//         let or = b(1) | b(2) | b(1);
//         assert!(matches!(&or, Trigger::Or(v) if v.0.len() == 2));
//         assert!(or.is_triggered_in(&Down(&[2])));
//         assert!(!or.is_triggered_in(&Down(&[3])));
//         assert_eq!(or.triggered_by_in(&Down(&[2])).next().map(|k| k.button), Some(2));
//
//         let and = b(1) & !b(2) & b(3);
//         assert!(and.is_triggered_in(&Down(&[1, 3])));
//         assert!(!and.is_triggered_in(&Down(&[1, 2, 3])));
//         let leaves: Vec<u8> = and.triggered_by_in(&Down(&[1, 3])).map(|k| k.button).collect();
//         assert_eq!(leaves, [1, 3]);
//
//         assert_eq!(!!b(1), b(1));
//         assert_eq!(Trigger::NONE | b(1), b(1));
//     }
//
//     #[cfg(feature = "serde")]
//     #[test]
//     fn serde_bounds_resolve() {
//         fn is_serde<T: Serialize + for<'de> Deserialize<'de>>() {}
//         is_serde::<ButtonsAction<u8>>();
//         is_serde::<TriggerDpad<ButtonAction<u8>>>();
//     }
//
//     #[test]
//     fn xor() {
//         let x = b(1) ^ b(2);
//         assert!(x.is_triggered_in(&Down(&[1])));
//         assert!(!x.is_triggered_in(&Down(&[1, 2])));
//         assert!(!x.is_triggered_in(&Down(&[])));
//         assert!((b(1) ^ b(1)).is_none());
//         assert_eq!(b(1) ^ b(2) ^ b(1), b(2));
//     }
//
//     #[derive(Clone, Copy, PartialEq, Debug)]
//     struct TestKey(u8);
//     impl Button for TestKey {}
//     crate::impl_button_trigger_ops!(TestKey);
//     impl ButtonTriggerInput<TestKey> for Down {
//         fn button_evolution(&self, button: TestKey, r: ButtonRepeat) -> ButtonEvolution {
//             self.button_evolution(button.0, r)
//         }
//     }
//
//     #[test]
//     fn button_ops() {
//         let t = ButtonAction::new(TestKey(2));
//         let a: ButtonsAction<TestKey> = TestKey(1) | TestKey(2);
//         let b: ButtonsAction<TestKey> = TestKey(1) | t;
//         let c: ButtonsAction<TestKey> = t | TestKey(1);
//         let d: ButtonsAction<TestKey> = t & a.clone();
//         let e: ButtonsAction<TestKey> = TestKey(3) ^ a.clone();
//         let mut f: ButtonsAction<TestKey> = !TestKey(1);
//         f &= TestKey(2);
//         f |= t;
//         f ^= TestKey(3);
//         assert!(a.is_triggered_in(&Down(&[2])));
//         assert!(b.is_triggered_in(&Down(&[2])));
//         assert!(c.is_triggered_in(&Down(&[1])));
//         assert!(d.is_triggered_in(&Down(&[2])));
//         assert!(e.is_triggered_in(&Down(&[3])));
//         assert!(!(!t).is_triggered_in(&Down(&[2])));
//         assert!(f.is_triggered_in(&Down(&[2])));
//     }
// }

/// Opposing actions for one movement axis. Both held cancel each other.
#[derive(Clone, Copy, Debug, Default)]
pub struct AxisBinding<T> {
    pub negative: T,
    pub positive: T,
}
impl<T> AxisBinding<T> {
    pub fn value_in<C: ?Sized>(&self, context: &C) -> i8
    where T: Requestable<C> {
        self.positive.is_requested_in(context) as i8 - self.negative.is_requested_in(context) as i8
    }
}
impl<T> Dpad<T> {
    /// Horizontal and vertical movement, with positive vertical pointing up.
    pub fn axes_in<C: ?Sized>(&self, context: &C) -> [i8; 2]
    where T: Requestable<C> {
        [self.right.is_requested_in(context) as i8 - self.left.is_requested_in(context) as i8,
         self.up.is_requested_in(context) as i8 - self.down.is_requested_in(context) as i8]
    }
}
