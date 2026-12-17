use std::sync::Arc;

/// Index of a file in a [`SourceMap`]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FileId(u32);

/// A byte range `start..end` (end exclusive) in one source file.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    pub file: FileId,
    pub start: u32,
    pub end: u32
}

/// A 1-based line and column pair.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LineCol {
    pub line: u32,
    pub col: u32,
}

/// A single source file.
#[derive(Debug)]
pub struct SourceFile {
    id: FileId,
    name: String,
    text: String,
    /// Byte offset of the starts of each line. Always `0` for the first entry.
    line_starts: Vec<u32>,
}

impl SourceFile {
    fn new(id: FileId, name: String, text: String) -> SourceFile {
        assert!(
            u32::try_from(text.len()).is_ok(),
            "source files over 4 GiB are not supported."
        );
        let line_starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i as u32 + 1))
            .collect();
        SourceFile { id, name, text, line_starts }
    }

    pub fn id(&self) -> FileId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// 1-based line and column of byte `offset`.
    pub fn line_col(&self, offset: u32) -> LineCol {
        let (index, before, _) = self.locate(offset);
        LineCol { line: index as u32 + 1, col: visual_width(before) + 1 }
    }

    /// The line containing `offset`, split at `offset`.
    pub(crate) fn split_line_at(&self, offset: u32) -> (&str, &str) {
        let (_, before, after) = self.locate(offset);
        (before, after)
    }

    /// The 0-based index of the line holding `offset` and that line split at `offset`.
    fn locate(&self, offset: u32) -> (usize, &str, &str) {
        let index = self.line_starts.partition_point(|&s| s <= offset) - 1;
        let start = self.line_starts[index] as usize;
        let end = self.line_starts
            .get(index + 1)
            .map_or(self.text.len(), |&s| s as usize);
        let line = &self.text()[start..end];
        let line = line.strip_suffix('\n').unwrap_or(line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let (before, after) = line.split_at((offset as usize - start).min(line.len()));
        (index, before, after)
    }
}

/// Columns taken up by `s`.
fn visual_width(s: &str) -> u32 {
    let mut col = 0;
    for c in s.chars() {
        col += if c == '\t' { 8 - col % 8 } else { 1 };
    }
    col
}

/// Every source file of a single run.
///
/// Files are in an `Arc` so the lexer may keep a handle on one file while an
/// `\include` adds another to the map.
#[derive(Debug, Default)]
pub struct SourceMap {
    files: Vec<Arc<SourceFile>>,
}

impl SourceMap {
    pub fn add(&mut self, name: impl Into<String>, text: impl Into<String>) -> FileId {
        let id = FileId(self.files.len() as u32);
        let file = SourceFile::new(id, name.into(), text.into());
        self.files.push(Arc::new(file));
        id
    }

    /// Gets the file named by `id`. Panics if `id` is from a different map.
    pub fn file(&self, id: FileId) -> &Arc<SourceFile> {
        &self.files[id.0 as usize]
    }
}
