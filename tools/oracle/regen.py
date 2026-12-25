"""Rewrite the files in tests/fixtures that come from LilyPond, with the lilypond on PATH
(2.24.4 so far):

  <name>.trace.txt    for every fixture: what trace.ily prints while LilyPond translates
                      it, then LilyPond's warnings and errors about the fixture, as
                      line:col: severity: message. Ones with no place in it are left out,
                      and so are the ones in LEFT_OUT.
  <name>.grobs.txt    for every fixture: what grobs.ily prints, with only the translators
                      in translators.txt, in the contexts it names.
  <name>.display.scm  for each fixture that has one: what \\displayMusic prints for the
                      music, which must start on line 2.
  <name>.layout.txt   for each fixture that has one: where layout.ily says LilyPond puts
                      each grob, with its full layout.
  <name>.stencils.txt for the same fixtures: each grob that draws something, with its
                      layer and the shapes it draws, from layout.ily's draw lines.
  emmentaler.txt      the glyph, attach and setting lines layout.ily prints for all of
                      those, once each, sorted.

And in crates/lily-core/src/grob:

  properties.txt      the name of every grob property LilyPond has, sorted.

Usage: python tools/oracle/regen.py
"""
import pathlib
import re
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor

ORACLE = pathlib.Path(__file__).resolve().parent
FIXTURES = ORACLE.parent.parent / "tests" / "fixtures"
GROB = ORACLE.parent.parent / "crates" / "lily-core" / "src" / "grob"
METRICS = ("glyph ", "attach ", "setting ")
# LilyPond says this about every key with quarter tones, though it draws them (D39).
LEFT_OUT = ("Incomplete keyAlterationOrder for key signature",)


def lilypond(lines, folder, name):
    """Runs LilyPond on `lines` as `name`.ly in `folder`, and returns what it printed."""
    path = folder / f"{name}.ly"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    run = subprocess.run(
        ["lilypond", "-dno-print-pages", "-I", str(ORACLE), "-o", str(folder / name), str(path)],
        capture_output=True, encoding="utf-8", errors="replace", timeout=120,
    )
    assert run.returncode == 0, run.stderr
    return run


def reduced_layout(folder):
    """Writes reduced.ily in `folder`: a layout whose contexts have only the translators in
    translators.txt. Checks that LilyPond calls them in the order that file gives."""
    ours = {}
    for line in (ORACLE / "translators.txt").read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            context, _, names = line.partition(":")
            ours[context] = names.split()
    lookup = "(ly:context-def-lookup (ly:output-def-lookup $defaultlayout name) 'consists)"
    run = lilypond([
        '\\version "2.24.0"',
        f"#(for-each (lambda (name) (format #t \"~a:~{{ ~a~}}\\n\" name {lookup})) '({' '.join(ours)}))",
    ], folder, "consists")
    removes = []
    for line in run.stdout.splitlines():
        context, _, names = line.partition(":")
        # LilyPond lists them in the reverse of the order it calls them in.
        theirs = names.split()[::-1]
        kept = [name for name in theirs if name in ours[context]]
        assert kept == ours[context], (context, kept, ours[context])
        dropped = " ".join(f'\\remove "{name}"' for name in theirs if name not in kept)
        removes.append(f"  \\context {{ \\{context} {dropped} }}")
    (folder / "reduced.ily").write_text("\\layout {\n" + "\n".join(removes) + "\n}\n",
                                        encoding="utf-8")


def properties(folder):
    run = lilypond([
        '\\version "2.24.0"',
        '#(for-each (lambda (name) (format #t "~a\\n" name)) all-backend-properties)',
    ], folder, "properties")
    names = sorted(run.stdout.split())
    (GROB / "properties.txt").write_bytes("".join(f"{name}\n" for name in names).encode("utf-8"))
    print("properties.txt", len(names), "lines")


def rewrite(folder, source):
    """Rewrites the files of the fixture `source`, and returns the metrics it uses."""
    name = source.stem
    metrics = set()
    lines = source.read_text(encoding="utf-8").splitlines()

    # The include goes on the \version line, so the line numbers stay the same.
    run = lilypond([lines[0] + ' \\include "trace.ily"'] + lines[1:], folder, name)
    trace = run.stdout.replace("\r\n", "\n")
    place = re.compile(rf"(?:^|[\\/]){re.escape(name)}\.ly:(\d+):(\d+): (warning|error): (.*)")
    for line in run.stderr.splitlines():
        if (found := place.search(line)) and found[4] not in LEFT_OUT:
            trace += "{}:{}: {}: {}\n".format(*found.groups())
    (FIXTURES / f"{name}.trace.txt").write_bytes(trace.encode("utf-8"))
    print(f"{name}.trace.txt", len(trace.splitlines()), "lines")

    run = lilypond([lines[0] + ' \\include "reduced.ily" \\include "grobs.ily"'] + lines[1:],
                   folder, name)
    grobs = run.stdout.replace("\r\n", "\n")
    (FIXTURES / f"{name}.grobs.txt").write_bytes(grobs.encode("utf-8"))
    print(f"{name}.grobs.txt", len(grobs.splitlines()), "lines")

    display = FIXTURES / f"{name}.display.scm"
    if display.exists():
        run = lilypond([lines[0], "\\void \\displayMusic " + lines[1]] + lines[2:], folder, name)
        display.write_bytes(run.stdout.replace("\r\n", "\n").encode("utf-8"))
        print(display.name, len(run.stdout.splitlines()), "lines")

    layout = FIXTURES / f"{name}.layout.txt"
    if layout.exists():
        run = lilypond([lines[0] + ' \\include "layout.ily"'] + lines[1:], folder, name)
        printed = run.stdout.replace("\r\n", "\n").splitlines(keepends=True)
        metrics = {line for line in printed if line.startswith(METRICS)}
        placed = "".join(line for line in printed if not line.startswith((*METRICS, "draw ")))
        layout.write_bytes(placed.encode("utf-8"))
        print(layout.name, len(placed.splitlines()), "lines")
        drawn = [line.removeprefix("draw ") for line in printed if line.startswith("draw ")]
        (FIXTURES / f"{name}.stencils.txt").write_bytes("".join(drawn).encode("utf-8"))
        print(f"{name}.stencils.txt", len(drawn), "lines")
    return metrics


with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    reduced_layout(folder)
    properties(folder)
    with ThreadPoolExecutor(8) as pool:
        used = pool.map(lambda source: rewrite(folder, source), sorted(FIXTURES.glob("*.ly")))
        metrics = set().union(*used)

(FIXTURES / "emmentaler.txt").write_bytes("".join(sorted(metrics)).encode("utf-8"))
print("emmentaler.txt", len(metrics), "lines")
