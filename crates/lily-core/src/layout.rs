//! Gives every grob a position, an extent, and a stencil.
//!
//! Layout runs after translation. [`engrave`] makes a [`Typesetter`], which kills hidden
//! items and places the columns, then reads every live grob into an [`Engraving`] for a
//! backend to draw.
//!
//! Everything else is worked out on demand. A grob property can hold a [`Procedure`],
//! which runs the first time layout reads the property, and its result replaces it. The
//! submodules hold these procedures, mostly one module for each kind of grob, and
//! `grob/defs.rs` defines which properties the procedures fill in.
//!
//! Distances are in staff spaces, with y pointing up, except where a property utilizes
//! LilyPond's units:
//! - `staff-position` and a stem's `length` are in half staff spaces.
//! - Line weights such as `thickness` are in multiples of [`LINE_THICKNESS`].
//!
//! See D33 (layout) and D34 (stencils) in `docs/decisions.md`.

pub(crate) mod axis_group;
pub(crate) mod bar;
pub(crate) mod break_align;
pub(crate) mod clef;
pub(crate) mod clef_modifier;
pub(crate) mod dot_column;
pub(crate) mod dots;
mod engraving;
pub(crate) mod ledger_line;
mod metrics;
pub(crate) mod noteheads;
pub(crate) mod rest;
pub(crate) mod spacing;
pub(crate) mod staff_symbol;
pub(crate) mod stem;
mod stencil;
pub(crate) mod timesignature;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use lily_font::EngravingDefaults;
use lily_syntax::{Diagnostics, Severity};

pub use engraving::{Engraving, PlacedColumn, PlacedGrob, engrave};
pub use metrics::{Metrics, smufl_name};
pub use stencil::{Interval, Part, Stencil};

use crate::value::Call;
use crate::{Axis, GrobId, Grobs, Layout, Object, Procedure, Side, Symbol, Value};

pub(crate) const LINE_THICKNESS: f64 = 0.1;

pub(crate) static X_PARENT_POSITIONING: Procedure =
    Procedure::grob("ly:grob::x-parent-positioning", |ts, grob| {
        ts.parent_positioning(grob, Axis::X)
    });

pub(crate) static Y_PARENT_POSITIONING: Procedure =
    Procedure::grob("ly:grob::y-parent-positioning", |ts, grob| {
        ts.parent_positioning(grob, Axis::Y)
    });

pub(crate) static STAFF_POSITION: Procedure =
    Procedure::grob("ly:staff-symbol-referencer::callback", staff_position);

fn staff_position(ts: &mut Typesetter<'_>, grob: GrobId) -> Value {
    Value::Inexact(ts.number(grob, "staff-position").unwrap_or(0.0) / 2.0)
}

fn log_name(log: i8) -> String {
    log.to_string().replace('-', "M")
}

pub struct Typesetter<'a> {
    grobs: Grobs,
    layout: &'a Layout,
    diagnostics: &'a mut Diagnostics,
    system: GrobId,
    pending: Vec<(GrobId, Symbol)>,
}

impl<'a> Typesetter<'a> {
    pub fn new(grobs: Grobs, layout: &'a Layout, diagnostics: &'a mut Diagnostics) -> Self {
        let system = grobs.ids().find(|&grob| grobs.def(grob).name == "System")
            .expect("translate makes a System");
        let mut ts = Typesetter { grobs, layout, diagnostics, system, pending: Vec::new() };
        ts.kill_hidden();
        spacing::place_columns(&mut ts);
        ts
    }

    pub fn grobs(&self) -> &Grobs {
        &self.grobs
    }

    pub fn system(&self) -> GrobId {
        self.system
    }

    pub(crate) fn metrics(&self) -> &'static dyn Metrics {
        self.layout.metrics()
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

    /// The grob `grob` points to as `key`.
    pub(crate) fn object(&self, grob: GrobId, key: &str) -> Option<GrobId> {
        match self.grobs.object(grob, Symbol::new(key))? {
            &Object::Grob(target) => Some(target),
            Object::Array(_) => None,
        }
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

    /// The glyph LilyPond calls `name`.
    pub(crate) fn glyph(&mut self, name: &str) -> Stencil {
        let smufl = smufl_name(name);
        match smufl.and_then(|smufl| Some((smufl, self.metrics().bbox(smufl)?))) {
            Some((smufl, bbox)) => Stencil::glyph(smufl, bbox),
            None => {
                self.warning(format!("the music font has no glyph for {name}"));
                Stencil::empty()
            },
        }
    }

    /// A line weight from the font's engraving defaults, in multiples of `line-thickness`.
    pub(crate) fn line_weight(
        &self,
        weight: fn(&EngravingDefaults) -> Option<f64>,
        fallback: f64,
    ) -> Value {
        let weight = weight(self.metrics().engraving_defaults());
        Value::Inexact(weight.map_or(fallback, |weight| weight / LINE_THICKNESS))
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

    /// The union of the extents of `group`'s live elements.
    pub(crate) fn elements_extent(&mut self, group: GrobId, axis: Axis) -> Interval {
        let mut extent = Interval::EMPTY;
        for element in self.array(group, "elements") {
            if !self.grobs.is_dead(element) {
                let at  = self.coordinate(element, group, axis);
                extent = extent.union(self.extent(element, axis).shifted(at));
            }
        }
        extent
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

    /// A problem with the score or the font, which layout can work around.
    pub(crate) fn warning(&mut self, message: String) {
        self.diagnostics.push_unplaced(Severity::Warning, message);
    }

    fn programming_error(&mut self, message: String) {
        self.diagnostics.push_unplaced(Severity::Error, format!("programming error: {message}"));
    }
}
