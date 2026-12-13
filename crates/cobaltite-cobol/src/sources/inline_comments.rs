use std::any::Any;

use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::{Data, Tag};

/// Marks inline comments (`*>` up to the end of the line) as comments
/// (`koopa.cobol.sources.InlineComments`).
pub struct InlineComments {
    source: Box<dyn Source>,
    unseen: Unseen,
    in_comment: bool,
}

impl InlineComments {
    pub fn new(source: Box<dyn Source>) -> InlineComments {
        InlineComments { source, unseen: Unseen::default(), in_comment: false }
    }

    fn nxt1(&mut self) -> Option<Data> {
        let data = self.source.next()?;
        let token = match &data {
            Data::Token(t) => t.clone(),
            _ => return Some(data),
        };

        // Comments only apply to program text.
        if !token.has_tag(Tag::PROGRAM_TEXT_AREA) {
            return Some(data);
        }

        // Inline comments end at the end of the line.
        if token.has_tag(Tag::END_OF_LINE) {
            self.in_comment = false;
            return Some(data);
        }

        if self.in_comment {
            return Some(Data::Token(token.with_tags(&[Tag::COMMENT]).without_tags(&[Tag::PROGRAM_TEXT_AREA])));
        }

        // Inline comments start with "*>".
        if token.has_tag(Tag::SEPARATOR) && token.text() == "*" {
            if let Some(b) = self.source.next() {
                if let Data::Token(t) = &b {
                    self.in_comment = t.has_tags(&[Tag::PROGRAM_TEXT_AREA, Tag::SEPARATOR]) && t.text() == ">";
                }
                self.source.unshift(b);
            }
        }

        if self.in_comment {
            Some(Data::Token(token.with_tags(&[Tag::COMMENT]).without_tags(&[Tag::PROGRAM_TEXT_AREA])))
        } else {
            Some(data)
        }
    }
}

impl Source for InlineComments {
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
