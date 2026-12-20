use crate::{Music, Pitch, Symbol, Value};

pub(super) fn make_relative(music: &Music, mut reference: Pitch) -> Pitch {
    if music.name() == Symbol::new("RelativeOctaveMusic") {
        return reference;
    }
    if let Some(written) = music.pitch() {
        reference = relative(written, reference);
        music.set(Symbol::new("pitch"), Value::Pitch(reference));
    }
    if let Some(element) = music.element() {
        reference = make_relative(&element, reference);
    }
    for element in music.elements() {
        reference = make_relative(&element, reference);
    }
    reference
}

fn relative(written: Pitch, reference: Pitch) -> Pitch {
    let step = i32::from(written.step());
    let nearest = (reference.steps() - step + 3).div_euclid(7);
    Pitch::new(nearest + written.octave() + 1, written.step(), written.alteration())
}
