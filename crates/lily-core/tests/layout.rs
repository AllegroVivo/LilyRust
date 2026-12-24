//! Layout (D33). Each M1 fixture's `.layout.txt` is what LilyPond 2.24.4 printed with
//! `tools/oracle/layout.ily`: each live grob's offset from its column, the system and its
//! staff, and its extents. So is `spacing`'s, for the spacing rules the others don't reach.
//! We lay the fixtures out with the metrics LilyPond used, from
//! `tests/fixtures/emmentaler.txt`, and compare within 0.001 staff spaces. With Bravura's
//! metrics the `Engraving` is a snapshot. Each fixture's `.stencils.txt` is what each grob
//! draws, from the same probe, and is compared in the same way (D34).
//! `python tools/oracle/regen.py` rewrites the fixtures.

use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;
use std::sync::LazyLock;

use lily_core::{
    Axis, ContextId, Engraving, GrobId, GrobKind, Grobs, Interval, Layout, Metrics, Moment, Part,
    Rational, Source, Stencil, Symbol, Translation, Translator, Typesetter, engrave, lower,
    smufl_name, translate,
};
use lily_font::{BBox, EngravingDefaults, Font, Point};
use lily_syntax::{Builtins, Diagnostics, Severity, SourceMap, parse};

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../../tests/fixtures/", $name, ".ly")),
            include_str!(concat!("../../../tests/fixtures/", $name, ".layout.txt")),
            include_str!(concat!("../../../tests/fixtures/", $name, ".stencils.txt")),
        )
    };
}

const FIXTURES: &[(&str, &str, &str, &str)] = &[
    fixture!("m1"),
    fixture!("dots"),
    fixture!("stems"),
    fixture!("rests"),
    fixture!("time-3-4"),
    fixture!("time-2-2"),
    fixture!("spacing"),
];

/// A field of a probe line: a number, an extent, or `None` for an empty extent.
type Field = (String, Option<Vec<f64>>);
/// A probe line's label and fields.
type Fields = (String, Vec<Field>);

/// LilyPond's `line-thickness`, which its line weights are counted in.
const LINE_THICKNESS: f64 = 0.1;

/// The metrics LilyPond used, under SMuFL's names.
struct Emmentaler {
    boxes: Vec<(&'static str, BBox)>,
    anchors: Vec<(&'static str, &'static str, Point)>,
    defaults: EngravingDefaults,
}

impl Metrics for Emmentaler {
    fn bbox(&self, glyph: &str) -> Option<BBox> {
        self.boxes.iter().find(|(name, _)| *name == glyph).map(|&(_, bbox)| bbox)
    }

    fn anchor(&self, glyph: &str, anchor: &str) -> Option<Point> {
        self.anchors.iter().find(|&&(name, a, _)| name == glyph && a == anchor).map(|a| a.2)
    }

    fn engraving_defaults(&self) -> &EngravingDefaults {
        &self.defaults
    }
}

static EMMENTALER: LazyLock<Emmentaler> =
    LazyLock::new(|| emmentaler(include_str!("../../../tests/fixtures/emmentaler.txt")));

fn number(word: &str) -> f64 {
    word.trim_matches(['[', ']', '(', ')']).parse().unwrap_or_else(|_| panic!("{word} is a number"))
}

fn smufl(name: &str) -> &'static str {
    smufl_name(name).unwrap_or_else(|| panic!("{name} has a SMuFL name"))
}

/// Reads the table `regen.py` writes. A stem attachment, in LilyPond's halves of the head
/// from its centre, becomes the anchor SMuFL would give. LilyPond's line weights, in
/// multiples of `line-thickness`, become engraving defaults.
fn emmentaler(text: &str) -> Emmentaler {
    let lines: Vec<Vec<&str>> =
        text.lines().map(|line| line.split_whitespace().collect()).collect();
    let mut boxes = Vec::new();
    for words in &lines {
        if let ["glyph", name, "X", left, right, "Y", bottom, top] = words[..] {
            let sw = Point { x: number(left), y: number(bottom) };
            let ne = Point { x: number(right), y: number(top) };
            boxes.push((smufl(name), BBox { sw, ne }));
        }
    }
    let defaults = EngravingDefaults::default();
    let mut metrics = Emmentaler { boxes, anchors: Vec::new(), defaults };
    let width = |glyph| metrics.bbox(glyph).map(|bbox| bbox.ne.x - bbox.sw.x).expect("a glyph");
    let black = width("noteheadBlack");
    let mut defaults = EngravingDefaults {
        staff_line_thickness: Some(LINE_THICKNESS),
        ..Default::default()
    };
    let mut anchors = Vec::new();
    for words in &lines {
        let weight = |word| Some(number(word) * LINE_THICKNESS);
        match words[..] {
            ["glyph", ..] => {},
            ["attach", name, direction, along, across] => {
                let glyph = smufl(name);
                let bbox = metrics.bbox(glyph).expect("a glyph");
                let half_x = (bbox.ne.x - bbox.sw.x) / 2.0;
                let half_y = (bbox.ne.y - bbox.sw.y) / 2.0;
                let x = bbox.sw.x + half_x + number(along) * half_x;
                let y = bbox.sw.y + half_y + number(across) * half_y;
                let anchor = if direction == "up" { "stemUpSE" } else { "stemDownNW" };
                anchors.push((glyph, anchor, Point { x, y }));
            },
            ["setting", "System", "line-thickness", value] => {
                assert_eq!(number(value), LINE_THICKNESS);
            },
            ["setting", "Stem", "thickness", value] => defaults.stem_thickness = weight(value),
            ["setting", "BarLine", "hair-thickness", value] => {
                defaults.thin_barline_thickness = weight(value);
            },
            ["setting", "BarLine", "thick-thickness", value] => {
                defaults.thick_barline_thickness = weight(value);
            },
            ["setting", "BarLine", "kern", value] => defaults.barline_separation = weight(value),
            ["setting", "LedgerLineSpanner", "length-fraction", value] => {
                defaults.leger_line_extension = Some(number(value) * black);
            },
            ["setting", "LedgerLineSpanner", "minimum-length-fraction", _] => {},
            ["setting", "StaffSymbol", "ledger-line-thickness", lines, ".", spaces] => {
                let thickness = number(lines) * LINE_THICKNESS + number(spaces);
                defaults.leger_line_thickness = Some(thickness);
            },
            _ => panic!("emmentaler.txt has an unknown line: {}", words.join(" ")),
        }
    }
    metrics.anchors = anchors;
    metrics.defaults = defaults;
    metrics
}

/// Notes each grob as the Score sees it made, to name it as the probe does.
struct Made {
    made: Rc<RefCell<Vec<(GrobId, Moment)>>>,
    score: bool,
}

impl Translator for Made {
    fn acknowledges(&self) -> &'static [&'static str] {
        if self.score { &["grob-interface"] } else { &[] }
    }

    fn initialize(&mut self, cx: &mut Translation, context: ContextId) {
        self.score = cx.name(context) == Symbol::new("Score");
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        grob: GrobId,
        _: &str,
        _: Source,
    ) {
        self.made.borrow_mut().push((grob, cx.now()));
    }
}

/// `<name>@<moment>`, with `#1`, `#2`... in the order they were made when that names
/// several.
fn labels(made: &[(GrobId, Moment)], grobs: &Grobs) -> Vec<(GrobId, String)> {
    made.iter().map(|&(grob, now)| {
        let name = grobs.def(grob).name;
        let same: Vec<_> = made.iter()
            .filter(|&&(other, then)| grobs.def(other).name == name && then == now)
            .collect();
        let mut label = format!("{name}@{:?}", now.main());
        if same.len() > 1 {
            let k = same.iter().position(|&&(other, _)| other == grob).expect("itself");
            write!(label, "#{}", k + 1).unwrap();
        }
        (grob, label)
    }).collect()
}

fn format_number(x: f64) -> String {
    format!("{:.4}", if x.abs() < 0.00005 { 0.0 } else { x })
}

fn format_extent(extent: Interval) -> String {
    if extent.is_empty() {
        "empty".into()
    } else {
        format!("[{} {}]", format_number(extent.start), format_number(extent.end))
    }
}

/// What the probe prints for `grob`. The VerticalAlignment's Y extent waits for vertical
/// spacing.
fn line(ts: &mut Typesetter<'_>, grob: GrobId, label: &str, staff: GrobId) -> String {
    let (name, kind) = (ts.grobs().def(grob).name, ts.grobs().def(grob).kind);
    let mut out = label.to_string();
    if kind == GrobKind::Item {
        let column = ts.column(grob);
        write!(out, " col {}", format_number(ts.coordinate(grob, column, Axis::X))).unwrap();
    }
    let system = ts.system();
    write!(out, " sys {}", format_number(ts.coordinate(grob, system, Axis::X))).unwrap();
    let mut parent = Some(grob);
    while let Some(at) = parent.filter(|&at| at != staff) {
        parent = ts.grobs().parent(at, Axis::Y);
    }
    if parent.is_some() {
        write!(out, " staff {}", format_number(ts.coordinate(grob, staff, Axis::Y))).unwrap();
    }
    let mut extent = |axis| match name {
        // Its extents are left unset, so the probe reads its stencil's.
        "LedgerLineSpanner" => ts.stencil(grob).map_or(Interval::EMPTY, |s| s.extent(axis)),
        _ => ts.extent(grob, axis),
    };
    write!(out, " X {}", format_extent(extent(Axis::X))).unwrap();
    if name != "VerticalAlignment" {
        write!(out, " Y {}", format_extent(extent(Axis::Y))).unwrap();
    }
    out + "\n"
}

/// Translates the score in `text`, with `metrics` for its layout, and gives its grobs and
/// their labels to `lay_out`, which must not find a problem.
fn laid_out<T>(
    text: &str,
    metrics: &'static dyn Metrics,
    lay_out: impl FnOnce(Grobs, &Layout, &mut Diagnostics, &[(GrobId, String)], &SourceMap) -> T,
) -> T {
    let made = Rc::new(RefCell::new(Vec::new()));
    let mut layout = Layout::default();
    layout.set_metrics(metrics);
    let shared = made.clone();
    layout.add_translator(Symbol::new("Made"), move || {
        Box::new(Made { made: shared.clone(), score: false })
    });
    let score = layout.context_mut(Symbol::new("Score")).expect("a built-in context");
    score.consists.push(Symbol::new("Made"));
    let mut sources = SourceMap::default();
    let id = sources.add("test.ly", text);
    let mut diagnostics = Diagnostics::default();
    let parse = parse(sources.file(id), &mut Builtins::default(), &mut diagnostics);
    let music = lower(&parse, &mut diagnostics);
    let grobs = translate(&music[0], &layout, &mut diagnostics).expect("grobs");
    let labels = labels(&made.borrow(), &grobs);
    let result = lay_out(grobs, &layout, &mut diagnostics, &labels, &sources);
    assert_eq!(diagnostics.render(&sources), "");
    result
}

/// Each live grob's line, as the probe prints them, sorted.
fn probed(text: &str) -> String {
    laid_out(text, &*EMMENTALER, |grobs, layout, diagnostics, labels, _| {
        let staff = grobs.ids().find(|&grob| grobs.def(grob).name == "VerticalAxisGroup")
            .expect("a staff");
        let mut ts = Typesetter::new(grobs, layout, diagnostics);
        let mut lines = Vec::new();
        for (grob, label) in labels {
            if !ts.grobs().is_dead(*grob) {
                lines.push(line(&mut ts, *grob, label, staff));
            }
        }
        lines.sort();
        lines.concat()
    })
}

fn label(labels: &[(GrobId, String)], id: GrobId) -> &str {
    labels.iter().find(|(grob, _)| *grob == id).map_or("System", |(_, label)| label)
}

/// Prints all of `engraving` but its stencils. A span is printed as where it starts,
/// `line:column`.
fn print(engraving: &Engraving, labels: &[(GrobId, String)], sources: &SourceMap) -> String {
    let label = |id| label(labels, id);
    let [x, y] = engraving.extent.map(format_extent);
    let mut out = format!("system X {x} Y {y}\nstaff lines {:?}\n", engraving.staff_lines);
    for column in &engraving.columns {
        let x = format_number(column.x);
        writeln!(out, "column {} when {:?} x {x}", label(column.id), column.when.main()).unwrap();
    }
    let mut grobs: Vec<String> = engraving.grobs.iter().map(|grob| {
        assert!(label(grob.id).starts_with(grob.name), "{} is {}", label(grob.id), grob.name);
        let ([at_x, at_y], [x, y]) =
            (grob.at.map(format_number), grob.extent.map(format_extent));
        let from = grob.span.map_or(String::new(), |span| {
            let start = sources.file(span.file).line_col(span.start);
            format!(" from {}:{}", start.line, start.col)
        });
        format!("{} at {at_x} {at_y} X {x} Y {y}{from}\n", label(grob.id))
    }).collect();
    grobs.sort();
    out + &grobs.concat()
}

fn fields(line: &str) -> Fields {
    let mut words = line.split_whitespace();
    let label = words.next().expect("a label").to_string();
    let mut fields = Vec::new();
    while let Some(key) = words.next() {
        let value = match words.next().expect("a value") {
            "empty" => None,
            word if word.starts_with('[') => {
                Some(vec![number(word), number(words.next().expect("an end"))])
            },
            word => Some(vec![number(word)]),
        };
        fields.push((key.to_string(), value));
    }
    (label, fields)
}

/// LilyPond's line with what `line` prints of ours.
fn lilyponds(line: &str) -> Fields {
    let (label, mut fields) = fields(line);
    fields.retain(|(key, _)| key != "Y" || !label.starts_with("VerticalAlignment@"));
    (label, fields)
}

/// Whether the fields match, each number within 0.001.
fn close(ours: &[Field], theirs: &[Field]) -> bool {
    let near = |x: &[f64], y: &[f64]| {
        x.len() == y.len() && x.iter().zip(y).all(|(x, y)| (x - y).abs() <= 0.001)
    };
    ours.len() == theirs.len() && ours.iter().zip(theirs).all(|((a, x), (b, y))| {
        a == b && match (x, y) {
            (Some(x), Some(y)) => near(x, y),
            (x, y) => x == y,
        }
    })
}

#[test]
fn layout_matches_lilypond_with_its_metrics() {
    let mut out = String::new();
    for &(name, text, lilypond, _) in FIXTURES {
        let ours = probed(text);
        let ours: Vec<_> = ours.lines().map(fields).collect();
        let theirs: Vec<_> = lilypond.lines().map(lilyponds).collect();
        for (label, fields) in &theirs {
            match ours.iter().find(|(ours, _)| ours == label) {
                None => writeln!(out, "{name}: {label} is missing").unwrap(),
                Some((_, ours)) if !close(ours, fields) => {
                    let lines = format!("  ours     {ours:?}\n  LilyPond {fields:?}");
                    writeln!(out, "{name}: {label}\n{lines}").unwrap();
                },
                Some(_) => {},
            }
        }
        for (label, _) in &ours {
            if !theirs.iter().any(|(theirs, _)| theirs == label) {
                writeln!(out, "{name}: {label} is alive, but not in LilyPond's").unwrap();
            }
        }
    }
    assert!(out.is_empty(), "{out}");
}

#[test]
fn layout_with_bravura() {
    for &(name, text, ..) in FIXTURES {
        let engraving =
            laid_out(text, Font::bravura(), |grobs, layout, diagnostics, labels, sources| {
                print(&engrave(grobs, layout, diagnostics), labels, sources)
            });
        insta::assert_snapshot!(format!("bravura_{name}"), engraving);
    }
}

/// A glyph's SMuFL name and where it is, or `box`, its extents and its blot.
type Shape = (&'static str, Vec<f64>);

fn shapes(stencil: &Stencil) -> Vec<Shape> {
    stencil.parts().iter().map(|part| match *part {
        Part::Glyph { name, at } => (name, at.to_vec()),
        Part::Box { extent: [x, y], blot } => ("box", vec![x.start, x.end, y.start, y.end, blot]),
    }).collect()
}

/// A shape the probe printed. LilyPond's staff lines have round ends, so a line covers the
/// same area as a box with round corners.
fn lilyponds_shape(line: &str) -> Shape {
    match line.split_whitespace().collect::<Vec<_>>()[..] {
        ["glyph", name, x, y] => (smufl(name), vec![number(x), number(y)]),
        ["box", "X", left, right, "Y", bottom, top, "blot", blot] => {
            ("box", [left, right, bottom, top, blot].map(number).to_vec())
        },
        ["line", "X", left, right, "Y", bottom, top, "thickness", thickness] => {
            let [left, right, bottom, top, thickness] =
                [left, right, bottom, top, thickness].map(number);
            let half = thickness / 2.0;
            ("box", vec![left - half, right + half, bottom - half, top + half, thickness])
        },
        _ => panic!("the probe printed an unknown shape: {line}"),
    }
}

#[test]
fn drawings_match_lilypond_with_its_metrics() {
    let mut out = String::new();
    for &(name, text, _, lilypond) in FIXTURES {
        let ours = laid_out(text, &*EMMENTALER, |grobs, layout, diagnostics, labels, _| {
            let grobs = engrave(grobs, layout, diagnostics).grobs;
            grobs.into_iter().filter_map(|grob| {
                Some((label(labels, grob.id).to_string(), shapes(&grob.stencil?)))
            }).collect::<Vec<_>>()
        });
        let theirs: Vec<_> =
            lilypond.lines().map(|line| line.split_once(' ').expect("a label")).collect();
        let mut layers = Vec::new();
        for (label, shapes) in &ours {
            let mut left = shapes.clone();
            for (_, line) in theirs.iter().filter(|(theirs, _)| theirs == label) {
                if let Some(layer) = line.strip_prefix("layer ") {
                    layers.push(number(layer));
                    continue;
                }
                let (kind, at) = lilyponds_shape(line);
                let same = left.iter().position(|(ours, x)| {
                    *ours == kind && x.iter().zip(&at).all(|(x, y)| (x - y).abs() <= 0.001)
                });
                match same {
                    Some(i) => drop(left.remove(i)),
                    None => writeln!(out, "{name}: {label} has no {kind} {at:?}").unwrap(),
                }
            }
            for (kind, at) in left {
                writeln!(out, "{name}: {label} has {kind} {at:?}, not in LilyPond's").unwrap();
            }
        }
        for (label, line) in &theirs {
            if line.starts_with("layer") && !ours.iter().any(|(ours, _)| ours == label) {
                writeln!(out, "{name}: {label} draws nothing").unwrap();
            }
        }
        assert!(layers.is_sorted(), "{name} is drawn out of order: {layers:?}");
    }
    assert!(out.is_empty(), "{out}");
}

/// From a note head in the drawing, an editor can find the note in the source (D10).
#[test]
fn drawn_note_heads_lead_to_their_notes() {
    let text = "{ c'4 a'2. }";
    let notes = laid_out(text, Font::bravura(), |grobs, layout, diagnostics, _, _| {
        let grobs = engrave(grobs, layout, diagnostics).grobs;
        grobs.into_iter().filter(|grob| grob.name == "NoteHead").map(|grob| {
            let span = grob.span.expect("a place in the source");
            let note = &text[span.start as usize..span.end as usize];
            (shapes(&grob.stencil.expect("a drawing"))[0].0, note)
        }).collect::<Vec<_>>()
    });
    assert_eq!(notes, [("noteheadBlack", "c'4"), ("noteheadHalf", "a'2.")]);
}

/// From anything drawn, an editor can find its text, unless nobody wrote it (D35). An
/// engraver that forgets where its grobs come from fails here.
#[test]
fn everything_drawn_leads_to_its_text() {
    let commands = [("Clef", r"\clef"), ("BarLine", r"\bar"), ("TimeSignature", r"\time")];
    let unwritten = ["StaffSymbol", "LedgerLineSpanner"];
    for &(name, text, ..) in FIXTURES {
        let grobs = laid_out(text, Font::bravura(), |grobs, layout, diagnostics, _, _| {
            engrave(grobs, layout, diagnostics).grobs
        });
        let mut found = Vec::new();
        for grob in grobs.into_iter().filter(|grob| grob.stencil.is_some()) {
            let from = grob.span.map(|span| &text[span.start as usize..span.end as usize]);
            let place = format!("{name}: {} from {from:?}", grob.name);
            if let Some(&(_, command)) = commands.iter().find(|(kind, _)| *kind == grob.name) {
                assert!(from.is_none_or(|from| from.starts_with(command)), "{place}");
                found.extend(from.map(|_| command));
            } else if unwritten.contains(&grob.name) {
                assert!(from.is_none(), "{place}");
            } else {
                assert!(from.is_some_and(|from| !from.starts_with('\\')), "{place}");
            }
        }
        for (_, command) in commands {
            let drawn = found.iter().filter(|&&found| found == command).count();
            assert_eq!(drawn, text.matches(command).count(), "{name}: {command}");
        }
    }
}

/// Music we can't draw yet is a warning, once for each kind, so that a wrong score is
/// never silent (D36). Each case goes when its feature arrives.
#[test]
fn music_that_is_not_drawn_yet_is_a_warning() {
    let mut out = String::new();
    for text in [
        "{ c'4 d'2. }",
        "{ c'4 cis' ees' c'8 fis' }",
        r"{ r4 c'4 c'16 c'8 }",
        r#"{ c'4 \clef "treble_8" c'4 \clef "treble^15" c'2 }"#,
        "<< { c''4 } { c'4 } { c'4 } >>",
    ] {
        let mut sources = SourceMap::default();
        let id = sources.add("test.ly", text);
        let mut diagnostics = Diagnostics::default();
        let parse = parse(sources.file(id), &mut Builtins::default(), &mut diagnostics);
        let music = lower(&parse, &mut diagnostics);
        let layout = Layout::default();
        let grobs = translate(&music[0], &layout, &mut diagnostics).expect("grobs");
        engrave(grobs, &layout, &mut diagnostics);
        writeln!(out, "{text}").unwrap();
        for diagnostic in diagnostics.all() {
            assert_eq!(diagnostic.severity, Severity::Warning);
            let from = diagnostic.span.map_or("-", |s| &text[s.start as usize..s.end as usize]);
            writeln!(out, "    {from}: {}", diagnostic.message).unwrap();
        }
    }
    insta::assert_snapshot!(out, @r#"
    { c'4 d'2. }
    { c'4 cis' ees' c'8 fis' }
        cis': accidentals aren't drawn yet
        c'8: flags and beams aren't drawn yet
    { r4 c'4 c'16 c'8 }
        c'16: flags and beams aren't drawn yet
    { c'4 \clef "treble_8" c'4 \clef "treble^15" c'2 }
        \clef "treble_8": clef modifier numbers aren't drawn yet
    << { c''4 } { c'4 } { c'4 } >>
        -: staves are drawn overlapping for now
    "#);
}

/// Spacing rules that no fixture reaches: how far LilyPond puts a moment's first column
/// from the one before it.
#[test]
fn gaps_match_lilypond() {
    let quarters = "b'4 b' b' b' b' b' b' b'";
    let cases = [
        // Two measures' shortest notes tie, and the shorter sets the spacing.
        ("{ b'4 b' b' b' b'4*1/2 b' b' b' b'4 b' b'1 }", (9, 8), 2.5042),
        // One measure of three doesn't, and its short notes get less room.
        ("{ b'4 b' b' b' b'4*1/2 b' b'4 b' b' b' b' b' b' }", (9, 8), 2.1042),
        // A whole note has no stem to correct for.
        ("{ c'4 g'1*3/4 }", (1, 4), 3.0022),
        // Nothing passes over a bar line.
        ("{ b'2. e1 b'4 }", (1, 1), 2.462),
        // Notes far enough apart in height may overlap.
        (&format!("{{ {quarters} b'4*1/64 c'4*1/64 b'4*31/32 b' b' b' }}"), (513, 256), 0.9538),
        (&format!("{{ {quarters} b'4*1/64 b'4*1/64 b'4*31/32 b' b' b' }}"), (513, 256), 1.8042),
        // LilyPond has 1.7743 here, since it follows the curves of the heads.
        (&format!("{{ {quarters} e''4*1/64 b'4*1/64 b'4*31/32 b' b' b' }}"), (513, 256), 1.8042),
        // A time signature keeps more room after it than a note does.
        ("{ s4 b'4 s2 b'1 }", (1, 4), 10.498),
    ];
    for (text, (num, den), lilypond) in cases {
        let columns = laid_out(text, &*EMMENTALER, |grobs, layout, diagnostics, _, _| {
            engrave(grobs, layout, diagnostics).columns
        });
        let when = Moment::new(Rational::new(num, den));
        let at = columns.iter().position(|column| column.when == when).expect("a column");
        let gap = columns[at].x - columns[at - 1].x;
        assert!((gap - lilypond).abs() <= 0.001, "{text}: {gap}, not {lilypond}");
    }
}

/// An editor lays out on a worker thread and sends the result to its window (D10).
#[test]
fn an_engraving_can_change_threads() {
    fn sent<T: Send + 'static>() {}
    sent::<Engraving>();
}
