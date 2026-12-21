//! The font (D32). Values pinned by hand come from Bravura 1.482's `Bravura.json`.

use std::fmt::Write;

use lily_font::{BBox, EngravingDefaults, Font, FontError, Glyph, PathCommand, Point};

const OTF: &[u8] = include_bytes!("../fonts/Bravura.otf");

/// The glyphs the M1 file and its fixtures draw (D14).
const M1: &[&str] = &[
    "noteheadBlack",
    "noteheadHalf",
    "noteheadWhole",
    "gClef",
    "timeSigCommon",
    "timeSigCutCommon",
    "timeSig3",
    "timeSig4",
    "restWhole",
    "restHalf",
    "restQuarter",
    "augmentationDot",
];

fn point(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn glyph(name: &str) -> &'static Glyph {
    Font::bravura().glyph(name).unwrap_or_else(|| panic!("Bravura has {name}"))
}

#[test]
fn bravura() {
    let font = Font::bravura();
    assert_eq!(font.name(), "Bravura");
    assert_eq!(font.units_per_staff_space(), 250.0);
    // SMuFL's 2,940 glyphs and Bravura's 528 optional ones, less the one in both.
    assert_eq!(font.glyphs().count(), 2940 + 528 - 1);
    assert!(std::ptr::eq(font, Font::bravura()));
}

#[test]
fn shared_across_threads() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Font>();
}

#[test]
fn pinned_by_hand() {
    let head = glyph("noteheadBlack");
    assert_eq!(head.code_point, '\u{E0A4}');
    assert_eq!(head.bbox, Some(BBox { sw: point(0.0, -0.5), ne: point(1.18, 0.5) }));
    assert_eq!(head.advance_width, Some(1.18));
    assert_eq!(head.anchor("stemUpSE"), Some(point(1.18, 0.168)));
    assert_eq!(head.anchor("stemDownNW"), Some(point(0.0, -0.168)));
    assert_eq!(head.anchor("noSuchAnchor"), None);
    let clef = glyph("gClef");
    assert_eq!(clef.code_point, '\u{E050}');
    assert_eq!(clef.bbox, Some(BBox { sw: point(0.0, -2.632), ne: point(2.684, 4.392) }));
    assert!(clef.anchors.is_empty());
    let dot = glyph("augmentationDot");
    assert_eq!(dot.bbox, Some(BBox { sw: point(0.0, -0.2), ne: point(0.4, 0.2) }));
}

#[test]
fn m1_glyphs() {
    let mut out = String::new();
    for &name in M1 {
        let glyph = glyph(name);
        let bbox = glyph.bbox.expect("an M1 glyph has a box");
        let advance = glyph.advance_width.expect("an M1 glyph has an advance width");
        let (sw, ne) = (bbox.sw, bbox.ne);
        let code_point = u32::from(glyph.code_point);
        let corners = format!("({}, {}) to ({}, {})", sw.x, sw.y, ne.x, ne.y);
        writeln!(out, "{name} U+{code_point:04X} {corners} advance {advance}").unwrap();
        for (anchor, at) in &glyph.anchors {
            writeln!(out, "  {anchor} ({}, {})", at.x, at.y).unwrap();
        }
    }
    insta::assert_snapshot!(out, @"
    noteheadBlack U+E0A4 (0, -0.5) to (1.18, 0.5) advance 1.18
      cutOutNW (0.208, 0.3)
      cutOutSE (0.94, -0.296)
      splitStemDownNE (0.968, -0.248)
      splitStemDownNW (0.12, -0.416)
      splitStemUpSE (1.092, 0.392)
      splitStemUpSW (0.312, 0.356)
      stemDownNW (0, -0.168)
      stemUpSE (1.18, 0.168)
    noteheadHalf U+E0A3 (0, -0.5) to (1.18, 0.5) advance 1.18
      cutOutNW (0.204, 0.296)
      cutOutSE (0.98, -0.3)
      splitStemDownNE (0.956, -0.3)
      splitStemDownNW (0.128, -0.428)
      splitStemUpSE (1.108, 0.372)
      splitStemUpSW (0.328, 0.38)
      stemDownNW (0, -0.168)
      stemUpSE (1.18, 0.168)
    noteheadWhole U+E0A2 (0, -0.5) to (1.688, 0.5) advance 1.688
      cutOutNW (0.172, 0.332)
      cutOutSE (1.532, -0.364)
    gClef U+E050 (0, -2.632) to (2.684, 4.392) advance 2.684
    timeSigCommon U+E08A (0.02, -0.996) to (1.696, 1.004) advance 1.696
    timeSigCutCommon U+E08B (0, -1.436) to (1.672, 1.444) advance 1.668
    timeSig3 U+E083 (0.08, -1.004) to (1.604, 0.996) advance 1.684
    timeSig4 U+E084 (0.08, -1) to (1.8, 1.004) advance 1.88
    restWhole U+E4E3 (0, -0.54) to (1.128, 0.036) advance 1.132
    restHalf U+E4E4 (0, -0.008) to (1.128, 0.568) advance 1.132
    restQuarter U+E4E5 (0.004, -1.5) to (1.08, 1.492) advance 1.08
    augmentationDot U+E1E7 (0, -0.2) to (0.4, 0.2) advance 0.4
    ");
}

#[test]
fn engraving_defaults() {
    let expected = EngravingDefaults {
        arrow_shaft_thickness: Some(0.16),
        barline_separation: Some(0.4),
        beam_spacing: Some(0.25),
        beam_thickness: Some(0.5),
        bracket_thickness: Some(0.5),
        dashed_barline_dash_length: Some(0.5),
        dashed_barline_gap_length: Some(0.25),
        dashed_barline_thickness: Some(0.16),
        h_bar_thickness: Some(1.0),
        hairpin_thickness: Some(0.16),
        leger_line_extension: Some(0.4),
        leger_line_thickness: Some(0.16),
        lyric_line_thickness: Some(0.16),
        octave_line_thickness: Some(0.16),
        pedal_line_thickness: Some(0.16),
        repeat_barline_dot_separation: Some(0.16),
        repeat_ending_line_thickness: Some(0.16),
        slur_endpoint_thickness: Some(0.1),
        slur_midpoint_thickness: Some(0.22),
        staff_line_thickness: Some(0.13),
        stem_thickness: Some(0.12),
        sub_bracket_thickness: Some(0.16),
        text_enclosure_thickness: Some(0.16),
        text_font_family: ["Academico", "Century Schoolbook", "Edwin", "serif"]
            .map(String::from)
            .into(),
        thick_barline_thickness: Some(0.5),
        thin_barline_thickness: Some(0.16),
        thin_thick_barline_separation: Some(0.4),
        tie_endpoint_thickness: Some(0.1),
        tie_midpoint_thickness: Some(0.22),
        tuplet_bracket_thickness: Some(0.16),
    };
    assert_eq!(Font::bravura().engraving_defaults(), &expected);
}

#[test]
fn optional_glyphs() {
    let small = glyph("noteheadBlackSmall");
    assert_eq!(small.code_point, '\u{F46A}');
    assert!(small.bbox.is_some() && small.advance_width.is_some());
    assert!(small.anchor("stemUpSE").is_some());
    // Bravura lists its ligatures among its optional glyphs too.
    assert_eq!(glyph("gClef2Above").code_point, '\u{F551}');
    // SMuFL gives this name to U+E4D7, but Bravura's metadata describes its own U+F42C.
    assert_eq!(glyph("caesuraSingleStroke").code_point, '\u{F42C}');
}

#[test]
fn missing() {
    let font = Font::bravura();
    assert!(font.glyph("noSuchGlyph").is_none());
    assert!(font.outline("noSuchGlyph").is_none());
    let control = glyph("controlBeginBeam");
    assert_eq!(control.bbox, None);
    assert_eq!(font.outline("controlBeginBeam"), Some(vec![]));
}

#[test]
fn metadata_can_be_sparse() {
    let font = Font::parse(OTF, r#"{"fontName": "Sparse"}"#).unwrap();
    assert_eq!(font.name(), "Sparse");
    let head = font.glyph("noteheadBlack").unwrap();
    assert_eq!((head.code_point, head.bbox, head.advance_width), ('\u{E0A4}', None, None));
    assert!(head.anchors.is_empty());
    assert_eq!(font.engraving_defaults(), &EngravingDefaults::default());
    assert_eq!(font.outline("noteheadBlack"), Font::bravura().outline("noteheadBlack"));
}

#[test]
fn load_errors() {
    let metadata = |text: &str| Font::parse(OTF, text).err();
    let entry = |section: &str, entry: &str| {
        metadata(&format!(r#"{{"fontName": "X", "{section}": {{{entry}}}}}"#))
    };
    let invalid = |message: &str| Some(FontError::Metadata(message.into()));

    assert!(matches!(Font::parse(b"not a font", r#"{"fontName": "X"}"#), Err(FontError::Otf(_))));
    let json = FontError::Json { line: 1, column: 14, message: "expected a value" };
    assert_eq!(metadata(r#"{"fontName": }"#), Some(json));
    assert_eq!(metadata("{}"), invalid("no fontName"));
    assert_eq!(metadata(r#"{"fontName": 1}"#), invalid("no fontName"));
    let not_an_object = invalid("glyphBBoxes isn't an object");
    assert_eq!(metadata(r#"{"fontName": "X", "glyphBBoxes": []}"#), not_an_object);

    let boxes = invalid("glyphBBoxes has a bad entry for noteheadBlack");
    assert_eq!(entry("glyphBBoxes", r#""noteheadBlack": {"bBoxSW": [0, 0]}"#), boxes);
    let one_number = r#""noteheadBlack": {"bBoxSW": [0, 0], "bBoxNE": [1]}"#;
    assert_eq!(entry("glyphBBoxes", one_number), boxes);
    let widths = invalid("glyphAdvanceWidths has a bad entry for noteheadBlack");
    assert_eq!(entry("glyphAdvanceWidths", r#""noteheadBlack": "wide""#), widths);
    let anchors = invalid("glyphsWithAnchors has a bad entry for noteheadBlack");
    assert_eq!(entry("glyphsWithAnchors", r#""noteheadBlack": []"#), anchors);
    assert_eq!(entry("glyphsWithAnchors", r#""noteheadBlack": {"stemUpSE": [1, "2"]}"#), anchors);
    let optional = invalid("optionalGlyphs has a bad entry for extra");
    assert_eq!(entry("optionalGlyphs", r#""extra": {"codepoint": "E000"}"#), optional);
    assert_eq!(entry("optionalGlyphs", r#""extra": {"codepoint": "U+D800"}"#), optional);
    assert_eq!(entry("optionalGlyphs", r#""extra": {}"#), optional);
    let defaults = |key: &str| invalid(&format!("engravingDefaults has a bad entry for {key}"));
    assert_eq!(entry("engravingDefaults", r#""stemThickness": "thin""#), defaults("stemThickness"));
    let family = defaults("textFontFamily");
    assert_eq!(entry("engravingDefaults", r#""textFontFamily": "serif""#), family);
    assert_eq!(entry("engravingDefaults", r#""textFontFamily": [1]"#), family);

    // What isn't read can't be wrong: entries for glyphs the font lacks, and keys SMuFL
    // doesn't have.
    assert_eq!(entry("glyphBBoxes", r#""noSuchGlyph": 1"#), None);
    assert_eq!(entry("engravingDefaults", r#""futureThickness": "?""#), None);
}

#[test]
fn error_messages() {
    let json = FontError::Json { line: 2, column: 7, message: "expected ':'" };
    assert_eq!(json.to_string(), "the metadata isn't JSON, at 2:7: expected ':'");
    let metadata = FontError::Metadata("no fontName".into());
    assert_eq!(metadata.to_string(), "unexpected font metadata: no fontName");
    let Err(otf) = Font::parse(b"not a font", "{}") else { panic!("not a font") };
    assert!(otf.to_string().starts_with("can't read the font file: "), "{otf}");
}

/// An outline as SVG path data, in font units.
fn path(outline: &[PathCommand]) -> String {
    let commands = outline.iter().map(|command| match *command {
        PathCommand::MoveTo(x, y) => format!("M {x} {y}"),
        PathCommand::LineTo(x, y) => format!("L {x} {y}"),
        PathCommand::QuadTo(x1, y1, x, y) => format!("Q {x1} {y1} {x} {y}"),
        PathCommand::CurveTo(x1, y1, x2, y2, x, y) => format!("C {x1} {y1} {x2} {y2} {x} {y}"),
        PathCommand::Close => "Z".into(),
    });
    commands.collect::<Vec<_>>().join("\n")
}

#[test]
fn notehead_outline() {
    let outline = Font::bravura().outline("noteheadBlack").unwrap();
    insta::assert_snapshot!(path(&outline), @"
    M 97 -125
    C 186 -125 295 -43 295 42
    C 295 93 255 125 198 125
    C 88 125 0 44 0 -42
    C 0 -94 43 -125 97 -125
    Z
    ");
}

/// The extent of some points, in staff spaces.
#[derive(Default)]
struct Extent(Option<BBox>);

impl Extent {
    fn add(&mut self, x: f32, y: f32) {
        let scale = Font::bravura().units_per_staff_space();
        let at = point(f64::from(x) / scale, f64::from(y) / scale);
        let bbox = self.0.get_or_insert(BBox { sw: at, ne: at });
        bbox.sw = point(bbox.sw.x.min(at.x), bbox.sw.y.min(at.y));
        bbox.ne = point(bbox.ne.x.max(at.x), bbox.ne.y.max(at.y));
    }
}

/// Whether `inner` is inside `outer`, give or take `slack`.
fn inside(inner: BBox, outer: BBox, slack: f64) -> bool {
    inner.sw.x >= outer.sw.x - slack
        && inner.sw.y >= outer.sw.y - slack
        && inner.ne.x <= outer.ne.x + slack
        && inner.ne.y <= outer.ne.y + slack
}

/// The outline's points on the curve lie in the metadata's box, which lies in the box of
/// all its points, control points too. That holds only if the em is 4 staff spaces.
#[test]
fn outlines_fit_their_boxes() {
    let font = Font::bravura();
    // The metadata rounds to thousandths of a staff space.
    let slack = 0.001;
    let mut checked = 0;
    for (name, glyph) in font.glyphs() {
        let (mut on_curve, mut all) = (Extent::default(), Extent::default());
        for command in font.outline(name).unwrap() {
            let (control, end) = match command {
                PathCommand::MoveTo(x, y) | PathCommand::LineTo(x, y) => (vec![], Some((x, y))),
                PathCommand::QuadTo(x1, y1, x, y) => (vec![(x1, y1)], Some((x, y))),
                PathCommand::CurveTo(x1, y1, x2, y2, x, y) => {
                    (vec![(x1, y1), (x2, y2)], Some((x, y)))
                }
                PathCommand::Close => (vec![], None),
            };
            for (x, y) in control {
                all.add(x, y);
            }
            if let Some((x, y)) = end {
                on_curve.add(x, y);
                all.add(x, y);
            }
        }
        let (Some(bbox), Some(on_curve), Some(all)) = (glyph.bbox, on_curve.0, all.0) else {
            continue;
        };
        assert!(inside(on_curve, bbox, slack), "{name}: {on_curve:?} isn't in {bbox:?}");
        assert!(inside(bbox, all, slack), "{name}: {bbox:?} isn't in {all:?}");
        checked += 1;
    }
    assert!(checked > 3000, "{checked} glyphs checked");
}
