use hexga_core::prelude::*;
use std::collections::HashMap;

#[test]
fn a_char_str_is_the_str_of_its_char() {
    // 1, 2, 3 and 4 bytes, and the zero byte.
    let chars = ['\0', 'a', 'é', '€', '🦀', char::MAX];
    for char in chars {
        let text = char.to_char_str();
        assert_eq!(&*text, char.to_string());
        assert_eq!(text.to_string(), char.to_string());
        assert_eq!(text.as_char(), char);
    }
    for a in chars {
        for b in chars {
            assert_eq!(a.to_char_str().cmp(&b.to_char_str()), a.to_string().cmp(&b.to_string()));
        }
    }
    // Found with a `str`.
    let map = HashMap::from([('é'.to_char_str(), 1)]);
    assert_eq!(map.get("é"), Some(&1));
}
