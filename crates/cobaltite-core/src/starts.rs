//! What parsers can start with. Most alternatives of a choice fail on the very
//! first token. Knowing which ones do saves trying them one by one.

use std::sync::{Arc, OnceLock};

use crate::data::{self, Data, Position, Tag, Tags};
use crate::grammar::{Gid, Grammars, Node, Opt, P};
use crate::util::{FastMap, FastSet};

/// What a parser can start with, after skipping what the grammar skips.
///
/// If it is something else which comes next then the parser does not consume
/// anything, nor leave any other trace. It does not even count as a rule which
/// matched: that would show in the final position of the parse.
#[derive(Clone, Default)]
pub(crate) struct Starts {
    grammar: Option<Gid>,
    /// Whether the parser succeeds when something else comes next.
    may_be_empty: bool,
    /// Words, as the keyword parser of the grammar reads them.
    words: FastSet<Arc<str>>,
    /// Texts of single tokens.
    texts: FastSet<Arc<str>>,
    tags: Tags,
    /// Whether the parser may succeed where nothing comes next.
    at_end: bool,
}

impl Starts {
    /// Adds the other ones. Fails if these are of another grammar, as that may
    /// skip other things.
    fn add(&mut self, other: &Starts) -> Option<()> {
        match (self.grammar, other.grammar) {
            (Some(a), Some(b)) if a != b => return None,
            (None, g) => self.grammar = g,
            _ => {}
        }
        self.words.extend(other.words.iter().cloned());
        self.texts.extend(other.texts.iter().cloned());
        self.tags = self.tags.union(other.tags);
        self.at_end |= other.at_end;
        Some(())
    }
}

/// What comes next in the stream, to compare with [`Starts`].
pub(crate) struct Next<'a> {
    /// The text of the token, in comparable form. `None` if there is none.
    pub text: Option<&'a str>,
    pub tags: Tags,
    /// The word which starts here, or "" if none does. `None` if nobody tried
    /// to read it so far.
    pub word: Option<&'a str>,
}

/// The alternatives of a choice by what these start with. The indexes of
/// alternatives are all in order.
pub(crate) struct ChoiceTable {
    pub grammar: Gid,
    /// The alternatives of which we can not tell.
    always: Vec<usize>,
    by_word: FastMap<Arc<str>, Vec<usize>>,
    /// All alternatives in `by_word`.
    with_words: Vec<usize>,
    by_text: FastMap<Arc<str>, Vec<usize>>,
    by_tag: Vec<(Tags, usize)>,
}

impl ChoiceTable {
    /// The first alternative, from the given one on, which may match.
    pub fn next(&self, from: usize, next: &Next<'_>) -> Option<usize> {
        let first = |list: &[usize]| list.iter().copied().find(|&i| i >= from);
        let always = first(&self.always);
        let Some(text) = next.text else { return always };
        let by_word = match next.word {
            Some(word) => self.by_word.get(word).and_then(|l| first(l)),
            None => first(&self.with_words),
        };
        let by_text = self.by_text.get(text).and_then(|l| first(l));
        let by_tag = self.by_tag.iter().find(|(tags, i)| *i >= from && tags.intersects(next.tags)).map(|t| t.1);
        [always, by_word, by_text, by_tag].into_iter().flatten().min()
    }
}

/// The results of the analysis, each made when first asked for.
#[derive(Default)]
pub(crate) struct StartsCache {
    starts: Vec<OnceLock<Option<Arc<Starts>>>>,
    tables: Vec<OnceLock<Option<ChoiceTable>>>,
    balances: Vec<OnceLock<bool>>,
    /// Whether a node can match nothing ([`Grammars::can_match_empty_inputs`]).
    pub(crate) can_match_empty: Vec<OnceLock<bool>>,
}

impl StartsCache {
    pub fn new(nodes: usize) -> StartsCache {
        StartsCache {
            starts: (0..nodes).map(|_| OnceLock::new()).collect(),
            tables: (0..nodes).map(|_| OnceLock::new()).collect(),
            balances: (0..nodes).map(|_| OnceLock::new()).collect(),
            can_match_empty: (0..nodes).map(|_| OnceLock::new()).collect(),
        }
    }
}

impl Grammars {
    /// What the parser can start with, or `None` if we can not tell.
    fn starts(&self, p: P) -> Option<Arc<Starts>> {
        self.starts_guarded(p, &mut FastSet::default())
    }

    /// The grammar by which `p` skips, if there is something it must start with.
    /// Borrowed, so that a parse on a thread of its own does not touch what the other threads
    /// read of the grammars at each token.
    pub(crate) fn must_start(&self, p: P) -> Option<(Gid, &Starts)> {
        let cell = &self.starts_cache.starts[p];
        if cell.get().is_none() {
            let _ = self.starts(p);
        }
        let starts = cell.get()?.as_ref()?;
        if starts.may_be_empty {
            return None;
        }
        Some((starts.grammar?, starts))
    }

    pub(crate) fn choice_table(&self, p: P) -> Option<&ChoiceTable> {
        self.starts_cache.tables[p]
            .get_or_init(|| match &self.nodes[p] {
                Node::Choice { alts, .. } => self.build_choice_table(alts),
                _ => None,
            })
            .as_ref()
    }

    fn build_choice_table(&self, alts: &[P]) -> Option<ChoiceTable> {
        let starts: Vec<Option<Arc<Starts>>> = alts.iter().map(|&q| self.starts(q)).collect();
        let grammar = starts.iter().flatten().find_map(|s| s.grammar)?;
        let mut table = ChoiceTable {
            grammar,
            always: Vec::new(),
            by_word: FastMap::default(),
            with_words: Vec::new(),
            by_text: FastMap::default(),
            by_tag: Vec::new(),
        };
        for (i, s) in starts.into_iter().enumerate() {
            // The table only tells where something comes next.
            let Some(s) = s.filter(|s| !s.may_be_empty && !s.at_end && s.grammar.is_none_or(|g| g == grammar)) else {
                table.always.push(i);
                continue;
            };
            for w in &s.words {
                table.by_word.entry(w.clone()).or_default().push(i);
            }
            if !s.words.is_empty() {
                table.with_words.push(i);
            }
            for t in &s.texts {
                table.by_text.entry(t.clone()).or_default().push(i);
            }
            if !s.tags.is_empty() {
                table.by_tag.push((s.tags, i));
            }
        }
        (table.always.len() < alts.len()).then_some(table)
    }

    fn starts_guarded(&self, p: P, visiting: &mut FastSet<P>) -> Option<Arc<Starts>> {
        let cell = &self.starts_cache.starts[p];
        if let Some(known) = cell.get() {
            return known.clone();
        }
        if !visiting.insert(p) {
            return None;
        }
        let starts = self.find_starts(p, visiting);
        visiting.remove(&p);
        cell.get_or_init(|| starts).clone()
    }

    fn find_starts(&self, p: P, visiting: &mut FastSet<P>) -> Option<Arc<Starts>> {
        use Node::*;
        let not_empty = |s: Arc<Starts>| (!s.may_be_empty).then_some(s);
        let with_empty = |s: Arc<Starts>, may_be_empty| Arc::new(Starts { may_be_empty, ..(*s).clone() });
        match &self.nodes[p] {
            // These leave a trace when they succeed.
            Scoped { body, .. } => self.starts_guarded(body.get().copied().unwrap(), visiting).and_then(not_empty),
            As { body, .. } | Marked { body, .. } | TestForKeyword { body, .. } | TestForCase { body, .. } => {
                self.starts_guarded(*body, visiting).and_then(not_empty)
            }
            Nested(q) | NotNested(q) | Once(q) => self.starts_guarded(*q, visiting).and_then(not_empty),
            Future { body } => self.starts_guarded(body.get().copied().unwrap(), visiting),
            Counting(q) | Plus(q) | At(q) => self.starts_guarded(*q, visiting),
            Sequence(ps) => {
                let mut all = Starts { may_be_empty: true, ..Starts::default() };
                for &q in ps {
                    let s = self.starts_guarded(q, visiting)?;
                    all.add(&s)?;
                    if !s.may_be_empty {
                        all.may_be_empty = false;
                        break;
                    }
                }
                Some(Arc::new(all))
            }
            Choice { alts: ps, .. } | Permuted { alts: ps, .. } => {
                let mut any = Starts::default();
                for &q in ps {
                    let s = self.starts_guarded(q, visiting)?;
                    any.add(&s)?;
                    any.may_be_empty |= s.may_be_empty;
                }
                Some(Arc::new(any))
            }
            Optional(q) | Star(q) => Some(with_empty(self.starts_guarded(*q, visiting)?, true)),
            NotEmpty(q) => Some(with_empty(self.starts_guarded(*q, visiting)?, false)),
            Not(q) => {
                let s = self.starts_guarded(*q, visiting)?;
                let may_be_empty = !s.may_be_empty;
                Some(with_empty(s, may_be_empty))
            }
            Keyword { grammar, word } => {
                let words = FastSet::from_iter([word.clone()]);
                Some(Arc::new(Starts { grammar: Some(*grammar), words, ..Starts::default() }))
            }
            Dispatched { grammar, table } => {
                let words = table.keys().cloned().collect();
                Some(Arc::new(Starts { grammar: Some(*grammar), words, ..Starts::default() }))
            }
            Literal { grammar, text, .. } => {
                // A literal stops at itself, where others would skip it.
                let nowhere = Position::zero();
                let token = data::Token::new(&**text, nowhere.clone(), nowhere, &[Tag::PROGRAM_TEXT_AREA]);
                if self.behavior(*grammar).can_be_skipped(&Data::Token(token), None) {
                    return None;
                }
                let mut texts = FastSet::from_iter([text.clone()]);
                if text.bytes().any(|b| b.is_ascii_digit()) {
                    // It may be in several tokens.
                    texts.extend(text.char_indices().skip(1).map(|(i, _)| Arc::from(&text[..i])));
                }
                Some(Arc::new(Starts { grammar: Some(*grammar), texts, ..Starts::default() }))
            }
            Token { grammar, text } => {
                let texts = FastSet::from_iter([text.clone()]);
                Some(Arc::new(Starts { grammar: Some(*grammar), texts, ..Starts::default() }))
            }
            Number { grammar, .. } => {
                Some(Arc::new(Starts { grammar: Some(*grammar), tags: Tags::of(&[Tag::NUMBER]), ..Starts::default() }))
            }
            Tagged { grammar, tag } => {
                Some(Arc::new(Starts { grammar: Some(*grammar), tags: Tags::of(&[*tag]), ..Starts::default() }))
            }
            // Where nothing gets skipped it may be something else which is next.
            WithOption(Opt::NoSkip, _) => None,
            // These look at what comes next by themselves, in ways which may
            // leave a trace.
            Limited { .. } | UpTo { .. } | Balancing { .. } | Native { .. } => None,
            Eof { grammar } => Some(Arc::new(Starts { grammar: Some(*grammar), at_end: true, ..Starts::default() })),
            SkipTo(_) | Any { .. } | Ranged { .. } | Tree { .. } | Fail => None,
        }
    }

    /// Does the outcome of this parser depend on the pairs which are open
    /// around it?
    pub(crate) fn uses_balance(&self, p: P) -> bool {
        *self.starts_cache.balances[p].get_or_init(|| self.reaches_balance(p, &mut FastSet::default()))
    }

    fn reaches_balance(&self, p: P, seen: &mut FastSet<P>) -> bool {
        use Node::*;
        if !seen.insert(p) {
            return false;
        }
        match &self.nodes[p] {
            Nested(_) | NotNested(_) | Balancing { .. } => true,
            Scoped { body, .. } | Future { body } => self.reaches_balance(body.get().copied().unwrap(), seen),
            Sequence(ps) | Choice { alts: ps, .. } | Permuted { alts: ps, .. } => {
                ps.iter().any(|&q| self.reaches_balance(q, seen))
            }
            Optional(q) | Star(q) | Plus(q) | Not(q) | At(q) | SkipTo(q) | WithOption(_, q) | NotEmpty(q)
            | Counting(q) | Once(q) => self.reaches_balance(*q, seen),
            As { body, .. } | Marked { body, .. } | TestForKeyword { body, .. } | TestForCase { body, .. } => {
                self.reaches_balance(*body, seen)
            }
            Limited { target, limiter } | UpTo { target, limiter } => {
                self.reaches_balance(*target, seen) || self.reaches_balance(*limiter, seen)
            }
            Dispatched { table, .. } => table.values().any(|&q| self.reaches_balance(q, seen)),
            // A tree is parsed on its own.
            Tree { .. } => false,
            Keyword { grammar, .. } => self.reaches_balance(self.grammars[*grammar].keyword, seen),
            Literal { .. } | Token { .. } | Number { .. } | Any { .. } | Eof { .. } | Tagged { .. } | Ranged { .. }
            | Fail => false,
            // Nobody can tell, but those we have do not look at this.
            Native { .. } => false,
        }
    }
}

impl Starts {
    pub fn fits(&self, next: &Next<'_>) -> bool {
        let Some(text) = next.text else { return self.at_end };
        self.texts.contains(text)
            || self.tags.intersects(next.tags)
            || !self.words.is_empty() && next.word.is_none_or(|w| self.words.contains(w))
    }

    /// As [`Starts::fits`], where the word is not known: the keyword parser
    /// reads the next token first, so the word starts with its text.
    pub fn fits_token(&self, text: Option<&str>, tags: Tags) -> bool {
        let Some(text) = text else { return self.at_end };
        self.texts.contains(text) || self.tags.intersects(tags) || self.words.iter().any(|w| w.starts_with(text))
    }
}
