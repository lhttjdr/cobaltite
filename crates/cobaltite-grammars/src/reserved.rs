//! Aliases of reserved words: a word which stands for a reserved word is taken for that word,
//! as cobc does with `-freserved=ALIAS=WORD`, and with `ADDSYN`, `MAKESYN` and `OVERRIDE`
//! after `$SET` or `>>SET` from where they are on. This comes after COPY and REPLACE.
//!
//! The text of NOTE is split up before, see [`crate::notes`].

use std::any::Any;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use cobaltite_core::sources::{Source, TokenSeparationLogic, Unseen};
use cobaltite_core::data::{Data, Tag, Token, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_rules::Word;

use crate::dialects::{as_directive, set_text, Dialect};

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
}

impl ReservedWords {
    pub fn new(source: Box<dyn Source>, dialect: Dialect) -> ReservedWords {
        let words = dialect.words.cloned().unwrap_or_default();
        ReservedWords { source, dialect, words, unseen: Unseen::default(), pending: VecDeque::new(), problems: Vec::new(), last_directive: None, dollar_line: None }
    }

    /// What cobc objects to in the directives which change reserved words, and in where
    /// directives are.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// What comes next. The directives of Micro Focus which change the reserved words, such as
    /// OSVS, change the dialect from where they are on.
    fn nxt1(&mut self) -> Option<Data> {
        let d = self.nxt2()?;
        if let Data::Tree(t) = &d {
            if let Some(directive) = as_directive(t).filter(|_| self.dialect.name == "MF") {
                self.dialect = self.dialect.with_directives([directive]);
            }
        }
        Some(d)
    }

    fn nxt2(&mut self) -> Option<Data> {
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
        let Some(first) = tokens.iter().position(|t| matches!(t.text(), ">" | "$")) else { return };
        let place = (tokens[first].start().resource().cloned(), tokens[first].start().linenumber);
        let start = if tokens.get(first + 1).is_some_and(|t| t.text() == ">") { first + 2 } else { first + 1 };
        let rest = tokens.get(start..).unwrap_or_default();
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
fn part(d: &Data) -> Option<&TokenRef> {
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
