//! WITH DEBUGGING MODE: debugging lines are lines like all others from that clause on, up to the end of the program
//! which has it (design/debugging-lines.md).

use std::any::Any;
use std::collections::VecDeque;

use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::{Data, Tag, TokenRef};

use super::copy_statement::{CopyStatement, Part};
use super::{DebuggingText, Places};

/// How far WITH DEBUGGING MODE reaches, which each dialect tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebuggingReach {
    /// The program which has it, with those contained in it.
    Program,
    /// From the clause to the end of the file.
    File,
    /// RM/COBOL, whose rule is not done yet: the clause is found word by word and holds to the end of the file. What is in front of
    /// it and behind it is read as `run` has always read it.
    Unsettled,
    /// Nothing: the clause is only a note.
    Nothing,
}

/// Where the pages of a dialect have such a line. Only the reason which is told of a line before the clause rests on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebuggingPlace {
    /// Only behind the clause.
    BehindClause,
    /// No page tells a place.
    NotTold,
}

/// The units which can have the clause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Program,
    Function,
    Class,
    Interface,
    Method,
}

impl Kind {
    /// That which the paragraph with this word begins, as PROGRAM-ID.
    fn begun_by(word: &str) -> Option<Kind> {
        word.strip_suffix("-ID").and_then(Kind::named)
    }

    /// That whose end marker has this word behind END.
    fn named(word: &str) -> Option<Kind> {
        Some(match word {
            "PROGRAM" => Kind::Program,
            "FUNCTION" => Kind::Function,
            "CLASS" => Kind::Class,
            "INTERFACE" => Kind::Interface,
            "METHOD" => Kind::Method,
            _ => return None,
        })
    }

    /// Whether END without a name can only be of the unit which has the clause. A program can contain programs, and an
    /// END PROGRAM without a name can be that of one of them.
    fn ends_without_name(self) -> bool {
        matches!(self, Kind::Class | Kind::Interface | Kind::Method)
    }
}

/// Whose name comes next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Naming {
    #[default]
    Nothing,
    /// After PROGRAM-ID, and its period or none.
    Begun(Kind),
    /// After END PROGRAM.
    Ended(Kind),
}

/// Which lines the clause is for, found by the words of the program text before COPY and REPLACE are done.
struct Clause {
    reach: DebuggingReach,
    statement: CopyStatement,
    /// The last word was END.
    after_end: bool,
    naming: Naming,
    /// The last unit begun.
    last: Option<(Kind, String)>,
    /// Whether this is the SOURCE-COMPUTER paragraph.
    in_paragraph: bool,
    /// The last word was DEBUGGING.
    after_debugging: bool,
    is_on: bool,
    /// The unit which has the clause.
    owner: Option<(Kind, String)>,
    /// How many units of the same kind and name are open in it: a contained program can have the name of the outer one
    /// (HRLHLHPDF102 of Enterprise Developer 2.1).
    same: usize,
    /// The end marker of the owner was read, but not its period.
    is_ending: bool,
}

impl Clause {
    fn new(reach: DebuggingReach) -> Clause {
        Clause {
            reach,
            statement: CopyStatement::default(),
            after_end: false,
            naming: Naming::Nothing,
            last: None,
            in_paragraph: false,
            after_debugging: false,
            is_on: false,
            owner: None,
            same: 0,
            is_ending: false,
        }
    }

    /// Takes a word in upper case, a literal with its quotation marks, `==`, a period, or another separator.
    fn see(&mut self, word: &str) {
        if self.statement.see(word) == Part::PseudoText {
            return;
        }
        let after_end = std::mem::replace(&mut self.after_end, word == "END");
        let after_debugging = std::mem::replace(&mut self.after_debugging, word == "DEBUGGING");
        match (std::mem::take(&mut self.naming), word) {
            // The period behind PROGRAM-ID.
            (Naming::Begun(kind), ".") => {
                self.naming = Naming::Begun(kind);
                return;
            }
            (Naming::Begun(kind), name) => return self.begun(kind, unquoted(name)),
            (Naming::Ended(kind), ".") if kind.ends_without_name() => self.ended(kind, None),
            (Naming::Ended(_), ".") => {}
            (Naming::Ended(kind), name) => return self.ended(kind, Some(unquoted(name))),
            (Naming::Nothing, _) => {}
        }
        match word {
            "." if self.is_ending => {
                (self.is_on, self.is_ending, self.in_paragraph) = (false, false, false);
                self.owner = None;
            }
            "SOURCE-COMPUTER" => self.in_paragraph = true,
            "OBJECT-COMPUTER" | "SPECIAL-NAMES" | "REPOSITORY" | "SECTION" | "DIVISION" => self.in_paragraph = false,
            "MODE" if self.in_paragraph && after_debugging && !self.is_on => {
                self.is_on = true;
                self.owner = self.last.clone();
                self.same = 0;
            }
            _ => {
                if let Some(kind) = Kind::named(word).filter(|_| after_end) {
                    self.naming = Naming::Ended(kind);
                } else if let Some(kind) = Kind::begun_by(word) {
                    self.naming = Naming::Begun(kind);
                }
            }
        }
    }

    /// The reading of RM/COBOL: MODE behind DEBUGGING in the SOURCE-COMPUTER paragraph, in comment-entries and pseudo-text too.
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

    fn begun(&mut self, kind: Kind, name: &str) {
        self.in_paragraph = false;
        self.last = Some((kind, name.to_string()));
        if self.is_on && self.last == self.owner {
            self.same += 1;
        }
    }

    fn ended(&mut self, kind: Kind, name: Option<&str>) {
        let is_owner = self.owner.as_ref().is_some_and(|(k, n)| *k == kind && name.is_none_or(|name| name == n));
        if self.reach != DebuggingReach::Program || !is_owner {
            return;
        }
        match self.same.checked_sub(1) {
            Some(same) => self.same = same,
            None => self.is_ending = true,
        }
    }

    /// Whether a name is next, in which a period can be, as in that of a class.
    fn is_naming(&self) -> bool {
        self.naming != Naming::Nothing
    }
}

/// A name without the quotation marks of a literal.
fn unquoted(name: &str) -> &str {
    let inside = |quote| name.strip_prefix(quote).and_then(|n| n.strip_suffix(quote));
    inside('"').or_else(|| inside('\'')).unwrap_or(name)
}

/// Puts the tokens of the program text together to words: one with `_` in it is several tokens, and `==` is two.
#[derive(Default)]
struct Words {
    /// The word so far, in upper case.
    word: String,
    /// How many `=` there are behind each other.
    equals: usize,
    /// A period which ends no sentence where text follows it at once, as in `COPY A.CPY`.
    period: bool,
    /// Where comment-entries are, whose words are no text of the program.
    places: Places,
}

impl Words {
    fn see(&mut self, t: &TokenRef, clause: &mut Clause) {
        let in_entry = self.places.in_comment_entry(t);
        self.places.see(t);
        let is_text = t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::WHITESPACE, Tag::END_OF_LINE]) && !in_entry;
        if !is_text {
            return self.end(clause);
        }
        let text = t.text();
        if std::mem::take(&mut self.period) {
            if clause.is_naming() && !self.word.is_empty() {
                self.word.push('.');
            } else {
                self.end_word(clause);
                if !clause.statement.is_in_copy() {
                    clause.see(".");
                }
            }
        }
        if text == "=" {
            self.end_word(clause);
            self.equals += 1;
            return;
        }
        self.end_equals(clause);
        if text == "." {
            self.period = true;
        } else if t.has_any_tag(&[Tag::WORD, Tag::NUMBER, Tag::STRING]) || matches!(text, "_" | "-" | "$" | "#" | "@" | ":") {
            self.word.extend(text.chars().flat_map(char::to_uppercase));
        } else {
            self.end_word(clause);
            clause.see(text);
        }
    }

    /// At a space or the end of the text of a line.
    fn end(&mut self, clause: &mut Clause) {
        self.end_equals(clause);
        self.end_word(clause);
        if std::mem::take(&mut self.period) {
            clause.see(".");
        }
    }

    fn end_word(&mut self, clause: &mut Clause) {
        if !self.word.is_empty() {
            clause.see(&self.word);
            self.word.clear();
        }
    }

    /// `====` is an empty pseudo-text, and `===` begins or ends one which has a `=` there.
    fn end_equals(&mut self, clause: &mut Clause) {
        for _ in 0..std::mem::take(&mut self.equals) / 2 {
            clause.see("==");
        }
    }
}

/// Takes the debugging lines after WITH DEBUGGING MODE for program text, as far as the clause reaches. Without this source
/// they are comments, with or without that clause.
///
/// This comes before COPY, as such a statement can be on a debugging line. So the end of the program is found by its words:
/// END PROGRAM with the name which the last PROGRAM-ID before the clause has. A name which is not found, as REPLACE makes it,
/// leaves the clause on, and what is read wrongly by that is found in the tree (`cobaltite_parser::preprocessing::debugging`).
pub struct DebuggingMode {
    source: Box<dyn Source>,
    unseen: Unseen,
    text: DebuggingText,
    pending: VecDeque<TokenRef>,
    /// The tokens of the line which was given last. They count when the next line is asked for, as the clause and its end change only the lines behind
    /// them, and as a copybook can come before the rest of its line.
    line: Vec<TokenRef>,
    words: Words,
    clause: Clause,
}

impl DebuggingMode {
    pub fn new(source: Box<dyn Source>, reach: DebuggingReach) -> DebuggingMode {
        DebuggingMode {
            source,
            unseen: Unseen::default(),
            text: DebuggingText::default(),
            pending: VecDeque::new(),
            line: Vec::new(),
            words: Words::default(),
            clause: Clause::new(reach),
        }
    }

    /// `rest`: what is behind a COPY or EXEC SQL INCLUDE statement on its line. It comes again after the copybook, as they put it there. It counts
    /// then, and not now. Text of a copybook before this one can be among it, where both statements are on one line.
    pub fn comes_again<'a>(&mut self, rest: impl IntoIterator<Item = &'a TokenRef>) {
        let place = |t: &TokenRef| (t.start().resource().cloned(), t.start().position_in_file);
        let from = rest.into_iter().map(place).find_map(|(file, at)| self.line.iter().map(place).position(|(f, p)| f == file && p >= at));
        if let Some(from) = from {
            self.line.truncate(from);
        }
        self.judge();
        // The copybook begins on a line of its own.
        self.words.end(&mut self.clause);
    }

    /// Takes the words of the last line.
    fn judge(&mut self) {
        let was_on = self.clause.is_on;
        for t in self.line.drain(..) {
            self.words.see(&t, &mut self.clause);
        }
        if self.clause.is_on != was_on {
            // The next line is the first which is another one.
            self.text = DebuggingText::default();
        }
    }

    /// A comment at the end of such a line is not program text.
    fn as_text(&mut self, t: TokenRef) {
        let is_text = |t: &TokenRef| t.has_tags(&[Tag::COMMENT, Tag::PROGRAM_TEXT_AREA]);
        let all = self.text.split(t).into_iter();
        self.pending.extend(all.map(|t| if is_text(&t) { t.without_tags(&[Tag::COMMENT]) } else { t }));
    }

    /// Token by token, without lines, names or ends: see [`DebuggingReach::Unsettled`].
    fn nxt_unsettled(&mut self) -> Option<Data> {
        if let Some(t) = self.pending.pop_front() {
            return Some(Data::Token(t));
        }
        match self.source.next()? {
            Data::Token(t) if self.clause.is_on => {
                self.as_text(t);
                self.pending.pop_front().map(Data::Token)
            }
            Data::Token(t) => {
                self.clause.look_for_clause(&t);
                Some(Data::Token(t))
            }
            other => Some(other),
        }
    }

    fn nxt1(&mut self) -> Option<Data> {
        if self.clause.reach == DebuggingReach::Unsettled {
            return self.nxt_unsettled();
        }
        if self.pending.is_empty() && self.line.last().is_some_and(|t| t.has_tag(Tag::END_OF_LINE)) {
            self.judge();
        }
        while self.pending.is_empty() {
            match self.source.next()? {
                Data::Token(t) if self.clause.is_on => self.as_text(t),
                Data::Token(t) => self.pending.push_back(t),
                other => return Some(other),
            }
        }
        let t = self.pending.pop_front()?;
        self.line.push(t.clone());
        Some(Data::Token(t))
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
