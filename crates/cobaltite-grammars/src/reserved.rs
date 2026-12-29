//! Aliases of reserved words: a word which stands for a reserved word is taken for that word,
//! as cobc does with `-freserved=ALIAS=WORD`, and with `ADDSYN`, `MAKESYN` and `OVERRIDE`
//! after `$SET` or `>>SET` from where they are on. This comes after COPY and REPLACE.
//!
//! Also the text of NOTE, where NOTE is reserved, which is no literals: what follows NOTE up to
//! the period is a comment (HRLHLHPDFA05), so a quote in it, as in `NOTE DON'T.`, starts none.

use std::any::Any;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use cobaltite_core::sources::{Source, TokenSeparationLogic, Unseen};
use cobaltite_core::data::tokens::{self, subtoken, subtoken_from};
use cobaltite_core::data::{Data, Tag, Token, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_rules::Word;

use crate::dialects::{as_directive, set_text, Dialect};
use crate::long_words::LongWords;
use crate::notes::NotePlaces;

pub struct ReservedWords {
    source: Box<dyn Source>,
    dialect: Dialect,
    words: BTreeMap<String, Word>,
    unseen: Unseen,
    pending: VecDeque<Data>,
    problems: Vec<String>,
    /// The file and the line of the last directive.
    last_directive: Option<(Option<Rc<str>>, i32)>,
    /// The line of the last `$` in the indicator area.
    dollar_line: Option<i32>,
    /// Whether this is in the text of NOTE.
    in_note: bool,
    places: NotePlaces,
    /// The parts of a literal in the text of NOTE which are still to come.
    note_parts: VecDeque<Data>,
    /// ACU-UNDERSCORE: underscores in COBOL words are hyphens, see
    /// [`Dialect::has_underscores_as_hyphens`].
    hyphens: bool,
    /// The word so far, in upper case, and whether this is between EXEC and END-EXEC, where the
    /// words are not those of COBOL.
    word: String,
    in_exec: bool,
    /// IDENTIFIERLEN: the words which are cut, those of the last word which are still to come, and what was read after it.
    long: LongWords,
    of_word: VecDeque<Data>,
    after_word: Option<Data>,
}

impl ReservedWords {
    pub fn new(source: Box<dyn Source>, dialect: Dialect) -> ReservedWords {
        let words = dialect.words.cloned().unwrap_or_default();
        let hyphens = dialect.has_underscores_as_hyphens();
        let long = LongWords::new(dialect.identifier_length());
        ReservedWords { source, dialect, words, unseen: Unseen::default(), pending: VecDeque::new(), problems: Vec::new(), last_directive: None, dollar_line: None, in_note: false, places: NotePlaces::default(), note_parts: VecDeque::new(), hyphens, word: String::new(), in_exec: false, long, of_word: VecDeque::new(), after_word: None }
    }

    /// What cobc objects to in the directives which change reserved words, and in where
    /// directives are.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// The words which IDENTIFIERLEN of Micro Focus cuts.
    pub fn long_words(&self) -> &LongWords {
        &self.long
    }

    /// What comes next, with the literals in the text of NOTE split up. That text ends at the
    /// period, as `noteText` has it; in fixed format also at what is in area A, where the
    /// text of a NOTE which starts a paragraph ends (`paragraphNote`).
    fn nxt1(&mut self) -> Option<Data> {
        let d = self.next_part()?;
        if let Data::Tree(t) = &d {
            // The directives of Micro Focus which change the reserved words, such as OSVS, or
            // ADDSYN.
            if let Some(directive) = as_directive(t).filter(|_| self.dialect.name == "MF") {
                self.dialect = self.dialect.with_directives([directive.clone()]);
                self.hyphens = self.dialect.underscores_as_hyphens_after(&directive, self.hyphens);
                self.long.set_most(self.dialect.identifier_length_after(&directive, self.long.most()));
                if let Some(text) = set_text(&directive) {
                    let text = self.dialect.outside.and_then(|o| o.expand(&text).ok()).unwrap_or(text);
                    self.problems.extend(self.dialect.set_words(&text, &mut self.words));
                }
            }
            self.end_word();
            return Some(d);
        }
        let Some(t) = d.as_token() else { return Some(d) };
        if t.has_tag(Tag::CUT_OFF) && self.hyphens && !self.in_exec {
            return Some(Data::Token(t.with_text(t.text().replace('_', "-"))));
        }
        if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.has_tag(Tag::COMMENT) || t.text().trim().is_empty() {
            self.end_word();
            return Some(d);
        }
        let d = match part(&d) {
            Some(t) => {
                let t = match self.hyphens && !self.in_exec && t.text().contains('_') {
                    true => t.with_text(t.text().replace('_', "-")),
                    false => t.clone(),
                };
                self.word.push_str(&t.text().to_ascii_uppercase());
                Data::Token(t)
            }
            None => {
                self.end_word();
                d
            }
        };
        let Some(t) = d.as_token() else { return Some(d) };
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
        } else if part(&d).is_some_and(|t| self.places.is_note(t.text())) && self.dialect.reserves("NOTE") == Some(true) {
            self.in_note = true;
        }
        Some(d)
    }

    /// At the end of a word: whether EXEC starts or END-EXEC ends what is not COBOL.
    fn end_word(&mut self) {
        let word = std::mem::take(&mut self.word);
        match word.as_str() {
            "EXEC" | "EXECUTE" => self.in_exec = true,
            "END-EXEC" => self.in_exec = false,
            _ => {}
        }
    }

    fn next_part(&mut self) -> Option<Data> {
        match self.note_parts.pop_front() {
            Some(d) => Some(d),
            None => self.nxt2(),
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

    /// What comes next, with the words cut which are longer than IDENTIFIERLEN.
    fn nxt2(&mut self) -> Option<Data> {
        if let Some(d) = self.of_word.pop_front() {
            return Some(d);
        }
        let d = match self.after_word.take() {
            Some(d) => d,
            None => self.nxt3()?,
        };
        if self.long.most().is_none() {
            return Some(d);
        }
        if part(&d).is_none() {
            self.long.pass(&d);
            return Some(d);
        }
        // A word can be several tokens, and goes on over what the continuation of a line skips.
        let mut run = vec![d];
        loop {
            match self.nxt3() {
                Some(n) if part(&n).is_some() || n.as_token().is_some_and(|t| t.has_tag(Tag::SKIPPED)) => run.push(n),
                n => {
                    self.after_word = n;
                    break;
                }
            }
        }
        self.of_word.extend(self.long.word(run, self.in_note));
        self.of_word.pop_front()
    }

    fn nxt3(&mut self) -> Option<Data> {
        if let Some(d) = self.pending.pop_front() {
            return Some(d);
        }
        let d = self.source.next()?;
        if let Data::Tree(t) = &d {
            if self.dialect.name == "GC" {
                if let Some(d) = as_directive(t) {
                    self.check_line(&d);
                }
                if let Some(text) = as_directive(t).and_then(|d| set_text(&d)) {
                    let problems = self.dialect.set_words(&text, &mut self.words);
                    self.problems.extend(problems);
                }
            }
            return Some(d);
        }
        if let Some(t) = d.as_token().filter(|_| self.dialect.name == "GC") {
            self.check_comment(&t.clone());
        }
        if !self.words.values().any(|w| matches!(w, Word::Alias(_))) || part(&d).is_none() {
            return Some(d);
        }
        // A word can be several tokens: COMP-1 is COMP- and 1.
        let mut run = vec![d];
        loop {
            match self.source.next() {
                Some(n) if part(&n).is_some() => run.push(n),
                Some(n) => {
                    self.pending.push_back(n);
                    break;
                }
                None => break,
            }
        }
        let tokens: Vec<&TokenRef> = run.iter().filter_map(part).collect();
        let text: String = tokens.iter().map(|t| t.text().to_ascii_uppercase()).collect();
        let Some(Word::Alias(target)) = self.words.get(&text) else {
            for d in run.into_iter().rev() {
                self.pending.push_front(d);
            }
            return self.pending.pop_front();
        };
        let (first, last) = (tokens[0], tokens[tokens.len() - 1]);
        let tags: Vec<Tag> = first.tags().iter().filter(|t| !matches!(t, Tag::WORD | Tag::NUMBER | Tag::SEPARATOR)).collect();
        // The word can be longer than the text which stands for it (COMP for COMP-3): each part
        // of the word is where all of that text is. It is split as if it were in the text.
        let end = first.start().offset_by(target.chars().count() as i32 - 1);
        let whole = Token::new(target.as_str(), first.start().clone(), end, &tags);
        for t in TokenSeparationLogic::apply(&whole).into_iter().rev() {
            let tags: Vec<Tag> = t.tags().iter().collect();
            let part = Token::new(t.text(), first.start().clone(), last.end().clone(), &tags);
            self.pending.push_front(Data::Token(part.as_replacing(first.replaced())));
        }
        self.pending.pop_front()
    }
}

impl ReservedWords {
    /// cobc 3.2 does not compile anything with two directives on one line, measured: neither
    /// with one after the other, nor with `>>` or `$` before a word in the text of one.
    fn check_line(&mut self, directive: &Rc<Tree>) {
        let tokens: Vec<TokenRef> = directive.tokens().into_iter().filter(|t| !t.has_tag(Tag::COMMENT)).collect();
        // The `$` of `$SET` in the indicator area is outside the tree of the directive; `>>` is in it.
        let lead = tokens.iter().take_while(|t| t.has_tag(Tag::SEQUENCE_NUMBER_AREA) || t.text().trim().is_empty()).count();
        let Some(at) = tokens.get(lead) else { return };
        let place = (at.start().resource().cloned(), at.start().linenumber);
        let start = match tokens[lead..].iter().take(2).map(|t| t.text()).collect::<Vec<_>>().as_slice() {
            [">", ">", ..] => lead + 2,
            ["$", ..] => lead + 1,
            _ => lead,
        };
        let rest = tokens.get(start..).unwrap_or_default();
        // In the rest of a `$SET` which its grammar does not read (`unreadable` in Directives.kg), another
        // `$SET` or `>>SET` is there as tokens of its own.
        let is_second = |(i, t): (usize, &TokenRef)| match t.text() {
            ">" => rest.get(i + 1).is_some_and(|n| n.text() == ">"),
            "$" => rest.get(i + 1).is_some_and(|n| n.text().starts_with(char::is_alphabetic)),
            _ => false,
        };
        if self.last_directive.as_ref() == Some(&place) || rest.iter().enumerate().any(is_second) {
            self.problems.push(format!("line {}: a second directive on the line of one, which cobc 3.2 does not compile", place.1));
        }
        self.last_directive = Some(place);
    }

    /// A line with `$` in the indicator area is a comment here if it is not understood as a
    /// directive. cobc 3.2 ignores such a line with a warning, but not `$SET` with a second
    /// directive after it on the line, measured.
    fn check_comment(&mut self, token: &TokenRef) {
        let line = token.start().linenumber;
        if token.text() == "$" && token.has_tag(Tag::INDICATOR_AREA) {
            self.dollar_line = Some(line);
            return;
        }
        if self.dollar_line != Some(line) {
            self.dollar_line = None;
            return;
        }
        let text = token.text().trim_start();
        let is_set = text.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("SET"));
        if token.has_tag(Tag::COMMENT) && is_set && has_second_directive(&text[3..]) {
            self.problems.push(format!("line {line}: a second directive on the line of one, which cobc 3.2 does not compile"));
        }
    }
}

/// Whether there is `>>`, or `$` before a letter, outside of literals.
fn has_second_directive(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let mut quote = None;
    for (i, &c) in chars.iter().enumerate() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '>' && chars.get(i + 1) == Some(&'>') => return true,
            None if c == '$' && chars.get(i + 1).is_some_and(|n| n.is_alphabetic()) => return true,
            None => {}
        }
    }
    false
}

/// A token of program text which is (part of) a word.
pub(crate) fn part(d: &Data) -> Option<&TokenRef> {
    let t = d.as_token()?;
    let is_part = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
    let fits = t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED, Tag::COMPILER_DIRECTIVE, Tag::STRING])
        && !t.text().is_empty()
        && t.text().chars().all(is_part);
    fits.then_some(t)
}

impl Source for ReservedWords {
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
