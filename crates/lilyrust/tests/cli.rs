//! The command (D36). Each test runs the real binary in a folder of its own. LilyPond
//! 2.24.4 was run on the same files, and does the same except where a test says so.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const GOOD: &str = "\\version \"2.24.0\"\n{ c'1 }\n";
const TWO: &str = "\\version \"2.24.0\"\n{ c'1 }\n{ d'1 }\n";
const WARNS: &str = "\\version \"2.24.0\"\n{ c'2 | c'2 }\n";
const ERRS: &str = "\\version \"2.24.0\"\n{ c'1 \\foo d'1 }\n";

/// A fresh folder for the test `name`, holding `files`.
fn folder(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    for (path, text) in files {
        let path = folder.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    folder
}

/// Every SVG in `folder` and the folders in it, sorted.
fn svgs(folder: &PathBuf) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        if path.is_dir() {
            found.extend(svgs(&path).into_iter().map(|below| format!("{name}/{below}")));
        } else if name.ends_with(".svg") {
            found.push(name);
        }
    }
    found.sort();
    found
}

/// Runs `lilyrust` with `args`, split at spaces, in a folder holding `files`. Gives its
/// exit code, the SVGs it wrote and its messages.
fn run(name: &str, files: &[(&str, &str)], args: &str) -> (i32, Vec<String>, String) {
    let files: Vec<_> = files.iter().map(|&(path, text)| (path, text.as_bytes())).collect();
    run_in(&folder(name, &files), args)
}

fn run_in(folder: &PathBuf, args: &str) -> (i32, Vec<String>, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_lilyrust"));
    let output = command.args(args.split(' ')).current_dir(folder).output().unwrap();
    assert!(output.stdout.is_empty(), "messages go to stderr");
    let messages = String::from_utf8(output.stderr).unwrap();
    (output.status.code().unwrap(), svgs(folder), messages)
}

/// The last line is in our own words.
#[test]
fn a_good_file() {
    let (code, svgs, messages) = run("good", &[("good.ly", GOOD)], "good.ly");
    assert_eq!((code, svgs), (0, vec!["good.svg".into()]));
    insta::assert_snapshot!(messages, @"
    LilyRust 0.1.0
    Processing `good.ly'
    Parsing...
    Interpreting music...
    Preprocessing graphical objects...
    Drawing systems...
    Success: compilation completed!
    ");
}

/// LilyPond would put both scores of `two.ly` on one page.
#[test]
fn several_files_and_scores() {
    let files = [("two.ly", TWO), ("errs.ly", ERRS), ("warns.ly", WARNS), ("empty.ly", "{ }")];
    let args = "two.ly missing.ly errs.ly warns.ly empty.ly";
    let (code, svgs, messages) = run("several", &files, args);
    assert_eq!(code, 1);
    assert_eq!(svgs, ["errs.svg", "two-1.svg", "two.svg", "warns.svg"]);
    insta::assert_snapshot!(messages, @r#"
    LilyRust 0.1.0
    Processing `two.ly'
    Parsing...
    Interpreting music...
    Preprocessing graphical objects...
    Interpreting music...
    Preprocessing graphical objects...
    Drawing systems...
    warning: cannot find file: `missing.ly'
    Processing `errs.ly'
    Parsing...
    errs.ly:2:7: error: unknown escaped string: `\foo'
    { c'1 
          \foo d'1 }
    Interpreting music...
    Preprocessing graphical objects...
    Drawing systems...
    Processing `warns.ly'
    Parsing...
    Interpreting music...
    warns.ly:2:7: warning: barcheck failed at: 1/2
    { c'2 
          | c'2 }
    Preprocessing graphical objects...
    Drawing systems...
    Processing `empty.ly'
    Parsing...
    Interpreting music...
    empty.ly:1:1: warning: skipping zero-duration score

    { }
    empty.ly:1:1: warning: to suppress this, consider adding a spacer rest

    { }
    fatal error: failed files: "missing.ly errs.ly"
    "#);
}

#[test]
fn log_levels() {
    let files = [("warns.ly", WARNS), ("errs.ly", ERRS)];
    let mut out = String::new();
    for args in ["-l NONE", "-s", "-l ERROR", "-l WARNING", "-l basic", "-l PROGRESS"] {
        let (code, _, messages) = run("levels", &files, &format!("{args} warns.ly errs.ly"));
        assert_eq!(code, 1);
        // Just the first line of each message.
        let first = |line: &&str| !line.is_empty() && !line.starts_with(['{', ' ']);
        out += &format!("{args}\n");
        for line in messages.lines().filter(first) {
            out += &format!("    {line}\n");
        }
    }
    insta::assert_snapshot!(out, @r#"
    -l NONE
    -s
        errs.ly:2:7: error: unknown escaped string: `\foo'
        fatal error: failed files: "errs.ly"
    -l ERROR
        errs.ly:2:7: error: unknown escaped string: `\foo'
        fatal error: failed files: "errs.ly"
    -l WARNING
        warns.ly:2:7: warning: barcheck failed at: 1/2
        errs.ly:2:7: error: unknown escaped string: `\foo'
        fatal error: failed files: "errs.ly"
    -l basic
        LilyRust 0.1.0
        Processing `warns.ly'
        warns.ly:2:7: warning: barcheck failed at: 1/2
        Processing `errs.ly'
        errs.ly:2:7: error: unknown escaped string: `\foo'
        fatal error: failed files: "errs.ly"
    -l PROGRESS
        LilyRust 0.1.0
        Processing `warns.ly'
        warns.ly:2:7: warning: barcheck failed at: 1/2
        Processing `errs.ly'
        errs.ly:2:7: error: unknown escaped string: `\foo'
        fatal error: failed files: "errs.ly"
    "#);
}

/// LilyPond would write `other.svg.svg` for `-o other.svg`.
#[test]
fn names() {
    let cases: &[(&str, &[&str])] = &[
        ("good", &["good.svg"]),
        ("a.b.ly", &["a.b.svg"]),
        ("a.b", &["a.b.svg"]),
        ("noext", &["noext.svg"]),
        ("sub/deep.ly", &["deep.svg"]),
        ("-o sub good.ly", &["sub/good.svg"]),
        ("-o other good.ly", &["other.svg"]),
        ("-o other.svg good.ly", &["other.svg"]),
        ("-o v1.2 two.ly", &["v1.2-1.svg", "v1.2.svg"]),
        ("-o sub/x good.ly", &["sub/x.svg"]),
        ("-dcrop two.ly", &["two-1.cropped.svg", "two-1.svg", "two.cropped.svg", "two.svg"]),
        ("-dcrop -dno-crop good.ly", &["good.svg"]),
        ("-dcrop=#f good.ly", &["good.svg"]),
        ("--svg -f svg -dbackend=svg good.ly", &["good.svg"]),
    ];
    let files = [
        ("good.ly", GOOD),
        ("a.b.ly", GOOD),
        ("noext", GOOD),
        ("sub/deep.ly", GOOD),
        ("two.ly", TWO),
    ];
    for (args, expected) in cases {
        let (code, svgs, messages) = run("names", &files, args);
        assert_eq!(code, 0, "{args}: {messages}");
        assert_eq!(svgs, *expected, "{args}");
    }
}

/// LilyPond would silently keep only the last one.
#[test]
fn two_scores_with_one_name() {
    for args in ["-s a/x.ly b/x.ly", "-s -o x a/x.ly b/y.ly"] {
        let files = [("a/x.ly", GOOD), ("b/x.ly", ERRS), ("b/y.ly", ERRS)];
        let folder = folder("same", &files.map(|(path, text)| (path, text.as_bytes())));
        let (code, svgs, messages) = run_in(&folder, args);
        assert_eq!((code, svgs), (1, vec!["x.svg".into()]), "{args}");
        assert!(messages.contains("error: two scores would both be `x.svg'\n"), "{messages}");
        let svg = fs::read_to_string(folder.join("x.svg")).unwrap();
        assert_eq!(svg.matches("noteheadWhole\" x").count(), 1, "the first file's");
    }
}

#[test]
fn a_folder_that_is_not_there() {
    let (code, svgs, messages) = run("no_folder", &[("good.ly", GOOD)], "-s -o no/x good.ly");
    assert_eq!((code, svgs.len()), (1, 0));
    assert!(messages.starts_with("error: cannot write `no/x.svg': "), "{messages}");
    assert!(messages.ends_with("fatal error: failed files: \"good.ly\"\n"), "{messages}");
}

/// Formats we can't write stop the command, where LilyPond would write a PDF. An option
/// it doesn't know is only a warning.
#[test]
fn unsupported_options() {
    for args in ["--pdf good.ly", "-f pdf good.ly", "-dbackend=ps good.ly", "-I . good.ly", "-s"] {
        let (code, svgs, _) = run("unsupported", &[("good.ly", GOOD)], args);
        assert_eq!((code, svgs.len()), (2, 0), "{args}");
    }
    let args = "-l WARNING -dpaper-size=a5 good.ly";
    let (code, svgs, messages) = run("unknown", &[("good.ly", GOOD)], args);
    assert_eq!((code, svgs.len()), (0, 1));
    assert_eq!(messages, "warning: ignoring unknown option: -dpaper-size=a5\n");
}

/// A byte-order mark is skipped, and text that isn't UTF-8 is a warning.
#[test]
fn encodings() {
    let bom = [b"\xef\xbb\xbf", GOOD.as_bytes()].concat();
    let folder = folder("encodings", &[("bom.ly", &bom), ("latin.ly", b"% caf\xe9\n{ c'1 }\n")]);
    let (code, svgs, messages) = run_in(&folder, "-l WARNING bom.ly latin.ly");
    assert_eq!((code, svgs.len()), (0, 2));
    assert_eq!(messages, "latin.ly:1:6: warning: non-UTF-8 input\n% caf\n     \u{fffd}\n");
}

/// Off unless asked for, where LilyPond's are on. They end in the line, the characters
/// before the place, and the column with tabs counted to 8.
#[test]
fn links() {
    let text = "{\r\n\tc'2 d'2 \\bar \"|.\"\r\n}\r\n";
    let folder = folder("links", &[("a&b/é#1.ly", text.as_bytes())]);
    let links = |args| {
        run_in(&folder, args);
        let svg = fs::read_to_string(folder.join("é#1.svg")).unwrap();
        let links = svg.split("href=\"textedit://").skip(1);
        let links = links.map(|rest| rest.split('"').next().unwrap().to_string());
        let mut links: Vec<_> = links.collect();
        links.dedup();
        links
    };
    assert_eq!(links("a&b/é#1.ly"), [""; 0]);
    assert_eq!(links("-dpoint-and-click -dno-point-and-click a&b/é#1.ly"), [""; 0]);
    let links = links("-dpoint-and-click a&b/é#1.ly");
    // The folder's own path, which can hold anything, comes before `/links/`.
    let after = |link: &String| link.split("/links/").last().unwrap().to_string();
    assert!(links.iter().all(|link| link.contains("/links/")), "the full path: {links:?}");
    assert!(links.iter().all(|link| !link.contains([' ', '\\'])), "{links:?}");
    insta::assert_snapshot!(links.iter().map(after).collect::<Vec<_>>().join("\n"), @"
    a%26b/%c3%a9%231.ly:2:9:17
    a%26b/%c3%a9%231.ly:2:1:9
    a%26b/%c3%a9%231.ly:2:5:13
    ");
}
