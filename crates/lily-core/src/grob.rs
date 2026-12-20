use crate::{PropertyMap, Symbol, Value};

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
}

const GROB_DEFS: &[GrobDef] = &[
    GrobDef {
        name: "NonMusicalPaperColumn",
        kind: GrobKind::Item,
        interfaces: &[
            "paper-column-interface",
            "item-interface",
            "grob-interface",
            "axis-group-interface",
            "font-interface",
            "non-musical-paper-column-interface",
            "separation-item-interface",
            "spaceable-grob-interface",
        ],
    },
    GrobDef {
        name: "PaperColumn",
        kind: GrobKind::Item,
        interfaces: &[
            "paper-column-interface",
            "item-interface",
            "grob-interface",
            "axis-group-interface",
            "font-interface",
            "musical-paper-column-interface",
            "separation-item-interface",
            "spaceable-grob-interface",
        ],
    },
    GrobDef {
        name: "System",
        kind: GrobKind::Spanner,
        interfaces: &[
            "system-interface",
            "spanner-interface",
            "grob-interface",
            "axis-group-interface",
            "outside-staff-axis-group-interface",
        ],
    },
];

struct Grob {
    def: &'static GrobDef,
    parents: [Option<GrobId>; 2],
    bounds: [Option<GrobId>; 2],
    properties: PropertyMap,
}

#[derive(Default)]
pub struct Grobs {
    grobs: Vec<Grob>,
}

impl Grobs {
    /// Makes a grob of kind `name`.
    pub(crate) fn add(&mut self, name: &str) -> GrobId {
        let def = GROB_DEFS.iter().find(|def| def.name == name)
            .unwrap_or_else(|| panic!("no grob named {name}"));
        let properties = PropertyMap::default();
        self.grobs.push(Grob { def, parents: [None; 2], bounds: [None; 2], properties });
        GrobId(self.grobs.len() - 1)
    }

    pub fn def(&self, grob: GrobId) -> &'static GrobDef {
        self.grobs[grob.0].def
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

    pub fn set_bound(&mut self, spanner: GrobId, side: Side, column: GrobId) {
        let grob = &mut self.grobs[spanner.0];
        assert_eq!(grob.def.kind, GrobKind::Spanner, "{} has no bounds", grob.def.name);
        grob.bounds[side as usize] = Some(column)
    }

    pub fn properties(&self, grob: GrobId) -> impl Iterator<Item = (Symbol, &Value)> {
        self.grobs[grob.0].properties.iter()
    }

    pub fn set(&mut self, grob: GrobId, key: Symbol, value: Value) {
        self.grobs[grob.0].properties.set(key, value)
    }
}



