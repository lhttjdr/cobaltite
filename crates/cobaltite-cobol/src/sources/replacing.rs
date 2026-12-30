//! Applying replacements (`koopa.cobol.sources.Replacing`).
//!
//! In Java, `ReplacementData` implemented `Data` and so travelled in-band
//! through the token stream. Here it travels as [`Data::Custom`].
//! [`Replacing::new`] recognizes it with [`replacement_data_of`];
//! [`Replacing::with_extractor`] accepts any other recognizer.

use std::any::Any;
use std::collections::VecDeque;

use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::{Data, Tag, TokenRef};

use super::debugging_lines::{as_comment, is_debugging_text};
use super::{ReplacementData, ReplacingPhrases};

/// Recognizes in-band [`ReplacementData`].
pub type ReplacementDataExtractor = Box<dyn Fn(&Data) -> Option<ReplacementData>>;

/// The default recognizer for in-band [`ReplacementData`]: a
/// [`Data::Custom`] holding one.
pub fn replacement_data_of(data: &Data) -> Option<ReplacementData> {
    data.as_custom::<ReplacementData>().cloned()
}

/// Applies replacement instructions it gets from its source by means of
/// [`ReplacementData`].
pub struct Replacing {
    source: Recorded,
    unseen: Unseen,
    extract: ReplacementDataExtractor,
    /// All active replacing phrases, in order of precedence (highest first).
    replacements: VecDeque<ReplacingPhrases>,
    /// Data which has been substituted in for a match.
    replacement_tokens: VecDeque<Data>,
    /// See [`Replacing::with_words_of_micro_focus`].
    micro_focus: bool,
    /// Where a replacement took, changed or made text of EXEC SQL ... END-EXEC: the first token of each place, and whether it did so
    /// over text of a copybook of COPY or with text of one.
    in_sql: Vec<(TokenRef, bool)>,
    /// Whether the last replacement was one over text of a copybook of COPY or with text of one.
    over_copybook: bool,
    /// Whether REPLACE took text of the program away and wrote nothing, and no word came since.
    has_removed: bool,
    /// Where the text as it is written is, and where the text with the replacements is.
    written: Within,
    result: Within,
}

/// Whether this is in EXEC SQL (or ORACLE, TOOLS, IAF) ... END-EXEC, which a precompiler translates.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Within {
    Cobol,
    Exec,
    Sql,
}

impl Within {
    /// After this text-word.
    fn after(self, t: &TokenRef) -> Within {
        let is = |w: &str| t.text().eq_ignore_ascii_case(w);
        match self {
            _ if is("END-EXEC") => Within::Cobol,
            Within::Sql => Within::Sql,
            Within::Exec if ["SQL", "ORACLE", "TOOLS", "IAF"].iter().any(|w| is(w)) => Within::Sql,
            _ if is("EXEC") => Within::Exec,
            _ => Within::Cobol,
        }
    }

    /// After these, and whether any of them is in EXEC SQL.
    fn after_all<'a>(self, all: impl Iterator<Item = &'a Data>) -> (Within, bool) {
        let words = all.filter_map(Data::as_token).filter(|t| can_start_match(t));
        words.fold((self, self == Within::Sql), |(within, in_sql), t| {
            let next = within.after(t);
            (next, in_sql || next == Within::Sql)
        })
    }
}

/// A source which keeps what is read from it and not given back, since `read` was emptied.
struct Recorded {
    source: Box<dyn Source>,
    read: Vec<Data>,
}

impl Source for Recorded {
    fn next(&mut self) -> Option<Data> {
        let data = self.source.next()?;
        self.read.push(data.clone());
        Some(data)
    }

    fn unshift(&mut self, data: Data) {
        self.read.pop();
        self.source.unshift(data)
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

impl Replacing {
    pub fn new(source: Box<dyn Source>) -> Replacing {
        Replacing::with_extractor(source, Box::new(replacement_data_of))
    }

    pub fn with_extractor(source: Box<dyn Source>, extract: ReplacementDataExtractor) -> Replacing {
        Replacing {
            source: Recorded { source, read: Vec::new() },
            unseen: Unseen::default(),
            extract,
            replacements: VecDeque::new(),
            replacement_tokens: VecDeque::new(),
            micro_focus: false,
            in_sql: Vec::new(),
            over_copybook: false,
            has_removed: false,
            written: Within::Cobol,
            result: Within::Cobol,
        }
    }

    /// Whether the two characters of `>=`, `<=`, `<>` and `**` are one text-word, as those of Micro Focus are, whose text-words are
    /// all "contiguous characters" which no separator parts (the glossary, HRLHLHGLOS01). GnuCOBOL 3.2 replaces the `>` of `>=`
    /// (measured).
    ///
    /// And whether a `#` is a part of a word, as in `#pid` of Micro Focus: see [`is_sign_of_name`].
    pub fn with_words_of_micro_focus(self, micro_focus: bool) -> Replacing {
        Replacing { micro_focus, ..self }
    }

    /// Where a replacement took, changed or made text of EXEC SQL ... END-EXEC, and whether over text of a copybook of COPY or with text of
    /// one.
    pub fn replaced_in_sql(&self) -> &[(TokenRef, bool)] {
        &self.in_sql
    }

    /// Follows a text-word which is not replaced. In EXEC SQL on one side alone, a replacement before it made or took the start.
    fn follow(&mut self, t: &TokenRef) {
        (self.written, self.result) = (self.written.after(t), self.result.after(t));
        if (self.written == Within::Sql) != (self.result == Within::Sql) {
            self.in_sql.push((t.clone(), self.over_copybook));
        }
    }

    fn nxt1(&mut self) -> Option<Data> {
        'replacing: loop {
            // An active replacement is processed first.
            if let Some(d) = self.replacement_tokens.pop_front() {
                return Some(d);
            }

            self.source.read.clear();
            let data = self.source.next()?;

            if let Some(r) = (self.extract)(&data) {
                if r.activates() {
                    if r.is_global() {
                        self.replacements.clear();
                    }
                    self.replacements.push_front(r.replacements().clone());
                } else if r.is_global() {
                    self.replacements.clear();
                } else {
                    // Popping when empty was only logged in Java.
                    self.replacements.pop_front();
                }
                continue;
            }

            // Anything that's not a token gets passed on as is.
            let leftmost = match &data {
                Data::Token(t) => t.clone(),
                _ => return Some(data),
            };

            // Nor can white space and the like start a match. (Java did try,
            // and could lose it that way.)
            if !can_start_match(&leftmost) {
                return Some(data);
            }

            // "The leftmost library text-word that is not a separator comma
            // or a separator semicolon is the first text-word used for
            // comparison."
            let text = leftmost.text();
            if text == "," || text == ";" {
                return Some(data);
            }

            // Reposition the stream to start with the leftmost token.
            self.source.unshift(data);

            // Try all active sets of replacements, in order of precedence.
            for phrases in &self.replacements {
                for phrase in phrases.iter() {
                    self.source.read.clear();
                    if phrase.applied_to(&mut self.source, &mut self.replacement_tokens) {
                        let (written, from_sql) = self.written.after_all(self.source.read.iter());
                        let (result, to_sql) = self.result.after_all(self.replacement_tokens.iter());
                        (self.written, self.result) = (written, result);
                        let is_word = |d: &&Data| d.as_token().is_some_and(can_start_match);
                        // Also where the REPLACE statement itself is in a copybook.
                        let words = self.source.read.iter().chain(&self.replacement_tokens).filter(is_word);
                        self.over_copybook = words.filter_map(Data::as_token).any(is_copied);
                        if from_sql || to_sql {
                            self.in_sql.push((leftmost.clone(), self.over_copybook));
                        }
                        // What it writes tells by its place that it was changed; of nothing the next word has to tell it.
                        self.has_removed = !self.replacement_tokens.iter().any(|d| is_word(&d)) && (self.has_removed || !self.over_copybook);
                        // "It appears on a debugging line if the first library
                        // text word that is being replaced is specified on a
                        // debugging line."
                        if is_debugging_text(&leftmost) {
                            for d in &mut self.replacement_tokens {
                                if let Data::Token(t) = d {
                                    *t = as_comment(t);
                                }
                            }
                        }
                        continue 'replacing;
                    }
                }
            }

            // No match: the leftmost text-word is copied as is. All of it, as
            // it may consist of several tokens, also on several lines if it is
            // continued. (Java only copied the first, and so could replace the
            // 1 in A-1.)
            self.follow(&leftmost);
            let mut first = self.source.next();
            if std::mem::take(&mut self.has_removed) {
                first = first.map(|d| d.as_token().map(|t| Data::Token(t.with_tags(&[Tag::AFTER_REMOVED]))).unwrap_or(d));
            }
            if self.micro_focus {
                if let Some(d) = self.source.next() {
                    if d.as_token().is_some_and(|t| is_operator_of_two(&leftmost, t)) {
                        self.replacement_tokens.push_back(d);
                        return first;
                    }
                    self.source.unshift(d);
                }
            }
            if self.is_part_of_word(&leftmost) || (is_hyphen(&leftmost) && self.word_goes_on()) {
                let mut before = leftmost;
                while let Some(d) = self.source.next() {
                    match d.as_token() {
                        Some(t) if t.has_tag(Tag::SKIPPED) => {}
                        Some(t) if self.is_part_of_word(t) && !splits_word(&before, t) => before = t.clone(),
                        Some(t) if is_hyphen(t) && !before.has_tag(Tag::STRING) && self.word_goes_on() => before = t.clone(),
                        _ => {
                            self.source.unshift(d);
                            break;
                        }
                    }
                    self.replacement_tokens.push_back(d);
                }
            }
            return first;
        }
    }

    /// Whether a word or a number follows at once, after a hyphen. What is between the two parts of
    /// a continued word, tagged as skipped, does not count: a hyphen ends the continued line as a
    /// token of its own (`word` of cobaltite_core::sources::separation, T0480).
    fn word_goes_on(&mut self) -> bool {
        let mut read = Vec::new();
        let mut goes_on = false;
        while let Some(next) = self.source.next() {
            let skipped = next.as_token().is_some_and(|t| t.has_tag(Tag::SKIPPED));
            goes_on = !skipped && next.as_token().is_some_and(|t| self.is_part_of_word(t) && (t.has_any_tag(&[Tag::WORD, Tag::NUMBER]) || is_sign_of_name(t, self.micro_focus)));
            read.push(next);
            if !skipped {
                break;
            }
        }
        // Back in reverse order: the source gives back last what it got back first.
        read.into_iter().rev().for_each(|d| self.source.unshift(d));
        goes_on
    }

    fn is_part_of_word(&self, t: &TokenRef) -> bool {
        let is_separator = t.has_tag(Tag::SEPARATOR) && !is_sign_of_name(t, self.micro_focus);
        t.has_tag(Tag::PROGRAM_TEXT_AREA) && !is_separator && can_start_match(t)
    }
}

/// Whether this is a character which comes as a separator, a token of its own, and belongs to the word it is in, at its start and end
/// too:
///
/// - `_`, a letter of COBOL words (HRLHLHCLANU005 of Visual COBOL 11.0) and in no list of separators, so `W_A` is one text-word;
/// - with `hash` a `#`, which stands before a data name for Micro Focus (tzq1742952433174 of Visual COBOL 12.0).
pub fn is_sign_of_name(t: &TokenRef, hash: bool) -> bool {
    t.has_tag(Tag::SEPARATOR) && (t.text() == "_" || hash && t.text() == "#")
}

/// Whether two tokens are one operator of two characters: `>=`, `<=`, `<>` or `**`.
pub fn is_operator_of_two(first: &TokenRef, second: &TokenRef) -> bool {
    let is_text = |t: &TokenRef| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT);
    is_text(first) && is_text(second) && matches!((first.text(), second.text()), (">", "=") | ("<", "=") | ("<", ">") | ("*", "*"))
}

/// A hyphen is no separator, but one after a number, as in `AB1234-NAME`, comes as one:
/// the text-word goes on if a word or a number follows it at once.
fn is_hyphen(t: &TokenRef) -> bool {
    t.text() == "-" && t.has_tag(Tag::PROGRAM_TEXT_AREA) && can_start_match(t)
}

/// GnuCOBOL: a literal may stand for a part of a word, as in `WS-'XX'` and
/// `'XX'-WS`, and can be replaced as such. (A prefix, as in `X"00"`, belongs
/// to the literal.)
pub fn splits_word(before: &TokenRef, next: &TokenRef) -> bool {
    // Parts of a literal which is continued on the next line.
    if before.has_tag(Tag::STRING) && next.has_tag(Tag::STRING) {
        return false;
    }
    let is_literal = |t: &TokenRef| t.text().starts_with(['"', '\'']);
    if is_literal(next) { before.text().ends_with(['-', '_', '#']) } else { is_literal(before) }
}

/// Whether a token is of a copybook of COPY or was written over one.
fn is_copied(t: &TokenRef) -> bool {
    t.has_tag(Tag::OVER_COPYBOOK) || t.replaced().is_some_and(|r| r.copybook().is_some())
}

fn can_start_match(t: &TokenRef) -> bool {
    (!t.has_tag(Tag::COMMENT) || is_debugging_text(t)) && !t.has_any_tag(&[
        Tag::WHITESPACE,
        Tag::END_OF_LINE,
        Tag::SKIPPED,
        Tag::SEQUENCE_NUMBER_AREA,
        Tag::INDICATOR_AREA,
        Tag::IDENTIFICATION_AREA,
    ])
}

impl Source for Replacing {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => match self.nxt1()? {
                Data::Token(t) if is_debugging_text(&t) => Some(Data::Token(as_comment(&t))),
                d => Some(d),
            },
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
