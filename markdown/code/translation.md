    pub fn from_locale(locale: &str) -> Self {
        let mut parts = locale.split(['-', '_', '.', '@']);
        let language = parts.next().unwrap_or_default();
        // After the language: maybe a script (`Latn`), then the region in 2 letters (`CH`).
        let region = parts.find(|part| part.len() == 2).unwrap_or_default();
        let is = |part: &str, names: &[&str]| names.iter().any(|name| part.eq_ignore_ascii_case(name));
        if is(region, &["CH", "LI", "LU"]) {
            Self::Qwertz
        } else if is(region, &["FR", "BE", "MC"]) {
            Self::Azerty
        } else if is(region, &["CA"]) {
            Self::Qwerty
        } else if is(language, &["fr", "br"]) {
            Self::Azerty
        } else if is(language, &["de", "cs", "sk", "hu", "sl", "hr", "bs", "sr", "sq", "lb", "rm"]) {
            Self::Qwertz
        } else {
            Self::Qwerty
        }
    }

Hum, make another crate, named hexga_locale to handle locale (as well as the local fallback list). 

Should be data driven using hexga asset.

Should handle:
- get and set local, 
- managing the translation (Asset<Translations>, reloaded when the local change.)
- Text direction (parsed for a special property of the local when the local was changed)
- Date/time/number formatting in a given local (parsed for a special property of the local when the local was changed, make a closure out of it I guess)
- keyboard configuration (parsed for a special property of the local when the local was changed)

I'm not sure about how translation should be loaded. I'm aiming at data driven stuff, I will be able to load custom user texture, param, and translation as well, so a single centralised file / directory for translation is bad, translation file can be splitted accross many place, but there should be a single key to query for translation.

Translation should have a non faillible method (return "TODO" if not impl) and a faillible/optional one.

It should be possible to set multiple local (they are ordered, there always between 1 and 4 local max).
This mean it possible to use multiple local/translation at once ! The local is not found /empty is en-US.






It should also be possible to control F the app/list element/button name/ui stuff in general