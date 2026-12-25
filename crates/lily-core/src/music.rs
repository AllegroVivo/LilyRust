use std::cell::RefCell;
use std::rc::Rc;

use lily_syntax::Span;

use crate::{Duration, Moment, Pitch, PropertyMap, Symbol, Value};

/// A music expression.
#[derive(Clone, Debug)]
pub struct Music(Rc<RefCell<Data>>);

#[derive(Debug)]
struct Data {
    name: Symbol,
    origin: Option<Span>,
    properties: PropertyMap,
}

impl Music {
    pub fn new(name: Symbol, origin: Option<Span>) -> Music {
        let data = Data { name, origin, properties: PropertyMap::default() };
        Music(Rc::new(RefCell::new(data)))
    }

    pub fn name(&self) -> Symbol {
        self.0.borrow().name
    }

    pub fn origin(&self) -> Option<Span> {
        self.0.borrow().origin
    }

    pub fn get(&self, key: Symbol) -> Option<Value> {
        self.0.borrow().properties.get(key).cloned()
    }

    pub fn set(&self, key: Symbol, value: Value) {
        self.0.borrow_mut().properties.set(key, value);
    }

    pub fn properties(&self) -> Vec<(Symbol, Value)> {
        self.0.borrow().properties.iter().map(|(key, value)| (key, value.clone())).collect()
    }

    pub fn ptr_eq(&self, other: &Music) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub fn deep_copy(&self) -> Music {
        let data = self.0.borrow();
        let mut properties = PropertyMap::default();
        for (key, value) in data.properties.iter() {
            properties.set(key, value.deep_copy());
        }
        let copy = Data { name: data.name, origin: data.origin, properties };
        Music(Rc::new(RefCell::new(copy)))
    }

    pub fn pitch(&self) -> Option<Pitch> {
        match self.get(Symbol::new("pitch"))? {
            Value::Pitch(pitch) => Some(pitch),
            _ => None,
        }
    }

    pub fn duration(&self) -> Option<Duration> {
        match self.get(Symbol::new("duration"))? {
            Value::Duration(duration) => Some(duration),
            _ => None,
        }
    }

    pub fn element(&self) -> Option<Music> {
        match self.get(Symbol::new("element"))? {
            Value::Music(music) => Some(music),
            _ => None,
        }
    }

    pub fn elements(&self) -> Vec<Music> {
        let Some(Value::List(items)) = self.get(Symbol::new("elements")) else {
            return Vec::new();
        };
        items.iter().filter_map(|item| match item {
            Value::Music(music) => Some(music.clone()),
            _ => None,
        }).collect()
    }

    pub fn length(&self) -> Option<Moment> {
        match self.name().name() {
            "SequentialMusic" => self.elements().iter().try_fold(Moment::ZERO, |total, music| {
                total.checked_add(music.length()?)
            }),
            "SimultaneousMusic" => self.elements().iter().try_fold(Moment::ZERO, |longest, music| {
                Some(longest.max(music.length()?))
            }),
            "PartialSet" => Some(Moment::ZERO),
            _ => match (self.duration(), self.element()) {
                (Some(duration), _) => Some(duration.length()),
                (None, Some(element)) => element.length(),
                (None, None) => Some(Moment::ZERO),
            },
        }
    }
}

impl PartialEq for Music {
    fn eq(&self, other: &Music) -> bool {
        let (a, b) = (self.0.borrow(), other.0.borrow());
        a.name == b.name && a.properties == b.properties
    }
}
