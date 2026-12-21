mod metrics;
mod stencil;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use lily_syntax::{Diagnostics, Severity};

pub use metrics::{Metrics, smufl_name};
pub use stencil::{Interval, Part, Stencil};

use crate::value::Call;
use crate::{Axis, GrobId, Grobs, Object, Procedure, Side, Symbol, Value};

pub(crate) static X_PARENT_POSITIONING: Procedure =
    Procedure::grob("ly:grob::x-parent-positioning", |ts, grob| {
        ts.parent_positioning(grob, Axis::X)
    });

pub(crate) static Y_PARENT_POSITIONING: Procedure =
    Procedure::grob("ly:grob::y-parent-positioning", |ts, grob| {
        ts.parent_positioning(grob, Axis::Y)
    });

pub struct Typesetter<'a> {
    grobs: Grobs,
    diagnostics: &'a mut Diagnostics,
    system: GrobId,
    pending: Vec<(GrobId, Symbol)>,
}

impl<'a> Typesetter<'a> {
    pub fn new(grobs: Grobs, diagnostics: &'a mut Diagnostics) -> Self {
        let system = grobs.ids().find(|&grob| grobs.def(grob).name == "System")
            .expect("translate makes a System");
        let mut ts = Typesetter { grobs, diagnostics, system, pending: Vec::new() };
        ts.kill_hidden();
        ts
    }

    pub fn grobs(&self) -> &Grobs {
        &self.grobs
    }

    pub fn system(&self) -> GrobId {
        self.system
    }

    /// The value of `key` on `grob`.
    pub fn property(&mut self, grob: GrobId, key: Symbol) -> Option<Value> {
        let value = self.grobs.get(grob, key)?.clone();
        let Value::Procedure(&Procedure { call: Call::Grob(call), .. }) = value else {
            return Some(value);
        };
        if self.pending.contains(&(grob, key)) {
            let name = self.grobs.def(grob).name;
            let message = format!("cyclic dependency: {name}'s {} needs itself", key.name());
            self.programming_error(message);
            return None;
        }
        self.pending.push((grob, key));
        let value = call(self, grob);
        self.pending.pop();
        self.grobs.set(grob, key, value.clone());
        Some(value)
    }

    pub(crate) fn number(&mut self, grob: GrobId, key: &str) -> Option<f64> {
        self.property(grob, Symbol::new(key))?.number()
    }

    /// The grobs `grob` points to as the array `key`.
    pub(crate) fn array(&self, grob: GrobId, key: &str) -> Vec<GrobId> {
        match self.grobs.object(grob, Symbol::new(key)) {
            Some(Object::Array(targets)) => targets.clone(),
            _ => Vec::new(),
        }
    }

    pub fn stencil(&mut self, grob: GrobId) -> Option<Rc<Stencil>> {
        match self.property(grob, Symbol::new("stencil"))? {
            Value::Stencil(stencil) => Some(stencil),
            _ => None,
        }
    }

    /// `grob`'s offset from its parent on `axis`
    pub fn offset(&mut self, grob: GrobId, axis: Axis) -> f64 {
        let key = match axis {
            Axis::X => "X-offset",
            Axis::Y => "Y-offset",
        };
        self.number(grob, key).unwrap_or(0.0) + self.grobs.translation(grob, axis)
    }

    /// Where `grob` is on `axis`, counted from `from`.
    pub fn coordinate(&mut self, grob: GrobId, from: GrobId, axis: Axis) -> f64 {
        let (mut at, mut total) = (grob, 0.0);
        while at != from {
            let Some(parent) = self.grobs.parent(at, axis) else {
                return total - self.coordinate(from, at, axis);
            };
            total += self.offset(at, axis);
            at = parent;
        }
        total
    }

    /// `grob`'s extent on `axis`.
    pub fn extent(&mut self, grob: GrobId, axis: Axis) -> Interval {
        let key = Symbol::new(match axis {
            Axis::X => "X-extent",
            Axis::Y => "Y-extent",
        });
        if self.grobs.is_dead(grob) {
            Interval::EMPTY
        } else if self.grobs.get(grob, key).is_some() {
            self.property(grob, key).and_then(|value| value.interval()).unwrap_or(Interval::EMPTY)
        } else {
            self.stencil(grob).map_or(Interval::EMPTY, |stencil| stencil.extent(axis))
        }
    }

    /// The paper column `item` is in.
    pub fn column(&self, item: GrobId) -> GrobId {
        let mut at = item;
        while !self.grobs.has_interface(at, "paper-column-interface") {
            at = self.grobs.parent(at, Axis::X).expect("an item hangs from its column");
        }
        at
    }

    /// Where `item`'s column falls in the system, as an index into a `break-visibility`.
    pub(crate) fn place(&self, item: GrobId) -> usize {
        let column = Some(self.column(item));
        if column == self.grobs.bound(self.system, Side::Left) {
            2
        } else if column == self.grobs.bound(self.system, Side::Right) {
            0
        } else {
            1
        }
    }

    /// Kills each item that its `break-visibility` hides where its column falls, then each
    /// column left with nothing alive in it.
    fn kill_hidden(&mut self) {
        let key = Symbol::new("break-visibility");
        for grob in self.grobs.ids() {
            if self.grobs.get(grob, key).is_some()
                && let Some(Value::Vector(visible)) = self.property(grob, key)
                && visible[self.place(grob)] == Value::Bool(false)
            {
                self.grobs.kill(grob);
            }
        }
        let ends = [Side::Left, Side::Right].map(|side| self.grobs.bound(self.system, side));
        for column in self.grobs.ids() {
            if self.grobs.has_interface(column, "paper-column-interface")
                && !ends.contains(&Some(column))
                && self.array(column, "elements").iter().all(|&grob| self.grobs.is_dead(grob))
            {
                self.grobs.kill(column);
            }
        }
    }

    /// Has `grob`'s parent on `axis` place its children.
    fn parent_positioning(&mut self, grob: GrobId, axis: Axis) -> Value {
        if let Some(parent) = self.grobs.parent(grob, axis) {
            self.property(parent, Symbol::new("positioning-done"));
        }
        Value::Inexact(0.0)
    }

    fn programming_error(&mut self, message: String) {
        self.diagnostics.push_unplaced(Severity::Error, format!("programming error: {message}"));
    }
}
