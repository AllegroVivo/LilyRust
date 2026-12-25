//! The music handle (D22, D23).

use std::rc::Rc;

use lily_core::{Duration, Moment, Music, Pitch, Rational, Symbol, Value};
use lily_syntax::{SourceMap, Span};

fn sym(name: &str) -> Symbol {
    Symbol::new(name)
}

fn note(octave: i32, step: u8) -> Music {
    let music = Music::new(sym("NoteEvent"), None);
    music.set(sym("pitch"), Value::Pitch(Pitch::new(octave, step, Rational::ZERO)));
    music
}

fn span(start: u32, end: u32) -> Span {
    let file = SourceMap::default().add("test.ly", "");
    Span { file, start, end }
}

fn elements<const N: usize>(music: [Music; N]) -> Value {
    Value::List(music.into_iter().map(Value::Music).collect())
}

#[test]
fn new_music_has_a_name_an_origin_and_no_properties() {
    let music = Music::new(sym("BarCheck"), Some(span(3, 4)));
    assert_eq!(music.name(), sym("BarCheck"));
    assert_eq!(music.origin(), Some(span(3, 4)));
    assert_eq!(music.properties(), []);
    assert_eq!(music.get(sym("pitch")), None);
}

#[test]
fn set_then_get() {
    let music = Music::new(sym("BarEvent"), None);
    music.set(sym("bar-type"), Value::String("|.".into()));
    music.set(sym("bar-type"), Value::String("||".into()));
    assert_eq!(music.get(sym("bar-type")), Some(Value::String("||".into())));
    assert_eq!(music.properties(), [(sym("bar-type"), Value::String("||".into()))]);
}

#[test]
fn clones_share_the_music() {
    let music = note(0, 0);
    let clone = music.clone();
    clone.set(sym("pitch"), Value::Pitch(Pitch::new(1, 0, Rational::ZERO)));
    assert_eq!(music.pitch(), Some(Pitch::new(1, 0, Rational::ZERO)));
    assert!(music.ptr_eq(&clone));
}

#[test]
fn equality_is_by_contents_as_in_equal() {
    let a = note(0, 0);
    assert_eq!(a, note(0, 0));
    assert!(!a.ptr_eq(&note(0, 0)));
    assert_ne!(a, note(0, 1));

    let other_name = Music::new(sym("RestEvent"), None);
    other_name.set(sym("pitch"), a.get(sym("pitch")).unwrap());
    assert_ne!(a, other_name);

    let with_origin = Music::new(sym("NoteEvent"), Some(span(0, 2)));
    with_origin.set(sym("pitch"), a.get(sym("pitch")).unwrap());
    assert_eq!(a, with_origin, "the origin doesn't count");
}

#[test]
fn property_order_counts_as_in_equal() {
    let duration = Value::Duration(Duration::new(2, 0, Rational::ONE).unwrap());
    let pitch_first = note(0, 0);
    pitch_first.set(sym("duration"), duration.clone());
    let duration_first = Music::new(sym("NoteEvent"), None);
    duration_first.set(sym("duration"), duration);
    duration_first.set(sym("pitch"), pitch_first.get(sym("pitch")).unwrap());
    assert_ne!(pitch_first, duration_first);
}

#[test]
fn nested_music_compares_by_contents() {
    let a = Music::new(sym("SequentialMusic"), None);
    a.set(sym("elements"), elements([note(0, 0), note(0, 1)]));
    let b = Music::new(sym("SequentialMusic"), None);
    b.set(sym("elements"), elements([note(0, 0), note(0, 1)]));
    assert_eq!(a, b);
    assert_eq!(Value::Music(a.clone()), Value::Music(b.clone()));
    b.set(sym("elements"), elements([note(0, 0), note(0, 2)]));
    assert_ne!(a, b);
}

#[test]
fn typed_accessors() {
    let duration = Duration::new(3, 1, Rational::ONE).unwrap();
    let music = note(-1, 6);
    music.set(sym("duration"), Value::Duration(duration));
    assert_eq!(music.pitch(), Some(Pitch::new(-1, 6, Rational::ZERO)));
    assert_eq!(music.duration(), Some(duration));

    let wrapper = Music::new(sym("RelativeOctaveMusic"), None);
    assert_eq!(wrapper.element(), None);
    wrapper.set(sym("element"), Value::Music(music.clone()));
    assert!(wrapper.element().unwrap().ptr_eq(&music));
}

#[test]
fn typed_accessors_skip_values_of_other_types() {
    let music = Music::new(sym("NoteEvent"), None);
    music.set(sym("pitch"), Value::Exact(Rational::from(0)));
    music.set(sym("duration"), Value::Bool(true));
    music.set(sym("element"), Value::Symbol(sym("x")));
    assert_eq!(music.pitch(), None);
    assert_eq!(music.duration(), None);
    assert_eq!(music.element(), None);
}

#[test]
fn elements_are_the_music_in_the_list() {
    let sequence = Music::new(sym("SequentialMusic"), None);
    assert_eq!(sequence.elements(), []);
    let (a, b) = (note(0, 0), note(0, 1));
    let items = [Value::Music(a.clone()), Value::Exact(Rational::from(3)), Value::Music(b.clone())];
    sequence.set(sym("elements"), Value::List(Rc::from(items)));
    let found = sequence.elements();
    assert_eq!(found.len(), 2);
    assert!(found[0].ptr_eq(&a) && found[1].ptr_eq(&b));

    sequence.set(sym("elements"), Value::Exact(Rational::from(3)));
    assert_eq!(sequence.elements(), []);
}

#[test]
fn a_deep_copy_shares_no_music() {
    let inner = note(0, 0);
    let paired = note(0, 1);
    let original = Music::new(sym("SequentialMusic"), Some(span(5, 9)));
    original.set(sym("elements"), elements([inner.clone()]));
    original.set(sym("element"), Value::Music(inner.clone()));
    let pair = (Value::Music(paired.clone()), Value::Bool(true));
    original.set(sym("pair"), Value::Pair(Rc::new(pair)));

    let copy = original.deep_copy();
    assert_eq!(copy, original);
    assert_eq!(copy.origin(), Some(span(5, 9)));
    assert!(!copy.ptr_eq(&original));
    assert!(!copy.elements()[0].ptr_eq(&inner));
    assert!(!copy.element().unwrap().ptr_eq(&inner));
    let Some(Value::Pair(pair)) = copy.get(sym("pair")) else { panic!("a pair") };
    let Value::Music(copied_pair) = &pair.0 else { panic!("music") };
    assert!(!copied_pair.ptr_eq(&paired));

    copy.elements()[0].set(sym("pitch"), Value::Pitch(Pitch::new(2, 0, Rational::ZERO)));
    copy.set(sym("element"), Value::Bool(false));
    assert_eq!(inner.pitch(), Some(Pitch::new(0, 0, Rational::ZERO)));
    assert_eq!(original.element(), Some(inner));
}

#[test]
fn length() {
    let lasting = |log: i8, factor: Rational| {
        let music = Music::new(sym("SkipEvent"), None);
        music.set(sym("duration"), Value::Duration(Duration::new(log, 0, factor).unwrap()));
        music
    };
    let with = |name: &str, key: &str, value: Value| {
        let music = Music::new(sym(name), None);
        music.set(sym(key), value);
        music
    };
    let (half, eighth) = (lasting(1, Rational::ONE), lasting(3, Rational::ONE));
    let together = with("SimultaneousMusic", "elements", elements([half, eighth]));
    let wrapped = with("RelativeOctaveMusic", "element", Value::Music(lasting(2, Rational::ONE)));
    let check = Music::new(sym("BarCheck"), None);
    // The duration of a `\partial` is how much of the measure is left.
    let quarter = Value::Duration(Duration::new(2, 0, Rational::ONE).unwrap());
    let partial = with("PartialSet", "duration", quarter);
    let partial = with("ContextSpeccedMusic", "element", Value::Music(partial));
    let together_with = elements([together, wrapped, check, partial]);
    let sequence = with("SequentialMusic", "elements", together_with);
    assert_eq!(sequence.length(), Some(Moment::new(Rational::new(3, 4))));
    assert_eq!(Music::new(sym("SimultaneousMusic"), None).length(), Some(Moment::ZERO));

    let tiny = |den: i64| lasting(0, Rational::new(1, den));
    let primes = elements([tiny(4294967291), tiny(4294967279)]);
    let too_long = with("SequentialMusic", "elements", primes);
    assert_eq!(too_long.length(), None);
}
