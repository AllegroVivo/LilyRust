//! Grobs (D25, D27-D31). Each fixture's `.grobs.txt` is what LilyPond 2.24.4 printed with
//! `tools/oracle/grobs.ily`, keeping only the translators that `tools/oracle/translators.txt`
//! names: each score's grobs, grouped by the moment each was made at, with its maker, its
//! parents and what was set on it, other than to its default. The `Printer` translator
//! here prints ours the same way.
//! `python tools/oracle/regen.py` rewrites the `.grobs.txt` files.

mod common;

use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;
use std::sync::Arc;

use common::{lower_text, translate_text};
use lily_core::{
    Axis, ContextId, GrobId, GrobKind, Grobs, Layout, Markup, Moment, Object, Side,
    Source, Symbol, Translation, Translator, Value, event_classes, translate,
};
use lily_syntax::{Diagnostics, SourceFile, SourceMap};

macro_rules! grobs {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../../tests/fixtures/", $name, ".ly")),
            include_str!(concat!("../../../tests/fixtures/", $name, ".grobs.txt")),
        )
    };
}

const GROBS: &[(&str, &str, &str)] = &[
    grobs!("m1"),
    grobs!("dots"),
    grobs!("stems"),
    grobs!("rests"),
    grobs!("time-3-4"),
    grobs!("time-2-2"),
    grobs!("bar-checks"),
    grobs!("clefs"),
    grobs!("contexts"),
    grobs!("lone-durations"),
    grobs!("note-columns"),
    grobs!("dot-columns"),
    grobs!("break-points"),
    grobs!("spacing"),
    grobs!("clef-changes"),
    grobs!("short-rests"),
    grobs!("breves"),
    grobs!("bar-lines"),
    grobs!("key-clefs"),
    grobs!("key-changes"),
    grobs!("key-rare"),
    grobs!("key-modes"),
    grobs!("key-events"),
    grobs!("pickup"),
    grobs!("partials"),
    grobs!("mid-measure"),
    grobs!("measures"),
    grobs!("accidentals"),
    grobs!("accidental-marks"),
    grobs!("accidental-layout"),
    grobs!("flags"),
];

const TRANSLATORS: &str = include_str!("../../../tools/oracle/translators.txt");

/// What every `Printer` shares: the output so far, the number of each context, and the
/// source, to say where events are.
struct Log {
    out: String,
    count: usize,
    numbers: Vec<(ContextId, usize)>,
    file: Arc<SourceFile>,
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

/// Prints what `grobs.ily` prints. Every Score, Staff and Voice has one, to number it,
/// and the Score's prints.
struct Printer {
    log: Rc<RefCell<Log>>,
    /// Whether it's the Score's.
    score: bool,
    /// Each grob made in the score so far, the moment it was made at, and its maker.
    made: Vec<(GrobId, Moment, String)>,
}

impl Printer {
    /// `grob` as `Name@moment`, then `#k` if it's the k-th of several made then.
    fn name(&self, cx: &Translation, grob: GrobId) -> String {
        let name = cx.grobs().def(grob).name;
        let Some(&(_, moment, _)) = self.made.iter().find(|(id, ..)| *id == grob) else {
            return name.to_string();
        };
        let label = format!("{name}@{:?}", moment.main());
        let same: Vec<GrobId> = self.made.iter()
            .filter(|(id, when, _)| *when == moment && cx.grobs().def(*id).name == name)
            .map(|(id, ..)| *id)
            .collect();
        match same.iter().position(|&id| id == grob) {
            Some(index) if same.len() > 1 => format!("{label}#{}", index + 1),
            _ => label,
        }
    }

    fn value(&self, cx: &Translation, value: &Value) -> String {
        let list = |items: &[Value]| {
            items.iter().map(|item| self.value(cx, item)).collect::<Vec<_>>().join(" ")
        };
        match value {
            Value::Bool(b) => (if *b { "#t" } else { "#f" }).into(),
            Value::Exact(n) => format!("{n:?}"),
            Value::String(s) => format!("{s:?}"),
            Value::Symbol(s) => s.name().to_string(),
            Value::List(items) => format!("({})", list(items)),
            Value::Vector(items) => format!("#({})", list(items)),
            Value::Pair(pair) => {
                format!("({} . {})", self.value(cx, &pair.0), self.value(cx, &pair.1))
            },
            Value::Moment(moment) if *moment == Moment::INFINITY => "(moment \"+inf.0\")".into(),
            Value::Moment(moment) => format!("(moment \"{:?}\")", moment.main()),
            Value::Grob(grob) => self.name(cx, *grob),
            Value::Procedure(procedure) => format!("#<procedure {} (_)>", procedure.name()),
            Value::Music(event) => {
                let origin = event.origin().expect("events have origins");
                let at = self.log.borrow().file.line_col(origin.start);
                format!("(event {} {}:{})", event_classes(event)[0], at.line, at.col)
            },
            Value::Markup(text) => format!("(markup {})", markup(text)),
            other => panic!("the printer doesn't print {other:?}"),
        }
    }

    fn object(&self, cx: &Translation, object: &Object) -> String {
        match object {
            Object::Grob(grob) => self.name(cx, *grob),
            Object::Array(grobs) => {
                let names: Vec<String> = grobs.iter().map(|&grob| self.name(cx, grob)).collect();
                format!("[{}]", names.join(" "))
            },
        }
    }

    fn block(&self, cx: &Translation, grob: GrobId, maker: &str) -> String {
        let grobs = cx.grobs();
        let mut out = format!("{} by {maker}\n", grobs.def(grob).name);
        for (axis, label) in [(Axis::X, "X"), (Axis::Y, "Y")] {
            if let Some(parent) = grobs.parent(grob, axis) {
                writeln!(out, "  {label} {}", self.name(cx, parent)).unwrap();
            }
        }
        if grobs.def(grob).kind == GrobKind::Spanner {
            let bound = |side| self.name(cx, grobs.bound(grob, side).expect("a bound"));
            writeln!(out, "  from {} to {}", bound(Side::Left), bound(Side::Right)).unwrap();
        }
        let defaults = grobs.defaults(grob);
        let properties = grobs.properties(grob)
            .filter(|&(key, value)| defaults.get(key) != Some(value))
            .map(|(key, value)| (key, self.value(cx, value)));
        let objects = grobs.objects(grob).map(|(key, object)| (key, self.object(cx, object)));
        let mut set: Vec<_> = properties.chain(objects).collect();
        set.sort_by_key(|(key, _)| key.name());
        for (key, text) in set {
            writeln!(out, "  {} {text}", key.name()).unwrap();
        }
        out
    }
}

/// `text` as the markup macro takes it, such as `#:vcenter "8"`.
fn markup(text: &Markup) -> String {
    match text {
        Markup::Text(text) => format!("{text:?}"),
        Markup::VCenter(text) => format!("#:vcenter {}", markup(text)),
    }
}

impl Translator for Printer {
    fn acknowledges(&self) -> &'static [&'static str] {
        if self.score { &["grob-interface"] } else { &[] }
    }

    fn initialize(&mut self, cx: &mut Translation, context: ContextId) {
        let mut log = self.log.borrow_mut();
        self.score = cx.name(context) == Symbol::new("Score");
        // Each score is a new translation, whose context ids start again.
        if self.score {
            log.numbers.clear();
        }
        log.count += 1;
        let number = log.count;
        log.numbers.push((context, number));
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        grob: GrobId,
        _: &str,
        source: Source,
    ) {
        let context = self.log.borrow().name(cx, source.context);
        let maker = format!("{context}/{}", source.translator.name());
        self.made.push((grob, cx.now(), maker));
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        if !self.score {
            return;
        }
        let Some(&Value::Grob(system)) = cx.get(context, Symbol::new("rootSystem")) else {
            panic!("the Score made a System");
        };
        let bound = |side| self.name(cx, cx.grobs().bound(system, side).expect("a bound"));
        let mut out = format!("System from {} to {}\n", bound(Side::Left), bound(Side::Right));
        for made in self.made.chunk_by(|a, b| a.1 == b.1) {
            writeln!(out, "@{:?}", made[0].1.main()).unwrap();
            let mut blocks: Vec<_> =
                made.iter().map(|(grob, _, maker)| self.block(cx, *grob, maker)).collect();
            blocks.sort();
            out.push_str(&blocks.concat());
        }
        self.log.borrow_mut().out.push_str(&out);
    }
}

/// What `Printer` prints for each score in `text`.
fn grobs(text: &str) -> String {
    let mut sources = SourceMap::default();
    let id = sources.add("test.ly", text);
    let file = sources.file(id).clone();
    let log = Rc::new(RefCell::new(Log { out: String::new(), count: 0, numbers: Vec::new(), file }));
    let mut layout = Layout::default();
    let shared = log.clone();
    layout.add_translator(Symbol::new("Printer"), move || {
        Box::new(Printer { log: shared.clone(), score: false, made: Vec::new() })
    });
    for context in ["Score", "Staff", "Voice"] {
        let def = layout.context_mut(Symbol::new(context)).expect("a built-in context");
        def.consists.push(Symbol::new("Printer"));
    }
    translate_text(text, &layout);
    log.borrow().out.clone()
}

#[test]
fn fixtures_match_lilypond() {
    for &(name, text, lilypond) in GROBS {
        assert_eq!(grobs(text), lilypond.replace("\r\n", "\n"), "{name}");
    }
}

/// The fixtures only hold for the translators LilyPond kept.
#[test]
fn the_layout_has_the_translators_the_oracle_keeps() {
    let layout = Layout::default();
    for line in TRANSLATORS.lines().filter(|line| !line.starts_with('#')) {
        let (context, names) = line.split_once(':').expect("context: translators");
        let def = layout.context(Symbol::new(context)).expect("a built-in context");
        let consists: Vec<&str> = def.consists.iter().map(|name| name.name()).collect();
        assert_eq!(consists, names.split_whitespace().collect::<Vec<_>>(), "{context}");
    }
}

/// Notes the columns its context sees at each timestep.
struct Columns {
    seen: Rc<RefCell<Vec<(Moment, Value, Value)>>>,
}

impl Translator for Columns {
    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let get = |name| cx.get(context, Symbol::new(name)).cloned().expect("a column");
        let columns = (get("currentCommandColumn"), get("currentMusicalColumn"));
        self.seen.borrow_mut().push((cx.now(), columns.0, columns.1));
    }
}

/// The translators below the Score see the columns of each timestep.
#[test]
fn the_current_columns() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut layout = Layout::default();
    let shared = seen.clone();
    layout.add_translator(Symbol::new("Columns"), move || {
        Box::new(Columns { seen: shared.clone() })
    });
    let voice = layout.context_mut(Symbol::new("Voice")).expect("a built-in context");
    voice.consists.push(Symbol::new("Columns"));
    let (music, _) = lower_text("{ c'4 d'4 }");
    let grobs = translate(&music[0], &layout, &mut Diagnostics::default()).expect("grobs");
    let mut out = String::new();
    for (now, command, musical) in seen.borrow().iter() {
        for column in [command, musical] {
            let &Value::Grob(column) = column else { panic!("a grob") };
            let when = grobs.properties(column).find(|(key, _)| *key == Symbol::new("when"));
            assert_eq!(when, Some((Symbol::new("when"), &Value::Moment(*now))));
            write!(out, "{} ", grobs.def(column).name).unwrap();
        }
        writeln!(out, "at {:?}", now.main()).unwrap();
    }
    insta::assert_snapshot!(out, @"
    NonMusicalPaperColumn PaperColumn at 0
    NonMusicalPaperColumn PaperColumn at 1/4
    NonMusicalPaperColumn PaperColumn at 1/2
    ");
}

/// Notes the grobs with an interface it acknowledges, made in its context or below.
struct Seen {
    acknowledges: &'static [&'static str],
    seen: Rc<RefCell<Vec<GrobId>>>,
}

impl Translator for Seen {
    fn acknowledges(&self) -> &'static [&'static str] {
        self.acknowledges
    }

    fn acknowledge(&mut self, _: &mut Translation, _: ContextId, grob: GrobId, _: &str, _: Source) {
        self.seen.borrow_mut().push(grob);
    }
}

/// The grobs with one of `acknowledges` that translating `text` makes, and all the grobs.
fn seen(text: &str, acknowledges: &'static [&'static str]) -> (Vec<GrobId>, Grobs) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut layout = Layout::default();
    let shared = seen.clone();
    layout.add_translator(Symbol::new("Seen"), move || {
        Box::new(Seen { acknowledges, seen: shared.clone() })
    });
    let score = layout.context_mut(Symbol::new("Score")).expect("a built-in context");
    score.consists.push(Symbol::new("Seen"));
    let (music, _) = lower_text(text);
    let grobs = translate(&music[0], &layout, &mut Diagnostics::default()).expect("grobs");
    (seen.take(), grobs)
}

/// A note's dots get both offsets, a rest's only the Y-offset. LilyPond also works out
/// layout values for a dotted rest while it translates, so dotted rests stay out of the
/// fixtures until layout (D29).
#[test]
fn dot_offsets() {
    let (dots, grobs) = seen("{ c'4. r4. }", &["dots-interface"]);
    let mut out = String::new();
    for dots in dots {
        let head = grobs.parent(dots, Axis::Y).expect("a head");
        write!(out, "{}:", grobs.def(head).name).unwrap();
        for key in ["X-offset", "Y-offset"] {
            if let Some(Value::Procedure(procedure)) = grobs.get(dots, Symbol::new(key))
                && procedure.name() == "ly:grob::x-parent-positioning"
            {
                write!(out, " {key}").unwrap();
            }
        }
        writeln!(out).unwrap();
    }
    insta::assert_snapshot!(out, @"
    NoteHead: X-offset Y-offset
    Rest: Y-offset
    ");
}

/// Each case, then when each note that gets an accidental starts. A `+` means there's a
/// natural in front of the accidental. LilyPond 2.24.4 makes the same ones.
#[test]
fn notes_that_get_accidentals() {
    let mut out = String::new();
    for text in [
        r#"{ cis'4 cis' c' cis'' | cis'4 cis'' c'' c' }"#,
        r#"{ \key g \major fis'4 f' fis' g' | f' fis' f'' fis'' }"#,
        r#"{ ces''4 ceses'' ces'' c'' | cisis'' cis'' cis'' cih'' | ceses''4 cis'' r c'' }"#,
        r#"{ \key fes \major beses'4 bes' b' beses' | bes'1 }"#,
        r#"{ cih'4 cis' cisih' c' | ceh' ces' ceseh' ceh' }"#,
        r#"{ cis'8 r c' s cis' 8 c'4 8 8 }"#,
        r#"{ \relative { cis'4 d cis' cis, } }"#,
        r#"{ cis'4 \key c \major cis' \key g \major cis' fis' }"#,
        r#"{ \key d \major c'4 \key d \major c' cis' \key c \major c' }"#,
        r#"{ ces''4 \key g \major ceses'' \key c \major ces'' ces'' }"#,
        r#"{ cis'4 d' \clef bass cis' d' | cis' c' \clef alto c' c' }"#,
        r#"{ \key g \major f'4 fis' \clef "treble_8" f' fis' }"#,
        r#"{ \key g \major f'4 \clef "treble_8" fis' \clef treble fis' f' }"#,
        r#"{ ceses''4 \clef bass ces'' ces'' ceses'' }"#,
        r#"{ cis'4 \clef bass \clef treble cis' \clef treble cis' \clef "treble_8" cis' }"#,
        r#"{ \clef "treble_8" cis'4 \clef "treble_(8)" cis' cis' c' }"#,
        r#"{ \clef alto cis'4 \clef tenor cis' \clef bass cis' cis' }"#,
        r#"{ cis'4 \clef bass \key g \major cis' \key c \major \clef treble cis' cis' }"#,
        r#"{ \partial 4 cis'4 | cis'2 cis' | c'1 }"#,
        r#"{ \partial 2 cis'4 \partial 4 cis' | cis'1 }"#,
        r#"{ cis'2 \partial 4 cis'4 | cis'1 }"#,
        r#"{ cis'1. cis'2 | c'1 }"#,
        r#"{ \time 3/4 cis'2 \time 2/4 cis'4 | cis'2 }"#,
        r#"<< { cis'4 c' } { c'4 cis' } >>"#,
        r#"{ s4 << { cis'4 c' } { c'4 cis' } >> }"#,
        r#"{ s4 << { c'4 cis' } { cis'4 c' } >> }"#,
        r#"{ s4 << { c'4 c' } { cis'4 cis' } >> }"#,
        r#"{ s4 << { fis'4 fis' } { cis''4 c'' } { fis''4 f' } >> }"#,
        r#"{ s4 << { cis'4 cis' } { cis'8 cis' c' cis' } >> }"#,
    ] {
        let (signs, grobs) = seen(text, &["accidental-interface"]);
        write!(out, "{text}\n   ").unwrap();
        for sign in signs {
            let head = grobs.parent(sign, Axis::Y).expect("a head");
            let column = grobs.parent(head, Axis::X).expect("a NoteColumn");
            let column = grobs.parent(column, Axis::X).expect("a PaperColumn");
            let Some(Value::Moment(when)) = grobs.get(column, Symbol::new("when")) else {
                panic!("a column has a time");
            };
            let span = grobs.origin(sign).expect("a note");
            let note = &text[span.start as usize..span.end as usize];
            let restores = grobs.get(sign, Symbol::new("restore-first")).is_some();
            write!(out, " {:?}:{note}{}", when.main(), if restores { "+" } else { "" }).unwrap();
        }
        out.push('\n');
    }
    insta::assert_snapshot!(out);
}

/// The System's left bound doesn't become its X parent, as a spanner's does. It has no
/// parents.
/// Clefs, bar lines, time signatures and key signatures are made from context properties.
/// They lead to the command that last set the property, if there was one (D35).
#[test]
fn origins_from_context_properties() {
    let mut out = String::new();
    for text in [
        "{ c'1 }",
        r#"{ \clef "treble_8" c'2 \bar "||" c'2 }"#,
        r#"{ \clef bass c'1 \clef "bass" c'1 }"#,
        r"<< { \clef alto \time 3/4 c'2. } { c'2. } >>",
        r"{ c'1 \key g \major g'1 g'1 \key f \major g'1 }",
    ] {
        writeln!(out, "{text}").unwrap();
        let (seen, grobs) = seen(text, &[
            "clef-interface",
            "clef-modifier-interface",
            "bar-line-interface",
            "time-signature-interface",
            "key-signature-interface",
        ]);
        for grob in seen {
            let origin = grobs.origin(grob);
            let from = origin.map_or("-", |span| &text[span.start as usize..span.end as usize]);
            writeln!(out, "    {}: {from}", grobs.def(grob).name).unwrap();
        }
    }
    insta::assert_snapshot!(out, @r#"
    { c'1 }
        Clef: -
        TimeSignature: -
        BarLine: -
        Clef: -
        KeySignature: -
    { \clef "treble_8" c'2 \bar "||" c'2 }
        Clef: \clef "treble_8"
        ClefModifier: \clef "treble_8"
        TimeSignature: -
        BarLine: \bar "||"
        Clef: \clef "treble_8"
        ClefModifier: \clef "treble_8"
        KeySignature: -
        BarLine: -
        Clef: \clef "treble_8"
        ClefModifier: \clef "treble_8"
        KeySignature: -
    { \clef bass c'1 \clef "bass" c'1 }
        Clef: \clef bass
        TimeSignature: -
        BarLine: -
        Clef: \clef "bass"
        KeySignature: -
        BarLine: -
        Clef: \clef "bass"
        KeySignature: -
    << { \clef alto \time 3/4 c'2. } { c'2. } >>
        Clef: \clef alto
        TimeSignature: \time 3/4
        Clef: -
        TimeSignature: \time 3/4
        BarLine: -
        Clef: \clef alto
        KeySignature: -
        BarLine: -
        Clef: -
        KeySignature: -
    { c'1 \key g \major g'1 g'1 \key f \major g'1 }
        Clef: -
        TimeSignature: -
        BarLine: -
        Clef: -
        KeySignature: \key g \major
        BarLine: -
        Clef: -
        KeySignature: \key g \major
        BarLine: -
        Clef: -
        KeySignature: \key f \major
        KeyCancellation: \key f \major
        BarLine: -
        Clef: -
        KeySignature: \key f \major
    "#);
}

#[test]
fn the_system_has_no_parents() {
    let (columns, grobs) = seen("{ c'4 }", &["paper-column-interface"]);
    let system = grobs.parent(columns[0], Axis::X).expect("the System");
    assert_eq!(grobs.def(system).name, "System");
    assert_eq!((grobs.parent(system, Axis::X), grobs.parent(system, Axis::Y)), (None, None));
}

/// Logs what it's told, for testing acknowledgement.
struct Recorder {
    name: &'static str,
    log: Rc<RefCell<String>>,
    acknowledges: &'static [&'static str],
    /// Whether it makes a PaperColumn in `process_music` at moment 0.
    makes: bool,
    /// Whether it makes a NonMusicalPaperColumn when it acknowledges a PaperColumn.
    answers: bool,
}

impl Recorder {
    fn say(&self, cx: &Translation, what: &str) {
        writeln!(self.log.borrow_mut(), "{:?} {} {what}", cx.now().main(), self.name).unwrap();
    }
}

impl Translator for Recorder {
    fn acknowledges(&self) -> &'static [&'static str] {
        self.acknowledges
    }

    fn process_music(&mut self, cx: &mut Translation, _: ContextId) {
        if self.makes && cx.now() == Moment::ZERO {
            cx.make_item("PaperColumn", None);
            self.say(cx, "makes PaperColumn");
        }
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        grob: GrobId,
        interface: &str,
        source: Source,
    ) {
        let name = cx.grobs().def(grob).name;
        let maker = format!("{}/{}", cx.name(source.context).name(), source.translator.name());
        self.say(cx, &format!("acknowledges {name} as {interface} from {maker}"));
        if self.answers && interface == "paper-column-interface" && name == "PaperColumn" {
            cx.make_item("NonMusicalPaperColumn", None);
            self.say(cx, "makes NonMusicalPaperColumn");
        }
    }

    fn process_acknowledged(&mut self, cx: &mut Translation, _: ContextId) {
        self.say(cx, "process_acknowledged");
    }

    fn stop_timestep(&mut self, cx: &mut Translation, _: ContextId) {
        self.say(cx, "stop_timestep");
    }
}

/// As LilyPond does it, between `process_music` and `stop_timestep`: each context,
/// children first, acknowledges the grobs made in it or below it, except a translator's
/// own, once for each interface in the grob's order. Grobs made while acknowledging are
/// acknowledged in the same round. Then it all goes again for grobs made for a context
/// below, such as the LeftEdge that Break_align_engraver makes for the Staff's Clef_engraver.
#[test]
fn acknowledging() {
    let log = Rc::new(RefCell::new(String::new()));
    let mut layout = Layout::default();
    let recorders = [
        ("Score", "A", &["grob-interface"][..], false, false),
        ("Staff", "B", &["grob-interface", "paper-column-interface"], false, true),
        ("Voice", "D", &["grob-interface"], false, false),
        ("Voice", "C", &["grob-interface"], true, false),
    ];
    for (context, name, acknowledges, makes, answers) in recorders {
        let log = log.clone();
        layout.add_translator(Symbol::new(name), move || {
            Box::new(Recorder { name, log: log.clone(), acknowledges, makes, answers })
        });
        let def = layout.context_mut(Symbol::new(context)).expect("a built-in context");
        def.consists.push(Symbol::new(name));
    }
    translate_text("{ s4 }", &layout);
    insta::assert_snapshot!(log.borrow(), @"
    0 C makes PaperColumn
    0 D process_acknowledged
    0 C process_acknowledged
    0 D acknowledges PaperColumn as grob-interface from Voice/C
    0 D process_acknowledged
    0 C process_acknowledged
    0 B process_acknowledged
    0 B acknowledges PaperColumn as paper-column-interface from Voice/C
    0 B makes NonMusicalPaperColumn
    0 B acknowledges PaperColumn as grob-interface from Voice/C
    0 B acknowledges Clef as grob-interface from Staff/Clef_engraver
    0 B acknowledges TimeSignature as grob-interface from Staff/Time_signature_engraver
    0 B acknowledges LedgerLineSpanner as grob-interface from Staff/Ledger_line_engraver
    0 B acknowledges StaffSymbol as grob-interface from Staff/Staff_symbol_engraver
    0 B acknowledges VerticalAxisGroup as grob-interface from Staff/Axis_group_engraver
    0 B acknowledges StaffSpacing as grob-interface from Staff/Separating_line_group_engraver
    0 B process_acknowledged
    0 A process_acknowledged
    0 A acknowledges NonMusicalPaperColumn as grob-interface from Score/Paper_column_engraver
    0 A acknowledges PaperColumn as grob-interface from Score/Paper_column_engraver
    0 A acknowledges PaperColumn as grob-interface from Voice/C
    0 A acknowledges Clef as grob-interface from Staff/Clef_engraver
    0 A acknowledges TimeSignature as grob-interface from Staff/Time_signature_engraver
    0 A acknowledges LedgerLineSpanner as grob-interface from Staff/Ledger_line_engraver
    0 A acknowledges StaffSymbol as grob-interface from Staff/Staff_symbol_engraver
    0 A acknowledges VerticalAxisGroup as grob-interface from Staff/Axis_group_engraver
    0 A acknowledges SystemStartBar as grob-interface from Score/System_start_delimiter_engraver
    0 A acknowledges SpacingSpanner as grob-interface from Score/Spacing_engraver
    0 A acknowledges VerticalAlignment as grob-interface from Score/Vertical_align_engraver
    0 A acknowledges NonMusicalPaperColumn as grob-interface from Staff/B
    0 A acknowledges StaffSpacing as grob-interface from Staff/Separating_line_group_engraver
    0 A acknowledges BreakAlignment as grob-interface from Score/Break_align_engraver
    0 A acknowledges LeftEdge as grob-interface from Staff/Clef_engraver
    0 A acknowledges BreakAlignGroup as grob-interface from Score/Break_align_engraver
    0 A acknowledges BreakAlignGroup as grob-interface from Score/Break_align_engraver
    0 A acknowledges BreakAlignGroup as grob-interface from Score/Break_align_engraver
    0 A process_acknowledged
    0 D process_acknowledged
    0 C process_acknowledged
    0 B process_acknowledged
    0 B acknowledges LeftEdge as grob-interface from Staff/Clef_engraver
    0 B process_acknowledged
    0 A process_acknowledged
    0 D stop_timestep
    0 C stop_timestep
    0 B stop_timestep
    0 A stop_timestep
    1/4 D process_acknowledged
    1/4 C process_acknowledged
    1/4 B process_acknowledged
    1/4 A process_acknowledged
    1/4 A acknowledges NonMusicalPaperColumn as grob-interface from Score/Paper_column_engraver
    1/4 A acknowledges PaperColumn as grob-interface from Score/Paper_column_engraver
    1/4 A process_acknowledged
    1/4 D stop_timestep
    1/4 C stop_timestep
    1/4 B stop_timestep
    1/4 A stop_timestep
    ");
}
