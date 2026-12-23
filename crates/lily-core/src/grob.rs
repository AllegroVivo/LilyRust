mod defs;

use std::collections::HashSet;
use std::iter::Iterator;
use std::rc::Rc;
use std::sync::LazyLock;

use lily_syntax::Span;

use crate::{Moment, Music, Procedure, PropertyMap, Rational, Symbol, Value};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct GrobId(usize);

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Axis {
    X,
    Y,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GrobKind {
    Item,
    Spanner,
}

pub struct GrobDef {
    pub name: &'static str,
    pub kind: GrobKind,
    pub interfaces: &'static [&'static str],
    pub defaults: &'static [(&'static str, Literal)],
}

/// A default property value.
#[derive(Copy, Clone, Debug)]
pub enum Literal {
    Bool(bool),
    Number(f64),
    Moment(i64, i64),
    String(&'static str),
    Symbol(&'static str),
    Pair(f64, f64),
    Procedure(&'static Procedure),
    Visibility([bool; 3]),
    SpaceAlist(&'static [(&'static str, &'static str, f64)]),
    Orders([&'static [&'static str]; 3]),
    Details(&'static [(&'static str, &'static [f64])]),
}

impl Literal {
    fn value(self) -> Value {
        let symbol = |name| Value::Symbol(Symbol::new(name));
        let list = |items: Rc<[Value]>| Value::List(items);
        match self {
            Literal::Bool(b) => Value::Bool(b),
            Literal::Number(x) => Value::Inexact(x),
            Literal::Moment(n, d) => Value::Moment(Moment::new(Rational::new(n, d))),
            Literal::String(s) => Value::String(s.into()),
            Literal::Symbol(name) => symbol(name),
            Literal::Pair(a, b) => Value::pair(Value::Inexact(a), Value::Inexact(b)),
            Literal::Procedure(procedure) => Value::Procedure(procedure),
            Literal::Visibility(visible) => Value::Vector(visible.map(Value::Bool).into()),
            Literal::SpaceAlist(entries) => list(entries.iter().map(|&(next, style, distance)| {
                Value::pair(symbol(next), Value::pair(symbol(style), Value::Inexact(distance)))
            }).collect()),
            Literal::Orders(orders) => Value::Vector(orders.iter().map(|order| {
                list(order.iter().map(|&name| symbol(name)).collect())
            }).collect()),
            Literal::Details(details) => list(details.iter().map(|&(key, numbers)| {
                Value::pair(symbol(key), list(numbers.iter().map(|&x| Value::Inexact(x)).collect()))
            }).collect()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Object {
    Grob(GrobId),
    Array(Vec<GrobId>),
}

struct Grob {
    def: &'static GrobDef,
    parents: [Option<GrobId>; 2],
    bounds: [Option<GrobId>; 2],
    defaults: PropertyMap,
    properties: PropertyMap,
    objects: Vec<(Symbol, Object)>,
    dead: bool,
    translation: [f64; 2],
    /// Where the property it was made from was set.
    origin: Option<Span>,
}

static PROPERTIES: LazyLock<HashSet<Symbol>> =
    LazyLock::new(|| include_str!("grob/properties.txt").lines().map(Symbol::new).collect());

/// Panics in debug builds if no grob property is called `key`.
fn check(key: Symbol) {
    debug_assert!(PROPERTIES.contains(&key), "no grob property is called {:?}", key.name());
}

#[derive(Default)]
pub struct Grobs {
    grobs: Vec<Grob>,
}

impl Grobs {
    /// Makes a grob of kind `name`.
    pub(crate) fn add(&mut self, name: &str) -> GrobId {
        let def = defs::GROB_DEFS.iter().find(|def| def.name == name)
            .unwrap_or_else(|| panic!("no grob named {name}"));
        let mut defaults = PropertyMap::default();
        for &(key, literal) in def.defaults {
            check(Symbol::new(key));
            defaults.set(Symbol::new(key), literal.value());
        }
        let (properties, objects) = (PropertyMap::default(), Vec::new());
        let (parents, bounds) = ([None; 2], [None; 2]);
        let (dead, translation, origin) = (false, [0.0; 2], None);
        let grob = Grob { def, parents, bounds, defaults, properties, objects, dead, translation, origin };
        self.grobs.push(grob);
        GrobId(self.grobs.len() - 1)
    }

    pub fn ids(&self) -> impl Iterator<Item = GrobId> + use<> {
        (0..self.grobs.len()).map(GrobId)
    }

    pub fn def(&self, grob: GrobId) -> &'static GrobDef {
        self.grobs[grob.0].def
    }

    pub fn has_interface(&self, grob: GrobId, interface: &str) -> bool {
        debug_assert!(
            defs::GROB_DEFS.iter().any(|def| def.interfaces.contains(&interface)),
            "no grob has an interface called {interface:?}",
        );
        self.def(grob).interfaces.contains(&interface)
    }

    pub fn parent(&self, grob: GrobId, axis: Axis) -> Option<GrobId> {
        self.grobs[grob.0].parents[axis as usize]
    }

    pub fn set_parent(&mut self, grob: GrobId, axis: Axis, parent: GrobId) {
        self.grobs[grob.0].parents[axis as usize] = Some(parent);
    }

    pub fn bound(&self, spanner: GrobId, side: Side) -> Option<GrobId> {
        self.grobs[spanner.0].bounds[side as usize]
    }

    /// A left bound becomes the spanner's X parent too, except for the System.
    pub fn set_bound(&mut self, spanner: GrobId, side: Side, column: GrobId) {
        let grob = &mut self.grobs[spanner.0];
        assert_eq!(grob.def.kind, GrobKind::Spanner, "{} has no bounds", grob.def.name);
        grob.bounds[side as usize] = Some(column);
        if side == Side::Left && grob.def.name != "System" {
            grob.parents[Axis::X as usize] = Some(column);
        }
    }

    pub fn properties(&self, grob: GrobId) -> impl Iterator<Item = (Symbol, &Value)> {
        self.grobs[grob.0].properties.iter()
    }

    pub fn get(&self, grob: GrobId, key: Symbol) -> Option<&Value> {
        check(key);
        let grob = &self.grobs[grob.0];
        grob.properties.get(key).or_else(|| grob.defaults.get(key))
    }

    /// What `grob` started with.
    pub fn defaults(&self, grob: GrobId) -> &PropertyMap {
        &self.grobs[grob.0].defaults
    }

    /// Changes what `key` starts as on `grob`.
    pub fn set_default(&mut self, grob: GrobId, key: Symbol, value: Value) {
        check(key);
        self.grobs[grob.0].defaults.set(key, value);
    }

    pub fn set(&mut self, grob: GrobId, key: Symbol, value: Value) {
        check(key);
        self.grobs[grob.0].properties.set(key, value)
    }

    /// Whether `grob`, or a grob it hangs from on the X axis, is non-musical.
    pub fn is_non_musical(&self, grob: GrobId) -> bool {
        self.get(grob, Symbol::new("non-musical")) == Some(&Value::Bool(true))
            || self.parent(grob, Axis::X).is_some_and(|parent| self.is_non_musical(parent))
    }

    /// The event `grob` comes from.
    pub fn event(&self, grob: GrobId) -> Option<&Music> {
        match self.get(grob, Symbol::new("cause"))? {
            Value::Music(event) => Some(event),
            Value::Grob(cause) => self.event(*cause),
            _ => None,
        }
    }

    pub fn origin(&self, grob: GrobId) -> Option<Span> {
        let cause = match self.get(grob, Symbol::new("cause")) {
            Some(Value::Music(event)) => event.origin(),
            Some(&Value::Grob(cause)) => self.origin(cause),
            _ => None,
        };
        cause.or(self.grobs[grob.0].origin)
    }

    pub fn set_origin(&mut self, grob: GrobId, origin: Option<Span>) {
        self.grobs[grob.0].origin = origin
    }

    pub fn objects(&self, grob: GrobId) -> impl Iterator<Item = (Symbol, &Object)> {
        self.grobs[grob.0].objects.iter().map(|(key, object)| (*key, object))
    }

    pub fn object(&self, grob: GrobId, key: Symbol) -> Option<&Object> {
        check(key);
        self.objects(grob).find(|(k, _)| *k == key).map(|(_, object)| object)
    }

    pub fn set_object(&mut self, grob: GrobId, key: Symbol, target: GrobId) {
        check(key);
        let objects = &mut self.grobs[grob.0].objects;
        match objects.iter_mut().find(|(k, _)| *k == key) {
            Some((_, object)) => *object = Object::Grob(target),
            None => objects.push((key, Object::Grob(target))),
        }
    }

    /// Adds `target` to the end of the array `key`.
    pub fn push_object(&mut self, grob: GrobId, key: Symbol, target: GrobId) {
        check(key);
        let objects = &mut self.grobs[grob.0].objects;
        match objects.iter_mut().find(|(k, _)| *k == key) {
            Some((_, Object::Array(array))) => array.push(target),
            Some(_) => panic!("{} holds one grob", key.name()),
            None => objects.push((key, Object::Array(vec![target]))),
        }
    }

    pub fn is_dead(&self, grob: GrobId) -> bool {
        self.grobs[grob.0].dead
    }

    pub(crate) fn kill(&mut self, grob: GrobId) {
         self.grobs[grob.0].dead = true;
    }

    pub fn translation(&self, grob: GrobId, axis: Axis) -> f64 {
        self.grobs[grob.0].translation[axis as usize]
    }
    
    pub(crate) fn translate(&mut self, grob: GrobId, axis: Axis, by: f64) {
        self.grobs[grob.0].translation[axis as usize] += by
    }

    /// Adds `element` to the elements of `group`.
    pub fn add_element(&mut self, group: GrobId, element: GrobId, axes: &[Axis]) {
        self.push_object(group, Symbol::new("elements"), element);
        for &axis in axes {
            if self.parent(element, axis).is_none() {
                self.set_parent(element, axis, group);
            }
        }
    }
}



