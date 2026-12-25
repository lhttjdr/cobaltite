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
    source: Box<dyn Source>,
    unseen: Unseen,
    extract: ReplacementDataExtractor,
    /// All active replacing phrases, in order of precedence (highest first).
    replacements: VecDeque<ReplacingPhrases>,
    /// Data which has been substituted in for a match.
    replacement_tokens: VecDeque<Data>,
}

impl Replacing {
    pub fn new(source: Box<dyn Source>) -> Replacing {
        Replacing::with_extractor(source, Box::new(replacement_data_of))
    }

    pub fn with_extractor(source: Box<dyn Source>, extract: ReplacementDataExtractor) -> Replacing {
        Replacing {
            source,
            unseen: Unseen::default(),
            extract,
            replacements: VecDeque::new(),
            replacement_tokens: VecDeque::new(),
        }
    }

    fn nxt1(&mut self) -> Option<Data> {
        'replacing: loop {
            // An active replacement is processed first.
            if let Some(d) = self.replacement_tokens.pop_front() {
                return Some(d);
            }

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
                    if phrase.applied_to(self.source.as_mut(), &mut self.replacement_tokens) {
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
            let first = self.source.next();
            if is_part_of_word(&leftmost) || (is_hyphen(&leftmost) && self.word_goes_on()) {
                let mut before = leftmost;
                while let Some(d) = self.source.next() {
                    match d.as_token() {
                        Some(t) if t.has_tag(Tag::SKIPPED) => {}
                        Some(t) if is_part_of_word(t) && !splits_word(&before, t) => before = t.clone(),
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
            goes_on = !skipped && next.as_token().is_some_and(|t| is_part_of_word(t) && t.has_any_tag(&[Tag::WORD, Tag::NUMBER]));
            read.push(next);
            if !skipped {
                break;
            }
        }
        // Back in reverse order: the source gives back last what it got back first.
        read.into_iter().rev().for_each(|d| self.source.unshift(d));
        goes_on
    }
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
    if is_literal(next) { before.text().ends_with('-') } else { is_literal(before) }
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

fn is_part_of_word(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::SEPARATOR) && can_start_match(t)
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
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
