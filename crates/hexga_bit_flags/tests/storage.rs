#[cfg(test)]
mod tests {
    use hexga_bit_flags::*;
    use std::mem::size_of;

    #[bit_index(u32)]
    enum Word {
        A,
        B,
        Last = 31,
    }

    #[bit_index([u32; 4])]
    enum Wide {
        First,
        Second = 31,
        Third = 32,
        Last = 127,
        Middle = Self::Second | Self::Third,
        NotFirst = !Self::First,
        Outer = (Self::First | Self::Last) & !Self::Middle,
    }

    #[bit_index]
    enum Big {
        Zero,
        Seventy = 70,
        TwoHundred = 200,
        ThreeHundred = 300,
    }

    #[bit_index]
    #[repr(u8)]
    enum Small {
        A,
        B = 9,
    }

    #[test]
    fn the_argument_is_the_storage_and_the_repr() {
        assert_eq!((size_of::<Word>(), size_of::<WordFlags>()), (4, 4));
        assert_eq!((Word::Last.bits(), Word::Last.index()), (1u32 << 31, 31));
        assert_eq!((Word::A | Word::Last).bits(), 0x8000_0001);
        assert_eq!((size_of::<Wide>(), size_of::<WideFlags>()), (4, 16));
        assert_eq!(Wide::Last.bits(), [0, 0, 0, 1 << 31]);
    }

    #[test]
    fn a_big_enum_takes_as_many_words_as_needed() {
        // No argument, no repr: `u64` words, and the smallest `repr`.
        assert_eq!((size_of::<Big>(), size_of::<BigFlags>()), (2, 40));
        let flags = Big::ThreeHundred | Big::Seventy | Big::Zero;
        assert_eq!(flags.len(), 3);
        assert_eq!(flags.collect::<Vec<_>>(), [Big::Zero, Big::Seventy, Big::ThreeHundred]);
        assert_eq!(flags.as_ref().iter_ones().collect::<Vec<_>>(), [0, 70, 300]);
        assert_eq!(Big::from_bits(Big::TwoHundred.bits()), Some(Big::TwoHundred));
        assert_eq!(Big::from_bits(flags.bits()), None);
        assert_eq!(Big::from_index(300), Some(Big::ThreeHundred));
        assert_eq!(Big::from_index(299), None);
        assert_eq!(BigFlags::ALL.len(), 4);
        // With a `repr`, the words are of this type.
        assert_eq!((size_of::<Small>(), size_of::<SmallFlags>()), (1, 2));
        assert_eq!((Small::A | Small::B).bits(), [1, 0b10]);
    }

    #[test]
    fn operations_across_the_words() {
        assert_eq!(WideFlags::Middle, Wide::Second | Wide::Third);
        assert_eq!(WideFlags::NotFirst, Wide::Second | Wide::Third | Wide::Last);
        assert_eq!(WideFlags::Outer, Wide::First | Wide::Last);
        assert_eq!(!WideFlags::Middle, Wide::First | Wide::Last);
        assert_eq!(WideFlags::ALL ^ Wide::Third, !Wide::Third);
        assert!(WideFlags::ALL.contains(WideFlags::Middle) && !WideFlags::Outer.intersects(Wide::Third));
        assert!(WideFlags::Middle.is_all_middle() && WideFlags::Third.is_any_middle() && !WideFlags::Third.is_all_middle());
        assert_eq!(WideFlags::Third.toggled_middle(), Wide::Second);
        assert_eq!(WideFlags::from_bits([u32::MAX; 4]), WideFlags::ALL);
        assert_eq!(WideFlags::try_from([0, 2, 0, 0]), Err([0, 2, 0, 0]));
        assert_eq!(Wide::try_from(Wide::Third.flags()), Ok(Wide::Third));
    }

    #[test]
    fn removing_keeps_the_other_flags() {
        let flags = Wide::First | Wide::Third | Wide::Last;
        assert_eq!(flags.removed(Wide::Third), Wide::First | Wide::Last);
        assert_eq!(flags.with_third(false), Wide::First | Wide::Last);
        let mut changed = flags;
        changed.set_first(false).set_second(true);
        assert_eq!(changed, Wide::Second | Wide::Third | Wide::Last);
        assert_eq!((Word::A | Word::B).with(Word::A, false), Word::B);
    }

    #[test]
    fn formatting() {
        assert_eq!(format!("{:?}", Wide::First | Wide::Last), "WideFlags(First | Last)");
        assert_eq!(format!("{:?}", WideFlags::EMPTY), "WideFlags()");
        assert_eq!(format!("{:?}", Word::B.flags()), "WordFlags(0b10, B)");
        assert_eq!(format!("{:x}", Wide::Third.flags()), "100000000");
        assert_eq!(format!("{:#X}", Wide::Last | Wide::First), "0x80000000000000000000000000000001");
        assert_eq!(format!("{:b}", WideFlags::EMPTY), "0");
        assert_eq!(format!("{:012b}", Small::B.flags()), "001000000000");
    }
}
