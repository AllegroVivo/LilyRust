//! Translation (D25). Each fixture's `.trace.txt` is what LilyPond 2.24.4 printed with
//! `tools/oracle/trace.ily` (the contexts it made, the events each heard, and some timing
//! and clef properties), then its warnings. The `Trace` translator here prints ours the
//! same way. `python tools/oracle/regen.py` rewrites the `.trace.txt` files.

mod common;

use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;

use common::sexp::display_value;
use common::{lower_text, translate_text};
use lily_core::{
    ContextId, Layout, Music, Rational, Symbol, Translation, Translator, Value, event_classes,
    translate,
};
use lily_syntax::Diagnostics;

macro_rules! trace {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../../tests/fixtures/", $name, ".ly")),
            include_str!(concat!("../../../tests/fixtures/", $name, ".trace.txt")),
        )
    };
}

const TRACES: &[(&str, &str, &str)] = &[
    trace!("m1"),
    trace!("dots"),
    trace!("stems"),
    trace!("rests"),
    trace!("time-3-4"),
    trace!("time-2-2"),
    trace!("bar-checks"),
    trace!("clefs"),
    trace!("contexts"),
    trace!("lone-durations"),
    trace!("note-columns"),
    trace!("dot-columns"),
    trace!("break-points"),
    trace!("spacing"),
    trace!("clef-changes"),
    trace!("short-rests"),
    trace!("breves"),
    trace!("bar-lines"),
    trace!("key-clefs"),
    trace!("key-changes"),
    trace!("key-rare"),
    trace!("key-modes"),
    trace!("key-events"),
    trace!("pickup"),
    trace!("partials"),
    trace!("mid-measure"),
    trace!("measures"),
];

/// The properties `trace.ily` prints, for each kind of context.
const PROPERTIES: &[(&str, &[&str])] = &[
    ("Score", &[
        "measurePosition",
        "measureLength",
        "currentBarNumber",
        "timeSignatureFraction",
        "whichBar",
        "measureStartNow",
    ]),
    ("Staff", &[
        "clefGlyph",
        "clefPosition",
        "middleCClefPosition",
        "middleCOffset",
        "middleCPosition",
        "clefTransposition",
        "clefTranspositionStyle",
        "hasAxisGroup",
        "hasStaffSpacing",
    ]),
];

/// What every `Trace` shares: the output so far, and the number of each context.
#[derive(Default)]
struct Log {
    out: String,
    count: usize,
    numbers: Vec<(ContextId, usize)>,
}

impl Log {
    fn name(&self, cx: &Translation, context: ContextId) -> String {
        let kind = cx.name(context).name();
        match self.numbers.iter().find(|(id, _)| *id == context) {
            Some((_, number)) => format!("{kind}#{number}"),
            None => kind.to_string(),
        }
    }
}

/// Prints what `trace.ily` prints.
struct Trace {
    log: Rc<RefCell<Log>>,
    /// Each property printed so far, as printed.
    shown: Vec<(&'static str, String)>,
}

impl Translator for Trace {
    fn listens_to(&self) -> &'static [&'static str] {
        &["StreamEvent"]
    }

    fn initialize(&mut self, cx: &mut Translation, context: ContextId) {
        let mut log = self.log.borrow_mut();
        // Each score is a new translation, whose context ids start again.
        if cx.name(context) == Symbol::new("Score") {
            log.numbers.clear();
        }
        log.count += 1;
        let number = log.count;
        log.numbers.push((context, number));
        let parent = cx.parent(context).expect("Global is above every traced context");
        let (name, parent) = (log.name(cx, context), log.name(cx, parent));
        writeln!(log.out, "{:?} {name} created in {parent}", cx.now().main()).unwrap();
    }

    fn listen(&mut self, cx: &mut Translation, context: ContextId, event: &Music, _: &str) {
        let mut log = self.log.borrow_mut();
        let class = event_classes(event).first().expect("only events are sent");
        let pitch = match event.pitch() {
            Some(pitch) => format!(" {}", display_value(&Value::Pitch(pitch))),
            None => String::new(),
        };
        let name = log.name(cx, context);
        writeln!(log.out, "{:?} {name} hears {class}{pitch}", cx.now().main()).unwrap();
    }

    fn stop_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        let mut log = self.log.borrow_mut();
        let kind = cx.name(context).name();
        let Some(&(_, properties)) = PROPERTIES.iter().find(|(k, _)| *k == kind) else {
            return;
        };
        for &property in properties {
            let value = cx.get(context, Symbol::new(property));
            let text = value.map_or("unset".to_string(), write);
            let shown = self.shown.iter().find(|(p, _)| *p == property);
            let before = shown.map_or("unset", |(_, text)| text);
            if text != before {
                let name = log.name(cx, context);
                writeln!(log.out, "{:?} {name} {property} = {text}", cx.now().main()).unwrap();
                self.shown.retain(|(p, _)| *p != property);
                self.shown.push((property, text));
            }
        }
    }
}

/// `value` as Scheme's `write` prints it, as far as the trace needs.
fn write(value: &Value) -> String {
    match value {
        Value::Bool(b) => if *b { "#t" } else { "#f" }.to_string(),
        Value::Exact(n) => format!("{n:?}"),
        Value::String(s) => format!("{s:?}"),
        Value::Symbol(s) => s.name().to_string(),
        Value::Pair(pair) => format!("({} . {})", write(&pair.0), write(&pair.1)),
        Value::Moment(moment) => format!("(moment \"{:?}\")", moment.main()),
        other => panic!("the trace doesn't print {other:?}"),
    }
}

/// The trace of translating `text`, then the diagnostics.
fn trace(text: &str) -> String {
    let log = Rc::new(RefCell::new(Log::default()));
    let mut layout = Layout::default();
    let shared = log.clone();
    layout.add_translator(Symbol::new("Trace"), move || {
        Box::new(Trace { log: shared.clone(), shown: Vec::new() })
    });
    for kind in ["Score", "Staff", "Voice"] {
        let def = layout.context_mut(Symbol::new(kind)).expect("a built-in context");
        def.consists.push(Symbol::new("Trace"));
    }
    // LilyPond draws accidentals, and we will in step 4 of Milestone 2.
    let ours = "accidentals aren't drawn yet\n";
    let diagnostics = translate_text(text, &layout);
    let lines = diagnostics.split_inclusive('\n').filter(|line| !line.ends_with(ours));
    let out = log.borrow().out.clone();
    out + &lines.collect::<String>()
}

#[test]
fn fixtures_match_lilypond() {
    for &(name, text, lilypond) in TRACES {
        assert_eq!(trace(text), lilypond.replace("\r\n", "\n"), "{name}");
    }
}

/// The lone durations get their pitches in a copy.
#[test]
fn the_music_is_left_alone() {
    let (music, _) = lower_text("{ c''4 8 }");
    translate(&music[0], &Layout::default(), &mut Diagnostics::default());
    let lone = &music[0].elements()[1];
    assert_eq!(lone.pitch(), None);
}

/// LilyPond agrees: with `\context { \Score timeSignatureFraction = #'(3 . 4) }` in
/// `\layout`, only the second warns.
#[test]
fn the_first_measure_follows_the_score_definition() {
    let mut layout = Layout::default();
    let (three, four) = (Value::Exact(Rational::from(3)), Value::Exact(Rational::from(4)));
    let score = layout.context_mut(Symbol::new("Score")).expect("a built-in context");
    let fraction = Value::Pair(Rc::new((three, four)));
    score.properties.set(Symbol::new("timeSignatureFraction"), fraction);
    assert_eq!(translate_text("{ c'2. | c'2. | }", &layout), "");
    assert_eq!(translate_text("{ c'1 | }", &layout), "1:7: warning: barcheck failed at: 1/4\n");
}

/// LilyPond agrees, with `Timing_translator` and `\alias Timing` moved to `\Staff`.
#[test]
fn each_staff_can_keep_its_own_time() {
    let mut layout = Layout::default();
    let translator = Symbol::new("Timing_translator");
    let score = layout.context_mut(Symbol::new("Score")).expect("a built-in context");
    let numbers = Symbol::new("Bar_number_engraver");
    score.consists.retain(|&name| name != translator && name != numbers);
    let aliases = std::mem::take(&mut score.aliases);
    let staff = layout.context_mut(Symbol::new("Staff")).expect("a built-in context");
    staff.consists.insert(0, translator);
    staff.aliases = aliases;
    let text = r"<< { c'1 \time 3/4 c'2. | c'2. | } { c'2 \partial 4 c'4 | c'1 | } { c'1 | c'2 | } >>";
    assert_eq!(translate_text(text, &layout), "1:79: warning: barcheck failed at: 1/2\n");
}

/// `\clef` looks for a Staff, and finds or makes a context that goes by that name.
/// LilyPond finds a TabStaff this way.
#[test]
fn contexts_are_found_and_made_by_their_other_names() {
    let mut layout = Layout::default();
    let (staff, other) = (Symbol::new("Staff"), Symbol::new("OtherStaff"));
    let score = layout.context_mut(Symbol::new("Score")).expect("a built-in context");
    score.default_child = Some(other);
    let def = layout.context_mut(staff).expect("a built-in context");
    def.name = other;
    def.aliases.push(staff);
    // The glyph of the first clef, and how many staves there are.
    let staves = |text: &str| {
        let (music, _) = lower_text(text);
        let grobs = translate(&music[0], &layout, &mut Diagnostics::default()).expect("grobs");
        let mut clefs = grobs.ids().filter(|&grob| grobs.def(grob).name == "Clef");
        let clef = clefs.next().expect("a clef");
        let glyph = write(grobs.get(clef, Symbol::new("glyph")).expect("a glyph"));
        (glyph, grobs.ids().filter(|&grob| grobs.def(grob).name == "StaffSymbol").count())
    };
    assert_eq!(staves(r"{ \clef bass c1 }"), (r#""clefs.F""#.into(), 1));
    let both = r"<< { \clef bass c1 } { \clef alto c1 } >>";
    assert_eq!(staves(both), (r#""clefs.C""#.into(), 1));
}

#[test]
fn music_too_long() {
    let text = r"{ c'1*1/4294967291 c'1*1/4294967279 }";
    assert_eq!(trace(text), "1:1: error: music too long\n");
}

/// A score that isn't translated has no grobs.
#[test]
fn skipped_scores_have_no_grobs() {
    let (music, _) = lower_text("{ c'4*0 } { c'4 }");
    let mut diagnostics = Diagnostics::default();
    assert!(translate(&music[0], &Layout::default(), &mut diagnostics).is_none());
    assert!(translate(&music[1], &Layout::default(), &mut diagnostics).is_some());
}

/// Logs each event class it's told about.
struct Listener {
    log: Rc<RefCell<String>>,
}

impl Translator for Listener {
    fn listens_to(&self) -> &'static [&'static str] {
        &["rhythmic-event", "note-event"]
    }

    fn listen(&mut self, cx: &mut Translation, _: ContextId, event: &Music, class: &str) {
        let name = event.name().name();
        writeln!(self.log.borrow_mut(), "{:?} {class} {name}", cx.now().main()).unwrap();
    }
}

/// A translator hears an event once for each class it listens for that the event has.
#[test]
fn listeners_hear_each_class() {
    let log = Rc::new(RefCell::new(String::new()));
    let mut layout = Layout::default();
    let shared = log.clone();
    layout.add_translator(Symbol::new("Listener"), move || {
        Box::new(Listener { log: shared.clone() })
    });
    let voice = layout.context_mut(Symbol::new("Voice")).expect("a built-in context");
    voice.consists.push(Symbol::new("Listener"));
    translate_text(r#"{ c'4 r4 \bar "|" }"#, &layout);
    insta::assert_snapshot!(log.borrow(), @"
    0 rhythmic-event NoteEvent
    0 note-event NoteEvent
    1/4 rhythmic-event RestEvent
    ");
}

/// Sets the clef's glyph itself, and notes whether it had an origin before and after.
struct SetsGlyph {
    origins: Rc<RefCell<Vec<[bool; 2]>>>,
}

impl Translator for SetsGlyph {
    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let key = Symbol::new("clefGlyph");
        let before = cx.origin(context, key).is_some();
        cx.set(context, key, Value::String("clefs.C".into()));
        self.origins.borrow_mut().push([before, cx.origin(context, key).is_some()]);
    }
}

/// A property has an origin only while its value is one that music set (D35).
#[test]
fn a_value_set_by_a_translator_has_no_origin() {
    let origins = Rc::new(RefCell::new(Vec::new()));
    let mut layout = Layout::default();
    let shared = origins.clone();
    layout.add_translator(Symbol::new("Sets_glyph"), move || {
        Box::new(SetsGlyph { origins: shared.clone() })
    });
    let staff = layout.context_mut(Symbol::new("Staff")).expect("a built-in context");
    staff.consists.push(Symbol::new("Sets_glyph"));
    assert_eq!(translate_text(r"{ c'1 \clef bass c'1 c'1 }", &layout), "");
    assert_eq!(origins.take(), [[false, false], [true, false], [false, false], [false, false]]);
}

#[test]
fn event_classes_are_most_specific_first() {
    let (music, _) = lower_text(r#"{ c'4 r4 s4 \bar "|" \time 3/4 \clef bass }"#);
    let mut out = String::new();
    for element in music[0].elements() {
        write!(out, "{}:", element.name().name()).unwrap();
        for class in event_classes(&element) {
            write!(out, " {class}").unwrap();
        }
        writeln!(out).unwrap();
    }
    insta::assert_snapshot!(out, @"
    NoteEvent: note-event melodic-event rhythmic-event music-event StreamEvent
    RestEvent: rest-event general-rest-event rhythmic-event music-event StreamEvent
    SkipEvent: skip-event rhythmic-event music-event StreamEvent
    BarEvent: bar-event music-event StreamEvent
    TimeSignatureMusic: time-signature-event music-event StreamEvent
    ContextSpeccedMusic:
    ");
}
