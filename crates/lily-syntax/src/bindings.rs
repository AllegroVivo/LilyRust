mod builtins;

pub use builtins::Builtins;

pub trait Bindings {
    /// What `\name` means right now, or `None` if it means nothing.
    fn escaped(&self, name: &str) -> Option<Binding>;

    /// The pitch `word` names in the current note language, if any.
    fn note_name(&self, word: &str) -> Option<NoteName>;

    /// Switches the note language.
    fn set_language(&mut self, name: &str) -> LanguageChange;
}

/// What an escaped word is bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Binding {
    Function { params: Vec<Param> },
    Duration { log: i8 },
    Mode { alterations: [Alteration; 7] },
    Language,
}

/// One parameter of a function
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Param {
    pub ty: ParamType,
    pub optional: bool,
}

impl Param {
    pub fn required(ty: ParamType) -> Param {
        Param { ty, optional: false }
    }

    pub fn optional(ty: ParamType) -> Param {
        Param { ty, optional: true }
    }
}

/// What a parameter accepts.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ParamType {
    Pitch,          // a bare pitch with no duration - `c'`
    Music,          // any music expression
    String,         // a string or bare word - `"treble"` / `treble`
    Fraction,       // `3/4`
    NumbersList,    // numbers separated by commas - `2,2` or `4`
    Mode,           // the name of a mode - `\major`
    Duration,       // `4.` or `\breve`, including multipliers
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum LanguageChange {
    Switched,
    Unsupported,
    Unknown,
}

/// The pitch a note name stands for, without octave.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct NoteName {
    /// 0 - 6 -> (C - B)
    pub step: u8,
    pub alteration: Alteration,
}

/// An alteration as an exact fraction of a whole tone.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Alteration {
    num: i32,
    den: u32,
}

impl Alteration {
    /// `nun/den` of a whole tone. Panics if `den` is 0.
    pub const fn new(num: i32, den: u32) -> Alteration {
        assert!(den != 0, "an alteration needs a nonzero denominator");
        let g = gcd(num.unsigned_abs(), den);
        Alteration { num: num / g as i32, den: den / g }
    }

    pub fn num(self) -> i32 {
        self.num
    }

    pub fn den(self) -> u32 {
        self.den
    }
}

const fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
