use super::{ContextId, Translation, Translator};
use crate::{Moment, Music, Rational, Symbol, Value};

pub(super) struct Timing {
    last: Moment,
}

impl Timing {
    pub(super) fn new() -> Timing {
        Timing { last: Moment::ZERO }
    }
}

impl Translator for Timing {
    fn listens_to(&self) -> &'static [&'static str] {
        &["bar-event"]
    }

    fn listen(&mut self, cx: &mut Translation, context: ContextId, event: &Music, _: &'static str) {
        if let Some(bar) = event.get(Symbol::new("bar-type")) {
            cx.set(context, Symbol::new("whichBar"), bar);
        }
    }

    fn initialize(&mut self, cx: &mut Translation, context: ContextId) {
        let length = measure_length(cx.get(context, Symbol::new("timeSignatureFraction")));
        cx.set(context, Symbol::new("measureLength"), Value::Moment(length));
        cx.set(context, Symbol::new("measurePosition"), Value::Moment(Moment::ZERO));
        cx.set(context, Symbol::new("currentBarNumber"), Value::Exact(Rational::ONE));
    }

    /// A `\bar` lasts one timestep.
    fn start_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        let length = moment(cx, context, "measureLength");
        let before = match cx.get(context, Symbol::new("partialLength")) {
            Some(&Value::Moment(left)) => length - left,
            _ => moment(cx, context, "measurePosition"),
        };
        let mut position = before + (cx.now() - self.last);
        let mut bar = match cx.get(context, Symbol::new("currentBarNumber")) {
            Some(&Value::Exact(bar)) => bar,
            _ => panic!("currentBarNumber is a number"),
        };
        while position >= length {
            position = position - length;
            bar = bar + Rational::ONE;
        }
        self.last = cx.now();
        cx.set(context, Symbol::new("measurePosition"), Value::Moment(position));
        cx.set(context, Symbol::new("currentBarNumber"), Value::Exact(bar));
        cx.unset(context, Symbol::new("whichBar"));
        cx.unset(context, Symbol::new("partialLength"));
        if position == Moment::ZERO {
            cx.set(context, Symbol::new("measureStartNow"), Value::Bool(true));
        }
    }

    /// Only the translators in this context and below see `measureStartNow`.
    fn stop_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        cx.unset(context, Symbol::new("measureStartNow"));
        let length = moment(cx, context, "measureLength");
        let mut left = length - moment(cx, context, "measurePosition");
        while left > length {
            left = left - length;
        }
        cx.add_moment(cx.now() + left);
    }
}

/// How long a measure of a time signature such as `(3 . 4)` is.
pub(super) fn measure_length(fraction: Option<&Value>) -> Moment {
    let Some(Value::Pair(pair)) = fraction else {
        panic!("timeSignatureFraction is a pair");
    };
    match &**pair {
        (Value::Exact(numerator), Value::Exact(denominator)) => {
            Moment::new(*numerator / *denominator)
        },
        _ => panic!("timeSignatureFraction is a pair of numbers"),
    }
}

fn moment(cx: &Translation, context: ContextId, key: &str) -> Moment {
    match cx.get(context, Symbol::new(key)) {
        Some(&Value::Moment(moment)) => moment,
        _ => panic!("{key} is a moment"),
    }
}
