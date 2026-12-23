use std::rc::Rc;
use super::{ContextId, Translation, Translator};
use crate::{Axis, GrobId, Markup, Rational, Symbol, Value};

/// /// Makes a clef where the clef changes, and one wherever the line may break.
#[derive(Default)]
pub(super) struct Clefs {
    /// The glyph, position, and transposition of the clef in effect.
    last: Option<[Option<Value>; 3]>,
}

impl Translator for Clefs {
    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        let get = |key| cx.get(context, Symbol::new(key)).cloned();
        let clef = [get("clefGlyph"), get("clefPosition"), get("clefTransposition")];
        let changed = self.last.as_ref() != Some(&clef);
        if changed || !cx.is_true(context, Symbol::new("forbidBreak")) {
            make_clef(cx, context, changed);
        }
        self.last = Some(clef);
    }
}

/// A clef that changes the clef shows wherever the line breaks. The glyph goes in
/// the clef's defaults.
fn make_clef(cx: &mut Translation, context: ContextId, changed: bool) {
    let get = |key| cx.get(context, Symbol::new(key)).cloned();
    let (glyph, position) = (get("clefGlyph"), get("clefPosition"));
    let (visibility, style) = (get("explicitClefVisibility"), get("clefTranspositionStyle"));
    let transposition = match get("clefTransposition") {
        Some(Value::Exact(transposition)) => transposition,
        _ => Rational::ZERO,
    };
    let origin = cx.origin(context, Symbol::new("clefGlyph"));
    let clef = cx.make_item("Clef", None);
    let grobs = cx.grobs_mut();
    grobs.set_origin(clef, origin);
    if let Some(glyph) = glyph {
        grobs.set_default(clef, Symbol::new("glyph"), glyph);
    }
    if let Some(position) = position {
        grobs.set(clef, Symbol::new("staff-position"), position);
    }
    if changed {
        if let Some(visibility) = visibility {
            grobs.set(clef, Symbol::new("break-visibility"), visibility);
        }
        grobs.set(clef, Symbol::new("non-default"), Value::Bool(true));
    }
    if transposition != Rational::ZERO {
        make_modifier(cx, clef, transposition, style);
    }
}

/// The 8 or 15 below or above a transposed clef.
fn make_modifier(cx: &mut Translation, clef: GrobId, steps: Rational, style: Option<Value>) {
    let number = steps.num().abs() + 1;
    let text = match style {
        Some(Value::Symbol(s)) if s == Symbol::new("parenthesized") => format!("({number})"),
        Some(Value::Symbol(s)) if s == Symbol::new("bracketed") => format!("[{number}]"),
        _ => number.to_string(),
    };
    let direction = if steps > Rational::ZERO { 1 } else { -1 };
    let modifier = cx.make_item("ClefModifier", None);
    let grobs = cx.grobs_mut();
    grobs.set_origin(modifier, grobs.origin(clef));
    grobs.set_parent(modifier, Axis::X, clef);
    grobs.set_parent(modifier, Axis::Y, clef);
    grobs.set(modifier, Symbol::new("direction"), Value::Exact(Rational::from(direction)));
    let text = Markup::VCenter(Rc::new(Markup::Text(text.into())));
    grobs.set(modifier, Symbol::new("text"), Value::Markup(text));
    grobs.push_object(modifier, Symbol::new("side-support-elements"), clef);
}
