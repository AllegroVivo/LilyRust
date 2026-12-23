use std::fmt;
use std::rc::Rc;

use crate::{
    ContextId, Duration, GrobId, Interval, Markup, Moment, Music, Pitch, Rational, Stencil, Symbol,
    Translation, Typesetter,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Exact(Rational),
    Inexact(f64),
    String(Rc<str>),
    Symbol(Symbol),
    List(Rc<[Value]>),
    Vector(Rc<[Value]>),
    Pair(Rc<(Value, Value)>),
    Pitch(Pitch),
    Duration(Duration),
    Moment(Moment),
    Music(Music),
    Procedure(&'static Procedure),
    Grob(GrobId),
    Markup(Markup),
    Stencil(Rc<Stencil>),
}

impl Value {
    pub(crate) fn deep_copy(&self) -> Value {
        match self {
            Value::Music(music) => Value::Music(music.deep_copy()),
            Value::List(items) => Value::List(items.iter().map(Value::deep_copy).collect()),
            Value::Vector(items) => Value::Vector(items.iter().map(Value::deep_copy).collect()),
            Value::Pair(pair) => Value::Pair(Rc::new((pair.0.deep_copy(), pair.1.deep_copy()))),
            other => other.clone(),
        }
    }

    pub(crate) fn pair(car: Value, cdr: Value) -> Value {
        Value::Pair(Rc::new((car, cdr)))
    }

    pub fn number(&self) -> Option<f64> {
        match self {
            Value::Exact(n) => Some(n.num() as f64 / n.den() as f64),
            Value::Inexact(x) => Some(*x),
            _ => None,
        }
    }

    pub fn interval(&self) -> Option<Interval> {
        let Value::Pair(pair) = self else {
            return None;
        };
        Some(Interval::new(pair.0.number()?, pair.1.number()?))
    }

    /// In an alist, what `key` is paired with.
    pub(crate) fn assoc(&self, key: Symbol) -> Option<&Value> {
        let Value::List(entries) = self else {
            return None;
        };
        entries.iter().find_map(|entry| match entry {
            Value::Pair(pair) if pair.0 == Value::Symbol(key) => Some(&pair.1),
            _ => None,
        })
    }
}

impl From<Interval> for Value {
    fn from(extent: Interval) -> Value {
        Value::pair(Value::Inexact(extent.start), Value::Inexact(extent.end))
    }
}

impl From<Stencil> for Value {
    fn from(stencil: Stencil) -> Value {
        Value::Stencil(Rc::new(stencil))
    }
}

/// A procedure built into LilyRust.
pub struct Procedure {
    name: &'static str,
    pub(crate) call: Call,
}

pub(crate) enum Call {
    /// Works on a context while it translates
    Context(fn(&mut Translation, ContextId)),
    /// Works out a grob's property during layout.
    Grob(fn(&mut Typesetter<'_>, GrobId) -> Value),
}

impl Procedure {
    pub(crate) const fn context(name: &'static str, call: fn(&mut Translation, ContextId)) -> Self {
        Procedure { name, call: Call::Context(call) }
    }

    pub(crate) const fn grob(
        name: &'static str,
        call: fn(&mut Typesetter<'_>, GrobId) -> Value
    ) -> Self {
        Procedure { name, call: Call::Grob(call) }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }
}

impl PartialEq for Procedure {
    fn eq(&self, other: &Procedure) -> bool {
        self.name == other.name
    }
}

impl fmt::Debug for Procedure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#<procedure {}>", self.name)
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

    pub fn remove(&mut self, key: Symbol) {
        self.entries.retain(|(k, _)| *k != key);
    }

    pub fn iter(&self) -> impl Iterator<Item = (Symbol, &Value)> {
        self.entries.iter().map(|(key, value)| (*key, value))
    }
}
