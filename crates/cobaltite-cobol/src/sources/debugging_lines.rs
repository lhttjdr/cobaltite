//! The text of debugging lines, for REPLACING and REPLACE.
//!
//! "Text words within a debugging line participate in the matching rules as if
//! the letter "D" did not appear in the indicator area." Such a line is one
//! comment for everything else, so it is only taken apart for that, and
//! [`super::Replacing`] makes plain comments of what is left.

use std::any::Any;
use std::collections::VecDeque;

use cobaltite_core::data::tokens;
use cobaltite_core::sources::{Source, TokenSeparationLogic, Unseen};
use cobaltite_core::{Data, Tag, TokenRef};

use super::replacing::replacement_data_of;

/// Whether this is a part of the text of a debugging line. Other comments are
/// not in the program text area.
pub fn is_debugging_text(t: &TokenRef) -> bool {
    t.has_tags(&[Tag::COMMENT, Tag::PROGRAM_TEXT_AREA])
}

/// A token which comes to be on a debugging line, or stays there, as a comment.
pub(crate) fn as_comment(t: &TokenRef) -> TokenRef {
    if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.has_tag(Tag::END_OF_LINE) {
        return t.clone();
    }
    t.with_tags(&[Tag::COMMENT]).without_tags(&[
        Tag::PROGRAM_TEXT_AREA,
        Tag::STRING,
        Tag::NUMBER,
        Tag::WORD,
        Tag::SEPARATOR,
        Tag::WHITESPACE,
        Tag::INCOMPLETE,
    ])
}

/// Splits the text of debugging lines into tokens.
#[derive(Default)]
pub struct DebuggingText {
    on_debugging_line: bool,
}

impl DebuggingText {
    /// What to use instead of the next token.
    pub fn split(&mut self, t: TokenRef) -> Vec<TokenRef> {
        if t.has_tag(Tag::INDICATOR_AREA) {
            // `D`, or `>>D` with what is before it.
            self.on_debugging_line = t.text().ends_with(['D', 'd']);
        } else if t.has_tag(Tag::END_OF_LINE) {
            self.on_debugging_line = false;
        } else if self.on_debugging_line && t.has_tag(Tag::COMMENT) && !t.has_tag(Tag::PROGRAM_TEXT_AREA) {
            return text_of_line(&t);
        }
        vec![t]
    }
}

fn text_of_line(line: &TokenRef) -> Vec<TokenRef> {
    let mut text = Vec::new();
    let mut length = 0;
    for t in TokenSeparationLogic::apply(line) {
        // An inline comment.
        if t.text() == "*" && line.char_at(length + 1) == Some('>') {
            text.push(tokens::subtoken_from(line, length));
            break;
        }
        length += t.len();
        text.push(t.with_tags(&[Tag::PROGRAM_TEXT_AREA]));
    }
    text
}

/// Splits the text of debugging lines into tokens wherever something is to be
/// replaced.
pub struct DebuggingLines {
    source: Box<dyn Source>,
    unseen: Unseen,
    text: DebuggingText,
    pending: VecDeque<TokenRef>,
    /// How many sets of replacements there are.
    active: usize,
}

impl DebuggingLines {
    pub fn new(source: Box<dyn Source>) -> DebuggingLines {
        DebuggingLines {
            source,
            unseen: Unseen::default(),
            text: DebuggingText::default(),
            pending: VecDeque::new(),
            active: 0,
        }
    }

    fn nxt1(&mut self) -> Option<Data> {
        if let Some(t) = self.pending.pop_front() {
            return Some(Data::Token(t));
        }
        let data = self.source.next()?;
        if let Some(r) = replacement_data_of(&data) {
            self.active = match (r.activates(), r.is_global()) {
                (true, true) => 1,
                (true, false) => self.active + 1,
                (false, true) => 0,
                (false, false) => self.active.saturating_sub(1),
            };
        }
        match data {
            Data::Token(t) if self.active > 0 => {
                self.pending.extend(self.text.split(t));
                self.pending.pop_front().map(Data::Token)
            }
            other => Some(other),
        }
    }
}

impl Source for DebuggingLines {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Notes where debugging lines start, for dialects which lack them: the `D` in the
/// indicator area, or a floating `>>D`.
pub struct DebuggingIndicators {
    source: Box<dyn Source>,
    unseen: Unseen,
    indicators: Vec<TokenRef>,
}

impl DebuggingIndicators {
    pub fn new(source: Box<dyn Source>) -> DebuggingIndicators {
        DebuggingIndicators { source, unseen: Unseen::default(), indicators: Vec::new() }
    }

    /// The indicators met so far, `>>D` with what is before it.
    pub fn indicators(&self) -> &[TokenRef] {
        &self.indicators
    }
}

impl Source for DebuggingIndicators {
    fn next(&mut self) -> Option<Data> {
        if let Some(d) = self.unseen.pop() {
            return Some(d);
        }
        let data = self.source.next()?;
        if let Data::Token(t) = &data {
            if t.has_tag(Tag::INDICATOR_AREA) && t.text().ends_with(['D', 'd']) {
                self.indicators.push(t.clone());
            }
        }
        Some(data)
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
