//! Tests for symbols, values and property maps (D22).

use std::collections::HashSet;
use std::rc::Rc;
use std::thread;

use lily_core::{Duration, Moment, Pitch, PropertyMap, Rational, Symbol, Value};

fn sym(name: &str) -> Symbol {
    Symbol::new(name)
}

fn exact(n: i64) -> Value {
    Value::Exact(Rational::from(n))
}

fn list(items: &[Value]) -> Value {
    Value::List(items.into())
}

// Symbol

#[test]
fn a_name_gives_the_same_symbol_every_time() {
    assert_eq!(sym("pitch"), sym("pitch"));
    assert_eq!(sym("pitch"), Symbol::new(&format!("pit{}", "ch")));
    assert_ne!(sym("pitch"), sym("duration"));
    assert_ne!(sym("pitch"), sym("Pitch"), "case matters");
    assert_eq!(sym("NoteEvent").name(), "NoteEvent");
    assert_eq!(sym("").name(), "");
    assert_eq!(sym(""), sym(""));
}

#[test]
fn a_symbol_is_stored_once() {
    assert!(std::ptr::eq(sym("clefGlyph").name(), sym("clefGlyph").name()));
}

#[test]
fn equal_symbols_hash_alike() {
    let set: HashSet<_> = [sym("elements"), sym("element"), sym("elements")].into();
    assert_eq!(set.len(), 2);
}

#[test]
fn threads_share_the_table() {
    let names: Vec<Symbol> = (0..8)
        .map(|_| thread::spawn(|| sym("shared-between-threads")))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    assert!(names.iter().all(|&name| name == sym("shared-between-threads")));
}

#[test]
fn symbols_are_send_and_sync() {
    fn check<T: Send + Sync + Copy>() {}
    check::<Symbol>();
}

// Value

#[test]
fn exact_numbers_have_one_form() {
    assert_eq!(Value::Exact(Rational::new(4, 2)), exact(2));
    assert_ne!(Value::Exact(Rational::new(1, 2)), exact(0));
}

#[test]
fn exactness_matters_as_in_scheme_equal() {
    // `(equal? 2 2.0)` is #f in Scheme.
    assert_ne!(exact(2), Value::Inexact(2.0));
    assert_eq!(Value::Inexact(2.0), Value::Inexact(2.0));
}

#[test]
fn strings_and_symbols_differ() {
    assert_ne!(Value::String("default".into()), Value::Symbol(sym("default")));
    assert_eq!(Value::String("|.".into()), Value::String("|.".into()));
}

#[test]
fn lists_and_pairs_compare_by_content() {
    assert_eq!(list(&[exact(2), exact(2)]), list(&[exact(2), exact(2)]));
    assert_ne!(list(&[exact(2), exact(2)]), list(&[exact(2)]));
    let fraction = Value::Pair(Rc::new((exact(4), exact(4))));
    assert_eq!(fraction, Value::Pair(Rc::new((exact(4), exact(4)))));
    assert_ne!(fraction, list(&[exact(4), exact(4)]), "(4 . 4) isn't (4 4)");
    assert_ne!(list(&[]), Value::Bool(false), "'() isn't #f");
}

#[test]
fn clones_share_their_contents() {
    let beats = list(&[exact(2), exact(2)]);
    let (Value::List(a), Value::List(b)) = (&beats, &beats.clone()) else {
        unreachable!()
    };
    assert!(Rc::ptr_eq(a, b));
}

#[test]
fn music_types_hold_their_own() {
    let pitch = Pitch::new(0, 3, Rational::new(1, 2));
    let duration = Duration::new(2, 1, Rational::ONE).unwrap();
    assert_eq!(Value::Pitch(pitch), Value::Pitch(pitch));
    assert_ne!(Value::Pitch(pitch), Value::Pitch(Pitch::new(0, 3, Rational::ZERO)));
    assert_eq!(Value::Duration(duration), Value::Duration(duration));
    assert_eq!(Value::Moment(duration.length()), Value::Moment(Moment::new(Rational::new(3, 8))));
}

#[test]
fn debug_is_derived() {
    assert_eq!(format!("{:?}", Value::Exact(Rational::new(3, 4))), "Exact(3/4)");
    assert_eq!(format!("{:?}", list(&[exact(2), exact(-6)])), "List([Exact(2), Exact(-6)])");
    assert_eq!(format!("{:?}", Value::String("clefs.G".into())), r#"String("clefs.G")"#);
    assert_eq!(format!("{:?}", Value::Symbol(sym("default"))), r#"Symbol(Symbol("default"))"#);
}

// PropertyMap

#[test]
fn an_empty_map_has_nothing() {
    let map = PropertyMap::default();
    assert_eq!(map.get(sym("pitch")), None);
    assert_eq!(map.iter().count(), 0);
}

#[test]
fn set_then_get() {
    let mut map = PropertyMap::default();
    map.set(sym("numerator"), exact(3));
    map.set(sym("denominator"), exact(4));
    assert_eq!(map.get(sym("numerator")), Some(&exact(3)));
    assert_eq!(map.get(sym("denominator")), Some(&exact(4)));
    assert_eq!(map.get(sym("beat-structure")), None);
}

#[test]
fn setting_again_replaces_in_place() {
    let mut map = PropertyMap::default();
    map.set(sym("pitch"), exact(1));
    map.set(sym("duration"), exact(2));
    map.set(sym("pitch"), exact(3));
    let entries: Vec<_> = map.iter().map(|(key, value)| (key.name(), value.clone())).collect();
    assert_eq!(entries, [("pitch", exact(3)), ("duration", exact(2))]);
}

#[test]
fn iteration_follows_the_order_of_first_setting() {
    let mut map = PropertyMap::default();
    for name in ["clefGlyph", "middleCClefPosition", "clefPosition", "clefTransposition"] {
        map.set(sym(name), exact(0));
    }
    let names: Vec<_> = map.iter().map(|(key, _)| key.name()).collect();
    assert_eq!(names, ["clefGlyph", "middleCClefPosition", "clefPosition", "clefTransposition"]);
}

#[test]
fn cloned_maps_are_independent() {
    let mut map = PropertyMap::default();
    map.set(sym("bar-type"), Value::String("|.".into()));
    let mut copy = map.clone();
    copy.set(sym("bar-type"), Value::String("||".into()));
    assert_eq!(map.get(sym("bar-type")), Some(&Value::String("|.".into())));
    assert_eq!(copy.get(sym("bar-type")), Some(&Value::String("||".into())));
}
