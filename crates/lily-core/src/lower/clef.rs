pub(super) struct Clef {
    pub glyph: &'static str,
    pub position: i64,
    pub middle_c: i64,
    pub transposition: i64,
    pub style: &'static str,
}

/// `(name, glyph, clefPosition, middleCClefPosition)`
const CLEFS: &[(&str, &str, i64, i64)] = &[
    ("treble", "clefs.G", -2, -6),
    ("violin", "clefs.G", -2, -6),
    ("G", "clefs.G", -2, -6),
    ("G2", "clefs.G", -2, -6),
    ("french", "clefs.G", -4, -8),
    ("soprano", "clefs.C", -4, -4),
    ("mezzosoprano", "clefs.C", -2, -2),
    ("alto", "clefs.C", 0, 0),
    ("C", "clefs.C", 0, 0),
    ("tenor", "clefs.C", 2, 2),
    ("baritone", "clefs.C", 4, 4),
    ("varbaritone", "clefs.F", 0, 4),
    ("bass", "clefs.F", 2, 6),
    ("F", "clefs.F", 2, 6),
    ("subbass", "clefs.F", 4, 8),
    ("percussion", "clefs.percussion", 0, 0),
];

impl Clef {
    pub fn parse(text: &str) -> Option<Clef> {
        let split = text
            .match_indices(['_', '^'])
            .rev()
            .find_map(|(at, sign)| Some((at, sign, suffix(&text[at + 1..])?)));
        let (name, transposition, style) = match split {
            Some((at, sign, (number, style))) => {
                let steps = i64::from(number) - 1;
                (&text[..at], if sign == "_" { -steps } else { steps }, style)
            },
            None => (text, 0, "default"),
        };
        let &(_, glyph, position, middle_c) = CLEFS.iter().find(|clef| clef.0 == name)?;
        Some(Clef { glyph, position, middle_c: middle_c - transposition, transposition, style })
    }
}

fn suffix(text: &str) -> Option<(u32, &'static str)> {
    let start = text.find(|c: char| c.is_ascii_alphanumeric())?;
    let (before, rest) = text.split_at(start);
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    let (digits, after) = rest.split_at(end);
    if digits.starts_with('0') || after.contains(|c: char| c.is_ascii_alphanumeric()) {
        return None;
    }
    let style = match before {
        "(" => "parenthesized",
        "[" => "bracketed",
        _ => "default",
    };
    Some((digits.parse().ok()?, style))
}
