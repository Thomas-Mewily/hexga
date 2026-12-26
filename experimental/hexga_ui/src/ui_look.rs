//! The looks: how each concept of the ui (a choice, some sections, a number...) is shown, as data.
//!
//! The code says what to draw ("pick one among these"), the look says how (tabs, radios, a combo box). A look never changes the
//! state of a concept, nor what a click does.
use super::*;

/// The looks of a concept: an enum like [`UiChoiceLook`]. Resolved by [`UiDrawer::ui_look_of`].
pub trait UiLookKind: Copy + PartialEq + 'static {
    /// The concept it is a look of.
    const CONCEPT: UiConcept;
    /// Every look of the concept: to choose one in an editor.
    const ALL: &'static [Self];
    /// Its name in an editor.
    fn name(self) -> &'static str;
    /// The one of `looks`: for the whole concept.
    fn of(looks: &UiLooks) -> Self;
    /// The one of `patch`: for one element.
    fn asked(patch: &UiLookPatch) -> Option<Self>;
}

macro_rules! looks {
    ($($(#[$doc:meta])* $concept:ident $field:ident $kind:ident { $($(#[$look_doc:meta])* $look:ident $name:literal,)* })*) => {
        /// A concept of the ui: what the code asks for. How it is shown is its look.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
        pub enum UiConcept { $($concept,)* }

        /// The look of each concept, for the whole ui: in [`UiStyle::look`]. The one of a single element is in a [`UiLookPatch`].
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
        pub struct UiLooks { $(pub $field: $kind,)* }
        impl UiLooks {
            pub const DEFAULT: Self = Self { $($field: $kind::DEFAULT,)* };
        }

        /// The looks asked for one element, stronger than what the code and the style ask for: from a file edited by a designer
        /// ([`UiWidgetLayout::look`]), or from [`UiDrawer::ui_set_look`]. Only the one of its concept is used.
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
        pub struct UiLookPatch { $(pub $field: Option<$kind>,)* }
        impl UiLookPatch {
            /// Nothing asked.
            pub const NONE: Self = Self { $($field: None,)* };
        }

        $(
            $(#[$doc])*
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
            #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
            pub enum $kind { $($(#[$look_doc])* $look,)* }
            impl $kind {
                /// The first one.
                pub const DEFAULT: Self = <Self as UiLookKind>::ALL[0];
            }
            impl UiLookKind for $kind {
                const CONCEPT: UiConcept = UiConcept::$concept;
                const ALL: &'static [Self] = &[$(Self::$look,)*];
                fn name(self) -> &'static str {
                    match self { $(Self::$look => $name,)* }
                }
                fn of(looks: &UiLooks) -> Self {
                    looks.$field
                }
                fn asked(patch: &UiLookPatch) -> Option<Self> {
                    patch.$field
                }
            }
            impl From<$kind> for UiLookPatch {
                fn from(look: $kind) -> Self {
                    Self { $field: Some(look), ..Self::default() }
                }
            }
        )*
    };
}

looks! {
    /// How a toggle looks: a yes or a no ([`UiCheckbox`]), or one value among others ([`UiRadio`]).
    Toggle toggle UiToggleLook {
        /// A box (or a circle for a radio) marked when it is checked, and its label after it.
        #[default]
        Mark "Mark",
        /// A track with a knob that slides, and its label after it. A radio is still a [`Self::Mark`].
        Switch "Switch",
        /// A button that stays pressed while it is checked, its label in it.
        Button "Button",
        /// A tab, underlined while it is checked.
        Tab "Tab",
        /// A small pill, filled while it is checked.
        Chip "Chip",
        /// Only its label, without anything behind it until the cursor is over it: for a [`UiIcon`].
        Icon "Icon",
    }
    /// How a choice looks ([`UiChoice`]): some values picked among others.
    Choice choice UiChoiceLook {
        /// One under the other, each one with a mark: circles, or boxes when several can be picked.
        #[default]
        Mark "Marks",
        /// A segmented control. On several lines when there isn't enough room, like the next ones.
        Button "Segmented control",
        Tab "Tabs",
        Chip "Chips",
        /// Rows under each other, the picked ones highlighted.
        List "List",
        /// A button that shows what is picked, and opens the list of the others.
        Combo "Combo box",
        /// What is picked, between two arrows that pick the one before and the one after.
        Arrows "Arrows",
    }
    /// How some sections look ([`UiSections`]): contents with a name, some of them open.
    Sections sections UiSectionsLook {
        /// Each content under its name, that opens it.
        #[default]
        Collapsing "Collapsing headers",
        /// The names in a segmented control, and the open contents under it.
        Button "Segmented control",
        Tab "Tabs",
        Chip "Chips",
        /// The names on the left, the open contents on the right.
        List "List on the left",
        /// The names in a combo box, and the open contents under it.
        Combo "Combo box",
        /// The name between two arrows, and the open contents under it.
        Arrows "Arrows",
        /// One content at a time, with arrows on the sides, dots, and a swipe.
        Carousel "Carousel",
        /// Every content under its name, open or not.
        All "All open",
    }
    /// How a number looks ([`UiNumber`]).
    Number number UiNumberLook {
        /// A field to drag, or to type in.
        #[default]
        Field "Field",
        /// A field with a `-` and a `+`.
        Spin "Field with - and +",
        /// Needs a range: else a [`Self::Field`].
        Slider "Slider",
        /// Turned by dragging it. Needs a range: else a [`Self::Field`].
        Knob "Knob",
        /// A click on a star. For a range from `0` to a number between `3` and `10`: else a [`Self::Slider`].
        Stars "Stars",
    }
    /// How some actions look ([`UiActions`]): one is chosen, then it is over.
    Actions actions UiActionsLook {
        /// Buttons side by side: a toolbar.
        #[default]
        Buttons "Buttons",
        /// Rows under each other, with their shortcuts.
        List "List",
        /// Names side by side in a bar, that open their sub menu.
        Bar "Menu bar",
        /// One button that opens them.
        Menu "... button",
        /// Around a circle.
        Radial "Radial menu",
    }
    /// How a content over the rest looks while it is open ([`UiFloating`]).
    Floating floating UiFloatingLook {
        /// A window with a title, that can be moved.
        #[default]
        Window "Window",
        /// A window that darkens and blocks what is behind.
        Modal "Modal window",
        /// Next to what opened it ([`UiFloating::with_source`]): without it, a [`Self::Window`].
        Popup "Popup",
        /// A panel that slides in from a side.
        Side "Side panel",
        /// All the space of its container.
        Full "Full screen",
    }
    /// How some items with fields look ([`UiCollection`]).
    Collection collection UiCollectionLook {
        /// A column for each field, with a header to sort them.
        #[default]
        Table "Table",
        /// A row for each item, its fields side by side, without a header.
        Rows "Rows",
        /// A card for each item, its fields under each other with their names.
        Cards "Cards",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_looks_of_a_concept_have_their_own_names() {
        fn check<L: UiLookKind>() {
            for (i, a) in L::ALL.iter().enumerate() {
                assert!(L::ALL[..i].iter().all(|b| a.name() != b.name()));
            }
        }
        check::<UiToggleLook>();
        check::<UiChoiceLook>();
        check::<UiSectionsLook>();
        check::<UiNumberLook>();
        check::<UiActionsLook>();
        check::<UiFloatingLook>();
        check::<UiCollectionLook>();
        assert_eq!(UiLooks::DEFAULT, UiLooks::default());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_file_only_says_the_looks_it_changes() {
        use hexga_encoding::traits::{FromRon, ToRon};
        let patch = UiLookPatch::from_ron("(sections: Some(list))").unwrap();
        assert_eq!(patch, UiSectionsLook::List.into());
        assert_eq!(UiLookPatch::from_ron(&patch.to_ron().unwrap()).unwrap(), patch);
        assert_eq!(UiLooks::from_ron("(number: knob)").unwrap(), UiLooks { number: UiNumberLook::Knob, ..UiLooks::DEFAULT });
    }
}
