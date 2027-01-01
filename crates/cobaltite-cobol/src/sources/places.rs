//! Where in a program the text is, for COPY and REPLACE, which are done before the parse: comment-entries, in which
//! they are words like others, and the end of a separately compiled program, up to which REPLACE holds.

use cobaltite_core::{Tag, TokenRef};

/// The paragraphs of the identification division which have a comment-entry.
const WITH_COMMENT_ENTRY: [&str; 6] = ["AUTHOR", "INSTALLATION", "DATE-WRITTEN", "DATE-COMPILED", "SECURITY", "REMARKS"];

/// What an `...-ID` starts and `END ...` ends.
const UNITS: [&str; 13] =
    ["PROGRAM", "FUNCTION", "CLASS", "INTERFACE", "ENUM", "DELEGATE", "VALUETYPE", "ATTRIBUTE", "METHOD", "PROPERTY", "INDEXER", "OPERATOR", "ITERATOR"];

/// The last column of area A.
const END_OF_AREA_A: i32 = 11;

#[derive(Default)]
pub struct Places {
    /// Outside the identification division, where a word such as SECURITY is a name.
    after_identification: bool,
    /// Text of the program came before on this line.
    on_line: bool,
    /// The last word, in upper case, and whether a sentence or a line starts with it: `END PROGRAM X.` may follow the period of the
    /// statement before it on one line.
    last: (String, bool),
    comment_entry: CommentEntry,
    /// The programs, classes and methods which are open.
    open: usize,
    ending: Ending,
}

#[derive(Default, PartialEq, Eq)]
enum CommentEntry {
    #[default]
    No,
    /// After the name of the paragraph: its period is next.
    Named,
    Inside,
}

/// The end of a separately compiled program: from its END PROGRAM up to the period.
#[derive(Default, PartialEq, Eq)]
enum Ending {
    #[default]
    No,
    Named,
    Ended,
}

impl Places {
    /// Takes the next token.
    pub fn see(&mut self, t: &TokenRef) {
        if t.has_tag(Tag::END_OF_LINE) {
            self.on_line = false;
            // In free format a comment ends on the line of its paragraph header (HRLHLHINTR01U008).
            if t.has_tag(Tag::FREE) {
                self.comment_entry = CommentEntry::No;
            }
            return;
        }
        if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.has_tag(Tag::COMMENT) || t.text().trim().is_empty() {
            return;
        }
        let first = !std::mem::replace(&mut self.on_line, true);
        if first && self.comment_entry == CommentEntry::Inside && self.is_in_area_a(t) {
            self.comment_entry = CommentEntry::No;
        }
        if self.comment_entry == CommentEntry::Inside {
            return;
        }
        let word = t.text().to_uppercase();
        self.comment_entry = match self.comment_entry {
            CommentEntry::Named if word == "." => CommentEntry::Inside,
            // Its header can stand behind the program name too: `PROGRAM-ID. A. AUTHOR. ME.`
            _ if (first || self.last.0 == ".") && !self.after_identification && WITH_COMMENT_ENTRY.contains(&word.as_str()) => CommentEntry::Named,
            _ => CommentEntry::No,
        };
        if word == "." && self.ending == Ending::Named {
            self.ending = Ending::Ended;
        }
        if word == "DIVISION" {
            self.after_identification = !matches!(self.last.0.as_str(), "IDENTIFICATION" | "ID");
        } else if word.strip_suffix("-ID").is_some_and(|unit| UNITS.contains(&unit)) {
            self.after_identification = false;
            self.open += 1;
        } else if self.last == ("END".to_string(), true) && UNITS.contains(&word.as_str()) {
            self.open = self.open.saturating_sub(1);
            if self.open == 0 {
                self.ending = Ending::Named;
            }
        }
        let starts = first || self.last.0 == ".";
        self.last = (word, starts);
    }

    /// What comes next is read as a line of its own: the rest of the line on which a statement stood, whose words were not seen
    /// (design/copy-replace.md, "What stands behind a statement on its line"). A comment-entry before the statement has ended: in one it
    /// would be words of the comment.
    pub fn begins_line(&mut self) {
        self.on_line = false;
        self.comment_entry = CommentEntry::No;
    }

    fn is_in_area_a(&self, t: &TokenRef) -> bool {
        !t.has_tag(Tag::FREE) && t.start().column() <= END_OF_AREA_A
    }

    /// Whether `next`, which was not yet seen, would be a part of a comment-entry.
    pub fn in_comment_entry(&self, next: &TokenRef) -> bool {
        self.comment_entry == CommentEntry::Inside && (self.on_line || !self.is_in_area_a(next))
    }

    /// Whether a separately compiled program has ended with the last token; once for each.
    pub fn unit_ended(&mut self) -> bool {
        let ended = self.ending == Ending::Ended;
        if ended {
            self.ending = Ending::No;
        }
        ended
    }
}
