use std::rc::Rc;

use crate::{Duration, GrobId, Moment, Music, Pitch, Rational, Symbol};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Exact(Rational),
    Inexact(f64),
    String(Rc<str>),
    Symbol(Symbol),
    List(Rc<[Value]>),
    Pair(Rc<(Value, Value)>),
    Pitch(Pitch),
    Duration(Duration),
    Moment(Moment),
    Music(Music),
    Procedure(Procedure),
    Grob(GrobId),
}

impl Value {
    /// A copy that shares no music with `self`.
    pub(crate) fn deep_copy(&self) -> Value {
        match self {
            Value::Music(music) => Value::Music(music.deep_copy()),
            Value::List(items) => Value::List(items.iter().map(Value::deep_copy).collect()),
            Value::Pair(pair) => Value::Pair(Rc::new((pair.0.deep_copy(), pair.1.deep_copy()))),
            other => other.clone(),
        }
    }
}

/// A procedure built into LilyRust.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Procedure {
    SetMiddleC,
}

impl Procedure {
    pub fn name(self) -> &'static str {
        match self {
            Procedure::SetMiddleC => "ly:set-middle-C!",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropertyMap {
    entries: Vec<(Symbol, Value)>,
}

impl PropertyMap {
    pub fn get(&self, key: Symbol) -> Option<&Value> {
        self.entries.iter().find(|(k, _)| *k == key).map(|(_, value)| value)
    }

    pub fn set(&mut self, key: Symbol, value: Value) {
        match self.entries.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value,
            None => self.entries.push((key, value)),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Symbol, &Value)> {
        self.entries.iter().map(|(key, value)| (*key, value))
    }
}
