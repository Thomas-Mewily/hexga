//! Button actions: which buttons (keys, mouse buttons...) do an action, ex: jump.
//!
//! Like most games: a [`ButtonActions`] has a primary and a secondary button, active if one of them is.
//!
//! ```ignore
//! let jump: KeyActions = ButtonActions::new(KeyCode::Space.into(), KeyCode::Up.into());
//! if jump.is_active_in(&input) { ... }
//! ```
use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{ButtonAction, ButtonActions, Dpad};
}
pub mod traits {
    pub use super::{Activable, ButtonActionInput};
}

/// Something active or not according to a context, ex: the keyboard state.
pub trait Activable<Ctx: ?Sized> {
    fn is_active_in(&self, ctx: &Ctx) -> bool;
}

/// Not bound: never active. Ex: an optional secondary button.
impl<T: Activable<Ctx>, Ctx: ?Sized> Activable<Ctx> for Option<T> {
    fn is_active_in(&self, ctx: &Ctx) -> bool {
        self.as_ref().is_some_and(|v| v.is_active_in(ctx))
    }
}

/// Gives the evolution of a button (key, mouse button...) to evaluate a [`ButtonAction`].
pub trait ButtonActionInput<B> {
    /// `repeat`: when repeated, each auto repeated event of a held button also counts as a press.
    fn button_evolution(&self, button: B, repeat: ButtonRepeat) -> ButtonEvolution;
}

/// A button (key, mouse button...) in a given state.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct ButtonAction<B> {
    pub button: B,
    pub repeat: ButtonRepeat,
    pub state: ButtonState,
    pub toggle: ButtonToggle,
}
impl<B> ButtonAction<B> {
    /// Active while the button is down.
    pub const fn new(button: B) -> Self {
        Self {
            button,
            repeat: ButtonRepeat::NotRepeated,
            state: ButtonState::Down,
            toggle: ButtonToggle::Hold,
        }
    }
    pub fn with_button(mut self, button: B) -> Self {
        self.button = button;
        self
    }
    pub const fn with_repeat(mut self, repeat: ButtonRepeat) -> Self {
        self.repeat = repeat;
        self
    }
    pub const fn with_state(mut self, state: ButtonState) -> Self {
        self.state = state;
        self
    }
    pub const fn with_toggle(mut self, toggle: ButtonToggle) -> Self {
        self.toggle = toggle;
        self
    }
}
impl<B> From<B> for ButtonAction<B> {
    fn from(button: B) -> Self {
        Self::new(button)
    }
}
impl<B> Has<ButtonState> for ButtonAction<B> {
    fn retrieve(&self) -> ButtonState {
        self.state
    }
}
impl<B> Has<ButtonRepeat> for ButtonAction<B> {
    fn retrieve(&self) -> ButtonRepeat {
        self.repeat
    }
}
impl<B> Has<ButtonToggle> for ButtonAction<B> {
    fn retrieve(&self) -> ButtonToggle {
        self.toggle
    }
}
impl<B: Copy, Ctx: ButtonActionInput<B> + ?Sized> Activable<Ctx> for ButtonAction<B> {
    fn is_active_in(&self, ctx: &Ctx) -> bool {
        let evo = ctx.button_evolution(self.button, self.repeat);
        let hold = evo.value() == self.state;
        match self.toggle {
            ButtonToggle::Hold => hold,
            ButtonToggle::Toggle => hold && evo.value() != evo.old_value(),
        }
    }
}

/// The buttons of an action: active if the primary or the secondary is.
///
/// `T` is usually a [`ButtonAction`], or an `Option` of it to leave one unbound.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
pub struct ButtonActions<T> {
    pub primary: T,
    pub secondary: T,
}
impl<T> ButtonActions<T> {
    pub const fn new(primary: T, secondary: T) -> Self {
        Self { primary, secondary }
    }

    /// The first active one: the primary, else the secondary.
    pub fn active_in<Ctx: ?Sized>(&self, ctx: &Ctx) -> Option<&T>
    where
        T: Activable<Ctx>,
    {
        [&self.primary, &self.secondary].into_iter().find(|v| v.is_active_in(ctx))
    }
}
impl<T> From<(T, T)> for ButtonActions<T> {
    fn from((primary, secondary): (T, T)) -> Self {
        Self::new(primary, secondary)
    }
}
impl<T: Activable<Ctx>, Ctx: ?Sized> Activable<Ctx> for ButtonActions<T> {
    fn is_active_in(&self, ctx: &Ctx) -> bool {
        self.primary.is_active_in(ctx) || self.secondary.is_active_in(ctx)
    }
}

/// 4 directions.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
pub struct Dpad<T> {
    pub up: T,
    pub down: T,
    pub left: T,
    pub right: T,
}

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
        let jump = ButtonActions::new(ButtonAction::new(1u8), ButtonAction::new(2));
        assert!(jump.is_active_in(&Down(&[1])));
        assert!(jump.is_active_in(&Down(&[2])));
        assert!(!jump.is_active_in(&Down(&[3])));
        assert_eq!(jump.active_in(&Down(&[2])).map(|a| a.button), Some(2));

        let only_primary = ButtonActions::new(Some(ButtonAction::new(1u8)), None);
        assert!(only_primary.is_active_in(&Down(&[1])));
        assert!(!only_primary.is_active_in(&Down(&[2])));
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
