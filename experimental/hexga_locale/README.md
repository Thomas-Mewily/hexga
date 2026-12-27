🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# hexga_locale

The [`Locale`] singleton: the languages of the user, the translations, and how the dates and the numbers are written.

```rust,ignore
use hexga_locale::prelude::*;

// The language of the system by default. From 1 to 4 locales, the preferred one first.
Locale.set_locales(["fr-FR", "ja"]);
// Where the translations are: a mod is over the app.
Locale.set_sources(["assets", "mods/castle"]);

Locale.translate("menu.play");       // "Jouer", or "TODO" if nothing has this key
Locale.try_translate("menu.play");   // Some("Jouer"), or None

// Many languages at once, with their language if there are many: "Jouer (fr)", "プレイ (ja)".
Locale.set_label(LocaleLabel::Language); // or Never, or Always: "Jouer (fr-FR)"
Locale.translations("menu.play");

let format = Locale.format();
format.number(1234567.5); // "1 234 567,5"
format.date_long(date);   // "vendredi 25 décembre 2026"
format.direction;         // TextDirection::LeftToRight
format.keyboard;          // KeyboardLayout::Azerty
```

## The files

A translation file is a map from keys to texts, in RON, JSON or XML. **The end of its name is its locale**, and it can be
anywhere in the sources:

```text
assets/fr.ron                 { "menu.play": "Jouer" }
assets/items/sword/fr.ron     { "item.sword": "Épée" }
assets/items/shield.fr.json   { "item.shield": "Bouclier" }
mods/castle/fr.ron            { "castle.name": "Le château", "menu.play": "À l'attaque !" }
```

The key is the one written in the file: where the file is doesn't matter, so a text is split or moved freely, and always asked
with the same key.

## Which text is used

1. Each locale of the user, in order.
2. For a locale, the most precise file: `fr-CH`, then `und-CH` (any language of this region), then `fr`.
3. For a same name of locale, the last source: a mod replaces the texts of the app.
4. English (`en-US`, then `en`), also the locale used when none is set or when it isn't valid.

## The locales are data too

The dates, the numbers, the direction and the keyboard are ordinary keys, that start with `locale.` (see [`LocaleFormat`]). Some
locales are already in the crate (`locales/`), a file of the app changes them or adds a new one:

```ron
{
    "locale.name": "Pirate",
    "locale.date": "dd/MM/yyyy",
    "locale.number.decimal": ".",
    "menu.play": "Set sail!",
}
```

The files are assets (`Asset<Translations>`): `Locale.hot_reload()` reads them again, and finds the new ones.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.
