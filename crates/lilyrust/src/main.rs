//! The `lilyrust` command.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf, absolute};
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{ArgAction, CommandFactory, Parser, ValueEnum};
use lily::Stage;
use lily_font::Font;
use lily_syntax::{Diagnostics, Severity, SourceFile, SourceMap, Span};

/// Typeset music from source files as SVG.
#[derive(Parser)]
#[command(name = "lilyrust", version, disable_version_flag = true)]
struct Args {
    /// The files to typeset.
    #[arg(required = true, value_name = "FILE")]
    files: Vec<PathBuf>,
    /// Write output to NAME, or into it if it's a folder.
    #[arg(short, long, value_name = "NAME")]
    output: Option<PathBuf>,
    /// Generate SVG files (default).
    #[arg(long = "svg")]
    _svg: bool,
    /// Generate files in FORMAT.
    #[arg(short = 'f', long = "formats", value_name = "FORMAT", value_parser = ["svg"])]
    _formats: Vec<String>,
    /// Set an option: crop, point-and-click or backend=svg.
    #[arg(short, long = "define-default", value_name = "SYM[=VAL]")]
    defines: Vec<String>,
    /// Print messages up to LEVEL.
    #[arg(short, long, value_name = "LEVEL", ignore_case = true, default_value = "INFO")]
    loglevel: Level,
    /// Print only errors, the same as --loglevel=ERROR.
    #[arg(short, long)]
    silent: bool,
    /// Print version.
    #[arg(short, long, action = ArgAction::Version)]
    version: (),
}

#[derive(Copy, Clone, PartialEq, PartialOrd, ValueEnum)]
#[value(rename_all = "UPPER")]
enum Level {
    None,
    Error,
    Warning,
    Basic,
    Progress,
    Info,
    Debug,
}

struct Run {
    level: Level,
    output: Option<PathBuf>,
    crop: bool,
    links: bool,
    written: HashSet<PathBuf>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let level = if args.silent { Level::Error } else { args.loglevel };
    let (crop, links, written) = (false, false, HashSet::new());
    let mut run = Run { level, output: args.output, crop, links, written };
    for define in &args.defines {
        run.define(define);
    }
    run.say(Level::Basic, concat!("LilyRust ", env!("CARGO_PKG_VERSION")));
    let mut failed = Vec::new();
    for path in &args.files {
        if !run.typeset(path) {
            failed.push(path.display().to_string());
        }
    }
    if failed.is_empty() {
        run.say(Level::Basic, "Success: compilation completed!");
        ExitCode::SUCCESS
    } else {
        run.say(Level::Error, format!("fatal error: failed files: \"{}\"", failed.join(" ")));
        ExitCode::FAILURE
    }
}

impl Run {
    fn say(&self, level: Level, message: impl AsRef<str>) {
        if level <= self.level {
            eprintln!("{}", message.as_ref())
        }
    }

    /// Sets a `-d` option, such as `crop`, `no-crop` or `crop=#f`.
    fn define(&mut self, define: &str) {
        let (name, value) = define.split_once('=').unwrap_or((define, "#t"));
        let (name, on) = match name.strip_prefix("no-") {
            Some(name) => (name, false),
            None => (name, value != "#f"),
        };
        match name {
            "crop" => self.crop = on,
            "point-and-click" => self.links = on,
            "backend" if value == "svg" => {},
            "backend" => {
                let message = format!("there's no {value} backend at this point");
                Args::command().error(ErrorKind::InvalidValue, message).exit()
            },
            _ => self.say(Level::Warning, format!("warning: ignoring unknown option: -d{define}")),
        }
    }

    /// Writes an SVG for each score in the file at `path`.
    fn typeset(&mut self, path: &Path) -> bool {
        let with_ly = path.with_added_extension("ly");
        let Some(path) = [path, &with_ly].into_iter().find(|path| path.is_file()) else {
            self.say(Level::Warning, format!("warning: cannot find file: `{}'", path.display()));
            return false;
        };
        self.say(Level::Basic, format!("Processing `{}'", path.display()));
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.say(Level::Error, format!("error: cannot read `{}': {error}", path.display()));
                return false;
            },
        };
        let bytes = bytes.strip_prefix("\u{feff}".as_bytes()).unwrap_or(&bytes);
        let mut sources = SourceMap::default();
        let file = sources.add(path.display().to_string(), String::from_utf8_lossy(bytes));
        let mut diagnostics = Diagnostics::default();
        if let Err(error) = str::from_utf8(bytes) {
            let at = error.valid_up_to() as u32;
            diagnostics.warning(Span { file, start: at, end: at }, "non-UTF-8 input");
        }

        let mut shown = 0;
        let mut show = |diagnostics: &Diagnostics| {
            for diagnostic in &diagnostics.all()[shown..] {
                let level = match diagnostic.severity {
                    Severity::Warning => Level::Warning,
                    Severity::Error => Level::Error,
                };
                self.say(level, diagnostic.render(&sources).trim_end_matches('\n'));
            }
            shown = diagnostics.all().len();
        };
        let source = sources.file(file);
        let engravings = lily::engrave(source, &mut diagnostics, |stage, diagnostics| {
            show(diagnostics);
            self.say(Level::Info, match stage {
                Stage::Parsing => "Parsing...",
                Stage::Interpreting => "Interpreting music...",
                Stage::Preprocessing => "Preprocessing graphical objects...",
            });
        });
        show(&diagnostics);
        if !engravings.is_empty() {
            self.say(Level::Info, "Drawing systems...");
        }

        let mut ok = !diagnostics.has_errors();
        let name = self.output_name(path);
        for (n, engraving) in engravings.iter().enumerate() {
            let svg = lily_svg::render(engraving, Font::bravura(), |span| {
                self.links.then(|| textedit(path, source, span))
            });
            let mut name = name.clone();
            if n > 0 {
                name.push(format!("-{n}"));
            }
            ok &= self.write(&name, ".svg", &svg);
            if self.crop {
                ok &= self.write(&name, ".cropped.svg", &svg);
            }
        }
        ok
    }

    /// Where the SVG for `path` goes, without its extension.
    fn output_name(&self, path: &Path) -> OsString {
        let stem = path.file_stem().expect("a file has a name");
        match &self.output {
            None => stem.into(),
            Some(folder) if folder.is_dir() => folder.join(stem).into(),
            Some(name) if name.extension().is_some_and(|extension| extension == "svg") => {
                name.with_extension("").into()
            },
            Some(name) => name.into(),
        }
    }

    /// Writes `svg` to `name` with `suffix` added. Returns whether the write was successful.
    fn write(&mut self, name: &OsString, suffix: &str, svg: &str) -> bool {
        let mut path = name.clone();
        path.push(suffix);
        let path = PathBuf::from(path);
        let shown = path.display();
        if self.written.contains(&path) {
            self.say(Level::Error, format!("error: two scores would both be `{shown}'"));
            return false;
        }
        if let Err(error) = fs::write(&path, svg) {
            self.say(Level::Error, format!("error: cannot write `{shown}': {error}"));
            return false;
        }
        self.written.insert(path)
    }
}

/// A link to a place in the source: the line, the characters before it, and the
/// column, counting tabs.
fn textedit(path: &Path, source: &SourceFile, span: Span) -> String {
    let path = absolute(path).expect("the current folder exists");
    let mut url = String::from("textedit://");
    for byte in path.display().to_string().bytes() {
        match byte {
            b'\\' => url.push('/'),
            b'/' | b':' | b'-' | b'.' | b'_' | b'~' => url.push(byte.into()),
            _ if byte.is_ascii_alphanumeric() => url.push(byte.into()),
            _ => url.push_str(&format!("%{byte:02x}")),
        }
    }
    let at = source.line_col(span.start);
    let before = &source.text()[..span.start as usize];
    let characters = before.chars().rev().take_while(|&c| c != '\n').count();
    url + &format!(":{}:{characters}:{}", at.line, at.col)
}
