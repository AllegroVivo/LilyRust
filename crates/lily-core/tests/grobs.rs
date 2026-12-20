//! Grobs (D25, D27). Each fixture's `.grobs.txt` is what LilyPond 2.24.4 printed with
//! `tools/oracle/grobs.ily`, keeping only the translators that `tools/oracle/translators.txt`
//! names: each score's grobs, grouped by the moment each was made at, with its maker, its
//! parents and what was set on it. The `Printer` translator here prints ours the same way.
//! `python tools/oracle/regen.py` rewrites the `.grobs.txt` files.

mod common;

use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;

use common::{lower_text, translate_text};
use lily_core::{
    Axis, ContextId, GrobId, Layout, Moment, Side, Source, Symbol, Translation, Translator, Value,
    translate,
};
use lily_syntax::Diagnostics;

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
];

const TRANSLATORS: &str = include_str!("../../../tools/oracle/translators.txt");

/// Prints what `grobs.ily` prints.
struct Printer {
    out: Rc<RefCell<String>>,
    /// Each grob made in the score so far, the moment it was made at, and its maker.
    made: Vec<(GrobId, Moment, String)>,
}

impl Printer {
    fn name(&self, cx: &Translation, grob: GrobId) -> String {
        let name = cx.grobs().def(grob).name;
        match self.made.iter().find(|(id, ..)| *id == grob) {
            Some((_, moment, _)) => format!("{name}@{:?}", moment.main()),
            None => name.to_string(),
        }
    }

    fn value(&self, cx: &Translation, value: &Value) -> String {
        match value {
            Value::Exact(n) => format!("{n:?}"),
            Value::Symbol(s) => s.name().to_string(),
            Value::Pair(pair) => {
                format!("({} . {})", self.value(cx, &pair.0), self.value(cx, &pair.1))
            },
            Value::Moment(moment) => format!("(moment \"{:?}\")", moment.main()),
            Value::Grob(grob) => self.name(cx, *grob),
            other => panic!("the printer doesn't print {other:?}"),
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
        let mut properties: Vec<_> = grobs.properties(grob).collect();
        properties.sort_by_key(|(key, _)| key.name());
        for (key, value) in properties {
            writeln!(out, "  {} {}", key.name(), self.value(cx, value)).unwrap();
        }
        out
    }
}

impl Translator for Printer {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["grob-interface"]
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        grob: GrobId,
        _: &str,
        source: Source,
    ) {
        let maker = format!("{}/{}", cx.name(source.context).name(), source.translator.name());
        self.made.push((grob, cx.now(), maker));
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        let Some(&Value::Grob(system)) = cx.get(context, Symbol::new("rootSystem")) else {
            panic!("the Score made a System");
        };
        let bound = |side| self.name(cx, cx.grobs().bound(system, side).expect("a bound"));
        let mut out = self.out.borrow_mut();
        writeln!(out, "System from {} to {}", bound(Side::Left), bound(Side::Right)).unwrap();
        for made in self.made.chunk_by(|a, b| a.1 == b.1) {
            writeln!(out, "@{:?}", made[0].1.main()).unwrap();
            let mut blocks: Vec<_> =
                made.iter().map(|(grob, _, maker)| self.block(cx, *grob, maker)).collect();
            blocks.sort();
            out.push_str(&blocks.concat());
        }
    }
}

/// What `Printer` prints for each score in `text`.
fn grobs(text: &str) -> String {
    let out = Rc::new(RefCell::new(String::new()));
    let mut layout = Layout::default();
    let shared = out.clone();
    layout.add_translator(Symbol::new("Printer"), move || {
        Box::new(Printer { out: shared.clone(), made: Vec::new() })
    });
    let score = layout.context_mut(Symbol::new("Score")).expect("a built-in context");
    score.consists.push(Symbol::new("Printer"));
    translate_text(text, &layout);
    out.take()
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
            cx.make_item("PaperColumn");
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
            cx.make_item("NonMusicalPaperColumn");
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
/// acknowledged in the same round.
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
    translate_text("{ c'4 }", &layout);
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
    0 B process_acknowledged
    0 A process_acknowledged
    0 A acknowledges NonMusicalPaperColumn as grob-interface from Score/Paper_column_engraver
    0 A acknowledges PaperColumn as grob-interface from Score/Paper_column_engraver
    0 A acknowledges PaperColumn as grob-interface from Voice/C
    0 A acknowledges NonMusicalPaperColumn as grob-interface from Staff/B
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
