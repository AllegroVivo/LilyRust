use super::{ContextId, Translation, Translator};
use crate::{Moment, Rational, Symbol, Value};

/// Makes a bar number at each bar line that starts a measure.
#[derive(Default)]
pub(super) struct BarNumbers;

impl Translator for BarNumbers {
    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let at_start = Some(&Value::Moment(Moment::ZERO));
        let Some(&Value::Exact(bar)) = cx.get(context, Symbol::new("currentBarNumber")) else {
            panic!("currentBarNumber is a number");
        };
        if cx.get(context, Symbol::new("measurePosition")) != at_start || bar <= Rational::ONE {
            return;
        }
        let staves = match cx.get(context, Symbol::new("stavesFound")) {
            Some(Value::List(staves)) => staves.clone(),
            _ => [].into(),
        };
        let number = cx.make_item("BarNumber", None);
        let grobs = cx.grobs_mut();
        grobs.set(number, Symbol::new("text"), Value::String(bar.num().to_string().into()));
        for staff in staves.iter() {
            if let &Value::Grob(staff) = staff {
                grobs.push_object(number, Symbol::new("side-support-elements"), staff);
            }
        }
    }
}
