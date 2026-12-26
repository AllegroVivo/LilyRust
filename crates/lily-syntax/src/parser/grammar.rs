use super::{Parser, Resolution};
use crate::bindings::{Binding, LanguageChange, Param, ParamType};
use crate::source::Span;
use crate::token::{Token, TokenKind};
use crate::tree::NodeKind;

/// How many blocks and calls may be open at once.
const MAX_DEPTH: usize = 256;

impl Parser<'_> {
    pub(super) fn file(&mut self) {
        // No flush first - starting trivia belongs to the file itself.
        self.builder.start_node(NodeKind::File);
        while let Some(token) = self.peek() {
            if self.starts_top_level(token){
                self.music();
            } else {
                self.unexpected(Some(token), None);
                self.skip(Self::starts_top_level);
            }
        }

        self.flush_trivia();
        self.finish();
    }

    /// Ensures that notes, resets, strings, and durations can't start at the top level.
    fn starts_top_level(&self, token: Token) -> bool {
        match token.kind {
            TokenKind::Word | TokenKind::Unsigned | TokenKind::String => false,
            TokenKind::EscapedWord => {
                !matches!(self.binding(token), Some(Binding::Duration { .. }))
            },
            kind => starts_music(kind),
        }
    }

    /// Puts the next token, and any after it up to one where parsing can resume, in an
    /// Error node.
    fn skip(&mut self, resume: fn(&Self, Token) -> bool) {
        self.start(NodeKind::Error);
        self.bump();
        while let Some(token) = self.peek() && !resume(self, token) {
            self.bump();
        }
        self.finish();
    }

    /// A single music expression.
    fn music(&mut self) {
        let token = self.peek().expect("music needs a token");
        match token.kind {
            TokenKind::LBrace => self.block(NodeKind::Sequential, TokenKind::RBrace),
            TokenKind::DoubleAngleOpen => {
                self.block(NodeKind::Simultaneous, TokenKind::DoubleAngleClose)
            },
            TokenKind::Word => match self.text(token) {
                "r" => self.rest(NodeKind::Rest),
                "s" => self.rest(NodeKind::Skip),
                _ => self.note(),
            },
            TokenKind::Unsigned => self.note(),
            TokenKind::EscapedWord => self.escaped(token),
            TokenKind::Pipe => {
                self.wrap(NodeKind::BarCheck);
            },
            TokenKind::HashScheme | TokenKind::DollarScheme => self.scheme(),
            TokenKind::String => {
                self.error(token.span, "string outside of text script or \\lyricmode");
                self.wrap(NodeKind::Error);
            },
            TokenKind::UnterminatedString | TokenKind::UnterminatedScheme => self.unterminated(token),
            kind => unreachable!("music can't start with {kind:?}"),
        }
    }

    /// `{ ... }` or `<< ... >>`.
    fn block(&mut self, kind: NodeKind, closer: TokenKind) {
        if !self.enter() {
            return;
        }
        self.start(kind);
        self.bump();
        self.closers.push(closer);
        loop {
            match self.peek() {
                Some(token) if token.kind == closer => {
                    self.bump();
                    break;
                }
                Some(token) if starts_music(token.kind) => self.music(),
                Some(token) if self.closers.contains(&token.kind) => {
                    self.unexpected(Some(token), None);
                    break;
                }
                Some(token) => {
                    self.unexpected(Some(token), None);
                    self.skip(|_, t| starts_music(t.kind) || is_closer(t.kind));
                },
                None => {
                    self.unexpected(None, None);
                    break;
                },
            }
        }
        self.closers.pop();
        self.finish();
        self.depth -= 1;
    }

    /// A note: a pitch with any `!` or `?` after it, a duration, or both.
    fn note(&mut self) {
        self.start(NodeKind::Note);
        let pitched = self.at(TokenKind::Word);
        if pitched {
            self.pitch();
            self.accidental_marks(TokenKind::Exclamation);
            self.accidental_marks(TokenKind::Question);
            self.late_octave_marks("badly placed octave marks");
        }
        if self.starts_duration() {
            self.duration();
            if pitched {
                self.late_octave_marks("octave marks must precede duration");
            }
        }
        self.finish();
    }

    /// Keeps octave marks that aren't right after the note name in an `Error` node.
    fn late_octave_marks(&mut self, message: &str) {
        if !self.at_octave_mark() {
            return;
        }
        let token = self.peek().expect("at an octave mark");
        self.error(token.span, message);
        self.start(NodeKind::Error);
        while self.at_octave_mark() {
            self.bump();
        }
        self.finish();
    }

    fn accidental_marks(&mut self, mark: TokenKind) {
        let mut is_on = false;
        while self.at(mark) {
            let token = self.bump();
            if is_on {
                let text = self.text(token);
                let message = format!("this `{text}' cancels out the `{text}' before it");
                self.diagnostics.warning(token.span, message);
            }
            is_on = !is_on;
        }
    }

    /// A note name and its octave marks.
    fn pitch(&mut self) {
        self.start(NodeKind::Pitch);
        let token = self.peek().expect("pitch needs a word");
        match self.bindings.note_name(self.text(token)) {
            Some(name) => {
                self.bump_resolved(Resolution::NoteName(name));
            },
            None => {
                let message = format!("not a note name: {}", self.text(token));
                self.error(token.span, message);
                self.wrap(NodeKind::Error);
            },
        }
        while self.at_octave_mark() {
            self.bump();
        }
        self.finish();
    }

    fn at_octave_mark(&mut self) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Quote | TokenKind::Comma))
    }

    /// A rest `r` or a skip `s`, and an optional duration.
    fn rest(&mut self, kind: NodeKind) {
        self.start(kind);
        self.bump();
        if self.starts_duration() {
            self.duration();
        }
        self.finish();
    }

    fn starts_duration(&mut self) -> bool {
        self.peek().is_some_and(|token| self.is_duration(token))
    }

    fn is_duration(&self, token: Token) -> bool {
        match token.kind {
            TokenKind::Unsigned => true,
            TokenKind::EscapedWord => {
                matches!(self.binding(token), Some(Binding::Duration { .. }))
            },
            _ => false,
        }
    }

    /// `4` or `\breve`, then dots, then multipliers such as `*2` or `*3/2`.
    fn duration(&mut self) {
        self.start(NodeKind::Duration);
        let token = self.peek().expect("duration needs a token");
        if token.kind == TokenKind::Unsigned {
            if self.text(token).parse::<u32>().is_ok_and(u32::is_power_of_two) {
                self.bump();
            } else {
                self.error(token.span, "not a duration");
                self.wrap(NodeKind::Error);
            }
        } else {
            let binding = self.binding(token).expect("is_duration checked the binding");
            self.bump_resolved(Resolution::Binding(binding));
        }
        while self.at(TokenKind::Dot) {
            self.bump();
        }
        while self.at(TokenKind::Star) {
            self.bump();
            if matches!(self.peek_kind(), Some(TokenKind::Unsigned | TokenKind::Fraction)) {
                self.bump();
            } else {
                let token = self.peek();
                self.unexpected(token, Some("number or fraction"));
                break;
            }
        }
        self.finish();
    }

    /// An escaped word.
    fn escaped(&mut self, token: Token) {
        if self.text(token) == "\\version" {
            self.version();
            return;
        }
        match self.binding(token) {
            Some(Binding::Duration { .. }) => self.note(),
            Some(binding @ Binding::Function { .. }) => self.call(binding),
            Some(binding @ Binding::Language) => {
                let name = self.nth(1).filter(|&arg| self.is_string(arg));
                self.call(binding);
                if let Some(name) = name && !self.gave_up {
                    self.set_language(name);
                }
            },
            Some(Binding::Mode { .. }) => {
                self.diagnostics.warning(token.span, "Ignoring non-music expression");
                self.wrap(NodeKind::Error);
            },
            None => self.unknown_escape(token),
        }
    }

    fn unknown_escape(&mut self, token: Token) {
        let message = format!("unknown escaped string: `{}'", self.text(token));
        self.error(token.span, message);
        self.wrap(NodeKind::Error);
    }

    /// Reports a string or Scheme expression cut off by the end of the input.
    fn unterminated(&mut self, token: Token) {
        let message = match token.kind {
            TokenKind::UnterminatedString => "EOF found inside string",
            _ => "EOF found inside a Scheme expression",
        };
        let after_opening = Span { start: token.span.start + 1, ..token.span };
        self.error(after_opening, message);
        self.wrap(NodeKind::Error);
    }

    /// `\version "2.26.0"`.
    fn version(&mut self) {
        self.start(NodeKind::Version);
        self.bump();
        match self.peek() {
            Some(token) if token.kind == TokenKind::String => {
                self.bump();
            },
            Some(token) if token.kind == TokenKind::UnterminatedString => {
                self.unterminated(token);
            },
            token => {
                let span = token.map_or(self.end_of_input(), |t| t.span);
                self.error(span, "quoted string expected after \\version");
            },
        }
        self.finish();
    }

    /// `#...` or `$...`.
    fn scheme(&mut self) {
        let token = self.wrap(NodeKind::Scheme);
        let message = "Scheme is not supported yet, ignoring this expression";
        self.diagnostics.warning(token.span, message);
    }

    /// A call: `\name`, then its arguments.
    fn call(&mut self, binding: Binding) {
        let params = match &binding {
            Binding::Function { params } => params.clone(),
            Binding::Language => vec![Param::required(ParamType::String)],
            Binding::Duration { .. } | Binding::Mode { .. } => { 
                unreachable!("a duration isn't a call")
            },
        };
        if !self.enter() {
            return;
        }
        self.start(NodeKind::Call);
        self.bump_resolved(Resolution::Binding(binding));
        self.arguments(&params);
        self.finish();
        self.depth -= 1;
    }

    /// Reads each parameter's argument, or skips it if it's optional and doesn't fit.
    fn arguments(&mut self, params: &[Param]) {
        for (index, &param) in params.iter().enumerate() {
            let token = self.peek();
            match token {
                Some(t) if t.kind == TokenKind::EscapedWord
                    && self.text(t) != "\\version" && self.binding(t).is_none() => {
                        self.unknown_escape(t);
                },
                Some(t) if matches!(t.kind, TokenKind::UnterminatedString | TokenKind::UnterminatedScheme) => {
                    self.unterminated(t);
                },
                Some(t) if self.fits(param, t) => self.argument(param.ty),
                _ if param.optional => {},
                Some(t) if self.starts_expression(t) => self.wrong_type(index + 1, param.ty, t),
                _ => {
                    self.unexpected(token, Some(expected_name(param.ty)));
                    return;
                },
            }
        }
    }

    /// Whether `token` starts an argument of the type `param` wants.
    fn fits(&mut self, param: Param, token: Token) -> bool {
        if matches!(token.kind, TokenKind::HashScheme | TokenKind::DollarScheme) {
            return !param.optional;
        }
        match param.ty {
            ParamType::Pitch => token.kind == TokenKind::Word && self.is_note_name(token),
            ParamType::Music => self.is_music(token),
            ParamType::String => self.is_string(token),
            ParamType::Fraction => token.kind == TokenKind::Fraction,
            ParamType::NumbersList => token.kind == TokenKind::Unsigned,
            ParamType::Mode => self.is_mode(token),
            ParamType::Duration => self.is_duration(token),
        }
    }

    /// Whether `token` names a mode, such as `\major`.
    fn is_mode(&self, token: Token) -> bool {
        token.kind == TokenKind::EscapedWord
            && matches!(self.binding(token), Some(Binding::Mode { .. }))
    }

    /// Whether `token` starts music that can be an argument.
    fn is_music(&self, token: Token) -> bool {
        match token.kind {
            TokenKind::LBrace
            | TokenKind::DoubleAngleOpen
            | TokenKind::Unsigned
            | TokenKind::Pipe => true,
            TokenKind::Word => !self.is_string(token),
            TokenKind::EscapedWord => self.binding(token).is_some() && !self.is_mode(token),
            _ => false,
        }
    }

    /// A string, or a bare word that isn't a note name, `r` or `s`.
    fn is_string(&self, token: Token) -> bool {
        match token.kind {
            TokenKind::String => true,
            TokenKind::Word => {
                !matches!(self.text(token), "r" | "s") && !self.is_note_name(token)
            },
            _ => false,
        }
    }

    /// Whether `token` starts something that's an argument of some type.
    fn starts_expression(&self, token: Token) -> bool {
        matches!(token.kind, TokenKind::Fraction | TokenKind::Real)
            || self.is_music(token)
            || self.is_string(token)
            || self.is_mode(token)
    }

    /// An argument that fits its parameter.
    fn argument(&mut self, ty: ParamType) {
        if matches!(self.peek_kind(), Some(TokenKind::HashScheme | TokenKind::DollarScheme)) {
            self.scheme();
            return;
        }
        match ty {
            ParamType::Pitch => self.pitch(),
            ParamType::Music => self.music(),
            ParamType::String => {
                self.wrap(NodeKind::String);
            },
            ParamType::Fraction => {
                self.wrap(NodeKind::Fraction);
            }
            ParamType::NumbersList => self.number_list(),
            ParamType::Mode => self.mode(),
            ParamType::Duration => self.duration(),
        }
    }
    
    fn mode(&mut self) {
        self.start(NodeKind::Mode);
        let token = self.peek().expect("mode needs a token");
        let binding = self.binding(token).expect("is_mode checked the binding");
        self.bump_resolved(Resolution::Binding(binding));
        self.finish();
    }

    /// Numbers separated by commas: `2,2,3`.
    fn number_list(&mut self) {
        self.start(NodeKind::NumberList);
        self.bump();
        while self.at(TokenKind::Comma) {
            self.bump();
            if self.at(TokenKind::Unsigned) {
                self.bump();
            } else {
                let token = self.peek();
                self.unexpected(token, Some("number"));
                break;
            }
        }
        self.finish();
    }

    /// Reads an argument of the wrong type into an Error node and reports it.
    fn wrong_type(&mut self, number: usize, ty: ParamType, token: Token) {
        let bare_word = token.kind == TokenKind::Word && self.is_string(token);
        self.start(NodeKind::Error);
        match token.kind {
            TokenKind::String | TokenKind::Unsigned | TokenKind::Fraction | TokenKind::Real => {
                self.bump();
            },
            _ if bare_word || self.is_mode(token) => {
                self.bump();
            },
            _ => self.music(),
        }
        self.finish();
        let text = &self.file.text()[token.span.start as usize..self.last_end as usize];
        let line = text.lines().next().unwrap_or_default();
        let found = if bare_word { format!("\"{line}\"")} else { line.to_string() };
        let name = type_name(ty);
        let message = format!("wrong type for argument {number}.  Expecting {name}, found {found}");
        self.error(token.span, message);
    }

    fn set_language(&mut self, arg: Token) {
        let text = self.text(arg);
        let name = match arg.kind {
            TokenKind::String => text[1..text.len() - 1].to_string(),
            _ => text.to_string(),
        };
        match self.bindings.set_language(&name) {
            LanguageChange::Switched => {},
            LanguageChange::Unsupported => {
                self.error(arg.span, format!("language `{name}' is not supported yet"))
            },
            LanguageChange::Unknown => {
                let message = format!("Could not find language `{name}'.  Ignoring.");
                self.diagnostics.warning(arg.span, message);
            },
        }
    }

    /// Counts one more open block or call. If that's too deep, reports it and puts the
    /// rest of the input in an Error node instead.
    fn enter(&mut self) -> bool {
        if self.depth < MAX_DEPTH {
            self.depth += 1;
            return true;
        }
        let token = self.peek().expect("enter needs a token");
        self.error(token.span, "music nested too deeply");
        self.start(NodeKind::Error);
        while self.peek().is_some() {
            self.bump();
        }
        self.finish();
        self.gave_up = true;
        false
    }
}

/// Whether `kind` can start music.
fn starts_music(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::LBrace
            | TokenKind::DoubleAngleOpen
            | TokenKind::Word
            | TokenKind::Unsigned
            | TokenKind::EscapedWord
            | TokenKind::Pipe
            | TokenKind::String
            | TokenKind::UnterminatedString
            | TokenKind::HashScheme
            | TokenKind::DollarScheme
            | TokenKind::UnterminatedScheme
    )
}

fn is_closer(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::RBrace | TokenKind::DoubleAngleClose)
}

fn type_name(ty: ParamType) -> &'static str {
    match ty {
        ParamType::Pitch => "pitch",
        ParamType::Music => "music",
        ParamType::String => "string",
        ParamType::Fraction => "fraction, as pair",
        ParamType::NumbersList => "number list",
        ParamType::Mode => "mode such as \\major",
        ParamType::Duration => "duration",
    }
}

/// How a syntax error names a parameter type it expected.
fn expected_name(ty: ParamType) -> &'static str {
    match ty {
        ParamType::Fraction => "fraction",
        ty => type_name(ty),
    }
}
