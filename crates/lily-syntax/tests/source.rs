//! Line and column numbering. The expected positions are the ones LilyPond 2.24.4
//! reported for an error at `\foo` in the same text.

use lily_syntax::{LineCol, SourceMap};

const VERSION: &str = "\\version \"2.24.0\"\n";

/// Line and column of the first `needle` in `text`.
fn pos(text: &str, needle: &str) -> LineCol {
    let mut map = SourceMap::default();
    let id = map.add("test.ly", text);
    let offset = text.find(needle).expect("needle not in text") as u32;
    map.file(id).line_col(offset)
}

fn lc(line: u32, col: u32) -> LineCol {
    LineCol { line, col }
}

#[test]
fn ascii() {
    let text = format!("{VERSION}{{ c4 \\foo d }}\n");
    assert_eq!(pos(&text, "\\foo"), lc(2, 6));
}

#[test]
fn multibyte_characters_count_once() {
    let text = format!("{VERSION}{{ c4 \"éé\" \\foo d }}\n");
    assert_eq!(pos(&text, "\\foo"), lc(2, 11));
}

#[test]
fn tabs_advance_to_next_multiple_of_8() {
    let cases = [
        ("{\tc4\t\\foo d }\n", 17),
        ("{ c\t\\foo }\n", 9),
        ("\t\t\\foo\n", 17),
        ("\"é\"\t\\foo\n", 9),
    ];
    for (line, col) in cases {
        let text = format!("{VERSION}{line}");
        assert_eq!(pos(&text, "\\foo"), lc(2, col), "line {line:?}");
    }
}

#[test]
fn crlf_line_endings() {
    let text = "\\version \"2.24.0\"\r\n{ c4\r\n  d \\foo e }\r\n";
    assert_eq!(pos(text, "\\foo"), lc(3, 5));
}

#[test]
fn start_of_line_is_column_1() {
    let text = format!("{VERSION}\\foo\n{{ c4 }}\n");
    assert_eq!(pos(&text, "\\foo"), lc(2, 1));
    assert_eq!(pos(&text, "\\version"), lc(1, 1));
}

#[test]
fn end_of_file() {
    let mut map = SourceMap::default();
    let newline = map.add("a.ly", "c4\n");
    let no_newline = map.add("b.ly", "c4");
    assert_eq!(map.file(newline).line_col(3), lc(2, 1));
    assert_eq!(map.file(no_newline).line_col(2), lc(1, 3));
}

#[test]
fn offset_inside_line_ending_counts_as_line_end() {
    let mut map = SourceMap::default();
    let id = map.add("a.ly", "c4\r\nd4\n");
    assert_eq!(map.file(id).line_col(2), lc(1, 3)); // the \r
    assert_eq!(map.file(id).line_col(3), lc(1, 3)); // the \n
}

#[test]
fn files_keep_their_ids_names_and_text() {
    let mut map = SourceMap::default();
    let a = map.add("a.ly", "{ c }");
    let b = map.add("dir/b.ly", "{ d }");
    assert_ne!(a, b);
    assert_eq!(map.file(a).id(), a);
    assert_eq!(map.file(b).id(), b);
    assert_eq!(map.file(b).name(), "dir/b.ly");
    assert_eq!(map.file(b).text(), "{ d }");
}
