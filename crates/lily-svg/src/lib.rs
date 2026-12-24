//! SVG output backend.

use lily_core::{Engraving, Part};
use lily_font::{Font, PathCommand};
use lily_syntax::Span;

/// A staff space in millimetres, when the staff is 20 points high.
const STAFF_SPACE: f64 = 5.0 * 25.4 / 72.27;

/// Draws `engraving` as an SVG, cropped to the music. `font` is the one it was laid out with.
pub fn render(
    engraving: &Engraving,
    font: &Font,
    link: impl Fn(Span) -> Option<String>,
) -> String {
    let font_name: String = font.name().chars().filter(|c| c.is_alphanumeric()).collect();
    let mut glyphs = Vec::new();
    let mut music = Vec::new();
    for grob in &engraving.grobs {
        let Some(stencil) = &grob.stencil  else {
            continue;
        };
        let url = grob.span.and_then(&link).map(|url| url.replace('&', "&amp;"));
        if let Some(url) = &url {
            music.push(format!(r#"<a href="{url}" style="color:inherit">"#));
        }
        music.push(format!(r#"<g class="{}">"#, grob.name));
        let [x, y] = grob.at;
        for part in stencil.parts() {
            music.push(match *part {
                Part::Glyph { name, at, size } => {
                    if !glyphs.contains(&name) {
                        glyphs.push(name);
                    }
                    let (x, y) = (number(x + at[0]), number(-y - at[1]));
                    let place = if size == 1.0 {
                        format!(r#"x="{x}" y="{y}""#)
                    } else {
                        format!(r#"transform="translate({x} {y}) scale({})""#, number(size))
                    };
                    format!(r##"<use href="#{font_name}-{name}" {place}/>"##)
                },
                Part::Box { extent: [across, up], blot } => {
                    let (x, y) = (number(x + across.start), number(-y - up.end));
                    let (w, h) = (number(across.length()), number(up.length()));
                    let r = number(blot / 2.0);
                    format!(r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/>"#)
                },
            });
        }
        music.push("</g>".into());
        if url.is_some() {
            music.push("</a>".into())
        }
    }
    let scale = number(1.0 / font.units_per_staff_space());
    let outlines: Vec<_> = glyphs.into_iter().map(|name| {
        let d = path(&font.outline(name).unwrap_or_default());
        format!(r#"<path id="{font_name}-{name}" transform="scale({scale} -{scale})" d="{d}"/>"#)
    }).collect();

    let [x, y] = engraving.extent;
    let (width, height) = (x.length(), y.length());
    let view = [x.start, -y.end, width, height].map(number).join(" ");
    let [w, h] = [width, height].map(|length| format!("{:.2}mm", length * STAFF_SPACE));
    let frame = format!(r#"width="{w}" height="{h}" viewBox="{view}""#);
    let mut lines = vec![
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {frame} fill="currentColor">"#),
        "<defs>".into(),
    ];
    lines.extend(outlines);
    lines.push("</defs>".into());
    lines.extend(music);
    lines.push("</svg>\n".into());
    lines.join("\n")
}

/// `x` with at most 4 decimals.
fn number(x: f64) -> String {
    let text = format!("{x:.4}");
    match text.trim_end_matches('0').trim_end_matches('.') {
        "-0" => "0".into(),
        text => text.into(),
    }
}

/// An outline as SVG path data.
fn path(outline: &[PathCommand]) -> String {
    let command = |letter: char, points: &[f32]| {
        let points: Vec<_> = points.iter().map(|&x| number(x.into())).collect();
        format!("{letter}{}", points.join(" "))
    };
    outline.iter().map(|part| match *part {
        PathCommand::MoveTo(x, y) => command('M', &[x, y]),
        PathCommand::LineTo(x, y) => command('L', &[x, y]),
        PathCommand::QuadTo(x1, y1, x, y) => command('Q', &[x1, y1, x, y]),
        PathCommand::CurveTo(x1, y1, x2, y2, x, y) => command('C', &[x1, y1, x2, y2, x, y]),
        PathCommand::Close => "Z".into(),
    }).collect()
}
