//! The SVG of each fixture that lily-core lays out, with Bravura (D34). What each grob draws is
//! compared with LilyPond in lily-core's layout tests.

use lily_core::{Layout, engrave, lower, translate};
use lily_font::Font;
use lily_syntax::{Builtins, Diagnostics, SourceMap, Span, parse};

macro_rules! fixture {
    ($name:literal) => {
        ($name, include_str!(concat!("../../../tests/fixtures/", $name, ".ly")))
    };
}

const FIXTURES: &[(&str, &str)] = &[
    fixture!("m1"),
    fixture!("dots"),
    fixture!("stems"),
    fixture!("rests"),
    fixture!("time-3-4"),
    fixture!("time-2-2"),
    fixture!("spacing"),
    fixture!("clef-changes"),
    fixture!("short-rests"),
    fixture!("breves"),
    fixture!("bar-lines"),
    fixture!("key-changes"),
    fixture!("pickup"),
    fixture!("measures"),
    fixture!("accidental-layout"),
    fixture!("flags"),
];

fn svg(text: &str) -> String {
    svg_with(text, Font::bravura())
}

/// The SVG of `text`, laid out with Bravura and drawn with `font`.
fn svg_with(text: &str, font: &Font) -> String {
    linked(text, font, |_| None)
}

fn linked(text: &str, font: &Font, link: impl Fn(Span) -> Option<String>) -> String {
    let mut sources = SourceMap::default();
    let id = sources.add("test.ly", text);
    let mut diagnostics = Diagnostics::default();
    let parse = parse(sources.file(id), &mut Builtins::default(), &mut diagnostics);
    let music = lower(&parse, &mut diagnostics);
    let layout = Layout::default();
    let grobs = translate(&music[0], &layout, &mut diagnostics).expect("grobs");
    let engraving = engrave(grobs, &layout, &mut diagnostics);
    assert_eq!(diagnostics.render(&sources), "");
    lily_svg::render(&engraving, font, link)
}

#[test]
fn fixtures() {
    for &(name, text) in FIXTURES {
        insta::assert_snapshot!(name, svg(text));
    }
}

/// Each `<use>` has its outline, and each outline is written once and used.
#[test]
fn outlines_are_written_once() {
    let svg = svg("{ c'4 d'2. }");
    let between = |before: &str| {
        let ids = svg.split(before).skip(1).map(|rest| rest.split('"').next().expect("an id"));
        ids.collect::<Vec<_>>()
    };
    let ids = ["gClef", "timeSigCommon", "noteheadBlack", "noteheadHalf", "augmentationDot"];
    let mut ids = ids.map(|glyph| format!("Bravura-{glyph}"));
    let (mut written, mut used) = (between("id=\""), between("href=\"#"));
    ids.sort();
    written.sort();
    used.sort();
    assert_eq!(written, ids);
    assert_eq!(used, ids);
}

/// Some SMuFL fonts have spaces in their names, and an id can't.
#[test]
fn ids_have_no_spaces() {
    let otf = include_bytes!("../../lily-font/fonts/Bravura.otf");
    let metadata = include_str!("../../lily-font/fonts/Bravura.json");
    let named = metadata.replacen(r#""fontName": "Bravura""#, r#""fontName": "Bravura Two""#, 1);
    let font = Font::parse(otf, &named).expect("a font");
    assert_eq!(font.name(), "Bravura Two");
    let svg = svg_with("{ c'4 }", &font);
    assert!(svg.contains(r#"<path id="BravuraTwo-gClef""#));
    assert!(svg.contains(r##"<use href="#BravuraTwo-gClef""##));
}

/// Everything with a place in the source links to what `link` gives for it (D36).
#[test]
fn links() {
    let text = r"{ \clef treble c'1 }";
    let svg = linked(text, Font::bravura(), |span| {
        let from = &text[span.start as usize..span.end as usize];
        (from != r"\clef treble").then(|| format!("test:{from}?a&b"))
    });
    let start = svg.find("</defs>").expect("the end of the outlines");
    insta::assert_snapshot!(&svg[start..], @r##"
    </defs>
    <g class="LedgerLineSpanner">
    <rect x="8.1038" y="2.92" width="2.8324" height="0.16" rx="0.08"/>
    </g>
    <g class="StaffSymbol">
    <rect x="0" y="1.935" width="14.622" height="0.13" rx="0.065"/>
    <rect x="0" y="0.935" width="14.622" height="0.13" rx="0.065"/>
    <rect x="0" y="-0.065" width="14.622" height="0.13" rx="0.065"/>
    <rect x="0" y="-1.065" width="14.622" height="0.13" rx="0.065"/>
    <rect x="0" y="-2.065" width="14.622" height="0.13" rx="0.065"/>
    </g>
    <g class="BarLine">
    <rect x="14.462" y="-2" width="0.16" height="4" rx="0"/>
    </g>
    <a href="test:c'1?a&amp;b" style="color:inherit">
    <g class="NoteHead">
    <use href="#Bravura-noteheadWhole" x="8.676" y="3"/>
    </g>
    </a>
    <g class="Clef">
    <use href="#Bravura-gClef" x="0.8" y="1"/>
    </g>
    <g class="TimeSignature">
    <use href="#Bravura-timeSigCommon" x="4.98" y="0"/>
    </g>
    </svg>
    "##);
}
