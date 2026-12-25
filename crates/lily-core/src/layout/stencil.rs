//! What a grob draws as a flat list of glyphs and boxes with the room it takes up.
//!
//! Distances are in staff spaces. A grob's stencil is counted from the grob's own position
//! with y pointing up. Arrays of two hold X and then Y.
//!
//! See D34 in `docs/decisions.md`.

use lily_font::BBox;

use crate::Axis;

/// An extent on one axis in staff spaces.
///
/// It's empty if `start` is greater than `end`. An interval of length 0 isn't empty.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Interval {
    /// The left end on the X axis or the bottom on the Y axis.
    pub start: f64,
    /// The right end on the X axis or the top on the Y axis.
    pub end: f64,
}

impl Interval {
    /// The extent of something that takes no room. Its union with another interval is the
    /// other interval.
    ///
    /// Other intervals can be empty too, so check with [`is_empty`](Self::is_empty) and not
    /// with `==`.
    pub const EMPTY: Interval = Interval { start: f64::INFINITY, end: f64::NEG_INFINITY };

    /// The interval from `start` to `end`. It's empty if they're the wrong way around.
    pub fn new(start: f64, end: f64) -> Interval {
        Interval { start, end }
    }

    /// Whether `start` is greater than `end`.
    pub fn is_empty(self) -> bool {
        self.start > self.end
    }

    /// The point halfway between the ends. [`EMPTY`](Self::EMPTY) has none and gives NaN.
    pub fn center(self) -> f64 {
        (self.start + self.end) / 2.0
    }

    /// The distance between the ends, or 0 if the interval is empty.
    pub fn length(self) -> f64 {
        if self.is_empty() { 0.0 } else { self.end - self.start }
    }

    /// The smallest interval that covers both. Any gap between them is covered too.
    pub fn union(self, other: Interval) -> Interval {
        Interval { start: self.start.min(other.start), end: self.end.max(other.end) }
    }

    /// The interval moved by `by`. A positive `by` goes right or up.
    pub fn shifted(self, by: f64) -> Interval {
        Interval { start: self.start + by, end: self.end + by }
    }

    /// Both ends multiplied by `by`, so the interval grows or shrinks around 0 and not around
    /// its center. `by` should be positive.
    pub fn scaled(self, by: f64) -> Interval {
        Interval { start: self.start * by, end: self.end * by }
    }

    /// Adds each end of `by` to the same end of the interval.
    ///
    /// `by.start` has to be negative to widen the interval at its start.
    pub fn widened(self, by: Interval) -> Interval {
        Interval { start: self.start + by.start, end: self.end + by.end }
    }

    /// The part that's in both intervals. It's empty if they don't meet and has a length of 0
    /// if they only touch.
    pub fn overlap(self, other: Interval) -> Interval {
        Interval { start: self.start.max(other.start), end: self.end.min(other.end) }
    }
}

/// What a grob draws.
///
/// The methods that change a stencil take it by value and return the result so that they can
/// be chained.
#[derive(Clone, Debug, PartialEq)]
pub struct Stencil {
    /// In the order they're drawn.
    parts: Vec<Part>,
    /// The room the stencil takes up. It's the box around the parts unless
    /// [`with_extent`](Self::with_extent) has replaced it.
    extent: [Interval; 2],
}

/// One shape in a [`Stencil`].
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// The glyph SMuFL calls `name` with its origin at `at`. `size` is 1 for the font's normal
    /// size.
    Glyph { name: &'static str, at: [f64; 2], size: f64 },
    /// A filled box with its corners rounded to a diameter of `blot`. They're square if
    /// it's 0.
    Box { extent: [Interval; 2], blot: f64 },
}

impl Stencil {
    /// A stencil that draws nothing and takes no room.
    pub fn empty() -> Stencil {
        Stencil { parts: Vec::new(), extent: [Interval::EMPTY; 2] }
    }

    /// The glyph SMuFL calls `name` at its normal size with its origin at 0.
    ///
    /// `bbox` is the glyph's box in the font's metrics and becomes the stencil's extent.
    pub(crate) fn glyph(name: &'static str, bbox: BBox) -> Stencil {
        let extent = [Interval::new(bbox.sw.x, bbox.ne.x), Interval::new(bbox.sw.y, bbox.ne.y)];
        Stencil { parts: vec![Part::Glyph { name, at: [0.0; 2], size: 1.0 }], extent }
    }

    /// A filled box that covers `x` and `y`. `blot` is the diameter of its rounded corners.
    pub fn round_box(x: Interval, y: Interval, blot: f64) -> Stencil {
        Stencil { parts: vec![Part::Box { extent: [x, y], blot }], extent: [x, y] }
    }

    /// The shapes to draw in order. Later ones go on top.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// The room the stencil takes up on `axis`.
    pub fn extent(&self, axis: Axis) -> Interval {
        self.extent[axis as usize]
    }

    /// Replaces the extent on `axis` without changing what's drawn.
    ///
    /// The staff uses this to leave the round ends of its lines out of its extent.
    pub(crate) fn with_extent(mut self, axis: Axis, extent: Interval) -> Stencil {
        self.extent[axis as usize] = extent;
        self
    }

    /// Moves the stencil by `by` on `axis`. A positive `by` goes right or up.
    pub fn translated(mut self, axis: Axis, by: f64) -> Stencil {
        let axis = axis as usize;
        for part in &mut self.parts {
            match part {
                Part::Glyph { at, .. } => at[axis] += by,
                Part::Box { extent, .. } => extent[axis] = extent[axis].shifted(by),
            }
        }
        self.extent[axis] = self.extent[axis].shifted(by);
        self
    }

    /// Multiplies every size and position by `by`. The stencil grows or shrinks around its
    /// origin. `by` should be positive.
    pub(crate) fn scaled(mut self, by: f64) -> Stencil {
        for part in &mut self.parts {
            match part {
                Part::Glyph { at, size, .. } => {
                    *at = at.map(|x| x * by);
                    *size *= by;
                },
                Part::Box { extent, blot } => {
                    *extent = extent.map(|side| side.scaled(by));
                    *blot *= by;
                },
            }
        }
        self.extent = self.extent.map(|side| side.scaled(by));
        self
    }

    /// Draws `other` on top of this stencil. Neither one moves and the extent covers both.
    pub fn combined(mut self, other: Stencil) -> Stencil {
        self.parts.extend(other.parts);
        for axis in 0..2 {
            self.extent[axis] = self.extent[axis].union(other.extent[axis]);
        }
        self
    }
}
