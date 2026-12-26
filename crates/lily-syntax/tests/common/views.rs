//! A printer for the typed views (D19). One node per line, `Kind @start..end` and what
//! its view decodes, children indented two spaces. It reaches the tree only through view
//! methods, so its snapshots check them all. Trivia never shows.

use std::fmt::Write;

use lily_syntax::ast::{self, Argument, AstNode, Item, Music};
use lily_syntax::{Alteration, Binding, Parse, ParamType, SyntaxNode};

pub fn views(parse: &Parse) -> String {
    let file = ast::File::cast(parse.root().clone()).expect("the root is a File");
    let mut printer = Printer { parse, out: String::new(), depth: 0 };
    printer.line(file.syntax(), String::new());
    printer.nested(|p| file.items().for_each(|item| p.item(item)));
    printer.out
}

struct Printer<'a> {
    parse: &'a Parse,
    out: String,
    depth: usize,
}

impl Printer<'_> {
    fn line(&mut self, node: &SyntaxNode, detail: String) {
        let span = node.span();
        let indent = self.depth * 2;
        write!(self.out, "{:indent$}{:?} @{}..{}", "", node.kind(), span.start, span.end).unwrap();
        if !detail.is_empty() {
            write!(self.out, " {detail}").unwrap();
        }
        self.out.push('\n');
    }

    fn nested(&mut self, f: impl FnOnce(&mut Self)) {
        self.depth += 1;
        f(self);
        self.depth -= 1;
    }

    fn item(&mut self, item: Item) {
        match item {
            Item::Music(music) => self.music(music),
            Item::Version(version) => self.line(version.syntax(), quoted(version.value())),
        }
    }

    fn music(&mut self, music: Music) {
        match music {
            Music::Sequential(block) => {
                self.line(block.syntax(), String::new());
                self.nested(|p| block.items().for_each(|item| p.item(item)));
            },
            Music::Simultaneous(block) => {
                self.line(block.syntax(), String::new());
                self.nested(|p| block.items().for_each(|item| p.item(item)));
            },
            Music::Note(note) => {
                let marks = [(note.is_forced(), "forced"), (note.is_cautionary(), "cautionary")];
                let marks = marks.iter().filter(|(is_on, _)| *is_on).map(|(_, mark)| *mark);
                self.line(note.syntax(), marks.collect::<Vec<_>>().join(", "));
                self.nested(|p| {
                    if let Some(pitch) = note.pitch() {
                        p.pitch(pitch);
                    }
                    if let Some(duration) = note.duration() {
                        p.duration(duration);
                    }
                });
            },
            Music::Rest(rest) => {
                self.line(rest.syntax(), String::new());
                self.nested(|p| rest.duration().into_iter().for_each(|d| p.duration(d)));
            },
            Music::Skip(skip) => {
                self.line(skip.syntax(), String::new());
                self.nested(|p| skip.duration().into_iter().for_each(|d| p.duration(d)));
            },
            Music::BarCheck(bar) => self.line(bar.syntax(), String::new()),
            Music::Call(call) => self.call(call),
            Music::Scheme(scheme) => self.line(scheme.syntax(), source(scheme.syntax())),
            Music::Error(error) => self.line(error.syntax(), source(error.syntax())),
        }
    }

    fn pitch(&mut self, pitch: ast::Pitch) {
        let name = match pitch.note_name(self.parse) {
            Some(name) => {
                let alteration = name.alteration;
                format!("step {}, alter {}/{}", name.step, alteration.num(), alteration.den())
            },
            None => "no note name".into(),
        };
        let text = pitch.syntax().text();
        self.line(pitch.syntax(), format!("{text} = {name}, octave {}", pitch.octave()));
    }

    fn duration(&mut self, duration: ast::Duration) {
        let mut detail = match duration.log(self.parse) {
            Some(log) => format!("{} = log {log}", duration.syntax().text()),
            None => format!("{} = no log", duration.syntax().text()),
        };
        if duration.dots() > 0 {
            write!(detail, ", dots {}", duration.dots()).unwrap();
        }
        for factor in duration.multipliers() {
            match factor {
                Some((num, den)) => write!(detail, ", times {num}/{den}").unwrap(),
                None => detail.push_str(", times too big"),
            }
        }
        self.line(duration.syntax(), detail);
    }

    fn call(&mut self, call: ast::Call) {
        let name = call.name().unwrap_or_else(|| "?".into());
        let signature = match call.binding(self.parse) {
            Some(Binding::Function { params }) => {
                let params: Vec<_> = params
                    .iter()
                    .map(|param| {
                        let optional = if param.optional { "?" } else { "" };
                        format!("{}{optional}", type_name(param.ty))
                    })
                    .collect();
                params.join(", ")
            },
            Some(Binding::Language) => "language".into(),
            Some(Binding::Duration { .. }) => "duration".into(),
            Some(Binding::Mode { .. }) => "mode".into(),
            None => "unbound".into(),
        };
        self.line(call.syntax(), format!("\\{name} ({signature})"));
        self.nested(|p| call.arguments().for_each(|argument| p.argument(argument)));
    }

    fn argument(&mut self, argument: Argument) {
        match argument {
            Argument::Pitch(pitch) => self.pitch(pitch),
            Argument::String(string) => self.line(string.syntax(), quoted(string.value())),
            Argument::Fraction(fraction) => {
                let detail = match fraction.value() {
                    Some((num, den)) => format!("{num}/{den}"),
                    None => "too big".into(),
                };
                self.line(fraction.syntax(), detail);
            },
            Argument::NumberList(list) => {
                let numbers: Vec<_> = list
                    .numbers()
                    .map(|n| n.map_or("too big".into(), |n| n.to_string()))
                    .collect();
                self.line(list.syntax(), numbers.join(", "));
            },
            Argument::Mode(mode) => {
                let detail = mode.alterations(self.parse).map_or("no mode".into(), alterations);
                self.line(mode.syntax(), detail);
            },
            Argument::Duration(duration) => self.duration(duration),
            Argument::Music(music) => self.music(music),
        }
    }
}

/// A mode's change to each step of the scale on C, such as `0 0 -1/2 0 0 -1/2 -1/2`.
pub fn alterations(mode: [Alteration; 7]) -> String {
    mode.map(|alteration| match alteration.num() {
        0 => "0".into(),
        num => format!("{num}/{}", alteration.den()),
    }).join(" ")
}

fn type_name(ty: ParamType) -> &'static str {
    match ty {
        ParamType::Pitch => "pitch",
        ParamType::Music => "music",
        ParamType::String => "string",
        ParamType::Fraction => "fraction",
        ParamType::NumbersList => "number list",
        ParamType::Mode => "mode",
        ParamType::Duration => "duration",
    }
}

/// A decoded string, quoted, or `no value`.
fn quoted(value: Option<String>) -> String {
    value.map_or("no value".into(), |v| format!("{v:?}"))
}

/// The node's source text, quoted. Shown for nodes that views don't decode.
fn source(node: &SyntaxNode) -> String {
    format!("{:?}", node.text())
}
