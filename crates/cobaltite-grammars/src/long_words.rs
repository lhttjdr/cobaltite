//! [MF] IDENTIFIERLEN: a COBOL word which is longer than what counts of it is "a name consisting of the first nn
//! characters" (COBCH1006 of the messages of Visual COBOL 12.0; GUID-E0DE015B). It is cut here, after COPY and REPLACE,
//! which compare whole words (HRLHLHCOMP02, HRLHLHCOMP03), and so is the same wherever a name is used: in the program, in
//! PROGRAM-ID, EXTERNAL and ASSIGN, and in the tags of XML and JSON. The rest of the word stays among the tokens, with
//! [`Tag::CUT_OFF`], for what looks for the word as it is written.
//!
//! Left as they are: literals, numbers, PICTURE strings, comment entries, the names of COPY which are still there, and
//! the words of EXEC SQL which are not of COBOL: all but host variables and the paragraphs of WHENEVER.

use std::collections::BTreeSet;

use cobaltite_core::data::tokens::{subtoken, subtoken_from};
use cobaltite_core::data::{Data, Report, Tag, TokenRef};
use cobaltite_core::util::{encode_with, encoded_length, is_utf8};

use crate::reserved::part;

/// The paragraphs of the identification division whose text is a comment entry (`commentEntry` of Cobol.kg).
const WITH_COMMENT_ENTRY: [&str; 7] = ["AUTHOR", "INSTALLATION", "DATE-WRITTEN", "DATE-COMPILED", "DATE-MODIFIED", "SECURITY", "REMARKS"];

/// The paragraphs which start a program or another unit, also where IDENTIFICATION DIVISION is left out.
const UNITS: [&str; 5] = ["PROGRAM-ID", "CLASS-ID", "METHOD-ID", "FUNCTION-ID", "INTERFACE-ID"];

#[derive(Clone, Copy, PartialEq)]
enum Picture {
    No,
    /// After PIC, PICTURE and IS.
    Next,
    /// In the string.
    Inside,
}

#[derive(Clone, Copy, PartialEq)]
enum Exec {
    No,
    /// After EXEC: the next word tells what it is.
    Starts,
    Sql,
    /// CICS and DLI: the names between parentheses are those of COBOL.
    OfCobol,
    /// Not known: nothing is cut.
    Other,
}

#[derive(Clone, Copy, PartialEq)]
enum Host {
    No,
    /// After `:`, or after `.` in `:GROUP.ITEM`.
    Next,
    /// After a host variable.
    After,
}

#[derive(Clone, Copy, PartialEq)]
enum Entry {
    No,
    /// After AUTHOR and the like, before their period.
    Named,
    Text,
}

/// What is known of the place where the next word is.
struct Place {
    picture: Picture,
    exec: Exec,
    host: Host,
    /// In EXEC SQL WHENEVER.
    is_whenever: bool,
    /// In the identification division.
    identifies: bool,
    entry: Entry,
    /// In a COPY statement.
    copies: bool,
    /// Whether the last thing was a period.
    after_period: bool,
    /// The last word, in upper case.
    previous: String,
}

pub struct LongWords {
    /// How much of a word counts, see [`crate::dialects::Dialect::identifier_length`].
    most: Option<usize>,
    place: Place,
    /// The first place of each word which was cut, and what it has become.
    cuts: Vec<(TokenRef, String)>,
    told: BTreeSet<String>,
    problems: Vec<Report>,
}

/// How much of a word is left.
#[derive(Debug, PartialEq)]
enum Cut {
    All,
    /// So many characters.
    To(usize),
    /// The last byte which counts is within a character, or it is not known where it is.
    Within,
}

impl LongWords {
    pub fn new(most: Option<usize>) -> LongWords {
        let place = Place {
            picture: Picture::No,
            exec: Exec::No,
            host: Host::No,
            is_whenever: false,
            identifies: false,
            entry: Entry::No,
            copies: false,
            after_period: true,
            previous: String::new(),
        };
        LongWords { most, place, cuts: Vec::new(), told: BTreeSet::new(), problems: Vec::new() }
    }

    pub fn most(&self) -> Option<usize> {
        self.most
    }

    pub fn set_most(&mut self, most: Option<usize>) {
        self.most = most;
    }

    /// A warning for each word which was cut, at its first place.
    pub fn cuts(&self) -> &[(TokenRef, String)] {
        &self.cuts
    }

    /// The words of which no page tells what is left: a program with them is not executed.
    pub fn problems(&self) -> &[Report] {
        &self.problems
    }

    /// What is no part of a word.
    pub fn pass(&mut self, d: &Data) {
        let Some(t) = d.as_token() else { return };
        if t.has_any_tag(&[Tag::SKIPPED, Tag::COMMENT]) {
            return;
        }
        let place = &mut self.place;
        if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.text().trim().is_empty() || t.text() == ";" {
            if place.picture == Picture::Inside {
                place.picture = Picture::No;
            }
            return;
        }
        if place.picture == Picture::Next {
            place.picture = Picture::Inside;
        }
        place.host = match (t.text(), place.host) {
            (":", _) | (".", Host::After) => Host::Next,
            _ => Host::No,
        };
        place.after_period = t.text() == ".";
        if place.after_period {
            place.copies = false;
            if place.entry == Entry::Named {
                place.entry = Entry::Text;
            }
        }
    }

    /// The tokens of a word, with what the continuation of its line skips between them, cut if it is a name which is too
    /// long. In the text of NOTE nothing is a name.
    pub fn word(&mut self, run: Vec<Data>, in_note: bool) -> Vec<Data> {
        let Some(most) = self.most.filter(|_| !in_note) else { return run };
        let text: String = run.iter().filter_map(part).map(|t| t.text()).collect();
        let is_name = self.place.has_name(text.to_ascii_uppercase());
        if !is_name || !has_letter(&text) || (text.is_ascii() && text.len() <= most) {
            return run;
        }
        let Some(first) = run.iter().find_map(part).cloned() else { return run };
        let encoding = cobaltite_cobol::util::byte_encoding_of(first.start().resource_name());
        let unit = if counts_bytes(most, encoding.as_deref()) { "bytes" } else { "characters" };
        let line = first.start().linenumber;
        let left = match cut(&text, most, encoding.as_deref()) {
            Cut::All => return run,
            Cut::To(n) => n,
            Cut::Within => {
                self.problems.push(Report::at(first.start(), format!(
                    "line {line}: not supported: the word {text}, of which only {most} {unit} count with IDENTIFIERLEN\"{most}\": the last of them is within a character, and the page does not tell what is left of it (GUID-E0DE015B)"
                )));
                return run;
            }
        };
        let kept: String = text.chars().take(left).collect();
        if !has_letter(&kept) {
            self.problems.push(Report::at(first.start(), format!(
                "line {line}: not supported: the word {text}, of which only {most} {unit} count with IDENTIFIERLEN\"{most}\": they are {kept}, which is no word, and the page does not tell what it is then (GUID-E0DE015B)"
            )));
            return run;
        }
        if self.told.insert(text.to_uppercase()) {
            let warning = format!("the word {text} is taken as {kept}, as only {most} {unit} of a name count with IDENTIFIERLEN\"{most}\" (GUID-E0DE015B)");
            self.cuts.push((first, warning));
        }
        let mut left = left;
        let mut all = Vec::with_capacity(run.len() + 1);
        for d in run {
            let Some(t) = part(&d).cloned() else {
                all.push(d);
                continue;
            };
            if t.len() <= left {
                left -= t.len();
                all.push(d);
            } else if left > 0 {
                all.push(Data::Token(subtoken(&t, 0, left)));
                all.push(Data::Token(cut_off(&subtoken_from(&t, left))));
                left = 0;
            } else {
                all.push(Data::Token(cut_off(&t)));
            }
        }
        all
    }
}

impl Place {
    /// Whether this word, in upper case, is at a place where names of COBOL are.
    fn has_name(&mut self, word: String) -> bool {
        let is_name = self.takes(&word);
        self.previous = word;
        self.after_period = false;
        is_name
    }

    fn takes(&mut self, word: &str) -> bool {
        match self.exec {
            Exec::Starts => {
                self.exec = match word {
                    "SQL" => Exec::Sql,
                    "CICS" | "DLI" => Exec::OfCobol,
                    _ => Exec::Other,
                };
                return false;
            }
            Exec::No => {}
            _ if word == "END-EXEC" => {
                (self.exec, self.host, self.is_whenever) = (Exec::No, Host::No, false);
                return false;
            }
            Exec::Sql => {
                let is_host = self.host == Host::Next;
                self.host = if is_host { Host::After } else { Host::No };
                self.is_whenever |= word == "WHENEVER";
                // WHENEVER ... GOTO, GO TO and DO PERFORM.
                return is_host || self.is_whenever && matches!(self.previous.as_str(), "GOTO" | "TO" | "PERFORM");
            }
            Exec::OfCobol => return true,
            Exec::Other => return false,
        }
        match self.picture {
            Picture::Next if word == "IS" => return false,
            Picture::Next | Picture::Inside => {
                self.picture = Picture::Inside;
                return false;
            }
            Picture::No => {}
        }
        match word {
            "DIVISION" => (self.identifies, self.entry) = (matches!(self.previous.as_str(), "ID" | "IDENTIFICATION"), Entry::No),
            "SECTION" => (self.identifies, self.entry) = (false, Entry::No),
            _ if UNITS.contains(&word) => (self.identifies, self.entry) = (true, Entry::No),
            _ if self.identifies && self.after_period && WITH_COMMENT_ENTRY.contains(&word) => self.entry = Entry::Named,
            _ => {}
        }
        if self.entry == Entry::Text || self.copies {
            return false;
        }
        match word {
            "PIC" | "PICTURE" => self.picture = Picture::Next,
            "EXEC" | "EXECUTE" => self.exec = Exec::Starts,
            "COPY" => self.copies = true,
            _ => {}
        }
        true
    }
}

/// Whether the text is a word and no number: all digits, or hyphens drawn as a line.
fn has_letter(text: &str) -> bool {
    text.chars().any(|c| !c.is_ascii_digit() && !matches!(c, '-' | '_'))
}

/// "62" and "128" are bytes, "30" and "31" characters, but bytes in a source in UTF-8 (GUID-E0DE015B).
fn counts_bytes(most: usize, encoding: Option<&str>) -> bool {
    most >= 62 || is_utf8(encoding)
}

/// How much of a word counts, in the encoding of its file.
fn cut(text: &str, most: usize, encoding: Option<&str>) -> Cut {
    if !counts_bytes(most, encoding) {
        return if text.chars().count() > most { Cut::To(most) } else { Cut::All };
    }
    let whole = encode_with(text, encoding).map(|bytes| bytes.len());
    if whole.is_ok_and(|n| n <= most) {
        return Cut::All;
    }
    // Where the bytes of a character depend on those before it, as with the escape sequences of ISO-2022-JP, or are not
    // known, there is no place for the cut.
    let lengths: Option<Vec<usize>> = text.chars().map(|c| encoded_length(c, encoding)).collect();
    let Some(lengths) = lengths.filter(|all| whole.is_err() || whole == Ok(all.iter().sum())) else {
        // No character has more than four bytes.
        return if whole.is_err() && text.chars().count() * 4 <= most { Cut::All } else { Cut::Within };
    };
    let mut used = 0;
    for (i, n) in lengths.into_iter().enumerate() {
        if used + n > most {
            return if used == most { Cut::To(i) } else { Cut::Within };
        }
        used += n;
    }
    Cut::All
}

/// What is cut off is no program text any more.
fn cut_off(t: &TokenRef) -> TokenRef {
    t.without_tags(&[Tag::PROGRAM_TEXT_AREA, Tag::WORD, Tag::NUMBER, Tag::SEPARATOR]).with_tags(&[Tag::SKIPPED, Tag::CUT_OFF])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "30" and "31" count characters, but bytes in UTF-8; "62" and "128" the bytes of the encoding (GUID-E0DE015B).
    #[test]
    fn what_is_left_guid_e0de015b() {
        let sjis = Some("Shift_JIS");
        let kanji = |n: usize| "漢".repeat(n);
        assert_eq!(cut(&"A".repeat(30), 30, None), Cut::All);
        assert_eq!(cut(&"A".repeat(31), 30, None), Cut::To(30));
        assert_eq!(cut(&"A".repeat(32), 31, None), Cut::To(31));
        assert_eq!(cut(&kanji(10), 30, None), Cut::All);
        assert_eq!(cut(&format!("{}A", kanji(10)), 30, None), Cut::To(10));
        assert_eq!(cut(&kanji(11), 31, None), Cut::Within);
        assert_eq!(cut(&kanji(30), 30, sjis), Cut::All);
        assert_eq!(cut(&kanji(31), 30, sjis), Cut::To(30));
        assert_eq!(cut(&kanji(32), 62, sjis), Cut::To(31));
        assert_eq!(cut(&format!("A{}", kanji(32)), 62, sjis), Cut::Within);
        assert_eq!(cut(&kanji(64), 128, sjis), Cut::All);
        assert_eq!(cut(&kanji(65), 128, sjis), Cut::To(64));
        assert_eq!(cut(&kanji(43), 128, None), Cut::Within);
        // With an escape sequence before and after each kanji: 288 bytes, and 9.
        assert_eq!(cut(&"漢A".repeat(32), 128, Some("ISO-2022-JP")), Cut::Within);
        // One before and one after all of them: 46 bytes, and 146.
        assert_eq!(cut(&kanji(20), 128, Some("ISO-2022-JP")), Cut::All);
        assert_eq!(cut(&kanji(70), 128, Some("ISO-2022-JP")), Cut::Within);
    }
}
