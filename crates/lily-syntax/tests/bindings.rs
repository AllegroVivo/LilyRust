//! Bindings (D9, D17): the builtin functions and durations, and the Dutch and English
//! note names. The note-name cases replay probes of LilyPond 2.24.4: every candidate word
//! is accepted exactly when LilyPond accepted it, with LilyPond's pitch.

use lily_syntax::{
    Alteration, Binding, Bindings, Builtins, LanguageChange, NoteName, Param, ParamType,
};

/// The suffixes the probes tried after every letter `c` to `b`.
const SUFFIXES: &[&str] = &[
    "", "is", "es", "isis", "eses", "ih", "eh", "isih", "eseh", "s", "ses", "h", "seh",
    "sis", "sih", "eeh", "ees", "eeses", "eseses", "isisis", "f", "ss", "ff", "x", "sharp",
    "flat", "sharpsharp", "flatflat", "-sharp", "-flat", "-sharpsharp", "-flatflat",
    "-sharp-sharp", "-flat-flat", "qs", "qf", "tqs", "tqf", "sx", "xs", "-quartersharp",
    "-quarterflat", "-threequartersharp", "-threequarterflat", "-natural", "natural",
    "-doublesharp", "-doubleflat", "-quarter-sharp", "-semisharp", "-semiflat",
    "-sesquisharp", "-sesquiflat", "xx", "-x", "-ss", "-ff", "-s", "-f", "tqx", "isisih",
    "esesih", "eseseh", "qss", "qff", "sqs", "fqf", "-natural-flat", "-flat-natural", "n",
    "nat", "-nat",
];

/// Other words the probes tried.
const OTHER_WORDS: &[&str] = &[
    "eseh", "aseh", "esih", "asih", "eh", "ah", "is", "es", "as", "ases", "h", "his", "hes",
    "ais", "C", "Cis", "cIs",
];

fn candidates() -> Vec<String> {
    let mut words: Vec<String> = "cdefgab"
        .chars()
        .flat_map(|letter| SUFFIXES.iter().map(move |suffix| format!("{letter}{suffix}")))
        .collect();
    words.extend(OTHER_WORDS.iter().map(|w| w.to_string()));
    words
}

fn name(step: u8, num: i32, den: u32) -> NoteName {
    NoteName {
        step,
        alteration: Alteration::new(num, den),
    }
}

/// Checks every candidate against LilyPond's table for the current language.
fn check_language(bindings: &Builtins, table: &[(&str, u8, (i32, u32))]) {
    for word in candidates() {
        let expected = table
            .iter()
            .find(|(w, _, _)| *w == word)
            .map(|&(_, step, (num, den))| name(step, num, den));
        assert_eq!(bindings.note_name(&word), expected, "{word}");
    }
    for &(word, step, (num, den)) in table {
        assert_eq!(bindings.note_name(word), Some(name(step, num, den)), "{word}");
    }
}

#[test]
fn dutch_is_the_default_and_matches_lilypond() {
    check_language(&Builtins::default(), DUTCH);
}

#[test]
fn english_matches_lilypond() {
    let mut bindings = Builtins::default();
    assert_eq!(bindings.set_language("english"), LanguageChange::Switched);
    check_language(&bindings, ENGLISH);
}

#[test]
fn es_and_as_depend_on_the_language() {
    let mut bindings = Builtins::default();
    let es = |b: &Builtins| b.note_name("es");
    let as_ = |b: &Builtins| b.note_name("as");
    assert_eq!(es(&bindings), Some(name(2, -1, 2)));
    assert_eq!(as_(&bindings), Some(name(5, -1, 2)));

    bindings.set_language("english");
    assert_eq!(es(&bindings), Some(name(2, 1, 2)));
    assert_eq!(as_(&bindings), Some(name(5, 1, 2)));

    assert_eq!(bindings.set_language("nederlands"), LanguageChange::Switched);
    assert_eq!(es(&bindings), Some(name(2, -1, 2)));
}

#[test]
fn rests_and_skips_are_not_note_names() {
    let mut bindings = Builtins::default();
    for language in ["nederlands", "english"] {
        bindings.set_language(language);
        for word in ["r", "s", "R", "q"] {
            assert_eq!(bindings.note_name(word), None, "{word} in {language}");
        }
    }
}

/// The other 14 names LilyPond 2.24.4 accepts. We don't have their tables yet.
#[test]
fn lilyponds_other_languages_are_unsupported_and_change_nothing() {
    let others = [
        "arabic", "catalan", "català", "deutsch", "espanol", "español", "français",
        "italiano", "norsk", "portugues", "português", "suomi", "svenska", "vlaams",
    ];
    let mut bindings = Builtins::default();
    for language in others {
        assert_eq!(bindings.set_language(language), LanguageChange::Unsupported, "{language}");
        assert_eq!(bindings.note_name("es"), Some(name(2, -1, 2)), "after {language}");
    }
}

/// Names LilyPond rejects too. Language names are case-sensitive.
#[test]
fn unknown_languages_change_nothing() {
    let mut bindings = Builtins::default();
    bindings.set_language("english");
    for language in ["klingon", "English", "Nederlands", "dutch", "en", "nl", "francais", ""] {
        assert_eq!(bindings.set_language(language), LanguageChange::Unknown, "{language}");
        assert_eq!(bindings.note_name("es"), Some(name(2, 1, 2)), "after {language}");
    }
}

#[test]
fn builtin_functions_and_their_signatures() {
    let bindings = Builtins::default();
    let function = |params: &[Param]| {
        Some(Binding::Function {
            params: params.to_vec(),
        })
    };
    assert_eq!(
        bindings.escaped("relative"),
        function(&[Param::optional(ParamType::Pitch), Param::required(ParamType::Music)])
    );
    assert_eq!(
        bindings.escaped("clef"),
        function(&[Param::required(ParamType::String)])
    );
    assert_eq!(
        bindings.escaped("time"),
        function(&[
            Param::optional(ParamType::NumbersList),
            Param::required(ParamType::Fraction),
        ])
    );
    assert_eq!(
        bindings.escaped("bar"),
        function(&[Param::required(ParamType::String)])
    );
    assert_eq!(
        bindings.escaped("key"),
        function(&[Param::required(ParamType::Pitch), Param::required(ParamType::Mode)])
    );
    assert_eq!(
        bindings.escaped("partial"),
        function(&[Param::required(ParamType::Duration)])
    );
    assert_eq!(bindings.escaped("language"), Some(Binding::Language));
}

#[test]
fn builtin_durations() {
    let bindings = Builtins::default();
    assert_eq!(bindings.escaped("breve"), Some(Binding::Duration { log: -1 }));
    assert_eq!(bindings.escaped("longa"), Some(Binding::Duration { log: -2 }));
    assert_eq!(bindings.escaped("maxima"), Some(Binding::Duration { log: -3 }));
}

/// How many half steps each mode raises or lowers each step of the scale on C, as in the
/// variable of that name in LilyPond.
#[test]
fn builtin_modes() {
    let bindings = Builtins::default();
    let modes = [
        ("major", [0, 0, 0, 0, 0, 0, 0]),
        ("ionian", [0, 0, 0, 0, 0, 0, 0]),
        ("dorian", [0, 0, -1, 0, 0, 0, -1]),
        ("phrygian", [0, -1, -1, 0, 0, -1, -1]),
        ("lydian", [0, 0, 0, 1, 0, 0, 0]),
        ("mixolydian", [0, 0, 0, 0, 0, 0, -1]),
        ("minor", [0, 0, -1, 0, 0, -1, -1]),
        ("aeolian", [0, 0, -1, 0, 0, -1, -1]),
        ("locrian", [0, -1, -1, 0, -1, -1, -1]),
    ];
    for (name, halves) in modes {
        let alterations = halves.map(|half| Alteration::new(half, 2));
        assert_eq!(bindings.escaped(name), Some(Binding::Mode { alterations }), "{name}");
    }
}

/// `\version` is a keyword the parser handles itself, so the bindings don't know it.
#[test]
fn unknown_names_are_unbound() {
    let bindings = Builtins::default();
    for name in ["foo", "version", "Relative", "\\relative", "", "score", "new"] {
        assert_eq!(bindings.escaped(name), None, "{name}");
    }
}

#[test]
fn params() {
    let p = Param::optional(ParamType::Pitch);
    assert_eq!((p.ty, p.optional), (ParamType::Pitch, true));
    let p = Param::required(ParamType::Music);
    assert_eq!((p.ty, p.optional), (ParamType::Music, false));
}

#[test]
fn alterations_are_reduced() {
    assert_eq!(Alteration::new(2, 4), Alteration::new(1, 2));
    assert_eq!(Alteration::new(-6, 8), Alteration::new(-3, 4));
    assert_eq!(Alteration::new(0, 5), Alteration::new(0, 1));
    let a = Alteration::new(-2, 4);
    assert_eq!((a.num(), a.den()), (-1, 2));
    let natural = Alteration::new(0, 7);
    assert_eq!((natural.num(), natural.den()), (0, 1));
}

#[test]
#[should_panic(expected = "an alteration needs a nonzero denominator")]
fn a_zero_denominator_panics() {
    Alteration::new(1, 0);
}

/// The parser holds its bindings as `&mut dyn Bindings`.
#[test]
fn bindings_work_as_a_trait_object() {
    let mut builtins = Builtins::default();
    let bindings: &mut dyn Bindings = &mut builtins;
    assert_eq!(bindings.set_language("english"), LanguageChange::Switched);
    assert_eq!(bindings.note_name("cs"), Some(name(0, 1, 2)));
    assert!(bindings.escaped("clef").is_some());
}

/// Every name LilyPond 2.24.4 accepted in `nederlands`: (word, step, alteration).
const DUTCH: &[(&str, u8, (i32, u32))] = &[
    ("c", 0, (0, 1)),
    ("ceh", 0, (-1, 4)),
    ("ces", 0, (-1, 2)),
    ("cih", 0, (1, 4)),
    ("cis", 0, (1, 2)),
    ("ceseh", 0, (-3, 4)),
    ("ceses", 0, (-1, 1)),
    ("cisih", 0, (3, 4)),
    ("cisis", 0, (1, 1)),
    ("d", 1, (0, 1)),
    ("deh", 1, (-1, 4)),
    ("des", 1, (-1, 2)),
    ("dih", 1, (1, 4)),
    ("dis", 1, (1, 2)),
    ("deseh", 1, (-3, 4)),
    ("deses", 1, (-1, 1)),
    ("disih", 1, (3, 4)),
    ("disis", 1, (1, 1)),
    ("e", 2, (0, 1)),
    ("es", 2, (-1, 2)),
    ("eeh", 2, (-1, 4)),
    ("ees", 2, (-1, 2)),
    ("eih", 2, (1, 4)),
    ("eis", 2, (1, 2)),
    ("eses", 2, (-1, 1)),
    ("eeseh", 2, (-3, 4)),
    ("eeses", 2, (-1, 1)),
    ("eisih", 2, (3, 4)),
    ("eisis", 2, (1, 1)),
    ("f", 3, (0, 1)),
    ("feh", 3, (-1, 4)),
    ("fes", 3, (-1, 2)),
    ("fih", 3, (1, 4)),
    ("fis", 3, (1, 2)),
    ("feseh", 3, (-3, 4)),
    ("feses", 3, (-1, 1)),
    ("fisih", 3, (3, 4)),
    ("fisis", 3, (1, 1)),
    ("g", 4, (0, 1)),
    ("geh", 4, (-1, 4)),
    ("ges", 4, (-1, 2)),
    ("gih", 4, (1, 4)),
    ("gis", 4, (1, 2)),
    ("geseh", 4, (-3, 4)),
    ("geses", 4, (-1, 1)),
    ("gisih", 4, (3, 4)),
    ("gisis", 4, (1, 1)),
    ("a", 5, (0, 1)),
    ("as", 5, (-1, 2)),
    ("aeh", 5, (-1, 4)),
    ("aes", 5, (-1, 2)),
    ("aih", 5, (1, 4)),
    ("ais", 5, (1, 2)),
    ("ases", 5, (-1, 1)),
    ("aeseh", 5, (-3, 4)),
    ("aeses", 5, (-1, 1)),
    ("aisih", 5, (3, 4)),
    ("aisis", 5, (1, 1)),
    ("b", 6, (0, 1)),
    ("beh", 6, (-1, 4)),
    ("bes", 6, (-1, 2)),
    ("bih", 6, (1, 4)),
    ("bis", 6, (1, 2)),
    ("beseh", 6, (-3, 4)),
    ("beses", 6, (-1, 1)),
    ("bisih", 6, (3, 4)),
    ("bisis", 6, (1, 1)),
];

/// Every name LilyPond 2.24.4 accepted in `english`: (word, step, alteration).
const ENGLISH: &[(&str, u8, (i32, u32))] = &[
    ("c", 0, (0, 1)),
    ("cf", 0, (-1, 2)),
    ("cs", 0, (1, 2)),
    ("cx", 0, (1, 1)),
    ("cff", 0, (-1, 1)),
    ("cqf", 0, (-1, 4)),
    ("cqs", 0, (1, 4)),
    ("css", 0, (1, 1)),
    ("ctqf", 0, (-3, 4)),
    ("ctqs", 0, (3, 4)),
    ("c-flat", 0, (-1, 2)),
    ("c-sharp", 0, (1, 2)),
    ("c-natural", 0, (0, 1)),
    ("c-flatflat", 0, (-1, 1)),
    ("c-sharpsharp", 0, (1, 1)),
    ("d", 1, (0, 1)),
    ("df", 1, (-1, 2)),
    ("ds", 1, (1, 2)),
    ("dx", 1, (1, 1)),
    ("dff", 1, (-1, 1)),
    ("dqf", 1, (-1, 4)),
    ("dqs", 1, (1, 4)),
    ("dss", 1, (1, 1)),
    ("dtqf", 1, (-3, 4)),
    ("dtqs", 1, (3, 4)),
    ("d-flat", 1, (-1, 2)),
    ("d-sharp", 1, (1, 2)),
    ("d-natural", 1, (0, 1)),
    ("d-flatflat", 1, (-1, 1)),
    ("d-sharpsharp", 1, (1, 1)),
    ("e", 2, (0, 1)),
    ("ef", 2, (-1, 2)),
    ("es", 2, (1, 2)),
    ("ex", 2, (1, 1)),
    ("eff", 2, (-1, 1)),
    ("eqf", 2, (-1, 4)),
    ("eqs", 2, (1, 4)),
    ("ess", 2, (1, 1)),
    ("etqf", 2, (-3, 4)),
    ("etqs", 2, (3, 4)),
    ("e-flat", 2, (-1, 2)),
    ("e-sharp", 2, (1, 2)),
    ("e-natural", 2, (0, 1)),
    ("e-flatflat", 2, (-1, 1)),
    ("e-sharpsharp", 2, (1, 1)),
    ("f", 3, (0, 1)),
    ("ff", 3, (-1, 2)),
    ("fs", 3, (1, 2)),
    ("fx", 3, (1, 1)),
    ("fff", 3, (-1, 1)),
    ("fqf", 3, (-1, 4)),
    ("fqs", 3, (1, 4)),
    ("fss", 3, (1, 1)),
    ("ftqf", 3, (-3, 4)),
    ("ftqs", 3, (3, 4)),
    ("f-flat", 3, (-1, 2)),
    ("f-sharp", 3, (1, 2)),
    ("f-natural", 3, (0, 1)),
    ("f-flatflat", 3, (-1, 1)),
    ("f-sharpsharp", 3, (1, 1)),
    ("g", 4, (0, 1)),
    ("gf", 4, (-1, 2)),
    ("gs", 4, (1, 2)),
    ("gx", 4, (1, 1)),
    ("gff", 4, (-1, 1)),
    ("gqf", 4, (-1, 4)),
    ("gqs", 4, (1, 4)),
    ("gss", 4, (1, 1)),
    ("gtqf", 4, (-3, 4)),
    ("gtqs", 4, (3, 4)),
    ("g-flat", 4, (-1, 2)),
    ("g-sharp", 4, (1, 2)),
    ("g-natural", 4, (0, 1)),
    ("g-flatflat", 4, (-1, 1)),
    ("g-sharpsharp", 4, (1, 1)),
    ("a", 5, (0, 1)),
    ("af", 5, (-1, 2)),
    ("as", 5, (1, 2)),
    ("ax", 5, (1, 1)),
    ("aff", 5, (-1, 1)),
    ("aqf", 5, (-1, 4)),
    ("aqs", 5, (1, 4)),
    ("ass", 5, (1, 1)),
    ("atqf", 5, (-3, 4)),
    ("atqs", 5, (3, 4)),
    ("a-flat", 5, (-1, 2)),
    ("a-sharp", 5, (1, 2)),
    ("a-natural", 5, (0, 1)),
    ("a-flatflat", 5, (-1, 1)),
    ("a-sharpsharp", 5, (1, 1)),
    ("b", 6, (0, 1)),
    ("bf", 6, (-1, 2)),
    ("bs", 6, (1, 2)),
    ("bx", 6, (1, 1)),
    ("bff", 6, (-1, 1)),
    ("bqf", 6, (-1, 4)),
    ("bqs", 6, (1, 4)),
    ("bss", 6, (1, 1)),
    ("btqf", 6, (-3, 4)),
    ("btqs", 6, (3, 4)),
    ("b-flat", 6, (-1, 2)),
    ("b-sharp", 6, (1, 2)),
    ("b-natural", 6, (0, 1)),
    ("b-flatflat", 6, (-1, 1)),
    ("b-sharpsharp", 6, (1, 1)),
];
