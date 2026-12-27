//! Gives every grob a position, an extent, and a stencil.
//!
//! Layout runs after translation. [`engrave`] makes a [`Typesetter`] to kill hidden items
//! and place the columns. It then reads every live grob into an [`Engraving`] for a
//! backend to draw.
//!
//! Everything else is worked out on demand. A grob property can hold a [`Procedure`] that
//! runs the first time layout reads the property. Its result then replaces it. Most of the
//! submodules hold the procedures for one kind of grob, and `grob/defs.rs` defines which
//! properties the procedures fill in.
//!
//! Distances are in staff spaces and y points up. The exceptions are properties that
//! utilize LilyPond's units:
//! - `staff-position` and a stem's `length` are in half staff spaces.
//! - Line weights such as `thickness` are in multiples of [`LINE_THICKNESS`].
//!
//! See D33 (layout) and D34 (stencils) in `docs/decisions.md`.

pub(crate) mod accidental;
pub(crate) mod axis_group;
pub(crate) mod bar;
pub(crate) mod break_align;
pub(crate) mod clef;
pub(crate) mod clef_modifier;
pub(crate) mod dot_column;
pub(crate) mod dots;
mod engraving;
pub(crate) mod flag;
pub(crate) mod key;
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

/// LilyPond's `line-thickness` in staff spaces. Line weight properties are multiples of it.
pub(crate) const LINE_THICKNESS: f64 = 0.1;

/// An `X-offset` that has the grob's X parent place its children.
pub(crate) static X_PARENT_POSITIONING: Procedure =
    Procedure::grob("ly:grob::x-parent-positioning", |ts, grob| {
        ts.parent_positioning(grob, Axis::X)
    });

/// A `Y-offset` that has the grob's Y parent place its children.
pub(crate) static Y_PARENT_POSITIONING: Procedure =
    Procedure::grob("ly:grob::y-parent-positioning", |ts, grob| {
        ts.parent_positioning(grob, Axis::Y)
    });

/// A `Y-offset` worked out from the grob's `staff-position`.
pub(crate) static STAFF_POSITION: Procedure =
    Procedure::grob("ly:staff-symbol-referencer::callback", staff_position);

/// Converts `staff-position` from half staff spaces to staff spaces. A grob without one goes
/// on the middle line.
fn staff_position(ts: &mut Typesetter<'_>, grob: GrobId) -> Value {
    Value::Inexact(ts.number(grob, "staff-position").unwrap_or(0.0) / 2.0)
}

/// How LilyPond's glyph names write a duration log. A quarter's 2 is `2` and a breve's -1 is
/// `M1`.
fn log_name(log: i8) -> String {
    log.to_string().replace('-', "M")
}

/// Works out the properties, positions, and extents of a score's grobs.
///
/// Reading a property can run the procedure it holds. That's why methods that look like
/// getters take `&mut self`. Procedures are given the typesetter so that they can read
/// other properties in turn.
pub struct Typesetter<'a> {
    grobs: Grobs,
    /// Where the music font's metrics come from.
    layout: &'a Layout,
    diagnostics: &'a mut Diagnostics,
    /// The System grob. Final positions are counted from it.
    system: GrobId,
    /// The properties being worked out now. Reading one of them again is a cyclic dependency.
    pending: Vec<(GrobId, Symbol)>,
}

impl<'a> Typesetter<'a> {
    /// Kills the hidden items in `grobs` and places the columns.
    ///
    /// # Panics
    ///
    /// If `grobs` has no System. `translate` should always make one.
    pub fn new(grobs: Grobs, layout: &'a Layout, diagnostics: &'a mut Diagnostics) -> Self {
        let system = grobs.ids().find(|&grob| grobs.def(grob).name == "System")
            .expect("translate makes a System");
        let mut ts = Typesetter { grobs, layout, diagnostics, system, pending: Vec::new() };
        ts.kill_hidden();
        spacing::place_columns(&mut ts);
        ts
    }

    /// The grobs with everything worked out so far.
    pub fn grobs(&self) -> &Grobs {
        &self.grobs
    }

    /// The System grob.
    pub fn system(&self) -> GrobId {
        self.system
    }

    /// The music font's metrics.
    pub(crate) fn metrics(&self) -> &'static dyn Metrics {
        self.layout.metrics()
    }

    /// The value of `key` on `grob`, or `None` if it has none.
    ///
    /// If the value is a layout procedure, this runs it and stores the result in its place.
    /// A procedure that ends up reading its own property is a cyclic dependency. The inner
    /// read reports a programming error and gives `None`.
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

    /// The value of `key` on `grob`, or `None` if it isn't a number.
    pub(crate) fn number(&mut self, grob: GrobId, key: &str) -> Option<f64> {
        self.property(grob, Symbol::new(key))?.number()
    }

    /// The grob `grob` points to as `key`, or `None` if there isn't one or it's an array.
    pub(crate) fn object(&self, grob: GrobId, key: &str) -> Option<GrobId> {
        match self.grobs.object(grob, Symbol::new(key))? {
            &Object::Grob(target) => Some(target),
            Object::Array(_) => None,
        }
    }

    /// The grobs `grob` points to as the array `key`. Empty if there's no such array.
    pub(crate) fn array(&self, grob: GrobId, key: &str) -> Vec<GrobId> {
        match self.grobs.object(grob, Symbol::new(key)) {
            Some(Object::Array(targets)) => targets.clone(),
            _ => Vec::new(),
        }
    }

    /// What `grob` draws, or `None` if it has no stencil.
    pub fn stencil(&mut self, grob: GrobId) -> Option<Rc<Stencil>> {
        match self.property(grob, Symbol::new("stencil"))? {
            Value::Stencil(stencil) => Some(stencil),
            _ => None,
        }
    }

    /// A stencil of the glyph LilyPond calls `name`.
    ///
    /// Warns and gives an empty stencil if [`smufl_name`] or the font doesn't have it.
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

    /// The line weight that `weight` picks from the font's engraving defaults.
    ///
    /// The result is a multiple of [`LINE_THICKNESS`]. So is `fallback`, the weight for
    /// fonts that don't give one.
    pub(crate) fn line_weight(
        &self,
        weight: fn(&EngravingDefaults) -> Option<f64>,
        fallback: f64,
    ) -> Value {
        let weight = weight(self.metrics().engraving_defaults());
        Value::Inexact(weight.map_or(fallback, |weight| weight / LINE_THICKNESS))
    }

    /// `grob`'s offset from its parent on `axis`.
    ///
    /// This is its `X-offset` or `Y-offset` plus its translation. The property has to be
    /// read first because reading it can make the parent translate `grob`.
    pub fn offset(&mut self, grob: GrobId, axis: Axis) -> f64 {
        let key = match axis {
            Axis::X => "X-offset",
            Axis::Y => "Y-offset",
        };
        self.number(grob, key).unwrap_or(0.0) + self.grobs.translation(grob, axis)
    }

    /// How far `grob` is from `from` on `axis` in staff spaces.
    ///
    /// The result is positive if `grob` is to the right of `from` or above it. Neither has
    /// to hang from the other, but both must hang from some common grob on `axis`. If they
    /// don't, this recurses until the stack overflows.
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

    /// `grob`'s extent on `axis`, or an empty one if it's dead or draws nothing.
    ///
    /// The extent is counted from `grob`'s own position. It comes from `X-extent` or
    /// `Y-extent` if `grob` has that property, or else from its stencil.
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

    /// The union of the extents of `group`'s live elements, or an empty one if there are none.
    ///
    /// The extent is counted from `group`'s own position.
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

    /// The paper column `item` is in. A column is in itself.
    ///
    /// # Panics
    ///
    /// If `item` doesn't hang from a column on the X axis.
    pub fn column(&self, item: GrobId) -> GrobId {
        let mut at = item;
        while !self.grobs.has_interface(at, "paper-column-interface") {
            at = self.grobs.parent(at, Axis::X).expect("an item hangs from its column");
        }
        at
    }

    /// The index into a `break-visibility` for where `item`'s column falls in the system.
    ///
    /// It's 0 at the end of the line, 1 in the middle, and 2 at the start.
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

    /// Kills each item that its `break-visibility` hides where its column falls. Then kills
    /// each column with nothing alive in it. The columns at the ends of the system stay.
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

    /// Has `grob`'s parent on `axis` place its children by reading its `positioning-done`.
    ///
    /// The result is always 0 because the parent moves `grob` by translating it.
    fn parent_positioning(&mut self, grob: GrobId, axis: Axis) -> Value {
        if let Some(parent) = self.grobs.parent(grob, axis) {
            self.property(parent, Symbol::new("positioning-done"));
        }
        Value::Inexact(0.0)
    }

    /// Warns about a problem with the score or the font that layout can work around.
    pub(crate) fn warning(&mut self, message: String) {
        self.diagnostics.push_unplaced(Severity::Warning, message);
    }

    /// Reports a mistake in how grobs are defined or laid out.
    fn programming_error(&mut self, message: String) {
        self.diagnostics.push_unplaced(Severity::Error, format!("programming error: {message}"));
    }
}
