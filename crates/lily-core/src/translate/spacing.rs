use super::{ContextId, Source, Translation, Translator};
use crate::{GrobId, Moment, Symbol, Value};

/// Makes the score's SpacingSpanner, and tells each musical column how long the shortest
/// notes starting and sounding there are.
#[derive(Default)]
pub(super) struct Spacings {
    spanner: Option<GrobId>,
    /// The lengths of this timestep's note heads and rests.
    starting: Vec<Moment>,
    /// When each note head or rest still sounding ends, and its length.
    playing: Vec<(Moment, Moment)>,
}

impl Spacings {
    fn spanner(&self) -> GrobId {
        self.spanner.expect("the spanner starts in the first process_music")
    }
}

impl Translator for Spacings {
    fn acknowledges(&self) -> &'static [&'static str] {
        &["rhythmic-head-interface"]
    }

    fn process_music(&mut self, cx: &mut Translation, context: ContextId) {
        if self.spanner.is_none() {
            self.spanner = Some(cx.start_spanner("SpacingSpanner", context));
        }
    }

    fn acknowledge(
        &mut self,
        cx: &mut Translation,
        _: ContextId,
        head: GrobId,
        _: &'static str,
        _: Source,
    ) {
        let duration = cx.grobs().event(head).and_then(|event| event.duration());
        self.starting.push(duration.expect("note heads and rests have durations").length());
    }

    fn stop_timestep(&mut self, cx: &mut Translation, context: ContextId) {
        let now = cx.now();
        self.playing.retain(|&(end, _)| end > now);
        self.playing.extend(self.starting.iter().map(|&length| (now + length, length)));
        let starter = self.starting.drain(..).fold(Moment::INFINITY, Moment::min);
        let lengths = self.playing.iter().map(|&(_, length)| length);
        let playing = lengths.fold(Moment::INFINITY, Moment::min);
        let spanner = self.spanner();
        let (command, musical) = (cx.command_column(context), cx.musical_column(context));
        let grobs = cx.grobs_mut();
        grobs.set_object(command, Symbol::new("spacing"), spanner);
        grobs.set_object(musical, Symbol::new("spacing"), spanner);
        grobs.set(musical, Symbol::new("shortest-starter-duration"), Value::Moment(starter));
        grobs.set(musical, Symbol::new("shortest-playing-duration"), Value::Moment(playing));
    }

    fn finalize(&mut self, cx: &mut Translation, context: ContextId) {
        cx.end_spanner(self.spanner(), context);
    }
}
