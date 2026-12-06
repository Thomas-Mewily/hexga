//! Input triggers: a tree of `or` / `and` / `xor` / `not` over leaves (keys, buttons...).
//!
//! [`Triggers`] is generic over the leaf `B` and over the container `C` of the children of
//! [`TriggerOr`] / [`TriggerAnd`] / [`TriggerXor`]: any `AsRef<[Triggers<B, C>]>`. [`TriggerVec`] by default.
//!
//! ```ignore
//! let jump: KeyTriggers = KeyCode::Space | KeyCode::Up;
//! let sprint: KeyTriggers = KeyCode::ShiftLeft & !KeyCode::ControlLeft;
//! if let Some(key) = jump.triggered_by_in(&input).next() { ... }
//! ```
use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Triggers, TriggerDpad, ButtonTrigger, ButtonTriggers, Dpad};
}
pub mod traits {
    pub use super::{Triggerable, TriggerChildren, Button, ButtonTriggerInput};
}

/// The default container of the children of [`TriggerOr`] / [`TriggerAnd`].
///
/// A newtype is needed to name the recursive type: `Vec<Triggers<B, Vec<Triggers<B, ...>>>>` can't be written.
/// Another container (ex: an `ArrayVec`) is a newtype like this one, implementing `AsRef<[Triggers<B, Self>]>`.
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(transparent)
)]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct TriggerVec<B>(pub Vec<Triggers<B, TriggerVec<B>>>);

impl<B> Default for TriggerVec<B> {
    fn default() -> Self {
        Self(Vec::new())
    }
}
impl<B> AsRef<[Triggers<B, Self>]> for TriggerVec<B> {
    fn as_ref(&self) -> &[Triggers<B, Self>] {
        &self.0
    }
}
impl<B> FromIterator<Triggers<B, Self>> for TriggerVec<B> {
    fn from_iter<I: IntoIterator<Item = Triggers<B, Self>>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}
impl<B> IntoIterator for TriggerVec<B> {
    type Item = Triggers<B, Self>;
    type IntoIter = std::vec::IntoIter<Triggers<B, Self>>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// Shorthand for the bounds [`Triggers::or`] / [`Triggers::and`] need on the container. Implemented for any such container.
pub trait TriggerChildren<B>: Sized + AsRef<[Triggers<B, Self>]> + FromIterator<Triggers<B, Self>> + IntoIterator<Item = Triggers<B, Self>> {}
impl<B, C> TriggerChildren<B> for C where C: AsRef<[Triggers<B, C>]> + FromIterator<Triggers<B, C>> + IntoIterator<Item = Triggers<B, C>> {}

/// Triggered if one of the children is. Empty: never triggered.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
pub struct TriggerOr<C>(pub C);

/// Triggered if all the children are. Empty: never triggered.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
pub struct TriggerAnd<C>(pub C);

/// Triggered if an odd number of the children are (for 2: one but not both). Empty: never triggered.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
pub struct TriggerXor<C>(pub C);

/// Triggered if the child is not.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct TriggerNot<B, C = TriggerVec<B>>(pub Box<Triggers<B, C>>);

/// Never triggered.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
pub struct TriggerNone;

/// A tree of `or` / `and` / `xor` / `not` over the leaves `B`, ex: [`ButtonTrigger<KeyCode>`].
///
/// Built with [`Triggers::or`] / `|`, [`Triggers::and`] / `&`, [`Triggers::xor`] / `^` and [`Triggers::not`] / `!`,
/// which flatten the nested `or` / `and` / `xor` and skip the duplicates.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Triggers<B, C = TriggerVec<B>> {
    Button(B),
    Or(TriggerOr<C>),
    And(TriggerAnd<C>),
    Xor(TriggerXor<C>),
    Not(TriggerNot<B, C>),
    None(TriggerNone),
}

impl<B, C> Default for Triggers<B, C> {
    fn default() -> Self {
        Self::NONE
    }
}

/// Only from a leaf: a `From` for the other variants would overlap with it.
impl<B, C> From<B> for Triggers<B, C> {
    fn from(value: B) -> Self {
        Self::Button(value)
    }
}

impl<B, C> Triggers<B, C> {
    pub const NONE: Self = Self::None(TriggerNone);

    pub fn not(self) -> Self {
        match self {
            Self::Not(n) => *n.0,
            other => Self::Not(TriggerNot(Box::new(other))),
        }
    }
}

impl<B, C: AsRef<[Self]>> Triggers<B, C> {
    /// Never triggered: [`TriggerNone`] or an empty `or` / `and`.
    pub fn is_none(&self) -> bool {
        match self {
            Self::Or(v) => v.0.as_ref().is_empty(),
            Self::And(v) => v.0.as_ref().is_empty(),
            Self::Xor(v) => v.0.as_ref().is_empty(),
            Self::None(_) => true,
            Self::Button(_) | Self::Not(_) => false,
        }
    }
}

impl<B: PartialEq, C: TriggerChildren<B> + PartialEq> Triggers<B, C> {
    pub fn and(self, other: impl Into<Self>) -> Self {
        self.merge(other.into(), MergeOp::And)
    }

    pub fn or(self, other: impl Into<Self>) -> Self {
        self.merge(other.into(), MergeOp::Or)
    }

    /// Triggered if an odd number of the children are (for 2: one but not both).
    /// A child present twice cancels itself (`a ^ a` is never triggered).
    pub fn xor(self, other: impl Into<Self>) -> Self {
        self.merge(other.into(), MergeOp::Xor)
    }

    fn merge(self, other: Self, op: MergeOp) -> Self {
        if self.is_none() {
            return other;
        }
        if other.is_none() {
            return self;
        }

        let mut items = Vec::new();
        for trigger in [self, other] {
            match (trigger, op) {
                (Self::Or(inner), MergeOp::Or) => items.extend(inner.0),
                (Self::And(inner), MergeOp::And) => items.extend(inner.0),
                (Self::Xor(inner), MergeOp::Xor) => items.extend(inner.0),
                (other, _) => items.push(other),
            }
        }

        // Few items, so a quadratic search is fine. Keeps the order.
        let mut unique: Vec<Self> = Vec::with_capacity(items.len());
        for item in items {
            match unique.iter().position(|u| u == &item) {
                // `a ^ a` cancels, `a | a` and `a & a` are `a`.
                Some(idx) if op == MergeOp::Xor => {
                    unique.remove(idx);
                }
                Some(_) => {}
                None => unique.push(item),
            }
        }

        // `or` / `and` / `xor` of one child is the child, of none is never triggered.
        if unique.len() <= 1 {
            return unique.pop().unwrap_or_default();
        }

        let children = unique.into_iter().collect();
        match op {
            MergeOp::Or => Self::Or(TriggerOr(children)),
            MergeOp::And => Self::And(TriggerAnd(children)),
            MergeOp::Xor => Self::Xor(TriggerXor(children)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MergeOp {
    Or,
    And,
    Xor,
}

impl<B: PartialEq, C: TriggerChildren<B> + PartialEq, R: Into<Self>> BitAnd<R> for Triggers<B, C> {
    type Output = Self;
    fn bitand(self, rhs: R) -> Self::Output {
        self.and(rhs)
    }
}
impl<B: PartialEq, C: TriggerChildren<B> + PartialEq, R: Into<Self>> BitAndAssign<R> for Triggers<B, C> {
    fn bitand_assign(&mut self, rhs: R) {
        *self = std::mem::take(self).and(rhs);
    }
}
impl<B: PartialEq, C: TriggerChildren<B> + PartialEq, R: Into<Self>> BitOr<R> for Triggers<B, C> {
    type Output = Self;
    fn bitor(self, rhs: R) -> Self::Output {
        self.or(rhs)
    }
}
impl<B: PartialEq, C: TriggerChildren<B> + PartialEq, R: Into<Self>> BitOrAssign<R> for Triggers<B, C> {
    fn bitor_assign(&mut self, rhs: R) {
        *self = std::mem::take(self).or(rhs);
    }
}
impl<B: PartialEq, C: TriggerChildren<B> + PartialEq, R: Into<Self>> BitXor<R> for Triggers<B, C> {
    type Output = Self;
    fn bitxor(self, rhs: R) -> Self::Output {
        self.xor(rhs)
    }
}
impl<B: PartialEq, C: TriggerChildren<B> + PartialEq, R: Into<Self>> BitXorAssign<R> for Triggers<B, C> {
    fn bitxor_assign(&mut self, rhs: R) {
        *self = std::mem::take(self).xor(rhs);
    }
}
impl<B, C> Not for Triggers<B, C> {
    type Output = Self;
    fn not(self) -> Self::Output {
        Triggers::not(self)
    }
}

/// Something triggered or not according to a context, ex: the keyboard state.
pub trait Triggerable<Ctx: ?Sized> {
    /// The leaves that can cause the trigger, ex: [`ButtonTrigger`].
    type Item;

    /// Iterator over the leaves that cause the trigger, returned by [`Self::triggered_by_in`].
    type TriggeredBy<'a>: Iterator<Item = &'a Self::Item>
    where
        Self: 'a,
        Ctx: 'a;

    /// Default: triggered if a leaf causes the trigger. Override it if the type can be triggered
    /// without any leaf (ex: [`Triggers`] through a `not`).
    fn is_triggered_in(&self, ctx: &Ctx) -> bool {
        self.triggered_by_in(ctx).next().is_some()
    }

    /// The leaves that cause the trigger. For a [`Triggers`]:
    /// - `or`: the leaves of the first triggered child,
    /// - `and`: the leaves of all the children,
    /// - `xor`: the leaves of the triggered children,
    /// - `not`: none (its leaves are not triggered).
    ///
    /// Empty if not triggered, but can also be empty when triggered (through a `not`):
    /// use [`Self::is_triggered_in`] to know if it is triggered.
    fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a>;
}

impl<B: Triggerable<Ctx>, C: AsRef<[Self]>, Ctx: ?Sized> Triggerable<Ctx> for Triggers<B, C> {
    type Item = B::Item;
    type TriggeredBy<'a>
        = TriggeredBy<'a, B, C, Ctx>
    where
        Self: 'a,
        Ctx: 'a;

    fn is_triggered_in(&self, ctx: &Ctx) -> bool {
        match self {
            Self::Button(k) => k.is_triggered_in(ctx),
            Self::Or(v) => v.0.as_ref().iter().any(|c| c.is_triggered_in(ctx)),
            Self::And(v) => {
                let children = v.0.as_ref();
                !children.is_empty() && children.iter().all(|c| c.is_triggered_in(ctx))
            }
            Self::Xor(v) => v.0.as_ref().iter().filter(|c| c.is_triggered_in(ctx)).count() % 2 == 1,
            Self::Not(v) => !v.0.is_triggered_in(ctx),
            Self::None(_) => false,
        }
    }

    fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
        TriggeredBy { ctx, pending: vec![self], current: None }
    }
}

/// The leaves that cause the trigger of a [`Triggers`], see [`Triggerable::triggered_by_in`].
///
/// Lazy: walks the tree depth first, evaluating the nodes as it goes.
pub struct TriggeredBy<'a, B, C, Ctx: ?Sized>
where
    B: Triggerable<Ctx> + 'a,
    Ctx: 'a,
{
    ctx: &'a Ctx,
    /// Nodes still to visit, the next one last. Each node only yields its leaves if it is triggered.
    pending: Vec<&'a Triggers<B, C>>,
    /// The leaves of the leaf being visited.
    current: Option<B::TriggeredBy<'a>>,
}

impl<'a, B, C, Ctx: ?Sized> Iterator for TriggeredBy<'a, B, C, Ctx>
where
    B: Triggerable<Ctx> + 'a,
    C: AsRef<[Triggers<B, C>]>,
    Ctx: 'a,
{
    type Item = &'a B::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(current) = &mut self.current {
                if let Some(item) = current.next() {
                    return Some(item);
                }
                self.current = None;
            }

            match self.pending.pop()? {
                Triggers::Button(k) => self.current = Some(k.triggered_by_in(self.ctx)),
                Triggers::Or(TriggerOr(children)) => {
                    if let Some(c) = children.as_ref().iter().find(|c| c.is_triggered_in(self.ctx)) {
                        self.pending.push(c);
                    }
                }
                node @ (Triggers::And(TriggerAnd(children)) | Triggers::Xor(TriggerXor(children))) => {
                    if node.is_triggered_in(self.ctx) {
                        self.pending.extend(children.as_ref().iter().rev());
                    }
                }
                Triggers::Not(_) | Triggers::None(_) => {}
            }
        }
    }
}

/// Gives the evolution of a button (key, mouse button...) to evaluate a [`ButtonTrigger`].
pub trait ButtonTriggerInput<B> {
    /// `repeat`: when repeated, each auto repeated event of a held button also counts as a press.
    fn button_evolution(&self, button: B, repeat: ButtonRepeat) -> ButtonEvolution;
}

/// A leaf of a [`Triggers`]: a button (key, mouse button...) in a given state.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct ButtonTrigger<B> {
    pub button: B,
    pub repeat: ButtonRepeat,
    pub state: ButtonState,
    pub toggle: ButtonToggle,
}
impl<B> ButtonTrigger<B> {
    /// Triggered while the button is down.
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
impl<B> From<B> for ButtonTrigger<B> {
    fn from(button: B) -> Self {
        Self::new(button)
    }
}
impl<B: Copy, Ctx: ButtonTriggerInput<B> + ?Sized> Triggerable<Ctx> for ButtonTrigger<B> {
    type Item = Self;
    type TriggeredBy<'a>
        = std::option::IntoIter<&'a Self>
    where
        Self: 'a,
        Ctx: 'a;

    fn is_triggered_in(&self, ctx: &Ctx) -> bool {
        let evo = ctx.button_evolution(self.button, self.repeat);
        let hold = evo.value() == self.state;
        match self.toggle {
            ButtonToggle::Hold => hold,
            ButtonToggle::Toggle => hold && evo.value() != evo.old_value(),
        }
    }

    fn triggered_by_in<'a>(&'a self, ctx: &'a Ctx) -> Self::TriggeredBy<'a> {
        self.is_triggered_in(ctx).then_some(self).into_iter()
    }
}

/// A button: a key code, a mouse button...
///
/// Combines with `|` `&` `^` `!` into a [`ButtonTriggers`]. The right side can be the button,
/// a [`ButtonTrigger`] of it or a [`ButtonTriggers`] of it.
///
/// The operators can't be implemented generically here (orphan rule):
/// implement them with [`impl_button_trigger_ops!`](crate::impl_button_trigger_ops).
pub trait Button:
    Copy
    + PartialEq
    + BitOr<Self, Output = ButtonTriggers<Self>>
    + BitOr<ButtonTrigger<Self>, Output = ButtonTriggers<Self>>
    + BitOr<ButtonTriggers<Self>, Output = ButtonTriggers<Self>>
    + BitAnd<Self, Output = ButtonTriggers<Self>>
    + BitAnd<ButtonTrigger<Self>, Output = ButtonTriggers<Self>>
    + BitAnd<ButtonTriggers<Self>, Output = ButtonTriggers<Self>>
    + BitXor<Self, Output = ButtonTriggers<Self>>
    + BitXor<ButtonTrigger<Self>, Output = ButtonTriggers<Self>>
    + BitXor<ButtonTriggers<Self>, Output = ButtonTriggers<Self>>
    + Not<Output = ButtonTriggers<Self>>
{
}

/// A [`Triggers`] over buttons. Built by combining buttons, [`ButtonTrigger`]s or other `ButtonTriggers`s:
///
/// ```ignore
/// let jump: KeyTriggers = KeyCode::Space | KeyCode::Up;
/// let mut fire: KeyTriggers = !KeyCode::ShiftLeft & ButtonTrigger::new(KeyCode::F).with_toggle(ButtonToggle::Toggle);
/// fire |= KeyCode::Enter;
/// ```
pub type ButtonTriggers<B, C = TriggerVec<ButtonTrigger<B>>> = Triggers<ButtonTrigger<B>, C>;

impl<B: Button, C> From<B> for Triggers<ButtonTrigger<B>, C> {
    fn from(button: B) -> Self {
        Self::Button(ButtonTrigger::new(button))
    }
}

macro_rules! impl_trigger_op {
    ($trait:ident, $fn:ident, $method:ident) => {
        impl<B: Button, R: Into<ButtonTriggers<B>>> $trait<R> for ButtonTrigger<B> {
            type Output = ButtonTriggers<B>;
            fn $fn(self, rhs: R) -> Self::Output {
                ButtonTriggers::from(self).$method(rhs)
            }
        }
    };
}
impl_trigger_op!(BitOr, bitor, or);
impl_trigger_op!(BitAnd, bitand, and);
impl_trigger_op!(BitXor, bitxor, xor);
impl<B: Button> Not for ButtonTrigger<B> {
    type Output = ButtonTriggers<B>;
    fn not(self) -> Self::Output {
        ButtonTriggers::from(self).not()
    }
}

/// Implements `|` `&` `^` `!` on a [`Button`] type, giving a [`ButtonTriggers`].
/// The right side can be the same button type, a [`ButtonTrigger`] of it or a [`ButtonTriggers`] of it.
#[macro_export]
macro_rules! impl_button_trigger_ops {
    ($button:ty) => {
        $crate::impl_button_trigger_ops!(@op $button, BitOr, bitor, or);
        $crate::impl_button_trigger_ops!(@op $button, BitAnd, bitand, and);
        $crate::impl_button_trigger_ops!(@op $button, BitXor, bitxor, xor);
        impl ::core::ops::Not for $button {
            type Output = $crate::trigger::ButtonTriggers<$button>;
            fn not(self) -> Self::Output {
                $crate::trigger::ButtonTriggers::<$button>::from(self).not()
            }
        }
    };
    (@op $button:ty, $trait:ident, $fn:ident, $method:ident) => {
        impl<R: ::core::convert::Into<$crate::trigger::ButtonTriggers<$button>>> ::core::ops::$trait<R> for $button {
            type Output = $crate::trigger::ButtonTriggers<$button>;
            fn $fn(self, rhs: R) -> Self::Output {
                $crate::trigger::ButtonTriggers::<$button>::from(self).$method(rhs)
            }
        }
    };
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

pub type TriggerDpad<B, C = TriggerVec<B>> = Dpad<Triggers<B, C>>;

#[cfg(test)]
mod tests {
    use super::*;

    struct Down(&'static [u8]);
    impl ButtonTriggerInput<u8> for Down {
        fn button_evolution(&self, button: u8, _: ButtonRepeat) -> ButtonEvolution {
            let s = ButtonState::from(self.0.contains(&button));
            PreviousValue::new(s, s)
        }
    }
    fn b(k: u8) -> ButtonTriggers<u8> {
        Triggers::from(ButtonTrigger::new(k))
    }

    #[test]
    fn combinators() {
        let or = b(1) | b(2) | b(1);
        assert!(matches!(&or, Triggers::Or(v) if v.0.0.len() == 2));
        assert!(or.is_triggered_in(&Down(&[2])));
        assert!(!or.is_triggered_in(&Down(&[3])));
        assert_eq!(or.triggered_by_in(&Down(&[2])).next().map(|k| k.button), Some(2));

        let and = b(1) & !b(2) & b(3);
        assert!(and.is_triggered_in(&Down(&[1, 3])));
        assert!(!and.is_triggered_in(&Down(&[1, 2, 3])));
        let leaves: Vec<u8> = and.triggered_by_in(&Down(&[1, 3])).map(|k| k.button).collect();
        assert_eq!(leaves, [1, 3]);

        assert_eq!(!!b(1), b(1));
        assert_eq!(Triggers::NONE | b(1), b(1));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_bounds_resolve() {
        fn is_serde<T: Serialize + for<'de> Deserialize<'de>>() {}
        is_serde::<ButtonTriggers<u8>>();
        is_serde::<TriggerDpad<ButtonTrigger<u8>>>();
    }

    #[test]
    fn xor() {
        let x = b(1) ^ b(2);
        assert!(x.is_triggered_in(&Down(&[1])));
        assert!(!x.is_triggered_in(&Down(&[1, 2])));
        assert!(!x.is_triggered_in(&Down(&[])));
        assert!((b(1) ^ b(1)).is_none());
        assert_eq!(b(1) ^ b(2) ^ b(1), b(2));
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    struct TestKey(u8);
    impl Button for TestKey {}
    crate::impl_button_trigger_ops!(TestKey);
    impl ButtonTriggerInput<TestKey> for Down {
        fn button_evolution(&self, button: TestKey, r: ButtonRepeat) -> ButtonEvolution {
            self.button_evolution(button.0, r)
        }
    }

    #[test]
    fn button_ops() {
        let t = ButtonTrigger::new(TestKey(2));
        let a: ButtonTriggers<TestKey> = TestKey(1) | TestKey(2);
        let b: ButtonTriggers<TestKey> = TestKey(1) | t;
        let c: ButtonTriggers<TestKey> = t | TestKey(1);
        let d: ButtonTriggers<TestKey> = t & a.clone();
        let e: ButtonTriggers<TestKey> = TestKey(3) ^ a.clone();
        let mut f: ButtonTriggers<TestKey> = !TestKey(1);
        f &= TestKey(2);
        f |= t;
        f ^= TestKey(3);
        assert!(a.is_triggered_in(&Down(&[2])));
        assert!(b.is_triggered_in(&Down(&[2])));
        assert!(c.is_triggered_in(&Down(&[1])));
        assert!(d.is_triggered_in(&Down(&[2])));
        assert!(e.is_triggered_in(&Down(&[3])));
        assert!(!(!t).is_triggered_in(&Down(&[2])));
        assert!(f.is_triggered_in(&Down(&[2])));
    }
}
