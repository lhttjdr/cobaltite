//! WITH DEBUGGING MODE, for programs which are to be executed: debugging lines
//! are lines like all others from that clause on.

use std::any::Any;
use std::collections::VecDeque;

use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::{Data, Tag, TokenRef};

use super::DebuggingText;

/// Takes the debugging lines after WITH DEBUGGING MODE for program text. Without
/// this source they are comments, with or without that clause. It does not look
/// for the end of the program: cobc does not do so either, and for others it
/// can be found out from the tree which lines these are.
///
/// This comes before COPY, as such a statement can be on a debugging line.
pub struct DebuggingMode {
    source: Box<dyn Source>,
    unseen: Unseen,
    text: DebuggingText,
    pending: VecDeque<TokenRef>,
    /// Whether this is the SOURCE-COMPUTER paragraph.
    in_paragraph: bool,
    /// The last word was DEBUGGING.
    after_debugging: bool,
    is_on: bool,
}

impl DebuggingMode {
    pub fn new(source: Box<dyn Source>) -> DebuggingMode {
        DebuggingMode {
            source,
            unseen: Unseen::default(),
            text: DebuggingText::default(),
            pending: VecDeque::new(),
            in_paragraph: false,
            after_debugging: false,
            is_on: false,
        }
    }

    fn look_for_clause(&mut self, t: &TokenRef) {
        if !t.has_tag(Tag::WORD) || t.has_tag(Tag::COMMENT) {
            return;
        }
        let word = t.text().to_ascii_uppercase();
        match word.as_str() {
            "SOURCE-COMPUTER" => self.in_paragraph = true,
            "OBJECT-COMPUTER" | "SPECIAL-NAMES" | "REPOSITORY" | "SECTION" | "DIVISION" => self.in_paragraph = false,
            "MODE" if self.in_paragraph && self.after_debugging => self.is_on = true,
            _ => {}
        }
        self.after_debugging = word == "DEBUGGING";
    }

    fn nxt1(&mut self) -> Option<Data> {
        if let Some(t) = self.pending.pop_front() {
            return Some(Data::Token(t));
        }
        match self.source.next()? {
            Data::Token(t) if self.is_on => {
                // A comment at the end of such a line is not program text.
                let is_text = |t: &TokenRef| t.has_tags(&[Tag::COMMENT, Tag::PROGRAM_TEXT_AREA]);
                let all = self.text.split(t).into_iter();
                self.pending.extend(all.map(|t| if is_text(&t) { t.without_tags(&[Tag::COMMENT]) } else { t }));
                self.pending.pop_front().map(Data::Token)
            }
            Data::Token(t) => {
                self.look_for_clause(&t);
                Some(Data::Token(t))
            }
            other => Some(other),
        }
    }
}

impl Source for DebuggingMode {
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
