//! The locales known without any file: written as the ones of an app, in `locales/`.
use super::*;

macro_rules! builtin {
    ($($tag:literal),+ $(,)?) => {
        /// Their tag, and the content of their file.
        pub(crate) const BUILTIN: &[(&str, &str)] = &[$(($tag, include_str!(concat!("../locales/", $tag, ".ron")))),+];
    };
}
builtin!(
    "ar", "br", "bs", "cs", "de", "de-CH", "en", "en-CA", "en-GB", "es", "fa", "fr", "fr-CA", "fr-CH", "he", "hr", "hu", "it", "ja", "ko", "lb", "nl", "pl", "pt", "rm", "ru", "sk", "sl", "sq", "sr", "und-BE", "und-CA", "und-CH", "und-FR", "und-LI", "und-LU", "und-MC", "ur", "zh",
);

/// The translations of `tag` known without any file.
pub(crate) fn builtin(tag: &str) -> Option<Asset<Translations>> {
    let (_, content) = BUILTIN.iter().find(|(name, _)| name.eq_ignore_ascii_case(tag))?;
    let translations = Translations::load_from_bytes_with_extension(content.as_bytes(), Some("ron")).expect("a valid built-in locale");
    Some(Asset::from_value(translations))
}
