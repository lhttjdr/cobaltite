//! The text of NOTE, where NOTE is reserved, which is no literals: what follows NOTE up to the
//! period is a comment (HRLHLHPDFA05), so a quote in it, as in `NOTE DON'T.`, starts none.
//!
//! This comes before COPY and REPLACE, which would otherwise see what follows such a quote on
//! its line as part of a literal: in `NOTE DON'T. COPY A.` the COPY would not be expanded.

use std::any::Any;
use std::collections::VecDeque;
use std::rc::Rc;

use cobaltite_core::data::tokens::{self, subtoken, subtoken_from};
use cobaltite_core::data::{Data, Tag, TokenRef};
use cobaltite_core::sources::{Source, TokenSeparationLogic, Unseen};

use crate::dialects::{as_directive, Dialect};

pub struct NoteText {
    source: Box<dyn Source>,
    dialect: Dialect,
    unseen: Unseen,
    /// Whether this is in the text of NOTE.
    in_note: bool,
    places: NotePlaces,
    /// The parts of a literal in the text of NOTE which are still to come.
    note_parts: VecDeque<Data>,
}

/// Where NOTE is the NOTE statement: in the procedure division (HRLHLHPDFA05), and before any
/// division, as in a copybook. After the header of another division NOTE is a name, as in
/// `CLASS NOTE IS 'A'`, reserved or not.
#[derive(Default)]
pub(crate) struct NotePlaces {
    outside_procedure: bool,
    /// The last word of program text, to know the division from `x DIVISION`.
    last_word: Option<String>,
}

impl NotePlaces {
    /// Takes each word of program text outside the text of NOTE; whether it is NOTE where NOTE is
    /// the statement.
    pub(crate) fn is_note(&mut self, word: &str) -> bool {
        let is_note = !self.outside_procedure && word.eq_ignore_ascii_case("NOTE");
        if word.eq_ignore_ascii_case("DIVISION") {
            self.outside_procedure = !self.last_word.as_deref().is_some_and(|w| w.eq_ignore_ascii_case("PROCEDURE"));
        }
        self.last_word = Some(word.to_string());
        is_note
    }
}

impl NoteText {
    pub fn new(source: Box<dyn Source>, dialect: Dialect) -> NoteText {
        NoteText {
            source,
            dialect,
            unseen: Unseen::default(),
            in_note: false,
            places: NotePlaces::default(),
            note_parts: VecDeque::new(),
        }
    }

    /// What comes next, with the literals in the text of NOTE split up. That text ends at the
    /// period, as `noteText` has it; in fixed format also at what is in area A, where the
    /// text of a NOTE which starts a paragraph ends (`paragraphNote`).
    fn nxt1(&mut self) -> Option<Data> {
        let d = self.next_part()?;
        if let Data::Tree(t) = &d {
            // The directives of Micro Focus which change the reserved words, such as OSVS.
            if let Some(directive) = as_directive(t).filter(|_| self.dialect.name == "MF") {
                self.dialect = self.dialect.with_directives([directive]);
            }
            return Some(d);
        }
        let Some(t) = d.as_token() else { return Some(d) };
        if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.has_tag(Tag::COMMENT) || t.text().trim().is_empty() {
            return Some(d);
        }
        if self.in_note {
            if !t.has_tag(Tag::FREE) && t.start().column() <= 11 {
                self.in_note = false;
            } else if t.has_tag(Tag::STRING) {
                let parts = self.split_note(&t.without_tags(&[Tag::STRING, Tag::INCOMPLETE]));
                for part in parts.into_iter().rev() {
                    self.note_parts.push_front(Data::Token(part));
                }
                return self.note_parts.pop_front();
            } else if t.text() == "." {
                self.in_note = false;
            }
        } else if is_word(t, t.text()) && self.places.is_note(t.text()) && self.dialect.reserves("NOTE") == Some(true) {
            self.in_note = true;
        }
        Some(d)
    }

    fn next_part(&mut self) -> Option<Data> {
        match self.note_parts.pop_front() {
            Some(d) => Some(d),
            None => self.source.next(),
        }
    }

    /// What was taken for a literal in the text of NOTE, as the text it is: its quotes are
    /// separators. If the note ends in it, at a period, what follows is program text again,
    /// which was split up wrongly from the quote on: it is split up anew, together with what
    /// follows it on the line.
    fn split_note(&mut self, plain: &TokenRef) -> Vec<TokenRef> {
        let text: Vec<char> = plain.text().chars().collect();
        let period = text.iter().position(|c| *c == '.');
        let stop = period.map_or(text.len(), |p| p + 1);
        let mut parts = Vec::new();
        let mut from = 0;
        for i in 0..=stop {
            if i < stop && !matches!(text[i], '"' | '\'') {
                continue;
            }
            if from < i {
                parts.extend(TokenSeparationLogic::apply(&subtoken(plain, from, i)));
            }
            if i < stop {
                parts.push(subtoken(plain, i, i + 1).tagged(&[Tag::SEPARATOR]));
            }
            from = i + 1;
        }
        if period.is_none() {
            return parts;
        }
        self.in_note = false;
        if stop == text.len() {
            return parts;
        }
        let rest = subtoken_from(plain, stop);
        let line = rest.start().linenumber;
        let replaced = plain.replaced().map(Rc::as_ptr);
        let mut tail = vec![rest];
        while let Some(d) = self.next_part() {
            let joins = d.as_token().is_some_and(|n| {
                n.has_tag(Tag::PROGRAM_TEXT_AREA)
                    && !n.has_any_tag(&[Tag::COMMENT, Tag::END_OF_LINE])
                    && n.start().linenumber == line
                    && n.replaced().map(Rc::as_ptr) == replaced
            });
            if !joins {
                self.note_parts.push_front(d);
                break;
            }
            tail.extend(d.as_token().cloned());
        }
        let tags: Vec<Tag> = plain.tags().iter().collect();
        let tail = tokens::join(&tail, &tags).as_replacing(plain.replaced());
        parts.extend(TokenSeparationLogic::apply(&tail));
        parts
    }
}

/// Whether a token of program text is this word.
fn is_word(t: &TokenRef, word: &str) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED, Tag::COMPILER_DIRECTIVE, Tag::STRING])
        && t.text().eq_ignore_ascii_case(word)
}

impl Source for NoteText {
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
