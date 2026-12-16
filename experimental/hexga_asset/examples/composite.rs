//! A path finds a resource, not always a file: `french/hello` is the entry `hello` of the file `french.json` (a composite
//! file), or the file `french/hello.json` (flattened: one file per entry).
//!
//! The same code loads, edits and saves an entry of a map and an element of a vector, in both layouts. Saving a
//! `Portion` only changes it: the other entries stay as they are in the file.
//!
//! Run with `cargo run -p hexga_asset --example composite`
use hexga_asset::prelude::*;
use hexga_encoding::prelude::*;
use hexga_io::prelude::*;
use std::collections::HashMap;

type Translation = HashMap<String, String>;
type TranslationPortion = Portion<Translation, String, String>;
type LetterPortion = Portion<Vec<char>, usize, char, ByValue>;

/// A path, with `/` on every platform.
fn show(path: &std::path::Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// Where a portion was found.
fn found_in<C, Index, Item, Access>(portion: &Portion<C, Index, Item, Access>) -> String
where
    Index: std::str::FromStr + Clone + std::fmt::Debug,
    C: Load + Save + hexga_core::asynchrone::Async,
    Item: Load + Save + Clone + hexga_core::asynchrone::Async,
{
    match portion.index() {
        Some(index) => format!("the item {index:?} of {}", show(&portion.file().unwrap())),
        None => format!("its own file {}", show(&portion.file().unwrap())),
    }
}

fn main() -> FileResult {
    Fs.remove_at("_tmp/composite").map_err(FileError::new)?;
    let french = Translation::from([("hello".to_owned(), "bonjour".to_owned()), ("goodbye".to_owned(), "salut".to_owned())]);
    let letters = vec!['a', 'b', 'c'];

    // The same resources in two layouts. Composite: a file for the whole map, a file for the whole vector.
    french.save("_tmp/composite/composite/french.json")?;
    letters.save("_tmp/composite/composite/letters.ron")?;
    // Flattened: a file per entry
    for (key, value) in &french {
        value.save(format!("_tmp/composite/flatten/french/{key}.json"))?;
    }
    for (index, letter) in letters.iter().enumerate() {
        letter.save(format!("_tmp/composite/flatten/letters/{index}.ron"))?;
    }

    for layout in ["composite", "flatten"] {
        let root = format!("_tmp/composite/{layout}");
        println!("--- {layout} ---");

        // An entry of a map: load, edit, save
        let mut goodbye = TranslationPortion::load(format!("{root}/french/goodbye"))?;
        println!("[load] french/goodbye = {:?}, in {}", *goodbye, found_in(&goodbye));
        *goodbye = "au revoir".to_owned();
        TranslationPortion::save(&mut goodbye)?;

        // An element of a vector: load, edit, save
        let mut b = LetterPortion::load(format!("{root}/letters/1"))?;
        println!("[load] letters/1 = {:?}, in {}", *b, found_in(&b));
        *b = b.to_ascii_uppercase();
        LetterPortion::save(&mut b)?;

        // Loaded again: only the edited ones changed
        let goodbye = TranslationPortion::load(format!("{root}/french/goodbye"))?;
        let hello = TranslationPortion::load(format!("{root}/french/hello"))?;
        let letters: Vec<char> = (0..3).map(|index| LetterPortion::load(format!("{root}/letters/{index}")).map(Portion::into_inner)).collect::<FileResult<_>>()?;
        println!("[save] french/goodbye = {:?}, french/hello = {:?}, letters = {letters:?}", *goodbye, *hello);
        assert_eq!((goodbye.as_str(), hello.as_str()), ("au revoir", "bonjour"));
        assert_eq!(letters, ['a', 'B', 'c']);

        // Adding an entry to a composite file is not supported
        let missing = TranslationPortion::load(format!("{root}/french/thanks"));
        println!("[missing] french/thanks: {:?}", missing.unwrap_err().kind);
    }

    // The composite files after the edits
    println!("--- the composite files ---");
    for file in ["_tmp/composite/composite/french.json", "_tmp/composite/composite/letters.ron"] {
        let content = Fs.read_bytes_at(file).map_err(FileError::new)?;
        println!("{file}: {}", String::from_utf8_lossy(&content).split_whitespace().collect::<Vec<_>>().join(" "));
    }
    Ok(())
}
