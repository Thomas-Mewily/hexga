#[cfg(test)]
mod tests {
    use hexga_bit_flags::*;

    #[bit_index]
    enum Unspecified {
        A,
        B,
    }

    #[bit_index(default = zero)]
    enum Zeroed {
        A,
        B,
    }

    #[bit_index(default = one)]
    enum Filled {
        A,
        B = 5,
    }

    #[bit_index(default = Self::A | Self::C)]
    enum Chosen {
        A,
        B,
        C,
    }

    #[bit_index(default = !Self::A)]
    enum AllButOne {
        A,
        B,
        C,
    }

    #[bit_index([u32; 4], default = one)]
    enum Wide {
        First,
        Last = 127,
    }

    #[bit_index(default = Self::Last, u64)]
    enum Reordered {
        First,
        Last,
    }

    #[test]
    fn no_flag_unless_chosen() {
        assert_eq!(UnspecifiedFlags::DEFAULT, UnspecifiedFlags::EMPTY);
        assert_eq!(UnspecifiedFlags::default(), UnspecifiedFlags::EMPTY);
        assert_eq!(ZeroedFlags::default(), ZeroedFlags::EMPTY);
    }

    #[test]
    fn every_flag_with_one() {
        assert_eq!(FilledFlags::DEFAULT, FilledFlags::ALL);
        assert_eq!(FilledFlags::default(), FilledFlags::ALL);
        assert_eq!(WideFlags::default(), WideFlags::ALL);
    }

    #[test]
    fn chosen_flags() {
        const DEFAULT: ChosenFlags = ChosenFlags::DEFAULT;
        assert_eq!(DEFAULT, ChosenFlags::A | ChosenFlags::C);
        assert_eq!(ChosenFlags::default(), DEFAULT);
        assert_eq!(AllButOneFlags::default(), AllButOneFlags::B | AllButOneFlags::C);
        assert_eq!(ReorderedFlags::default().bits(), 2u64);
    }
}
