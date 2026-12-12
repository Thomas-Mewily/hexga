#[cfg(test)]
mod tests {
    use hexga_bit_flags::*;
    use postcard;
    use serde_json;

    #[bit_index]
    #[repr(u8)]
    enum TestFlags {
        A,
        B,
        C = 2,
        E = TestFlags::A | Self::B,
    }

    #[test]
    fn test_json_serialization() {
        let flags = TestFlags::A | TestFlags::C;

        // Test JSON serialization (text format)
        let json = serde_json::to_string(&flags).unwrap();
        println!("JSON: {}", json);

        // Test JSON deserialization
        let deserialized: TestFlagsFlags = serde_json::from_str(&json).unwrap();
        assert_eq!(flags, deserialized);
        assert_eq!(json, r#"{"a":true,"b":false,"c":true}"#)
    }

    #[test]
    fn test_binary_serialization() {
        let flags = TestFlags::A | TestFlags::C;

        // Test binary serialization
        let binary = postcard::to_stdvec(&flags).unwrap();
        println!("Binary: {:?}", binary);

        // Test binary deserialization
        let deserialized: TestFlagsFlags = postcard::from_bytes(&binary).unwrap();
        assert_eq!(flags, deserialized);
    }

    #[test]
    fn test_empty_flags() {
        let flags = TestFlagsFlags::EMPTY;

        // Test JSON
        let json = serde_json::to_string(&flags).unwrap();
        let deserialized: TestFlagsFlags = serde_json::from_str(&json).unwrap();
        assert_eq!(flags, deserialized);

        // Test binary
        let binary = postcard::to_stdvec(&flags).unwrap();
        let deserialized: TestFlagsFlags = postcard::from_bytes(&binary).unwrap();
        assert_eq!(flags, deserialized);
    }

    #[test]
    fn test_single_flag() {
        let flags = TestFlags::B.flags();

        // Test JSON
        let json = serde_json::to_string(&flags).unwrap();
        let deserialized: TestFlagsFlags = serde_json::from_str(&json).unwrap();
        assert_eq!(flags, deserialized);

        // Test binary
        let binary = postcard::to_stdvec(&flags).unwrap();
        let deserialized: TestFlagsFlags = postcard::from_bytes(&binary).unwrap();
        println!("Bin {:?}", binary);
        assert_eq!(flags, deserialized);
        assert_eq!(binary, &[2]);
    }

    #[bit_index]
    /// Doc comments, `Default` and serde names are kept.
    #[repr(u8)]
    #[derive(Default)]
    enum Named {
        /// First.
        DPadUp,
        #[serde(rename = "other")]
        Renamed,
        #[default]
        LeftTrigger2,
    }

    #[bit_index]
    #[serde(rename_all = "kebab-case")]
    enum Kebab {
        DPadUp,
    }

    #[test]
    fn enum_and_flags_use_the_same_names() {
        for (value, name) in [(Named::DPadUp, "d_pad_up"), (Named::Renamed, "other"), (Named::default(), "left_trigger2")] {
            assert_eq!(serde_json::to_string(&value).unwrap(), format!(r#""{name}""#));
            assert!(serde_json::to_string(&value.flags()).unwrap().contains(&format!(r#""{name}":true"#)));
        }
        assert_eq!(serde_json::to_string(&Kebab::DPadUp).unwrap(), r#""d-pad-up""#);
        assert_eq!(serde_json::to_string(&KebabFlags::DPadUp).unwrap(), r#"{"d-pad-up":true}"#);
    }

    #[bit_index([u16; 3])]
    enum Wide {
        Super,
        Fn = 16,
        Match = 40,
    }

    #[test]
    fn flags_of_several_words() {
        let flags = Wide::Super | Wide::Match;
        // Names that are keywords in lowercase.
        let json = serde_json::to_string(&flags).unwrap();
        assert_eq!(json, r#"{"super":true,"fn":false,"match":true}"#);
        assert_eq!(serde_json::from_str::<WideFlags>(&json).unwrap(), flags);

        // The same bytes as the array.
        let binary = postcard::to_stdvec(&flags).unwrap();
        assert_eq!(binary, postcard::to_stdvec(&flags.bits()).unwrap());
        assert_eq!(postcard::from_bytes::<WideFlags>(&binary).unwrap(), flags);
        let unknown_bit = postcard::to_stdvec(&[0u16, 2, 0]).unwrap();
        assert!(postcard::from_bytes::<WideFlags>(&unknown_bit).is_err());
    }
}
