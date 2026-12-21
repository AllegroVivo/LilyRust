//! Music written as LilyPond's `\displayMusic` writes it, and a reader for what LilyPond
//! wrote, so the two can be compared (D23).
//!
//! Both sides become an `Sexp`, with each music's properties sorted by name: LilyPond's
//! order comes from how its association lists grow, and means nothing. Whitespace doesn't
//! count either. The printer gives each piece of music its own line.

use lily_core::{Music, Rational, Value};

#[derive(Clone, Debug, PartialEq)]
pub enum Sexp {
    /// `'NoteEvent`, `-6`, `"clefs.G"`, `'()`: the text as written.
    Atom(String),
    List(Vec<Sexp>),
}

/// `music` as `make-music` expressions, with properties sorted.
pub fn display(music: &Music) -> String {
    pretty(&sorted(music_sexp(music)))
}

/// One value, as `display` writes it.
pub fn display_value(value: &Value) -> String {
    pretty(&sorted(value_sexp(value)))
}

/// What LilyPond's `\displayMusic` printed, rewritten as `display` writes it.
pub fn display_lilypond(text: &str) -> String {
    pretty(&sorted(read(text)))
}

fn atom(text: impl Into<String>) -> Sexp {
    Sexp::Atom(text.into())
}

fn music_sexp(music: &Music) -> Sexp {
    let mut items = vec![atom("make-music"), atom(format!("'{}", music.name().name()))];
    for (key, value) in music.properties() {
        items.push(atom(format!("'{}", key.name())));
        items.push(value_sexp(&value));
    }
    Sexp::List(items)
}

fn value_sexp(value: &Value) -> Sexp {
    match value {
        Value::Bool(b) => atom(if *b { "#t" } else { "#f" }),
        Value::Exact(n) => atom(format!("{n:?}")),
        Value::Inexact(x) => atom(format!("{x:?}")),
        Value::String(s) => atom(format!("{s:?}")),
        Value::Symbol(s) => atom(format!("'{}", s.name())),
        Value::List(items) if items.is_empty() => atom("'()"),
        Value::List(items) => {
            Sexp::List(std::iter::once(atom("list")).chain(items.iter().map(value_sexp)).collect())
        },
        Value::Pair(pair) => {
            Sexp::List(vec![atom("cons"), value_sexp(&pair.0), value_sexp(&pair.1)])
        },
        Value::Pitch(pitch) => {
            let mut items = vec![
                atom("ly:make-pitch"),
                atom(pitch.octave().to_string()),
                atom(pitch.step().to_string()),
            ];
            if pitch.alteration() != Rational::ZERO {
                items.push(atom(format!("{:?}", pitch.alteration())));
            }
            Sexp::List(items)
        },
        // LilyPond leaves out trailing arguments that have their default values.
        Value::Duration(duration) => {
            let mut items = vec![atom("ly:make-duration"), atom(duration.log().to_string())];
            if duration.dots() > 0 || duration.factor() != Rational::ONE {
                items.push(atom(duration.dots().to_string()));
            }
            if duration.factor() != Rational::ONE {
                items.push(atom(format!("{:?}", duration.factor())));
            }
            Sexp::List(items)
        },
        Value::Moment(moment) => {
            Sexp::List(vec![atom("ly:make-moment"), atom(format!("{:?}", moment.main()))])
        },
        Value::Music(music) => music_sexp(music),
        Value::Procedure(procedure) => atom(procedure.name()),
        Value::Vector(_) | Value::Grob(_) | Value::Markup(_) | Value::Stencil(_) => {
            panic!("the music we lower holds no vectors, grobs, markup or stencils")
        },
    }
}

/// Reads the one expression in `text`.
fn read(text: &str) -> Sexp {
    let mut stack = vec![Vec::new()];
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        let Some(c) = rest.chars().next() else { break };
        let len = match c {
            '(' => {
                stack.push(Vec::new());
                1
            },
            ')' => {
                let list = stack.pop().expect("a ( before every )");
                stack.last_mut().expect("a ( before every )").push(Sexp::List(list));
                1
            },
            _ => {
                let len = atom_len(rest);
                stack.last_mut().expect("balanced").push(atom(&rest[..len]));
                len
            },
        };
        rest = &rest[len..];
    }
    let mut top = stack.pop().expect("balanced");
    assert!(stack.is_empty() && top.len() == 1, "one expression, balanced");
    top.pop().unwrap()
}

/// How long the atom that `text` starts with is.
fn atom_len(text: &str) -> usize {
    if text.starts_with("'()") {
        return 3;
    }
    if let Some(body) = text.strip_prefix('"') {
        let mut escaped = false;
        for (at, c) in body.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => return at + 2,
                _ => {},
            }
        }
        panic!("unterminated string");
    }
    text.find(|c: char| c.is_whitespace() || c == '(' || c == ')').unwrap_or(text.len())
}

/// `sexp` with each music's properties sorted by name.
fn sorted(sexp: Sexp) -> Sexp {
    let Sexp::List(items) = sexp else { return sexp };
    let mut items: Vec<Sexp> = items.into_iter().map(sorted).collect();
    if items.first() == Some(&atom("make-music")) {
        let properties = items.split_off(2);
        let mut pairs: Vec<&[Sexp]> = properties.chunks(2).collect();
        pairs.sort_by_key(|pair| match &pair[0] {
            Sexp::Atom(key) => key.clone(),
            Sexp::List(_) => panic!("a property name is an atom"),
        });
        items.extend(pairs.into_iter().flatten().cloned());
    }
    Sexp::List(items)
}

fn pretty(sexp: &Sexp) -> String {
    let mut out = String::new();
    write(sexp, 0, &mut out);
    out
}

/// A list holding no music goes on one line. Music puts each property whose value holds
/// music on a new line, and other lists holding music put each item on one.
fn write(sexp: &Sexp, indent: usize, out: &mut String) {
    let items = match sexp {
        Sexp::Atom(text) => return out.push_str(text),
        Sexp::List(items) => items,
    };
    out.push('(');
    if !has_music(sexp) {
        for (n, item) in items.iter().enumerate() {
            if n > 0 {
                out.push(' ');
            }
            write(item, indent, out);
        }
    } else if items[0] == atom("make-music") {
        out.push_str("make-music ");
        write(&items[1], indent, out);
        for pair in items[2..].chunks(2) {
            if has_music(&pair[1]) {
                newline(indent + 2, out);
            } else {
                out.push(' ');
            }
            write(&pair[0], indent, out);
            out.push(' ');
            write(&pair[1], indent + 2, out);
        }
    } else {
        write(&items[0], indent, out);
        for item in &items[1..] {
            newline(indent + 2, out);
            write(item, indent + 2, out);
        }
    }
    out.push(')');
}

fn has_music(sexp: &Sexp) -> bool {
    match sexp {
        Sexp::Atom(_) => false,
        Sexp::List(items) => {
            items.first() == Some(&atom("make-music")) || items.iter().any(has_music)
        },
    }
}

fn newline(indent: usize, out: &mut String) {
    out.push('\n');
    out.extend(std::iter::repeat_n(' ', indent));
}
