use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::LazyLock;

use lily_font::{BBox, EngravingDefaults, Font, Point};
use lily_syntax::{Diagnostics, Severity};

use super::{Interval, Metrics, Part, Stencil, Typesetter};
use crate::{Axis, Duration, GrobId, Grobs, Layout, Music, Procedure, Rational, Symbol, Value};

/// Grobs with the System that every layout has.
fn grobs() -> Grobs {
    let mut grobs = Grobs::default();
    grobs.add("System");
    grobs
}

/// Works out `X-offset` by reading it.
static SELFISH: Procedure = Procedure::grob("selfish", |ts, grob| {
    ts.property(grob, Symbol::new("X-offset")).unwrap_or(Value::Bool(false))
});

#[test]
fn a_callback_that_needs_itself_is_a_programming_error() {
    let mut grobs = grobs();
    let stem = grobs.add("Stem");
    grobs.set(stem, Symbol::new("X-offset"), Value::Procedure(&SELFISH));
    let (layout, mut diagnostics) = (Layout::default(), Diagnostics::default());
    let mut ts = Typesetter::new(grobs, &layout, &mut diagnostics);
    assert_eq!(ts.property(stem, Symbol::new("X-offset")), Some(Value::Bool(false)));
    let [diagnostic] = diagnostics.all() else {
        panic!("one diagnostic: {:?}", diagnostics.all());
    };
    assert_eq!(diagnostic.severity, Severity::Error);
    let message = "programming error: cyclic dependency: Stem's X-offset needs itself";
    assert_eq!(diagnostic.message, message);
}

/// A font with no glyphs.
struct Blank(EngravingDefaults);

impl Metrics for Blank {
    fn bbox(&self, _: &str) -> Option<BBox> {
        None
    }

    fn anchor(&self, _: &str, _: &str) -> Option<Point> {
        None
    }

    fn engraving_defaults(&self) -> &EngravingDefaults {
        &self.0
    }
}

static BLANK: LazyLock<Blank> = LazyLock::new(|| Blank(EngravingDefaults::default()));

#[test]
fn a_glyph_the_font_lacks_is_a_warning_and_draws_nothing() {
    let mut grobs = grobs();
    let dots = grobs.add("Dots");
    let mut layout = Layout::default();
    layout.set_metrics(&*BLANK);
    let mut diagnostics = Diagnostics::default();
    let mut ts = Typesetter::new(grobs, &layout, &mut diagnostics);
    assert!(ts.stencil(dots).expect("a stencil").parts().is_empty());
    let [diagnostic] = diagnostics.all() else {
        panic!("one diagnostic: {:?}", diagnostics.all());
    };
    assert_eq!(diagnostic.severity, Severity::Warning);
    assert_eq!(diagnostic.message, "the music font has no glyph for dots.dot");
}

#[test]
fn everything_in_a_scaled_stencil_is_scaled() {
    let line = Stencil::round_box(Interval::new(1.0, 2.0), Interval::new(-2.0, 2.0), 0.5);
    let bbox = BBox { sw: Point { x: 0.0, y: 0.0 }, ne: Point { x: 3.0, y: 1.0 } };
    let glyph = Stencil::glyph("noteheadBlack", bbox).translated(Axis::X, 4.0);
    let half = line.combined(glyph).scaled(0.5);
    assert_eq!(half.extent(Axis::X), Interval::new(0.5, 3.5));
    assert_eq!(half.extent(Axis::Y), Interval::new(-1.0, 1.0));
    let extent = [Interval::new(0.5, 1.0), Interval::new(-1.0, 1.0)];
    assert_eq!(half.parts(), [
        Part::Box { extent, blot: 0.25 },
        Part::Glyph { name: "noteheadBlack", at: [2.0, 0.0], size: 0.5 },
    ]);
}

/// As LilyPond 2.24 draws them: the second dot two dot widths after the first. Bravura's
/// dot is 0.4 wide.
#[test]
fn double_dots_are_two_dot_widths_apart() {
    let mut grobs = grobs();
    let note = Music::new(Symbol::new("NoteEvent"), None);
    let duration = Duration::new(2, 2, Rational::ONE).expect("a duration");
    note.set(Symbol::new("duration"), Value::Duration(duration));
    let dots = grobs.add("Dots");
    grobs.set(dots, Symbol::new("cause"), Value::Music(note));
    let (layout, mut diagnostics) = (Layout::default(), Diagnostics::default());
    let mut ts = Typesetter::new(grobs, &layout, &mut diagnostics);
    let x = ts.extent(dots, Axis::X);
    assert!(x.start == 0.0 && (x.end - 1.2).abs() < 1e-9, "{x:?}");
}

/// The tip of a quarter's stem, in staff spaces, for a head at `position` with the stem
/// forced to `direction`.
fn tip(position: i64, direction: i64) -> f64 {
    let mut grobs = grobs();
    let head = grobs.add("NoteHead");
    let stem = grobs.add("Stem");
    let exact = |n: i64| Value::Exact(Rational::from(n));
    grobs.set(head, Symbol::new("staff-position"), exact(position));
    grobs.set_object(head, Symbol::new("stem"), stem);
    grobs.push_object(stem, Symbol::new("note-heads"), head);
    grobs.set(stem, Symbol::new("duration-log"), exact(2));
    grobs.set(stem, Symbol::new("direction"), exact(direction));
    let (layout, mut diagnostics) = (Layout::default(), Diagnostics::default());
    let mut ts = Typesetter::new(grobs, &layout, &mut diagnostics);
    let y = ts.extent(stem, Axis::Y);
    if direction > 0 { y.end } else { y.start }
}

/// A stem pointing away from the middle line is shorter, the more so the farther its head
/// is from the line, down to a staff space less. These are LilyPond 2.24's tips.
#[test]
fn stems_away_from_the_middle_line_are_shorter() {
    let cases: [(i64, i64, f64); 5] =
        [(0, 1, 3.3333), (1, 1, 3.6667), (3, 1, 4.3333), (-1, -1, -3.6667), (-6, -1, -5.5)];
    for (position, direction, lilypond) in cases {
        let tip = tip(position, direction);
        assert!((tip - lilypond).abs() < 0.001, "{position} {direction}: {tip}");
    }
}

/// A ledger line reaches the font's `legerLineExtension` past a black note head on each
/// side: 0.4 staff spaces in Bravura, whose black head is 1.18 wide.
#[test]
fn ledger_lines_reach_the_fonts_extension_past_the_head() {
    let mut grobs = grobs();
    let system = grobs.ids().next().expect("the System");
    let staff = grobs.add("StaffSymbol");
    let spanner = grobs.add("LedgerLineSpanner");
    let head = grobs.add("NoteHead");
    for grob in [staff, spanner, head] {
        grobs.set_parent(grob, Axis::X, system);
    }
    grobs.set(head, Symbol::new("staff-position"), Value::Exact(Rational::from(-6)));
    grobs.set_object(spanner, Symbol::new("staff-symbol"), staff);
    grobs.push_object(spanner, Symbol::new("note-heads"), head);
    let (layout, mut diagnostics) = (Layout::default(), Diagnostics::default());
    let mut ts = Typesetter::new(grobs, &layout, &mut diagnostics);
    let x = ts.stencil(spanner).expect("a stencil").extent(Axis::X);
    assert!((x.start + 0.4).abs() < 1e-9 && (x.end - 1.58).abs() < 1e-9, "{x:?}");
}

/// 3/4 in Bravura, whose 3 is narrower than its 4. The stencil's own extent is the 4's, so
/// it can't show where the 3 went.
#[test]
fn time_signature_digits_are_centred_on_each_other() {
    let mut grobs = grobs();
    let column = grobs.add("NonMusicalPaperColumn");
    let time = grobs.add("TimeSignature");
    grobs.add_element(column, time, &[Axis::X]);
    let exact = |n: i64| Value::Exact(Rational::from(n));
    grobs.set(time, Symbol::new("fraction"), Value::pair(exact(3), exact(4)));
    let (layout, mut diagnostics) = (Layout::default(), Diagnostics::default());
    let mut ts = Typesetter::new(grobs, &layout, &mut diagnostics);
    let stencil = ts.stencil(time).expect("a stencil");
    let middles: Vec<f64> = stencil.parts().iter().map(|part| match part {
        Part::Glyph { name, at, .. } => {
            let bbox = Font::bravura().bbox(name).expect("a digit");
            at[0] + (bbox.sw.x + bbox.ne.x) / 2.0
        },
        Part::Box { .. } => panic!("a time signature is glyphs"),
    }).collect();
    let [three, four] = middles[..] else {
        panic!("two digits: {middles:?}");
    };
    assert!((three - four).abs() < 1e-9, "{middles:?}");
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = r#"no grob property is called "stem-spacing-convention""#)]
fn an_unknown_property_panics() {
    let mut grobs = Grobs::default();
    let stem = grobs.add("Stem");
    grobs.get(stem, Symbol::new("stem-spacing-convention"));
}

#[test]
#[cfg(debug_assertions)]
fn every_property_access_checks_the_name() {
    let accesses: [fn(&mut Grobs, GrobId, Symbol); 6] = [
        |grobs, grob, key| drop(grobs.get(grob, key).cloned()),
        |grobs, grob, key| grobs.set(grob, key, Value::Bool(true)),
        |grobs, grob, key| grobs.set_default(grob, key, Value::Bool(true)),
        |grobs, grob, key| drop(grobs.object(grob, key).cloned()),
        |grobs, grob, key| grobs.set_object(grob, key, grob),
        |grobs, grob, key| grobs.push_object(grob, key, grob),
    ];
    for (i, access) in accesses.into_iter().enumerate() {
        let panics = |key: &str| {
            let mut grobs = Grobs::default();
            let stem = grobs.add("Stem");
            let access = AssertUnwindSafe(|| access(&mut grobs, stem, Symbol::new(key)));
            catch_unwind(access).is_err()
        };
        assert!(!panics("stem"), "access {i} knows `stem`");
        assert!(panics("stme"), "access {i} doesn't check the name");
    }
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = r#"no grob has an interface called "paper-ccolumn-interface""#)]
fn an_unknown_interface_panics() {
    let mut grobs = Grobs::default();
    let stem = grobs.add("Stem");
    grobs.has_interface(stem, "paper-ccolumn-interface");
}
