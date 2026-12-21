//! SMuFL font metadata, glyph metrics and outlines.

mod json;

use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

use ttf_parser::{Face, GlyphId, OutlineBuilder};

use json::Json;

const BRAVURA_OTF: &[u8] = include_bytes!("../fonts/Bravura.otf");
const BRAVURA_METADATA: &str = include_str!("../fonts/Bravura.json");
const GLYPH_NAMES: &str = include_str!("../fonts/glyphnames.json");

/// A SMuFL font.
pub struct Font {
    face: Face<'static>,
    name: String,
    glyphs: HashMap<String, Glyph>,
    engraving_defaults: EngravingDefaults,
}

/// A glyph's code point and metrics.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub code_point: char,
    pub bbox: Option<BBox>,
    pub advance_width: Option<f64>,
    pub anchors: Vec<(String, Point)>,
    id: GlyphId,
}

impl Glyph {
    pub fn anchor(&self, name: &str) -> Option<Point> {
        self.anchors.iter().find(|(anchor, _)| anchor == name).map(|&(_, point)| point)
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BBox {
    pub sw: Point,
    pub ne: Point,
}

/// SMuFL's engraving defaults, or `None` where the font does not provide a default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EngravingDefaults {
    pub arrow_shaft_thickness: Option<f64>,
    pub barline_separation: Option<f64>,
    pub beam_spacing: Option<f64>,
    pub beam_thickness: Option<f64>,
    pub bracket_thickness: Option<f64>,
    pub dashed_barline_dash_length: Option<f64>,
    pub dashed_barline_gap_length: Option<f64>,
    pub dashed_barline_thickness: Option<f64>,
    pub h_bar_thickness: Option<f64>,
    pub hairpin_thickness: Option<f64>,
    pub leger_line_extension: Option<f64>,
    pub leger_line_thickness: Option<f64>,
    pub lyric_line_thickness: Option<f64>,
    pub octave_line_thickness: Option<f64>,
    pub pedal_line_thickness: Option<f64>,
    pub repeat_barline_dot_separation: Option<f64>,
    pub repeat_ending_line_thickness: Option<f64>,
    pub slur_endpoint_thickness: Option<f64>,
    pub slur_midpoint_thickness: Option<f64>,
    pub staff_line_thickness: Option<f64>,
    pub stem_thickness: Option<f64>,
    pub sub_bracket_thickness: Option<f64>,
    pub text_enclosure_thickness: Option<f64>,
    pub text_font_family: Vec<String>,
    pub thick_barline_thickness: Option<f64>,
    pub thin_barline_thickness: Option<f64>,
    pub thin_thick_barline_separation: Option<f64>,
    pub tie_endpoint_thickness: Option<f64>,
    pub tie_midpoint_thickness: Option<f64>,
    pub tuplet_bracket_thickness: Option<f64>,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PathCommand {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    QuadTo(f32, f32, f32, f32),
    CurveTo(f32, f32, f32, f32, f32, f32),
    Close,
}

/// Why a font couldn't be loaded.
#[derive(Debug, PartialEq)]
pub enum FontError {
    /// The font file isn't OpenType.
    Otf(String),
    /// The metadata isn't JSON.
    Json { line: usize, column: usize, message: &'static str },
    /// The metadata isn't laid out as SMuFL describes.
    Metadata(String),
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FontError::Otf(message) => write!(f, "can't read the font file: {message}"),
            FontError::Json { line, column, message } => {
                write!(f, "the metadata isn't JSON, at {line}:{column}: {message}")
            },
            FontError::Metadata(message) => write!(f, "unexpected font metadata: {message}"),
        }
    }
}

impl std::error::Error for FontError {}

impl Font {
    pub fn bravura() -> &'static Font {
        static BRAVURA: OnceLock<Font> = OnceLock::new();
        BRAVURA.get_or_init(|| Font::parse(BRAVURA_OTF, BRAVURA_METADATA).expect("Bravura loads"))
    }

    pub fn parse(otf: &'static [u8], metadata: &str) -> Result<Font, FontError> {
        let face = Face::parse(otf, 0).map_err(|error| FontError::Otf(error.to_string()))?;
        let metadata = json::parse(metadata)?;
        let Some(Json::String(name)) = metadata.get("fontName") else {
            return Err(FontError::Metadata("no fontName".into()));
        };

        let mut names: Vec<_> = code_points().iter().map(|(name, &c)| (name.as_str(), c)).collect();
        for (name, entry) in section(&metadata, "optionalGlyphs")? {
            names.push((name, code_point(entry).ok_or_else(|| invalid("optionalGlyphs", name))?));
        }
        let mut glyphs = HashMap::new();
        for (name, code_point) in names {
            let Some(id) = face.glyph_index(code_point) else {
                continue;
            };
            let glyph = Glyph { code_point, bbox: None, advance_width: None, anchors: vec![], id };
            glyphs.insert(name.to_string(), glyph);
        }

        for (name, entry) in section(&metadata, "glyphBBoxes")? {
            if let Some(glyph) = glyphs.get_mut(name) {
                let (sw, ne) = (entry.get("bBoxSW"), entry.get("bBoxNE"));
                let (Some(sw), Some(ne)) = (sw.and_then(point), ne.and_then(point)) else {
                    return Err(invalid("glyphBBoxes", name));
                };
                glyph.bbox = Some(BBox { sw, ne })
            }
        }

        for(name, entry) in section(&metadata, "glyphAdvanceWidths")? {
            if let Some(glyph) = glyphs.get_mut(name) {
                let &Json::Number(width) = entry else {
                    return Err(invalid("glyphAdvanceWidths", name));
                };
                glyph.advance_width = Some(width);
            }
        }

        for(name, entry) in section(&metadata, "glyphsWithAnchors")? {
            if let Some(glyph) = glyphs.get_mut(name) {
                let Json::Object(anchors) = entry else {
                    return Err(invalid("glyphsWithAnchors", name));
                };
                for (anchor, at) in anchors {
                    let at = point(at).ok_or_else(|| invalid("glyphsWithAnchors", name))?;
                    glyph.anchors.push((anchor.clone(), at));
                }
            }
        }

        let engraving_defaults = engraving_defaults(&metadata)?;
        Ok(Font{ face, name: name.clone(), glyphs, engraving_defaults })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The glyph SMuFL calls `name`, if the font has it.
    pub fn glyph(&self, name: &str) -> Option<&Glyph> {
        self.glyphs.get(name)
    }

    /// Every glyph the font has, in no particular order.
    pub fn glyphs(&self) -> impl Iterator<Item = (&str, &Glyph)> {
        self.glyphs.iter().map(|(name, glyph)| (name.as_str(), glyph))
    }

    pub fn engraving_defaults(&self) -> &EngravingDefaults {
        &self.engraving_defaults
    }

    pub fn units_per_staff_space(&self) -> f64 {
        f64::from(self.face.units_per_em()) / 4.0
    }

    /// The outline of the glyph SMuFL calls `name`, if the font has it.
    pub fn outline(&self, name: &str) -> Option<Vec<PathCommand>> {
        let glyph = self.glyph(name)?;
        let mut outline = Outline(vec![]);
        self.face.outline_glyph(glyph.id, &mut outline);
        Some(outline.0)
    }
}

struct Outline(Vec<PathCommand>);

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push(PathCommand::MoveTo(x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.push(PathCommand::LineTo(x, y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.push(PathCommand::QuadTo(x1, y1, x, y))
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.push(PathCommand::CurveTo(x1, y1, x2, y2, x, y))
    }

    fn close(&mut self) {
        self.0.push(PathCommand::Close)
    }
}

fn code_points() -> &'static HashMap<String, char> {
    static CODE_POINTS: OnceLock<HashMap<String, char>> = OnceLock::new();
    CODE_POINTS.get_or_init(|| {
        let Ok(Json::Object(glyphs)) = json::parse(GLYPH_NAMES) else {
            panic!("glyphnames.json is an object");
        };
        let code_point = |entry| code_point(entry).expect("each glyph has a code point");
        glyphs.iter().map(|(name, entry)| (name.clone(), code_point(entry))).collect()
    })
}

fn code_point(entry: &Json) -> Option<char> {
    let Some(Json::String(text)) = entry.get("codepoint") else {
        return None;
    };
    char::from_u32(u32::from_str_radix(text.strip_prefix("U+")?, 16).ok()?)
}

fn point(value: &Json) -> Option<Point> {
    if let Json::Array(xy) = value
        && let [Json::Number(x), Json::Number(y)] = xy.as_slice()
    {
        return Some(Point { x: *x, y: *y });
    }
    None
}

fn section<'a>(metadata: &'a Json, key: &str) -> Result<&'a [(String, Json)], FontError> {
    match metadata.get(key) {
        None => Ok(&[]),
        Some(Json::Object(members)) => Ok(members),
        Some(_) => Err(FontError::Metadata(format!("{key} isn't an object"))),
    }
}

fn invalid(section: &str, name: &str) -> FontError {
    FontError::Metadata(format!("{section} has a bad entry for {name}"))
}

fn engraving_defaults(metadata: &Json) -> Result<EngravingDefaults, FontError> {
    let mut defaults = EngravingDefaults::default();
    for (key, value) in section(metadata, "engravingDefaults")? {
        let bad = || invalid("engravingDefaults", key);
        let field = match key.as_str() {
            "arrowShaftThickness" => &mut defaults.arrow_shaft_thickness,
            "barlineSeparation" => &mut defaults.barline_separation,
            "beamSpacing" => &mut defaults.beam_spacing,
            "beamThickness" => &mut defaults.beam_thickness,
            "bracketThickness" => &mut defaults.bracket_thickness,
            "dashedBarlineDashLength" => &mut defaults.dashed_barline_dash_length,
            "dashedBarlineGapLength" => &mut defaults.dashed_barline_gap_length,
            "dashedBarlineThickness" => &mut defaults.dashed_barline_thickness,
            "hBarThickness" => &mut defaults.h_bar_thickness,
            "hairpinThickness" => &mut defaults.hairpin_thickness,
            "legerLineExtension" => &mut defaults.leger_line_extension,
            "legerLineThickness" => &mut defaults.leger_line_thickness,
            "lyricLineThickness" => &mut defaults.lyric_line_thickness,
            "octaveLineThickness" => &mut defaults.octave_line_thickness,
            "pedalLineThickness" => &mut defaults.pedal_line_thickness,
            "repeatBarlineDotSeparation" => &mut defaults.repeat_barline_dot_separation,
            "repeatEndingLineThickness" => &mut defaults.repeat_ending_line_thickness,
            "slurEndpointThickness" => &mut defaults.slur_endpoint_thickness,
            "slurMidpointThickness" => &mut defaults.slur_midpoint_thickness,
            "staffLineThickness" => &mut defaults.staff_line_thickness,
            "stemThickness" => &mut defaults.stem_thickness,
            "subBracketThickness" => &mut defaults.sub_bracket_thickness,
            "textEnclosureThickness" => &mut defaults.text_enclosure_thickness,
            "textFontFamily" => {
                let Json::Array(names) = value else {
                    return Err(bad());
                };
                let names = names.iter().map(|name| match name {
                    Json::String(name) => Some(name.clone()),
                    _ => None,
                });
                defaults.text_font_family = names.collect::<Option<_>>().ok_or_else(bad)?;
                continue;
            }
            "thickBarlineThickness" => &mut defaults.thick_barline_thickness,
            "thinBarlineThickness" => &mut defaults.thin_barline_thickness,
            "thinThickBarlineSeparation" => &mut defaults.thin_thick_barline_separation,
            "tieEndpointThickness" => &mut defaults.tie_endpoint_thickness,
            "tieMidpointThickness" => &mut defaults.tie_midpoint_thickness,
            "tupletBracketThickness" => &mut defaults.tuplet_bracket_thickness,
            _ => continue,
        };
        let &Json::Number(number) = value else {
            return Err(bad());
        };
        *field = Some(number);
    }
    Ok(defaults)
}
