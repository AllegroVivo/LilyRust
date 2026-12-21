use lily_syntax::{Diagnostics, Severity};

use super::Typesetter;
use crate::{Grobs, Procedure, Symbol, Value};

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
    let mut diagnostics = Diagnostics::default();
    let mut ts = Typesetter::new(grobs, &mut diagnostics);
    assert_eq!(ts.property(stem, Symbol::new("X-offset")), Some(Value::Bool(false)));
    let [diagnostic] = diagnostics.all() else {
        panic!("one diagnostic: {:?}", diagnostics.all());
    };
    assert_eq!(diagnostic.severity, Severity::Error);
    let message = "programming error: cyclic dependency: Stem's X-offset needs itself";
    assert_eq!(diagnostic.message, message);
}
