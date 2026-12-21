use std::fmt::Debug;
use crate::source::{SourceMap, Span};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

impl Severity {
    fn label(self) -> &'static str {
        match self {
            Severity::Warning => "warning",
            Severity::Error => "error",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    /// The location of the problem, or `None` for problems with no place in source.
    pub span: Option<Span>,
    pub message: String,
}

impl Diagnostic {
    /// Renders this diagnostic as a string in the following format:
    ///
    /// ```text
    /// a.ly:2:6: error: unknown escaped string: '\foo'
    /// { c4
    ///      \foo d }
    /// ```
    pub fn render(&self, sources: &SourceMap) -> String {
        let severity = self.severity.label();
        let Some(span) = self.span else {
            return format!("{severity}: {}\n", self.message);
        };
        let file = sources.file(span.file);
        let pos = file.line_col(span.start);
        let (before, after) = file.split_line_at(span.start);
        let indent = " ".repeat(pos.col as usize - 1);
        format!(
            "{}:{}:{}: {severity}: {}\n{before}\n{indent}{after}\n",
            file.name(), pos.line, pos.col, self.message
        )
    }
}

/// Collects diagnostics in the order they're raised.
#[derive(Debug, Default)]
pub struct Diagnostics {
    list: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn error(&mut self, span: Span, message: impl Into<String>) {
        self.push(Severity::Error, span, message.into())
    }

    pub fn warning(&mut self, span: Span, message: impl Into<String>) {
        self.push(Severity::Warning, span, message.into())
    }

    pub fn push(&mut self, severity: Severity, span: Span, message: String) {
        self.list.push(Diagnostic { severity, span: Some(span), message });
    }

    pub fn push_unplaced(&mut self, severity: Severity, message: String) {
        self.list.push(Diagnostic { severity, span: None, message })
    }

    pub fn has_errors(&self) -> bool {
        self.list.iter().any(|d| d.severity == Severity::Error)
    }

    pub fn all(&self) -> &[Diagnostic] {
        &self.list
    }

    pub fn render(&self, sources: &SourceMap) -> String {
        self.list.iter().map(|d| d.render(sources)).collect()
    }
}
