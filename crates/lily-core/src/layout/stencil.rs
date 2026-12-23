use lily_font::BBox;

use crate::Axis;

/// An extent on one axis, in staff spaces.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Interval {
    pub start: f64,
    pub end: f64,
}

impl Interval {
    pub const EMPTY: Interval = Interval { start: f64::INFINITY, end: f64::NEG_INFINITY };

    pub fn new(start: f64, end: f64) -> Interval {
        Interval { start, end }
    }

    pub fn is_empty(self) -> bool {
        self.start > self.end
    }

    pub fn length(self) -> f64 {
        if self.is_empty() { 0.0 } else { self.end - self.start }
    }

    pub fn union(self, other: Interval) -> Interval {
        Interval { start: self.start.min(other.start), end: self.end.max(other.end) }
    }

    pub fn shifted(self, by: f64) -> Interval {
        Interval { start: self.start + by, end: self.end + by }
    }

    pub fn widened(self, by: Interval) -> Interval {
        Interval { start: self.start + by.start, end: self.end + by.end }
    }

    pub fn overlap(self, other: Interval) -> Interval {
        Interval { start: self.start.max(other.start), end: self.end.min(other.end) }
    }
}

/// What a grob draws
#[derive(Clone, Debug, PartialEq)]
pub struct Stencil {
    parts: Vec<Part>,
    extent: [Interval; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// The glyph SMuFL calls `name`, with its origin at `at`.
    Glyph { name: &'static str, at: [f64; 2] },
    /// A filled box, its corners rounded to a diameter of `blot`.
    Box { extent: [Interval; 2], blot: f64 },
}

impl Stencil {
    pub fn empty() -> Stencil {
        Stencil { parts: Vec::new(), extent: [Interval::EMPTY; 2] }
    }

    pub(crate) fn glyph(name: &'static str, bbox: BBox) -> Stencil {
        let extent = [Interval::new(bbox.sw.x, bbox.ne.x), Interval::new(bbox.sw.y, bbox.ne.y)];
        Stencil { parts: vec![Part::Glyph { name, at: [0.0; 2] }], extent }
    }

    pub fn round_box(x: Interval, y: Interval, blot: f64) -> Stencil {
        Stencil { parts: vec![Part::Box { extent: [x, y], blot }], extent: [x, y] }
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    pub fn extent(&self, axis: Axis) -> Interval {
        self.extent[axis as usize]
    }

    pub(crate) fn with_extent(mut self, axis: Axis, extent: Interval) -> Stencil {
        self.extent[axis as usize] = extent;
        self
    }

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

    pub fn combined(mut self, other: Stencil) -> Stencil {
        self.parts.extend(other.parts);
        for axis in 0..2 {
            self.extent[axis] = self.extent[axis].union(other.extent[axis]);
        }
        self
    }
}
