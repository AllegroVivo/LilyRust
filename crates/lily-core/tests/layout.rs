//! Layout (D33). Each M1 fixture's `.layout.txt` is what LilyPond 2.24.4 printed with
//! `tools/oracle/layout.ily`: each live grob's offset from its column, the system and its
//! staff, and its extents. So is `spacing`'s, for the spacing rules the others don't reach,
//! and so are the fixtures of what came after M1.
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
    PlacedColumn, Rational, Source, Stencil, Symbol, Translation, Translator, Typesetter, engrave,
    lower, smufl_name, translate,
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
    fixture!("clef-changes"),
    fixture!("short-rests"),
    fixture!("breves"),
    fixture!("bar-lines"),
    fixture!("key-clefs"),
    fixture!("key-changes"),
    fixture!("key-rare"),
    fixture!("pickup"),
    fixture!("measures"),
    fixture!("accidental-layout"),
    fixture!("flags"),
];

/// Where we differ from LilyPond on purpose, and by how much at most: a clef's number is next
/// to the clef's box, not its outline, and dashes are centred on the staff lines (D38).
/// Accidentals are placed by their boxes too, which only shows for some glyphs (D41).
const LOOSE: &[(&str, &str, f64)] = &[
    ("clef-changes", "ClefModifier@3/2", 0.005),
    ("clef-changes", "ClefModifier@4", 0.041),
    ("clef-changes", "VerticalAxisGroup@0", 0.041),
    ("bar-lines", "BarLine@9", 0.1),
    ("bar-lines", "BarLine@77/4", 0.1),
    ("accidental-layout", "Accidental@25/2", 0.018),
    ("accidental-layout", "Accidental@53/4", 0.048),
];

fn tolerance(fixture: &str, label: &str) -> f64 {
    let loose = LOOSE.iter().find(|&&(name, grob, _)| name == fixture && grob == label);
    loose.map_or(0.001, |&(.., by)| by + 0.0001)
}

/// A field of a probe line: a number, an extent, or `None` for an empty extent.
type Field = (String, Option<Vec<f64>>);
/// A probe line's label and fields.
type Fields = (String, Vec<Field>);

/// SMuFL has no such glyph. We draw the normal one, 0.8 times as large.
const SMALL_PERCUSSION: &str = "clefs.percussion_change";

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
///
/// LilyPond puts a flag's origin at the right side of its stem, 0.04 from the tip. SMuFL
/// counts from the left side, so the flags get anchors that say the same (D42).
fn emmentaler(text: &str) -> Emmentaler {
    let lines: Vec<Vec<&str>> =
        text.lines().map(|line| line.split_whitespace().collect()).collect();
    let stem = lines.iter().find_map(|words| match words[..] {
        ["setting", "Stem", "thickness", value] => Some(number(value) * LINE_THICKNESS),
        _ => None,
    }).expect("a stem");
    let mut boxes = Vec::new();
    for words in &lines {
        if let ["glyph", name, "X", left, right, "Y", bottom, top] = words[..]
            && name != SMALL_PERCUSSION
        {
            // LilyPond counts a flag's box from the middle of the stem, half a stem to the left
            // of where it draws the flag.
            let by = if name.starts_with("flags.") { stem / 2.0 } else { 0.0 };
            let sw = Point { x: number(left) - by, y: number(bottom) };
            let ne = Point { x: number(right) - by, y: number(top) };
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
            ["glyph", name, ..] if name.starts_with("flags.") => {
                anchors.push((smufl(name), "stemUpNW", Point { x: -stem, y: 0.04 }));
                anchors.push((smufl(name), "stemDownSW", Point { x: -stem, y: -0.04 }));
            },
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

/// What a line says. A DotColumn's X extent is left out: LilyPond works it out too early for
/// a rest's dots, and the Dots in it have their own. An AccidentalPlacement's is left out too.
/// Ours is empty, and the accidentals in it have their own.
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
        let groups = ["DotColumn@", "AccidentalPlacement@"];
        let is_group = groups.iter().any(|group| label.starts_with(group));
        if key != "X" || !is_group {
            fields.push((key.to_string(), value));
        }
    }
    (label, fields)
}

/// LilyPond's line with what `line` prints of ours.
fn lilyponds(line: &str) -> Fields {
    let (label, mut fields) = fields(line);
    fields.retain(|(key, _)| key != "Y" || !label.starts_with("VerticalAlignment@"));
    (label, fields)
}

/// Whether the fields match, each number within `by`.
fn close(ours: &[Field], theirs: &[Field], by: f64) -> bool {
    let near = |x: &[f64], y: &[f64]| {
        x.len() == y.len() && x.iter().zip(y).all(|(x, y)| (x - y).abs() <= by)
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
                Some((_, ours)) if !close(ours, fields, tolerance(name, label)) => {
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

/// A glyph's SMuFL name, where it is and its size, or `box`, its extents and its blot.
type Shape = (&'static str, Vec<f64>);

fn shapes(stencil: &Stencil) -> Vec<Shape> {
    stencil.parts().iter().map(|part| match *part {
        Part::Glyph { name, at: [x, y], size } => (name, vec![x, y, size]),
        Part::Box { extent: [x, y], blot } => ("box", vec![x.start, x.end, y.start, y.end, blot]),
    }).collect()
}

/// The shapes in a line the probe printed. LilyPond's staff lines and dashes have round
/// ends, so each covers the same area as a box with round corners.
fn lilyponds_shapes(line: &str) -> Vec<Shape> {
    let shape = match line.split_whitespace().collect::<Vec<_>>()[..] {
        ["glyph", SMALL_PERCUSSION, x, y] => {
            (smufl("clefs.percussion"), vec![number(x), number(y), 0.8])
        },
        ["glyph", name, x, y] => (smufl(name), vec![number(x), number(y), 1.0]),
        ["box", "X", left, right, "Y", bottom, top, "blot", blot] => {
            ("box", [left, right, bottom, top, blot].map(number).to_vec())
        },
        ["dashes", "X", x, _, "Y", bottom, top, "thickness", width, "on", on, "off", off, "phase", phase] => {
            let [x, bottom, top, width, on, off, phase] =
                [x, bottom, top, width, on, off, phase].map(number);
            let half = width / 2.0;
            let starts = (0..).map(|i| bottom - phase + f64::from(i) * (on + off));
            return starts.take_while(|&start| start < top).map(|start| {
                let (from, to) = (start.max(bottom), (start + on).min(top));
                ("box", vec![x - half, x + half, from - half, to + half, width])
            }).collect();
        },
        ["line", "X", left, right, "Y", bottom, top, "thickness", thickness] => {
            let [left, right, bottom, top, thickness] =
                [left, right, bottom, top, thickness].map(number);
            let half = thickness / 2.0;
            ("box", vec![left - half, right + half, bottom - half, top + half, thickness])
        },
        _ => panic!("the probe printed an unknown shape: {line}"),
    };
    vec![shape]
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
                let by = tolerance(name, label);
                for (kind, at) in lilyponds_shapes(line) {
                    let same = left.iter().position(|(ours, x)| {
                        *ours == kind && x.iter().zip(&at).all(|(x, y)| (x - y).abs() <= by)
                    });
                    match same {
                        Some(i) => drop(left.remove(i)),
                        None => writeln!(out, "{name}: {label} has no {kind} {at:?}").unwrap(),
                    }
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
    let commands = [
        ("Clef", r"\clef"),
        ("BarLine", r"\bar"),
        ("TimeSignature", r"\time"),
        ("KeySignature", r"\key"),
    ];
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
            } else if grob.name == "KeyCancellation" {
                assert!(from.is_some_and(|from| from.starts_with(r"\key")), "{place}");
            } else if grob.name == "ClefModifier" {
                assert!(from.is_some_and(|from| from.starts_with(r"\clef")), "{place}");
            } else if unwritten.contains(&grob.name) {
                assert!(from.is_none(), "{place}");
            } else {
                assert!(from.is_some_and(|from| !from.starts_with('\\')), "{place}");
            }
        }
        for (_, command) in commands {
            let drawn = found.iter().filter(|&&found| found == command).count();
            // `\bar ""` draws nothing, and neither does a key with no signs.
            let empty = [r#"\bar """#, r"\key c \major", r"\key a \minor", r"\key f \lydian"];
            let empty = empty.iter().filter(|empty| empty.starts_with(command));
            let undrawn: usize = empty.map(|empty| text.matches(empty).count()).sum();
            let written = text.matches(command).count() - undrawn;
            assert_eq!(drawn, written, "{name}: {command}");
        }
    }
}

/// A bar line we can't draw takes the same room as `\bar ""`, even beside a stem (D38).
/// LilyPond does the same with names it doesn't know. It does draw `S`.
#[test]
fn unknown_bar_lines_are_like_empty_ones() {
    let placed = |text: &str| {
        let engraving = laid_out(text, &*EMMENTALER, |grobs, layout, _, _, _| {
            // The warning about the bar line has its own test.
            engrave(grobs, layout, &mut Diagnostics::default())
        });
        let grobs = engraving.grobs.into_iter();
        grobs.map(|grob| (grob.name, grob.at, grob.extent, grob.stencil)).collect::<Vec<_>>()
    };
    for text in [r#"{ c'1 \bar "?" c'1 \bar "|." }"#, r#"{ e'4 \bar "?" }"#] {
        let empty = placed(&text.replace('?', ""));
        for kind in ["|:", "x|", "S"] {
            assert_eq!(placed(&text.replace('?', kind)), empty, "{kind} in {text}");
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
        "{ c'4 cis' ees'! c'8 fisis'4 }",
        r"{ \key ceses \minor c''1 \key bisis \lydian b' }",
        r"{ r4 c'4 c'16 c'8 c'16 }",
        "{ c'8 r c' c'4 << c'8 e' >> r8 }",
        r#"{ c'4 \clef "treble_8" c'4 \clef "treble^15" c'2 }"#,
        r#"{ c'4 \clef "treble_9" c'4 \clef "treble^(8)" c'2 }"#,
        r#"{ c'1 \bar "|:" c'1 \bar "S" c'1 \bar "|." }"#,
        "{ g'4 << e' c' >> << d' f' e' >> << c' c' >> }",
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
    { c'4 cis' ees'! c'8 fisis'4 }
    { \key ceses \minor c''1 \key bisis \lydian b' }
        \key ceses \minor: key signatures are drawn without signs past double sharps and flats
    { r4 c'4 c'16 c'8 c'16 }
        c'16: beams aren't drawn yet, so short notes keep their flags
    { c'8 r c' c'4 << c'8 e' >> r8 }
    { c'4 \clef "treble_8" c'4 \clef "treble^15" c'2 }
    { c'4 \clef "treble_9" c'4 \clef "treble^(8)" c'2 }
        \clef "treble_9": clef modifier numbers other than a plain 8 or 15 aren't drawn yet
    { c'1 \bar "|:" c'1 \bar "S" c'1 \bar "|." }
        \bar "|:": this kind of bar line isn't available yet
    { g'4 << e' c' >> << d' f' e' >> << c' c' >> }
        d': notes a second or less apart are drawn as overlapping for now
    << { c''4 } { c'4 } { c'4 } >>
        -: staves are drawn overlapping for now
    "#);
}

/// How accidentals at one moment are stacked: how far each is from the notes, and its height
/// (D41). LilyPond places them in the same order, but closer, since it follows their outlines.
/// The skip keeps the notes in one staff.
#[test]
fn accidentals_are_stacked_by_their_boxes() {
    let mut out = String::new();
    for text in [
        "{ s4 << cis'4 gis' >> }",
        "{ s4 << ces'4 ees' ges' bes' >> }",
        "{ s4 << fis'4 bes' dis'' ges'' >> }",
        "{ s4 << cis'4 bis' >> }",
        "{ s4 << cis'4 cis'' ees'' >> }",
        "{ s4 << ees'4 ees'? >> }",
        "{ s4 << ees'4 ees' >> }",
        "{ s4 << cis'4 c'! >> }",
    ] {
        writeln!(out, "{text}").unwrap();
        for line in probed(text).lines().filter(|line| line.starts_with("Accidental")) {
            if let [label, "col", x, _, _, "staff", y, ..] =
                line.split_whitespace().collect::<Vec<_>>()[..]
                && !label.starts_with("AccidentalPlacement")
            {
                writeln!(out, "    {label} {x} {y}").unwrap();
            }
        }
    }
    insta::assert_snapshot!(out);
}

/// A ledger line stops halfway to its head's accidental, but it's never longer than usual to get
/// there. LilyPond's is the same.
#[test]
fn ledger_lines_do_not_reach_for_accidentals() {
    let length = |text: &str| {
        let grobs = laid_out(text, &*EMMENTALER, |grobs, layout, diagnostics, _, _| {
            engrave(grobs, layout, diagnostics).grobs
        });
        let lines = grobs.into_iter().find(|grob| grob.name == "LedgerLineSpanner");
        lines.and_then(|lines| lines.stencil).expect("a ledger line").extent(Axis::X).length()
    };
    let near = length("{ s4 cis'4 }");
    let far = length("{ s4 << cis'4 gis' >> }");
    let plain = length("{ s4 c'4 }");
    assert!((plain - near - 0.151).abs() < 0.001, "{plain} and {near}");
    assert!((plain - far).abs() < 0.001, "{plain} and {far}");
}

/// The columns of `text` with LilyPond's metrics.
fn columns(text: &str) -> Vec<PlacedColumn> {
    laid_out(text, &*EMMENTALER, |grobs, layout, diagnostics, _, _| {
        engrave(grobs, layout, diagnostics).columns
    })
}

/// How close accidentals and dots get to what's before or after them: how far LilyPond puts a
/// moment's last column from the one before it.
#[test]
fn gaps_around_accidentals_match_lilypond() {
    let cases = [
        // A bar line keeps an accidental away up to a staff space past its ends.
        ("{ b'1 ges?1 }", (1, 1), 3.2601),
        ("{ b'1 fes?1 }", (1, 1), 2.09),
        // It does the same with dots.
        ("{ c'2. b'2. }", (1, 1), 2.6773),
        ("{ c'2. c'''2. }", (1, 1), 1.8773),
        // A clef barely reaches past its own ends, even where it sticks out of the staff.
        (r"{ \clef tenor b'2 \clef treble ces'''?2 }", (1, 2), 5.122),
        (r"{ \clef tenor b'2 \clef bass ces'?2 }", (1, 2), 3.1467),
        (r"{ \clef tenor b'2 \clef treble cis2 }", (1, 2), 3.052),
        // A key signature keeps them away at every height.
        (r"{ b'2 \key g \major ges'''?2 }", (1, 2), 5.07),
        // A note keeps them away from its ledger lines, but not from the staff.
        ("{ a'''4 eis''?4 r2 }", (1, 4), 4.5542),
        ("{ a'''4 dis''?4 r2 }", (1, 4), 3.38),
        // A leap makes no difference before an accidental.
        ("{ c'4 g'4 r2 }", (1, 4), 3.2523),
        ("{ c'4 gis'4 r2 }", (1, 4), 3.3542),
    ];
    for (text, (num, den), lilypond) in cases {
        let columns = columns(text);
        let when = Moment::new(Rational::new(num, den));
        let at = columns.iter().rposition(|column| column.when == when).expect("a column");
        let gap = columns[at].x - columns[at - 1].x;
        assert!((gap - lilypond).abs() <= 0.001, "{text}: {gap}, not {lilypond}");
    }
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
        // A bar line in the middle of a measure splits it in two for this.
        ("{ b'4*1/4 b'4*3/4 \\bar \"|\" b'4*1/2 b' \\bar \"|\" b'4*1/2 b' b'4 }", (1, 16), 1.9042),
        // A clef doesn't, since the line can't break there.
        ("{ b'4*1/4 b'4*3/4 \\clef alto b'4*1/2 b' \\clef bass b'4*1/2 b' b'4 }", (1, 16), 2.5042),
        // A whole note has no stem to correct for.
        ("{ c'4 g'1*3/4 }", (1, 4), 3.0022),
        // After a flag, the stems' directions don't matter, before a note or a bar line.
        ("{ c'8 d''4 r16 r r2 }", (1, 8), 3.7042),
        ("{ d''8 c'4 r16 r r2 }", (1, 8), 3.7042),
        ("{ r2 r4 r16 r c'8 | c'1 }", (1, 1), 3.7042),
        ("{ r2 r4 r16 r d''8 | c'1 }", (1, 1), 3.7042),
        // They still do if only the second note has one.
        ("{ d''4 c'8 r16 r r2 }", (1, 4), 4.4756),
        // The next note keeps clear of an up flag.
        ("{ c'8 c'4 r8 r2 }", (1, 8), 2.5674),
        // Nothing passes over a bar line.
        ("{ b'2. e1 b'4 }", (1, 1), 2.462),
        // Notes far enough apart in height may overlap.
        (&format!("{{ {quarters} b'4*1/64 c'4*1/64 b'4*31/32 b' b' b' }}"), (513, 256), 0.9538),
        (&format!("{{ {quarters} b'4*1/64 b'4*1/64 b'4*31/32 b' b' b' }}"), (513, 256), 1.8042),
        // LilyPond has 1.7743 here, since it follows the curves of the heads.
        (&format!("{{ {quarters} e''4*1/64 b'4*1/64 b'4*31/32 b' b' b' }}"), (513, 256), 1.8042),
        // A clef in the middle of a measure goes closer, whether the note has a dot or not.
        ("{ c'2. \\clef bass c4 }", (3, 4), 3.2773),
        // So does a time signature, which can go closer still.
        ("{ c'2 \\partial 4 \\time 3/4 c'4 }", (1, 2), 2.8764),
        // After a long note, all of the clef comes before the room for the note ends.
        ("{ \\time 3/2 f'1*5/4 \\clef bass c4 }", (5, 4), 4.3041),
        // So does a key signature with few signs, or few naturals.
        ("{ c'2 \\key g \\major g'2 }", (1, 2), 3.1754),
        ("{ c'2 \\key bes \\major g'2 }", (1, 2), 2.8764),
        ("{ \\key g \\major g'2 \\key c \\major g'2 }", (1, 2), 3.6087),
        ("{ \\key d \\major g'2 \\key c \\major g'2 }", (1, 2), 2.8764),
        ("{ \\key g \\major g'2 \\key c \\major \\partial 2 \\time 2/4 g'2 }", (1, 2), 2.8764),
        ("{ r2. \\key f \\major r4 }", (3, 4), 4.18),
        // A key signature at the end of a line keeps some room after it, even an empty one
        // after naturals.
        ("{ c'1 \\key g \\major }", (1, 1), 8.8501),
        ("{ \\key g \\major g'1 \\key f \\major }", (1, 1), 9.8367),
        ("{ \\key g \\major g'1 \\key c \\major }", (1, 1), 8.4167),
        ("{ \\key g \\major g'1 \\key f \\major \\time 3/4 }", (1, 1), 12.5915),
        ("{ c'1 \\key c \\major }", (1, 1), 6.25),
        // Nothing to draw keeps the usual distance from a note.
        ("{ c'4 }", (1, 4), 3.0022),
        ("{ c'4 \\bar \"\" }", (1, 4), 3.0023),
        // A time signature keeps more room after it than a note does.
        ("{ s4 b'4 s2 b'1 }", (1, 4), 10.498),
        // A clef change lets notes above or below it come closer.
        ("{ a''2 \\clef bass r2 }", (1, 2), 2.3027),
        ("{ \\clef bass d'''1*3/4 \\clef french r4 }", (3, 4), 3.51),
        ("{ \\clef bass c,,1*3/4 \\clef tenor r4 }", (3, 4), 3.366),
        // Except past an end of the clef that sticks out of the staff.
        ("{ \\clef bass d'''1*3/4 \\clef treble r4 }", (3, 4), 3.862),
        ("{ \\clef bass c,,1*3/4 \\clef french r4 }", (3, 4), 3.862),
        // The small 8 on a clef counts too.
        ("{ b1*3/4 \\clef \"bass_8\" r4 }", (3, 4), 3.6827),
        ("{ b1*3/4 \\clef \"bass^8\" r4 }", (3, 4), 3.4153),
        // Skipped measures get room for their length, whatever the time signature.
        ("{ \\time 3/2 s1. | c'1. }", (3, 2), 15.0482),
        // Before the first measure, they get as much as a whole note.
        ("{ \\partial 2 s2 | c'1 }", (1, 2), 12.72),
        // In a long pickup, the measure starts partway through the first note.
        ("{ \\partial 1*3/2 c'1. | c'1 }", (3, 2), 6.762),
        // A note longer than the measure gets no more room than the measure.
        ("{ \\partial 1*2 c'1*2 | c'1 }", (2, 1), 6.06),
    ];
    for (text, (num, den), lilypond) in cases {
        let columns = columns(text);
        let when = Moment::new(Rational::new(num, den));
        let at = columns.iter().position(|column| column.when == when).expect("a column");
        let gap = columns[at].x - columns[at - 1].x;
        assert!((gap - lilypond).abs() <= 0.001, "{text}: {gap}, not {lilypond}");
    }
}

/// With any font, a dot goes past its note's flag if they'd touch. LilyPond lets them overlap
/// by up to half a dot (D42).
#[test]
fn dots_keep_clear_of_flags() {
    for metrics in [Font::bravura() as &dyn Metrics, &*EMMENTALER] {
        for log in 3..=10 {
            for pitch in ["d,", "e,", "g", "c'", "d'", "e'", "f'", "a'", "b'", "e''", "c''''"] {
                let text = format!("{{ {pitch}{}. r2 }}", 1 << log);
                let grobs = laid_out(&text, metrics, |grobs, layout, diagnostics, _, _| {
                    engrave(grobs, layout, diagnostics).grobs
                });
                let extent = |name| {
                    grobs.iter().find(|grob| grob.name == name).expect("it's drawn").extent
                };
                let ([x, y], [flag_x, flag_y]) = (extent("Dots"), extent("Flag"));
                let is_clear = x.overlap(flag_x).is_empty() || y.overlap(flag_y).is_empty();
                assert!(is_clear, "{text}");
            }
        }
    }
}

/// An editor lays out on a worker thread and sends the result to its window (D10).
#[test]
fn an_engraving_can_change_threads() {
    fn sent<T: Send + 'static>() {}
    sent::<Engraving>();
}
