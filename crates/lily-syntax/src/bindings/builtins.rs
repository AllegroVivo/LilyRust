use super::{Alteration, Binding, Bindings, LanguageChange, NoteName, Param, ParamType};

/// Global builtins.
#[derive(Clone, Debug, Default)]
pub struct Builtins {
    language: Language,
}

#[derive(Copy, Clone, Default, Debug, Eq, PartialEq)]
enum Language {
    #[default]
    Nederlands,
    English
}

const UNSUPPORTED: &[&str] = &[
    "arabic", "catalan", "català", "deutsch", "espanol", "español", "français",
    "italiano", "norsk", "portugues", "português", "suomi", "svenska", "vlaams",
];

impl Bindings for Builtins {
    fn escaped(&self, name: &str) -> Option<Binding> {
        let function = |params: &[Param]| Binding::Function { params: params.to_vec() };
        let binding = match name {
            "relative" => function(&[
                Param::optional(ParamType::Pitch),
                Param::required(ParamType::Music),
            ]),
            "clef" | "bar" => function(&[Param::required(ParamType::String)]),
            "time" => function(&[
                Param::optional(ParamType::NumbersList),
                Param::required(ParamType::Fraction),
            ]),
            "key" => function(&[
                Param::required(ParamType::Pitch),
                Param::required(ParamType::Mode),
            ]),
            "language" => Binding::Language,
            "partial" => function(&[Param::required(ParamType::Duration)]),
            "breve" => Binding::Duration { log: -1 },
            "longa" => Binding::Duration { log: -2 },
            "maxima" => Binding::Duration { log: -3 },
            _ => return mode(name),
        };
        Some(binding)
    }

    fn note_name(&self, word: &str) -> Option<NoteName> {
        match self.language {
            Language::Nederlands => dutch(word),
            Language::English => english(word),
        }
    }

    fn set_language(&mut self, name: &str) -> LanguageChange {
        self.language = match name {
            "nederlands" => Language::Nederlands,
            "english" => Language::English,
            _ if UNSUPPORTED.contains(&name) => return LanguageChange::Unsupported,
            _ => return LanguageChange::Unknown,
        };
        LanguageChange::Switched
    }
}

fn mode(name: &str) -> Option<Binding> {
    let changes = match name {
        "major" | "ionian" => [0, 0, 0, 0, 0, 0, 0],
        "dorian" => [0, 0, -1, 0, 0, 0, -1],
        "phrygian" => [0, -1, -1, 0, 0, -1, -1],
        "lydian" => [0, 0, 0, 1, 0, 0, 0],
        "mixolydian" => [0, 0, 0, 0, 0, 0, -1],
        "minor" | "aeolian" => [0, 0, -1, 0, 0, -1, -1],
        "locrian" => [0, -1, -1, 0, -1, -1, -1],
        _ => return None,
    };
    Some(Binding::Mode { alterations: changes.map(|halves| Alteration::new(halves, 2)) })
}

/// A letter, then `is` or `es` for each half step up or down, and `ih` or `eh` for a
/// quarter step. `e` and `a` may drop the `e` of `es`: `es` and `as`.
fn dutch(word: &str) -> Option<NoteName> {
    let (step, suffix) = match word {
        "es" => (2, "es"),
        "eses" => (2, "eses"),
        "as" => (5, "es"),
        "ases" => (5, "eses"),
        _ => split(word)?,
    };
    let (num, den) = match suffix {
        "" => (0, 1),
        "is" => (1, 2),
        "es" => (-1, 2),
        "isis" => (1, 1),
        "eses" => (-1, 1),
        "ih" => (1, 4),
        "eh" => (-1, 4),
        "isih" => (3, 4),
        "eseh" => (-3, 4),
        _ => return None,
    };
    Some(NoteName { step, alteration: Alteration::new(num, den) })
}

/// A letter, then `s` and `f` for sharp and flat (or spelled out after a hyphen),
/// `x` or `ss` and `ff` for doubles, `qs` and `qf` for quarter tones, `tqs` and
/// `tqf` for three quarters.
fn english(word: &str) -> Option<NoteName> {
    let (step, suffix) = split(word)?;
    let (num, den) = match suffix {
        "" | "-natural" => (0, 1),
        "s" | "-sharp" => (1, 2),
        "f" | "-flat" => (-1, 2),
        "x" | "ss" | "-sharpsharp" => (1, 1),
        "ff" | "-flatflat" => (-1, 1),
        "qs" => (1, 4),
        "qf" => (-1, 4),
        "tqs" => (3, 4),
        "tqf" => (-3, 4),
        _ => return None,
    };
    Some(NoteName { step, alteration: Alteration::new(num, den) })
}

/// The step named by the first letter, and the rest of the word.
fn split(word: &str) -> Option<(u8, &str)> {
    let step = match word.as_bytes().first()? {
        b'c' => 0,
        b'd' => 1,
        b'e' => 2,
        b'f' => 3,
        b'g' => 4,
        b'a' => 5,
        b'b' => 6,
        _ => return None,
    };
    Some((step, &word[1..]))
}
