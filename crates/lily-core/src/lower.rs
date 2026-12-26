mod clef;
mod relative;

use lily_syntax::ast::{self, Argument, AstNode, Item};
use lily_syntax::{Alteration, Diagnostics, Parse, Span};

use crate::translate::SET_MIDDLE_C;
use crate::{Duration, Music, Pitch, Rational, Symbol, Value, key};

pub fn lower(parse: &Parse, diagnostics: &mut Diagnostics) -> Vec<Music> {
    let file = ast::File::cast(parse.root().clone()).expect("the root is a File");
    let quarter = Duration::new(2, 0, Rational::ONE).expect("a quarter fits");
    let mut lowering = Lowering { parse, diagnostics, default_duration: quarter };
    lowering.items(file.items())
}

struct Lowering<'a> {
    parse: &'a Parse,
    diagnostics: &'a mut Diagnostics,
    default_duration: Duration,
}

impl Lowering<'_> {
    fn items(&mut self, items: impl Iterator<Item = Item>) -> Vec<Music> {
        items
            .filter_map(|item| match item {
                Item::Music(music) => self.music(&music),
                Item::Version(_) => None,
            })
            .collect()
    }

    fn music(&mut self, music: &ast::Music) -> Option<Music> {
        let origin = music.syntax().span();
        match music {
            ast::Music::Sequential(block) => {
                let elements = self.items(block.items());
                Some(make("SequentialMusic", origin, [("elements", list(elements))]))
            },
            ast::Music::Simultaneous(block) => {
                let elements = self.items(block.items());
                Some(make("SimultaneousMusic", origin, [("elements", list(elements))]))
            },
            ast::Music::Note(note) => self.note(note, origin),
            ast::Music::Rest(rest) => self.rest("RestEvent", rest.duration(), origin),
            ast::Music::Skip(skip) => self.rest("SkipEvent", skip.duration(), origin),
            ast::Music::BarCheck(_) => Some(make("BarCheck", origin, [])),
            ast::Music::Call(call) => self.call(call, origin),
            ast::Music::Scheme(_) | ast::Music::Error(_) => None,
        }
    }

    fn note(&mut self, note: &ast::Note, origin: Span) -> Option<Music> {
        let pitch = match note.pitch() {
            Some(pitch) => Some(self.pitch(&pitch)?),
            None => None,
        };
        let duration = self.duration(note.duration())?;
        let music = make("NoteEvent", origin, [("duration", Value::Duration(duration))]);
        if let Some(pitch) = pitch {
            music.set(Symbol::new("pitch"), Value::Pitch(pitch));
        }
        if note.is_cautionary() {
            music.set(Symbol::new("cautionary"), Value::Bool(true));
        }
        if note.is_forced() || note.is_cautionary() {
            music.set(Symbol::new("force-accidental"), Value::Bool(true));
        }
        Some(music)
    }

    fn rest(&mut self, name: &str, duration: Option<ast::Duration>, origin: Span) -> Option<Music> {
        let duration = self.duration(duration)?;
        Some(make(name, origin, [("duration", Value::Duration(duration))]))
    }

    fn pitch(&self, pitch: &ast::Pitch) -> Option<Pitch> {
        let name = pitch.note_name(self.parse)?;
        Some(Pitch::new(pitch.octave() - 1, name.step, rational(name.alteration)))
    }

    fn duration(&mut self, written: Option<ast::Duration>) -> Option<Duration> {
        if let Some(written) = written {
            self.default_duration = self.written_duration(&written)?;
        }
        Some(self.default_duration)
    }

    fn written_duration(&mut self, written: &ast::Duration) -> Option<Duration> {
        let log = written.log(self.parse)?;
        let span = written.syntax().span();
        let mut factor = Some(Rational::ONE);
        for multiplier in written.multipliers() {
            factor = match multiplier {
                Some((_, 0)) => {
                    self.diagnostics.error(span, "division by zero");
                    return None;
                },
                Some((num, den)) => {
                    factor.and_then(|f| f.checked_mul(Rational::new(num.into(), den.into())))
                },
                None => None,
            };
        }
        let dots = u32::try_from(written.dots()).expect("a file under 4 GiB has fewer dots");
        let duration = factor.and_then(|factor| Duration::new(log, dots, factor));
        if duration.is_none() {
            self.diagnostics.error(span, "duration out of range");
        }
        duration
    }

    fn call(&mut self, call: &ast::Call, origin: Span) -> Option<Music> {
        let name = call.name()?;
        let arguments: Vec<Argument> = call.arguments().collect();
        match (name.as_str(), arguments.as_slice()) {
            ("relative", [Argument::Pitch(start), Argument::Music(music)]) => {
                let start = self.pitch(start)?;
                self.relative(start, music, origin)
            },
            ("relative", [Argument::Music(music)]) => {
                self.relative(Pitch::new(-1, 3, Rational::ZERO), music, origin)
            },
            ("clef", [Argument::String(name)]) => self.clef(name, origin),
            ("time", [Argument::NumberList(beats), Argument::Fraction(fraction)]) => {
                self.time(Some(beats), fraction, origin)
            },
            ("time", [Argument::Fraction(fraction)]) => self.time(None, fraction, origin),
            ("key", [Argument::Pitch(tonic), Argument::Mode(mode)]) => {
                self.key(tonic, mode, origin)
            },
            ("partial", [Argument::Duration(left)]) => self.partial(left, origin),
            ("bar", [Argument::String(bar)]) => {
                Some(make("BarEvent", origin, [("bar-type", string(&bar.value()?))]))
            },
            _ => None,
        }
    }

    fn relative(&mut self, start: Pitch, music: &ast::Music, origin: Span) -> Option<Music> {
        let music = self.music(music)?;
        relative::make_relative(&music, start);
        Some(make("RelativeOctaveMusic", origin, [("element", Value::Music(music))]))
    }

    fn clef(&mut self, name: &ast::String, origin: Span) -> Option<Music> {
        let text = name.value()?;
        let Some(clef) = clef::Clef::parse(&text) else {
            let message = format!("unknown clef type `{text}'");
            self.diagnostics.warning(name.syntax().span(), message);
            return Some(make("Music", origin, []));
        };
        let set = |property: &str, value: Value| {
            make("PropertySet", origin, [("symbol", symbol(property)), ("value", value)])
        };
        let settings = vec![
            set("clefGlyph", string(clef.glyph)),
            set("middleCClefPosition", exact(clef.middle_c)),
            set("clefPosition", exact(clef.position)),
            set("clefTransposition", exact(clef.transposition)),
            set("clefTranspositionStyle", symbol(clef.style)),
            make("ApplyContext", origin, [("procedure", Value::Procedure(&SET_MIDDLE_C))]),
        ];
        let settings = make("SequentialMusic", origin, [("elements", list(settings))]);
        Some(make("ContextSpeccedMusic", origin, [
            ("context-type", symbol("Staff")),
            ("element", Value::Music(settings)),
        ]))
    }

    fn time(
        &mut self,
        beats: Option<&ast::NumberList>,
        fraction: &ast::Fraction,
        origin: Span,
    ) -> Option<Music> {
        let mut beat_structure = Vec::new();
        if let Some(beats) = beats {
            let Some(numbers) = beats.numbers().collect::<Option<Vec<u32>>>() else {
                return self.out_of_range(beats.syntax().span());
            };
            beat_structure = numbers.into_iter().map(|n| exact(n.into())).collect();
        }
        let Some((numerator, denominator)) = fraction.value() else {
            return self.out_of_range(fraction.syntax().span());
        };
        if numerator == 0 || denominator == 0 {
            let span = fraction.syntax().span();
            self.diagnostics.error(span, "time signature needs non-zero numbers");
            return None;
        }
        Some(make("TimeSignatureMusic", origin, [
            ("numerator", exact(numerator.into())),
            ("denominator", exact(denominator.into())),
            ("beat-structure", Value::List(beat_structure.into()))
        ]))
    }

    fn key(&self, tonic: &ast::Pitch, mode: &ast::Mode, origin: Span) -> Option<Music> {
        let tonic = self.pitch(tonic)?;
        let tonic = Pitch::new(-1, tonic.step(), tonic.alteration());
        let mode = mode.alterations(self.parse)?.map(rational);
        Some(make("KeyChangeEvent", origin, [
            ("pitch-alist", key::alist(key::steps(tonic, mode))),
            ("tonic", Value::Pitch(tonic)),
        ]))
    }
    
    fn partial(&mut self, left: &ast::Duration, origin: Span) -> Option<Music> {
        let left = Value::Duration(self.written_duration(left)?);
        let partial = make("PartialSet", origin, [("duration", left)]);
        Some(make("ContextSpeccedMusic", origin, [
            ("context-type", symbol("Timing")),
            ("element", Value::Music(partial)),
        ]))
    }

    fn out_of_range(&mut self, span: Span) -> Option<Music> {
        self.diagnostics.error(span, "number out of range");
        None
    }
}

fn make<const N: usize>(name: &str, origin: Span, properties: [(&str, Value); N]) -> Music {
    let music = Music::new(Symbol::new(name), Some(origin));
    for (key, value) in properties {
        music.set(Symbol::new(key), value);
    }
    music
}

fn list(music: Vec<Music>) -> Value {
    Value::List(music.into_iter().map(Value::Music).collect())
}

fn rational(alteration: Alteration) -> Rational {
    Rational::new(alteration.num().into(), alteration.den().into())
}

fn exact(n: i64) -> Value {
    Value::Exact(Rational::from(n))
}

fn string(text: &str) -> Value {
    Value::String(text.into())
}

fn symbol(name: &str) -> Value {
    Value::Symbol(Symbol::new(name))
}
