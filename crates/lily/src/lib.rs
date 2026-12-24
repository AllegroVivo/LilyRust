//! Runs the stages that turn a LilyRust file into engraved music.

use std::sync::Arc;

use lily_core::{Engraving, Layout, lower, translate};
use lily_syntax::{Builtins, Diagnostics, SourceFile, parse};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Stage {
    Parsing,
    /// Translating a score's music into grobs.
    Interpreting,
    /// Laying out the score's grobs.
    Preprocessing,
}

pub fn engrave(
    file: &Arc<SourceFile>,
    diagnostics: &mut Diagnostics,
    mut on_stage: impl FnMut(Stage, &Diagnostics),
) -> Vec<Engraving> {
    let layout = Layout::default();
    on_stage(Stage::Parsing, diagnostics);
    let parsed = parse(file, &mut Builtins::default(), diagnostics);
    let mut engravings = Vec::new();
    for music in lower(&parsed, diagnostics) {
        on_stage(Stage::Interpreting, diagnostics);
        if let Some(grobs) = translate(&music, &layout, diagnostics) {
            on_stage(Stage::Preprocessing, diagnostics);
            engravings.push(lily_core::engrave(grobs, &layout, diagnostics));
        }
    }
    engravings
}
