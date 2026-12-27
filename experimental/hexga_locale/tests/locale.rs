use hexga_asset::prelude::*;
use hexga_io::{FsMemory, prelude::*};
use hexga_locale::{LocaleID, prelude::*};

fn write(path: &str, content: &'static str) {
    Fs.write_bytes_at(path, content.as_bytes()).unwrap();
}

/// The locale is shared by the whole program: a single test.
#[test]
fn the_locale() {
    Fs.scope_fn_with(FileSystem::new(FsMemory::default()), |_| {
        every_locale_is_valid();
        translations();
        formats();
    });
}

fn every_locale_is_valid() {
    let files = std::fs::read_dir("locales").unwrap().map(|file| file.unwrap().path());
    for path in files {
        let tag = path.file_stem().unwrap().to_str().unwrap().to_owned();
        Locale.set_locales(tag.as_str());
        let format = Locale.format();
        assert_eq!(format.id.to_string(), tag);
        // A wrong number of names would be the ones in English.
        if let Ok(content) = std::fs::read_to_string(&path)
            && content.contains("locale.months\"")
        {
            for name in format.months.iter().chain(&format.months_short).chain(&format.weekdays).chain(&format.weekdays_short) {
                assert!(content.contains(name.as_str()), "{tag}: {name}");
            }
        }
    }
}

fn translations() {
    write("app/en.ron", r#"{ "play": "Play", "quit": "Quit" }"#);
    write("app/fr.ron", r#"{ "play": "Jouer" }"#);
    write("app/menu/fr_CH.ron", r#"{ "seventy": "septante" }"#);
    write("app/items/sword.fr.json", r#"{ "sword": "Épée" }"#);
    write("app/items/ja.ron", r#"{ "sword": "剣", "tea": "お茶" }"#);
    write("app/items/fr.png", "not a translation");
    write("app/broken.fr.ron", "{ not a map");
    write("mod/fr.ron", r#"{ "play": "En avant" }"#);

    Locale.set_locales(["fr-CH", "ja"]);
    assert_eq!(Locale.try_translate("play"), None);
    assert_eq!(&*Locale.translate("play"), "TODO");

    Locale.set_sources(["app"]);
    assert_eq!(&*Locale.translate("play"), "Jouer");
    assert_eq!(&*Locale.translate("seventy"), "septante");
    assert_eq!(&*Locale.translate("sword"), "Épée");
    // Not in French, then not in Japanese.
    assert_eq!(&*Locale.translate("tea"), "お茶");
    assert_eq!(&*Locale.translate("quit"), "Quit");
    let all = Locale.translations("sword");
    assert_eq!(all.iter().map(|all| (all.id.to_string(), &*all.text)).collect::<Vec<_>>(), [("fr-CH".to_owned(), "Épée"), ("ja".to_owned(), "剣")]);

    // The language is next to the text only when there are many.
    let written = |label: LocaleLabel| {
        Locale.set_label(label);
        Locale.translations("sword").iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
    };
    assert_eq!(written(LocaleLabel::Never), "Épée, 剣");
    assert_eq!(written(LocaleLabel::Always), "Épée (fr-CH), 剣 (ja)");
    assert_eq!(written(LocaleLabel::Language), "Épée (fr), 剣 (ja)");
    Locale.set_locales(["fr-CH", "fr-FR", "ja"]);
    assert_eq!(written(LocaleLabel::Language), "Épée (fr-CH), Épée (fr-FR), 剣 (ja)");
    Locale.set_locales("fr-CH");
    assert_eq!(written(LocaleLabel::Always), "Épée");
    Locale.set_locales(["fr-CH", "ja"]);

    // The last source is over the others.
    Locale.add_source("mod");
    assert_eq!(&*Locale.translate("play"), "En avant");

    // Reloaded: a changed file, a new one, and a removed one.
    write("app/items/sword.fr.json", r#"{ "sword": "Lame" }"#);
    write("app/new.fr.ron", r#"{ "new": "Nouveau", "locale.number.group": "_" }"#);
    Fs.remove_at("mod/fr.ron").unwrap();
    assert_eq!(&*Locale.translate("sword"), "Épée");
    assert!(Locale.hot_reload());
    assert_eq!(&*Locale.translate("sword"), "Lame");
    assert_eq!(&*Locale.translate("new"), "Nouveau");
    assert_eq!(&*Locale.translate("play"), "Jouer");
    assert_eq!(Locale.format().number(1000), "1_000");

    // Not valid: the last valid texts are kept.
    write("app/new.fr.ron", "{ oops");
    assert_eq!(Locale.try_hot_reload().unwrap_err().len(), 1);
    assert_eq!(&*Locale.translate("new"), "Nouveau");

    Locale.set_sources::<PathBuf>([]);
}

fn formats() {
    let date: hexga_calendar::DateTime = "2026-12-25 20:05:09".parse().unwrap();
    let of = |id: &str| {
        Locale.set_locales(id);
        Locale.format()
    };
    let us = of("en-US");
    assert_eq!((us.date(date.date), us.time(date.time)), ("12/25/2026".into(), "8:05 PM".into()));
    assert_eq!(us.date_long(date.date), "Friday, December 25, 2026");
    assert_eq!(us.date_time(date), "12/25/2026 8:05 PM");
    assert_eq!(us.time("00:30".parse().unwrap()), "12:30 AM");
    let numbers = [(0., "0"), (999., "999"), (1000., "1,000"), (-1234567.25, "-1,234,567.25"), (f64::INFINITY, "inf")];
    numbers.iter().for_each(|(number, text)| assert_eq!(us.number(number), *text));

    let fr = of("fr-FR");
    assert_eq!((fr.date(date.date), fr.time_long(date.time)), ("25/12/2026".into(), "20:05:09".into()));
    assert_eq!(fr.date_long(date.date), "vendredi 25 décembre 2026");
    assert_eq!(fr.number(format_args!("{:.2}", 1234.5)), "1\u{a0}234,50");
    assert_eq!(of("es").date_long(date.date), "viernes, 25 de diciembre de 2026");
    assert_eq!(of("ja").date_long(date.date), "2026年12月25日金曜日");
    assert_eq!((of("ar").direction, of("fr").direction), (TextDirection::RightToLeft, TextDirection::LeftToRight));

    // The region, then the language.
    use KeyboardLayout::*;
    let keyboards = [
        ("fr-FR", Azerty), ("fr_BE.UTF-8", Azerty), ("nl-BE", Azerty), ("fr", Azerty), ("fr-CH", Qwertz), ("fr-CA", Qwerty),
        ("de_DE@euro", Qwertz), ("sr-Latn-RS", Qwertz), ("en-US", Qwerty), ("zh-Hant-TW", Qwerty), ("", Qwerty), ("C", Qwerty),
    ];
    for (id, keyboard) in keyboards {
        assert_eq!(of(id).keyboard, keyboard, "{id}");
    }
    assert_eq!(Locale.primary(), LocaleID::DEFAULT);
}
