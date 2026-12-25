//! What layout reads from a music font and LilyPond's glyph names in SMuFL's terms.
//!
//! [`Metrics`] is a trait so that tests can lay music out with LilyPond's own glyph boxes
//! in place of Bravura's, and compare the positions with LilyPond's.
//!
//! See D33 in `docs/decisions.md`.

use lily_font::{BBox, EngravingDefaults, Font, Point};

/// What layout needs from a music font.
pub trait Metrics {
    /// `glyph`'s box, or `None` if the font hasn't got it.
    fn bbox(&self, glyph: &str) -> Option<BBox>;

    /// Where `glyph`'s `anchor` is, such as `stemUpSE`, if the font gives one.
    fn anchor(&self, glyph: &str, anchor: &str) -> Option<Point>;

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

/// The SMuFL name of the glyph that LilyPond's font calls `lilypond
pub fn smufl_name(lilypond: &str) -> Option<&'static str> {
    GLYPH_NAMES.iter().find(|&&(name, _)| name == lilypond).map(|&(_, smufl)| smufl)
}

const GLYPH_NAMES: &[(&str, &str)] = &[
    ("accidentals.doublesharp", "accidentalDoubleSharp"),
    ("accidentals.flat", "accidentalFlat"),
    ("accidentals.flatflat", "accidentalDoubleFlat"),
    ("accidentals.mirroredflat", "accidentalQuarterToneFlatStein"),
    ("accidentals.mirroredflat.flat", "accidentalThreeQuarterTonesFlatZimmermann"),
    ("accidentals.natural", "accidentalNatural"),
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
