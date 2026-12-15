//! Aliases of reserved words: a word which stands for a reserved word is taken for that word,
//! as cobc does with `-freserved=ALIAS=WORD`, and with `ADDSYN`, `MAKESYN` and `OVERRIDE`
//! after `$SET` or `>>SET` from where they are on. This comes after COPY and REPLACE.

use std::any::Any;
use std::collections::{BTreeMap, VecDeque};

use cobaltite_core::sources::{Source, TokenSeparationLogic, Unseen};
use cobaltite_core::data::{Data, Tag, Token, TokenRef};
use cobaltite_rules::Word;

use crate::dialects::{as_directive, set_text, Dialect};

pub struct ReservedWords {
    source: Box<dyn Source>,
    dialect: Dialect,
    words: BTreeMap<String, Word>,
    unseen: Unseen,
    pending: VecDeque<Data>,
    problems: Vec<String>,
}

impl ReservedWords {
    pub fn new(source: Box<dyn Source>, dialect: Dialect) -> ReservedWords {
        let words = dialect.words.cloned().unwrap_or_default();
        ReservedWords { source, dialect, words, unseen: Unseen::default(), pending: VecDeque::new(), problems: Vec::new() }
    }

    /// What cobc objects to in the directives which change reserved words.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    fn nxt1(&mut self) -> Option<Data> {
        if let Some(d) = self.pending.pop_front() {
            return Some(d);
        }
        let d = self.source.next()?;
        if let Data::Tree(t) = &d {
            if self.dialect.name == "GC" {
                if let Some(text) = as_directive(t).and_then(|d| set_text(&d)) {
                    let problems = self.dialect.set_words(&text, &mut self.words);
                    self.problems.extend(problems);
                }
            }
            return Some(d);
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
        let whole = Token::new(target.as_str(), first.start().clone(), last.end().clone(), &tags);
        let whole = whole.as_replacing(first.replaced());
        for t in TokenSeparationLogic::apply(&whole).into_iter().rev() {
            self.pending.push_front(Data::Token(t));
        }
        self.pending.pop_front()
    }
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
