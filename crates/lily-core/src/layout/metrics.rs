//! What layout reads from a music font and LilyPond's glyph names in SMuFL's terms.
//!
//! [`Metrics`] is a trait so that tests can lay music out with LilyPond's own glyph boxes
//! in place of Bravura's and compare the positions with LilyPond's.
//!
//! See D33 in `docs/decisions.md`.

use lily_font::{BBox, EngravingDefaults, Font, Point};

/// What layout needs from a music font.
///
/// Glyphs go by their SMuFL names. Use [`smufl_name`] to get one from LilyPond's name.
/// Distances are in staff spaces at the font's normal size. Points are counted from the
/// glyph's origin with y pointing up.
pub trait Metrics {
    /// The box around `glyph`, or `None` if the font has no such glyph or gives no box for it.
    fn bbox(&self, glyph: &str) -> Option<BBox>;

    /// Where `glyph`'s `anchor` is, or `None` if the font doesn't give one.
    ///
    /// `anchor` is a SMuFL anchor name. `stemUpSE` is where an upward stem meets the right
    /// side of a note head and `stemDownNW` is where a downward one meets the left side.
    fn anchor(&self, glyph: &str, anchor: &str) -> Option<Point>;

    /// The line weights and separations the font recommends. Any of them can be missing.
    fn engraving_defaults(&self) -> &EngravingDefaults;
}

impl Metrics for Font {
    fn bbox(&self, glyph: &str) -> Option<BBox> {
        self.glyph(glyph)?.bbox
    }

    fn anchor(&self, glyph: &str, anchor: &str) -> Option<Point> {
        self.glyph(glyph)?.anchor(anchor)
    }

    fn engraving_defaults(&self) -> &EngravingDefaults {
        Font::engraving_defaults(self)
    }
}

/// The SMuFL name of the glyph that LilyPond's font calls `lilypond`.
///
/// `None` means that the name isn't in LilyRust's table. A name that is in the table can
/// still be missing from the font.
pub fn smufl_name(lilypond: &str) -> Option<&'static str> {
    GLYPH_NAMES.iter().find(|&&(name, _)| name == lilypond).map(|&(_, smufl)| smufl)
}

/// Each glyph LilyRust can use as `(LilyPond's name, SMuFL's name)`.
///
/// The number in a note head, rest or flag is its duration log. `M1` is -1 for a breve. The `u`
/// or `d` in a flag is the stem's direction.
///
/// `clefs.8` and `clefs.15` are LilyRust's own names. They're the small numbers on clefs that
/// LilyPond sets as text.
const GLYPH_NAMES: &[(&str, &str)] = &[
    ("accidentals.doublesharp", "accidentalDoubleSharp"),
    ("accidentals.flat", "accidentalFlat"),
    ("accidentals.flatflat", "accidentalDoubleFlat"),
    ("accidentals.leftparen", "accidentalParensLeft"),
    ("accidentals.mirroredflat", "accidentalQuarterToneFlatStein"),
    ("accidentals.mirroredflat.flat", "accidentalThreeQuarterTonesFlatZimmermann"),
    ("accidentals.natural", "accidentalNatural"),
    ("accidentals.rightparen", "accidentalParensRight"),
    ("accidentals.sharp", "accidentalSharp"),
    ("accidentals.sharp.slashslash.stem", "accidentalQuarterToneSharpStein"),
    ("accidentals.sharp.slashslash.stemstemstem", "accidentalThreeQuarterTonesSharpStein"),
    ("clefs.C", "cClef"),
    ("clefs.C_change", "cClefChange"),
    ("clefs.F", "fClef"),
    ("clefs.F_change", "fClefChange"),
    ("clefs.G", "gClef"),
    ("clefs.G_change", "gClefChange"),
    ("clefs.percussion", "unpitchedPercussionClef1"),
    ("clefs.8", "clef8"),
    ("clefs.15", "clef15"),
    ("dots.dot", "augmentationDot"),
    ("flags.d3", "flag8thDown"),
    ("flags.d4", "flag16thDown"),
    ("flags.d5", "flag32ndDown"),
    ("flags.d6", "flag64thDown"),
    ("flags.d7", "flag128thDown"),
    ("flags.d8", "flag256thDown"),
    ("flags.d9", "flag512thDown"),
    ("flags.d10", "flag1024thDown"),
    ("flags.u3", "flag8thUp"),
    ("flags.u4", "flag16thUp"),
    ("flags.u5", "flag32ndUp"),
    ("flags.u6", "flag64thUp"),
    ("flags.u7", "flag128thUp"),
    ("flags.u8", "flag256thUp"),
    ("flags.u9", "flag512thUp"),
    ("flags.u10", "flag1024thUp"),
    ("noteheads.sM1", "noteheadDoubleWhole"),
    ("noteheads.s0", "noteheadWhole"),
    ("noteheads.s1", "noteheadHalf"),
    ("noteheads.s2", "noteheadBlack"),
    ("rests.M1", "restDoubleWhole"),
    ("rests.0", "restWhole"),
    ("rests.1", "restHalf"),
    ("rests.2", "restQuarter"),
    ("rests.3", "rest8th"),
    ("rests.4", "rest16th"),
    ("rests.5", "rest32nd"),
    ("rests.6", "rest64th"),
    ("rests.7", "rest128th"),
    ("rests.8", "rest256th"),
    ("rests.9", "rest512th"),
    ("rests.10", "rest1024th"),
    ("timesig.C22", "timeSigCutCommon"),
    ("timesig.C44", "timeSigCommon"),
    ("zero", "timeSig0"),
    ("one", "timeSig1"),
    ("two", "timeSig2"),
    ("three", "timeSig3"),
    ("four", "timeSig4"),
    ("five", "timeSig5"),
    ("six", "timeSig6"),
    ("seven", "timeSig7"),
    ("eight", "timeSig8"),
    ("nine", "timeSig9"),
];
