mod defs;

use crate::{Music, PropertyMap, Symbol, Value};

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
    String(&'static str),
    Symbol(&'static str),
}

impl Literal {
    fn value(self) -> Value {
        match self {
            Literal::Bool(b) => Value::Bool(b),
            Literal::String(s) => Value::String(s.into()),
            Literal::Symbol(name) => Value::Symbol(Symbol::new(name)),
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
            defaults.set(Symbol::new(key), literal.value());
        }
        let (properties, objects) = (PropertyMap::default(), Vec::new());
        let (parents, bounds) = ([None; 2], [None; 2]);
        self.grobs.push(Grob { def, parents, bounds, defaults, properties, objects });
        GrobId(self.grobs.len() - 1)
    }

    pub fn def(&self, grob: GrobId) -> &'static GrobDef {
        self.grobs[grob.0].def
    }

    pub fn has_interface(&self, grob: GrobId, interface: &str) -> bool {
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
        let grob = &self.grobs[grob.0];
        grob.properties.get(key).or_else(|| grob.defaults.get(key))
    }

    /// What `grob` started with.
    pub fn defaults(&self, grob: GrobId) -> &PropertyMap {
        &self.grobs[grob.0].defaults
    }

    /// Changes what `key` starts as on `grob`.
    pub fn set_default(&mut self, grob: GrobId, key: Symbol, value: Value) {
        self.grobs[grob.0].defaults.set(key, value);
    }

    pub fn set(&mut self, grob: GrobId, key: Symbol, value: Value) {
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

    pub fn objects(&self, grob: GrobId) -> impl Iterator<Item = (Symbol, &Object)> {
        self.grobs[grob.0].objects.iter().map(|(key, object)| (*key, object))
    }

    pub fn object(&self, grob: GrobId, key: Symbol) -> Option<&Object> {
        self.objects(grob).find(|(k, _)| *k == key).map(|(_, object)| object)
    }

    pub fn set_object(&mut self, grob: GrobId, key: Symbol, target: GrobId) {
        let objects = &mut self.grobs[grob.0].objects;
        match objects.iter_mut().find(|(k, _)| *k == key) {
            Some((_, object)) => *object = Object::Grob(target),
            None => objects.push((key, Object::Grob(target))),
        }
    }

    /// Adds `target` to the end of the array `key`.
    pub fn push_object(&mut self, grob: GrobId, key: Symbol, target: GrobId) {
        let objects = &mut self.grobs[grob.0].objects;
        match objects.iter_mut().find(|(k, _)| *k == key) {
            Some((_, Object::Array(array))) => array.push(target),
            Some(_) => panic!("{} holds one grob", key.name()),
            None => objects.push((key, Object::Array(vec![target]))),
        }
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



