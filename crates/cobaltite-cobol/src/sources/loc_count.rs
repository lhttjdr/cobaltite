use std::any::Any;
use std::fmt;

use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::{Data, Tag};

/// Counts lines, lines with code and lines with comments as data passes
/// through (`koopa.cobol.sources.LOCCount`).
pub struct LOCCount {
    source: Box<dyn Source>,
    unseen: Unseen,
    lines: i32,
    code: i32,
    comments: i32,
    done: bool,
    saw_code: bool,
    saw_comment: bool,
}

impl LOCCount {
    pub fn new(source: Box<dyn Source>) -> LOCCount {
        LOCCount {
            source,
            unseen: Unseen::default(),
            lines: 0,
            code: 0,
            comments: 0,
            done: false,
            saw_code: false,
            saw_comment: false,
        }
    }

    fn nxt1(&mut self) -> Option<Data> {
        if self.done {
            return None;
        }

        let d = self.source.next();
        let t = match &d {
            Some(Data::Token(t)) => Some(t.clone()),
            Some(_) => return d,
            None => None,
        };

        match &t {
            None => self.end_of_line(),
            Some(t) if t.has_tag(Tag::END_OF_LINE) => self.end_of_line(),
            Some(t) if t.has_tag(Tag::SKIPPED) => {}
            Some(t) if t.has_tag(Tag::COMMENT) => self.saw_comment = true,
            Some(t) if t.has_tag(Tag::PROGRAM_TEXT_AREA) => self.saw_code = true,
            Some(_) => {}
        }
        self.done = t.is_none();

        d
    }

    fn end_of_line(&mut self) {
        self.lines += 1;
        if self.saw_code {
            self.code += 1;
        }
        if self.saw_comment {
            self.comments += 1;
        }
        self.saw_code = false;
        self.saw_comment = false;
    }

    pub fn number_of_lines(&self) -> i32 {
        self.lines
    }

    pub fn number_of_lines_with_code(&self) -> i32 {
        self.code
    }

    pub fn number_of_lines_with_comments(&self) -> i32 {
        self.comments
    }
}

impl fmt::Display for LOCCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LOC {{ lines: {}, code: {}, comments: {} }}", self.lines, self.code, self.comments)
    }
}

impl Source for LOCCount {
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
