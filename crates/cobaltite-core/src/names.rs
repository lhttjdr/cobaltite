//! Words which are names in a source, though some syntax has them as keywords:
//! syntax which the dialect of the source does not have.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;

use crate::data::DialectMark;
use crate::grammar::{Collect, Gid, Grammars, Node, P};
use crate::util::{FastMap, FastSet};

/// For [`Parse::with_names`]. Only for the grammars it was made with.
///
/// [`Parse::with_names`]: crate::parse::Parse::with_names
pub struct Names {
    words: BTreeSet<Arc<str>>,
    pub(crate) grammar: Gid,
    /// The marked nodes which the dialect does not have.
    foreign: FastSet<P>,
    /// Of these, the ones which can start with some of the words, and which.
    starts: FastMap<P, FastSet<Arc<str>>>,
    /// By the rule: as [`Grammars::is_keyword_in_scope`], but only these words, and
    /// without what is foreign.
    keywords: RefCell<FastMap<P, Arc<FastSet<Arc<str>>>>>,
    /// Of the words, those which are never keywords, see [`Names::with_free`].
    free: BTreeSet<Arc<str>>,
}

impl Names {
    /// `words` are comparable texts of a grammar.
    pub fn new(grammars: &Grammars, grammar: Gid, words: BTreeSet<Arc<str>>, is_foreign: &dyn Fn(&DialectMark) -> bool) -> Names {
        let is_foreign = |n: &Node| matches!(n, Node::Marked { mark, .. } if mark.to_dialect_mark().is_some_and(|m| is_foreign(&m)));
        let foreign: FastSet<P> = grammars.nodes.iter().enumerate().filter(|(_, n)| is_foreign(n)).map(|(p, _)| p).collect();
        let start = |&p: &P| {
            let mut all = FastSet::default();
            grammars.add_all_leading_keywords(p, &mut all, &mut FastSet::default(), &Collect { without: None, literals: true });
            all.retain(|w| words.contains(w));
            (!all.is_empty()).then_some((p, all))
        };
        let starts = foreign.iter().filter_map(start).collect();
        Names { words, grammar, foreign, starts, keywords: RefCell::default(), free: BTreeSet::new() }
    }

    /// With some of the words which are never keywords, wherever they are: they are not
    /// reserved, while the syntax of the dialect has them, as with `-fnot-reserved` of cobc.
    pub fn with_free(mut self, free: BTreeSet<Arc<str>>) -> Names {
        self.free = free.into_iter().filter(|w| self.words.contains(w)).collect();
        self
    }

    pub(crate) fn is_free(&self, word: &str) -> bool {
        self.free.contains(word)
    }

    pub(crate) fn has(&self, word: &str) -> bool {
        self.words.contains(word)
    }

    /// Whether something marked cannot be meant if it starts with a name.
    pub(crate) fn starts_of(&self, p: P) -> Option<&FastSet<Arc<str>>> {
        self.starts.get(&p)
    }

    /// For a word which is one of the names: whether it is a keyword here
    /// nevertheless, as the dialect has some such syntax itself.
    pub(crate) fn is_keyword_in_scope(&self, grammars: &Grammars, p: P, word: &str) -> bool {
        let Some(body) = grammars.future_body(p) else { return false };
        let mut keywords = self.keywords.borrow_mut();
        let found = keywords.entry(p).or_insert_with(|| {
            let mut all = FastSet::default();
            grammars.add_all_keywords_in_scope(body, &mut all, &mut FastSet::default(), &Collect { without: Some(&|p| self.foreign.contains(&p)), literals: false });
            all.retain(|w| self.has(w));
            Arc::new(all)
        });
        found.contains(word)
    }

    /// Whether the same gets parsed with both.
    pub(crate) fn is_same(&self, other: &Names) -> bool {
        self.words == other.words && self.foreign == other.foreign && self.free == other.free
    }
}
