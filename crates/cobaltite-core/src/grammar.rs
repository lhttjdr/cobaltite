//! Grammars: a builder IR ([`Expr`]), and the linked, immutable parser graph
//! ([`Grammars`]) which the parse runtime walks.
//!
//! In Java every grammar rule was a lazily created `ParserCombinator` object
//! and grammars were classes which inherited rules from each other. Here all
//! parsers of all grammars live in one arena of [`Node`]s, addressed by
//! [`P`] indices. A grammar is a namespace with its own rule table; grammar
//! "inheritance" is modelled by registering the parent's rules first and
//! letting the child override them by name.

use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use crate::data::{Access, Data, DialectMark, Mark, Tag};
use crate::parse::Parse;
use crate::starts::StartsCache;
use crate::util::{FastMap, FastSet};

/// A parser id (index into the node arena).
pub type P = usize;
/// A grammar id.
pub type Gid = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Hiding,
    Private,
}

impl Visibility {
    pub fn adds_markers(self) -> bool {
        self != Visibility::Private
    }

    pub fn allows_markers_to_be_hidden(self) -> bool {
        self == Visibility::Hiding
    }
}

/// Parse options (`koopa.core.parsers.combinators.Opt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Opt {
    NoSkip,
}

/// A hand written parser. It receives the parse and the grammar it belongs to.
/// What it does may only depend on what it gets from the parse, as it does not
/// get called again when the parse knows what came of it the last time.
pub type NativeFn = Arc<dyn Fn(&mut Parse<'_>, Gid) -> bool + Send + Sync>;

// ---------------------------------------------------------------------------
// Grammar behaviour
// ---------------------------------------------------------------------------

/// The overridable parts of a grammar (`koopa.core.grammars.Grammar`).
pub trait GrammarBehavior: Send + Sync {
    fn namespace(&self) -> &str;

    fn is_case_sensitive(&self) -> bool;

    fn is_program_text(&self, d: &Data) -> bool {
        matches!(d, Data::Token(t) if t.has_tag(Tag::PROGRAM_TEXT_AREA))
    }

    fn can_be_skipped(&self, d: &Data, _parse: Option<&Parse<'_>>) -> bool {
        matches!(d, Data::Token(t) if t.has_any_tag(&[Tag::WHITESPACE, Tag::END_OF_LINE]))
    }
}

/// A simple behaviour with default skipping rules.
pub struct BasicBehavior {
    pub namespace: String,
    pub case_sensitive: bool,
}

impl GrammarBehavior for BasicBehavior {
    fn namespace(&self) -> &str {
        &self.namespace
    }

    fn is_case_sensitive(&self) -> bool {
        self.case_sensitive
    }
}

// ---------------------------------------------------------------------------
// Builder IR
// ---------------------------------------------------------------------------

/// What a mark of a grammar node says, as the grammar holds it: plain data, so that all threads
/// can share the grammars. Each parse makes its own [`Mark`] of it, once for each node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkDef {
    Dialects { dialects: Vec<Arc<str>>, except: bool, rule: Arc<str> },
    Access(Access),
}

impl MarkDef {
    /// The mark of a parse.
    pub fn to_mark(&self) -> Mark {
        match self {
            MarkDef::Dialects { dialects, except, rule } => Mark::Dialects(Rc::new(DialectMark {
                dialects: dialects.iter().map(|d| Rc::from(&**d)).collect(),
                except: *except,
                rule: Rc::from(&**rule),
            })),
            MarkDef::Access(a) => Mark::Access(*a),
        }
    }

    /// The dialect mark, if this is one.
    pub fn to_dialect_mark(&self) -> Option<DialectMark> {
        match self {
            MarkDef::Dialects { dialects, except, rule } => Some(DialectMark {
                dialects: dialects.iter().map(|d| Rc::from(&**d)).collect(),
                except: *except,
                rule: Rc::from(&**rule),
            }),
            MarkDef::Access(_) => None,
        }
    }
}

impl fmt::Display for MarkDef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MarkDef::Dialects { dialects, except, .. } => {
                let what = if *except { "%except" } else { "%only" };
                write!(f, "{}({})", what, dialects.join(" "))
            }
            MarkDef::Access(a) => write!(f, "%{}", a.name()),
        }
    }
}

/// Grammar expressions, as written by generated code and hand written
/// grammars. Lowered into [`Node`]s by [`GrammarsBuilder::finish`].
#[derive(Clone)]
pub enum Expr {
    /// A rule of the current grammar, by (fully qualified) name.
    Ref(Arc<str>),
    /// A rule of another grammar: (grammar key, rule name).
    Ext(Arc<str>, Arc<str>),
    /// An inline, unregistered scoped definition (Fluent `with(name).as(..)`).
    Scoped { name: Arc<str>, body: Box<Expr> },
    /// An unnamed indirection (Fluent helper definitions).
    Helper(Arc<str>),
    Seq(Vec<Expr>),
    /// Optimizing choice (`choice(..)`).
    Choice(Vec<Expr>),
    /// Optimizing permutation (`permuted(..)`).
    Permuted(Vec<Expr>),
    Optional(Box<Expr>),
    Star(Box<Expr>),
    Plus(Box<Expr>),
    Not(Box<Expr>),
    At(Box<Expr>),
    SkipTo(Box<Expr>),
    WithOption(Opt, Box<Expr>),
    /// With a mark. If that is about dialects, the rule is yet to be filled in.
    Marked(MarkDef, Box<Expr>),
    As(Arc<str>, Box<Expr>),
    Limited(Box<Expr>, Box<Expr>),
    UpTo(Box<Expr>, Box<Expr>),
    /// Balancing: pairs of (open, close), then the target.
    Balancing(Vec<(Expr, Expr)>, Box<Expr>),
    Nested(Box<Expr>),
    NotNested(Box<Expr>),
    NotEmpty(Box<Expr>),
    Keyword(Arc<str>),
    Literal(Arc<str>),
    Token(Arc<str>),
    Number(Arc<str>),
    Any,
    Eof,
    Tagged(Tag),
    Ranged(i32, i32),
    NotAKeyword(Box<Expr>),
    /// Test for case: (uppercase?, true for all?).
    TestForCase(bool, bool, Box<Expr>),
    Dispatched(Vec<(Arc<str>, Expr)>),
    Tree(Option<Arc<str>>, Arc<str>, Option<Box<Expr>>),
    Todo,
    Native(Arc<str>, NativeFn),
}

/// Short constructors for [`Expr`], used by generated code.
pub mod dsl {
    use super::*;

    pub fn r(name: &str) -> Expr {
        Expr::Ref(name.into())
    }
    pub fn ext(grammar: &str, name: &str) -> Expr {
        Expr::Ext(grammar.into(), name.into())
    }
    /// `sequence(..)`: a single element is returned as is.
    pub fn seq(mut parts: Vec<Expr>) -> Expr {
        if parts.len() == 1 {
            parts.pop().unwrap()
        } else {
            Expr::Seq(parts)
        }
    }
    pub fn choice(parts: Vec<Expr>) -> Expr {
        Expr::Choice(parts)
    }
    pub fn permuted(parts: Vec<Expr>) -> Expr {
        Expr::Permuted(parts)
    }
    pub fn optional(parts: Vec<Expr>) -> Expr {
        Expr::Optional(Box::new(seq(parts)))
    }
    pub fn star(e: Expr) -> Expr {
        Expr::Star(Box::new(e))
    }
    pub fn plus(e: Expr) -> Expr {
        Expr::Plus(Box::new(e))
    }
    pub fn not(e: Expr) -> Expr {
        Expr::Not(Box::new(e))
    }
    pub fn at(e: Expr) -> Expr {
        Expr::At(Box::new(e))
    }
    pub fn skipto(e: Expr) -> Expr {
        Expr::SkipTo(Box::new(e))
    }
    pub fn noskip(parts: Vec<Expr>) -> Expr {
        Expr::WithOption(Opt::NoSkip, Box::new(seq(parts)))
    }
    /// `e`, which only the given dialects have. It matches all the same: it
    /// is up to others to object (see [`crate::parse::Parse::dialect_uses`]).
    pub fn only(dialects: &[&str], e: Expr) -> Expr {
        marked(dialects, false, e)
    }
    /// `e`, which the given dialects do not have; otherwise as [`only`].
    pub fn except(dialects: &[&str], e: Expr) -> Expr {
        marked(dialects, true, e)
    }
    fn marked(dialects: &[&str], except: bool, e: Expr) -> Expr {
        let dialects = dialects.iter().map(|d| Arc::from(*d)).collect();
        Expr::Marked(MarkDef::Dialects { dialects, except, rule: Arc::from("") }, Box::new(e))
    }
    /// `e`, and what the statement does with the items named in it.
    pub fn access(access: Access, e: Expr) -> Expr {
        Expr::Marked(MarkDef::Access(access), Box::new(e))
    }
    pub fn as_(name: &str, e: Expr) -> Expr {
        Expr::As(name.into(), Box::new(e))
    }
    pub fn limited(target: Expr, limiter: Expr) -> Expr {
        Expr::Limited(Box::new(target), Box::new(limiter))
    }
    pub fn upto(target: Expr, limiter: Expr) -> Expr {
        Expr::UpTo(Box::new(target), Box::new(limiter))
    }
    /// `balancing(open1, close1, ..., target)`.
    pub fn balancing(mut parts: Vec<Expr>) -> Expr {
        assert!(parts.len() >= 3 && parts.len() % 2 == 1);
        let target = parts.pop().unwrap();
        let mut pairs = Vec::new();
        let mut it = parts.into_iter();
        while let (Some(o), Some(c)) = (it.next(), it.next()) {
            pairs.push((o, c));
        }
        Expr::Balancing(pairs, Box::new(target))
    }
    pub fn nested(e: Expr) -> Expr {
        Expr::Nested(Box::new(e))
    }
    pub fn not_nested(e: Expr) -> Expr {
        Expr::NotNested(Box::new(e))
    }
    pub fn not_empty(e: Expr) -> Expr {
        Expr::NotEmpty(Box::new(e))
    }
    pub fn keyword(text: &str) -> Expr {
        Expr::Keyword(text.into())
    }
    pub fn literal(text: &str) -> Expr {
        Expr::Literal(text.into())
    }
    pub fn token(text: &str) -> Expr {
        Expr::Token(text.into())
    }
    pub fn number(text: &str) -> Expr {
        Expr::Number(text.into())
    }
    pub fn any() -> Expr {
        Expr::Any
    }
    pub fn eof() -> Expr {
        Expr::Eof
    }
    pub fn tagged(tag: Tag) -> Expr {
        Expr::Tagged(tag)
    }
    pub fn ranged(begin: i32, end: i32) -> Expr {
        Expr::Ranged(begin, end)
    }
    pub fn not_a_keyword(e: Expr) -> Expr {
        Expr::NotAKeyword(Box::new(e))
    }
    pub fn dispatched(entries: Vec<(&str, Expr)>) -> Expr {
        Expr::Dispatched(entries.into_iter().map(|(k, e)| (Arc::from(k), e)).collect())
    }
    pub fn tree(namespace: Option<&str>, name: &str, body: Option<Expr>) -> Expr {
        Expr::Tree(namespace.map(Arc::from), name.into(), body.map(Box::new))
    }
    pub fn todo() -> Expr {
        Expr::Todo
    }
    pub fn native(name: &str, f: impl Fn(&mut Parse<'_>, Gid) -> bool + Send + Sync + 'static) -> Expr {
        Expr::Native(name.into(), Arc::new(f))
    }
}

// ---------------------------------------------------------------------------
// Nodes
// ---------------------------------------------------------------------------

/// A linked parser.
pub enum Node {
    Scoped { grammar: Gid, name: Arc<str>, visibility: Visibility, allow_keywords: bool, body: OnceLock<P> },
    /// `FutureParser` without a scope.
    Future { body: OnceLock<P> },
    Sequence(Vec<P>),
    /// `Choice`; `grammar` is set for optimizing choices.
    Choice { alts: Vec<P>, grammar: Option<Gid> },
    Permuted { alts: Vec<P>, grammar: Option<Gid> },
    Optional(P),
    Star(P),
    Plus(P),
    Not(P),
    At(P),
    SkipTo(P),
    WithOption(Opt, P),
    Marked { mark: MarkDef, body: P },
    As { grammar: Gid, name: Arc<str>, body: P },
    Limited { target: P, limiter: P },
    UpTo { target: P, limiter: P },
    Balancing { grammar: Gid, target: P, pairs: Vec<(P, P)> },
    Nested(P),
    NotNested(P),
    NotEmpty(P),
    Counting(P),
    Once(P),
    Keyword { grammar: Gid, word: Arc<str> },
    /// A quoted word of a grammar. `glued`: something is to stand right behind it (`++`), so it need not be a whole word.
    Literal { grammar: Gid, text: Arc<str>, glued: bool },
    Token { grammar: Gid, text: Arc<str> },
    Number { grammar: Gid, text: Arc<str> },
    Any { grammar: Gid },
    Eof { grammar: Gid },
    Tagged { grammar: Gid, tag: Tag },
    Ranged { grammar: Gid, begin: i32, end: i32 },
    TestForKeyword { grammar: Gid, accept: bool, body: P },
    TestForCase { grammar: Gid, uppercase: bool, for_all: bool, body: P },
    Dispatched { grammar: Gid, table: FastMap<Arc<str>, P> },
    Tree { namespace: Option<Arc<str>>, name: Arc<str>, body: Option<P> },
    Fail,
    Native { grammar: Gid, name: Arc<str>, f: NativeFn },
}

pub struct GrammarInfo {
    pub key: String,
    pub behavior: Box<dyn GrammarBehavior + Send + Sync>,
    pub rules: HashMap<String, P>,
    /// The parser for a keyword (`Grammar.keyword()`).
    pub keyword: P,
}

/// The linked set of grammars.
pub struct Grammars {
    pub(crate) nodes: Vec<Node>,
    pub(crate) grammars: Vec<GrammarInfo>,
    by_key: HashMap<String, Gid>,
    /// Optimized replacements for optimizing choices / permutations.
    pub(crate) optimized: Vec<Option<P>>,
    /// The node names of `Scoped` and `As` nodes, built once.
    node_names: Vec<Option<(String, String)>>,
    // Lazily computed caches.
    keywords_in_scope: Vec<OnceLock<FastSet<Arc<str>>>>,
    /// The texts of all keywords in all scopes.
    keywords: FastSet<Arc<str>>,
    /// For [`Grammars::has_word`].
    words: OnceLock<FastSet<Arc<str>>>,
    pub(crate) starts_cache: StartsCache,
}

/// Which words to collect from a rule.
#[derive(Default)]
pub(crate) struct Collect<'a> {
    /// What is in these nodes does not count.
    pub without: Option<&'a dyn Fn(P) -> bool>,
    /// Also those which are only compared as text, and are no keywords. Only words of their own,
    /// though: not what only starts a token, as the `N` of `N"text"` (`'N' ++ str`).
    pub literals: bool,
}

impl Grammars {
    pub fn node(&self, p: P) -> &Node {
        &self.nodes[p]
    }

    pub fn grammar(&self, g: Gid) -> &GrammarInfo {
        &self.grammars[g]
    }

    pub fn grammar_id(&self, key: &str) -> Option<Gid> {
        self.by_key.get(key).copied()
    }

    pub fn behavior(&self, g: Gid) -> &dyn GrammarBehavior {
        &*self.grammars[g].behavior
    }

    /// All the marks of syntax which only some dialects have.
    pub fn dialect_marks(&self) -> impl Iterator<Item = DialectMark> + '_ {
        self.nodes.iter().filter_map(|n| match n {
            Node::Marked { mark, .. } => mark.to_dialect_mark(),
            _ => None,
        })
    }

    /// A rule of a grammar, by fully qualified rule name.
    pub fn rule(&self, grammar: &str, name: &str) -> Option<P> {
        let g = self.grammar_id(grammar)?;
        self.grammars[g].rules.get(name).copied()
    }

    /// The name of the node a `Scoped` or `As` parser produces.
    /// The namespace and name of the node a `Scoped` or `As` parser produces.
    pub fn node_name(&self, p: P) -> Option<(&str, &str)> {
        self.node_names.get(p).and_then(|n| n.as_ref()).map(|(namespace, name)| (namespace.as_str(), name.as_str()))
    }

    /// The mark of a `Marked` parser.
    pub fn node_mark(&self, p: P) -> Option<&MarkDef> {
        match self.nodes.get(p) {
            Some(Node::Marked { mark, .. }) => Some(mark),
            _ => None,
        }
    }

    /// `comparable_text(g, text) == comparable`, without allocating.
    pub fn comparable_eq(&self, g: Gid, text: &str, comparable: &str) -> bool {
        if self.behavior(g).is_case_sensitive() {
            text == comparable
        } else if text.is_ascii() && comparable.is_ascii() {
            // The same as `to_uppercase` of the letters of ASCII, which is most of the text.
            text.eq_ignore_ascii_case(comparable)
        } else {
            text.chars().flat_map(char::to_uppercase).eq(comparable.chars())
        }
    }

    pub fn comparable_text(&self, g: Gid, word: &str) -> String {
        match self.comparable_cow(g, word) {
            std::borrow::Cow::Borrowed(word) => word.to_string(),
            std::borrow::Cow::Owned(word) => word,
        }
    }

    /// `comparable_text`, without a copy where the text is that already: it is case sensitive,
    /// or the word is ASCII without lower case letters.
    pub fn comparable_cow<'a>(&self, g: Gid, word: &'a str) -> std::borrow::Cow<'a, str> {
        use std::borrow::Cow;
        if self.behavior(g).is_case_sensitive() || (word.is_ascii() && !word.bytes().any(|b| b.is_ascii_lowercase())) {
            Cow::Borrowed(word)
        } else {
            Cow::Owned(word.to_uppercase())
        }
    }

    pub fn is_program_text(&self, g: Gid, d: &Data) -> bool {
        self.behavior(g).is_program_text(d)
    }

    /// Follows `Future` indirections.
    pub fn future_body(&self, p: P) -> Option<P> {
        match &self.nodes[p] {
            Node::Scoped { body, .. } | Node::Future { body } => body.get().copied(),
            _ => None,
        }
    }

    pub fn scoped_name(&self, p: P) -> Option<&str> {
        match &self.nodes[p] {
            Node::Scoped { name, .. } => Some(name),
            _ => None,
        }
    }

    /// `ParserCombinator.isMatching(name)`.
    pub fn is_matching(&self, p: P, n: &str) -> bool {
        match &self.nodes[p] {
            Node::Scoped { name, .. } | Node::As { name, .. } => &**name == n,
            _ => false,
        }
    }

    pub fn allows_keywords(&self, p: P) -> bool {
        match &self.nodes[p] {
            Node::Scoped { allow_keywords, .. } => *allow_keywords,
            _ => true,
        }
    }

    /// `FutureParser.isKeywordInScope`.
    pub fn is_keyword_in_scope(&self, p: P, word: &str) -> bool {
        match &self.nodes[p] {
            Node::Scoped { .. } | Node::Future { .. } => self.keywords_in_scope[p]
                .get_or_init(|| {
                    let mut kws = FastSet::default();
                    let body = self.future_body(p).unwrap();
                    // Note: FutureParser asks its *body*, so a Scoped node's
                    // own scope check is bypassed here, as in Java.
                    self.add_all_keywords_in_scope(body, &mut kws, &mut FastSet::default(), &Collect::default());
                    kws
                })
                .contains(word),
            _ => false,
        }
    }

    /// Whether some syntax has this word, as a keyword or just by its text.
    pub fn has_word(&self, word: &str) -> bool {
        let all = self.words.get_or_init(|| {
            let text = |n: &Node| match n {
                Node::Keyword { word: t, .. } | Node::Token { text: t, .. } | Node::Literal { text: t, .. } => Some(t.clone()),
                _ => None,
            };
            let of_tables = self.nodes.iter().filter_map(|n| if let Node::Dispatched { table, .. } = n { Some(table) } else { None });
            self.nodes.iter().filter_map(text).chain(of_tables.flat_map(|t| t.keys().cloned())).collect()
        });
        all.contains(word)
    }

    /// Is this a keyword in any scope at all? Most words are not.
    pub(crate) fn is_keyword_anywhere(&self, word: &str) -> bool {
        self.keywords.contains(word)
    }

    pub(crate) fn add_all_keywords_in_scope(
        &self,
        p: P,
        kws: &mut FastSet<Arc<str>>,
        seen: &mut FastSet<P>,
        what: &Collect,
    ) {
        use Node::*;
        if what.without.is_some_and(|without| without(p)) {
            return;
        }
        match &self.nodes[p] {
            Scoped { allow_keywords, body, .. } => {
                if !seen.insert(p) {
                    return;
                }
                if *allow_keywords {
                    self.add_all_leading_keywords(body.get().copied().unwrap(), kws, seen, what);
                }
            }
            Future { body } => self.add_all_keywords_in_scope(body.get().copied().unwrap(), kws, seen, what),
            Sequence(ps) | Choice { alts: ps, .. } | Permuted { alts: ps, .. } => {
                for &q in ps {
                    self.add_all_keywords_in_scope(q, kws, seen, what);
                }
            }
            Optional(q) | Star(q) | Plus(q) | WithOption(_, q) | Nested(q) | NotNested(q) | NotEmpty(q)
            | Counting(q) | Once(q) => self.add_all_keywords_in_scope(*q, kws, seen, what),
            As { body, .. } | Marked { body, .. } | TestForKeyword { body, .. } | TestForCase { body, .. } => {
                self.add_all_keywords_in_scope(*body, kws, seen, what)
            }
            Limited { target, .. } | UpTo { target, .. } | Balancing { target, .. } => {
                self.add_all_keywords_in_scope(*target, kws, seen, what)
            }
            Keyword { word: t, .. } | Number { text: t, .. } | Token { text: t, .. } => {
                kws.insert(t.clone());
            }
            Dispatched { table, .. } => {
                for &q in table.values() {
                    self.add_all_keywords_in_scope(q, kws, seen, what);
                }
            }
            Not(_) | At(_) | SkipTo(_) | Tree { .. } | Fail | Literal { .. } | Any { .. } | Eof { .. }
            | Tagged { .. } | Ranged { .. } | Native { .. } => {}
        }
    }

    pub(crate) fn add_all_leading_keywords(
        &self,
        p: P,
        kws: &mut FastSet<Arc<str>>,
        seen: &mut FastSet<P>,
        what: &Collect,
    ) {
        use Node::*;
        if what.without.is_some_and(|without| without(p)) {
            return;
        }
        match &self.nodes[p] {
            Scoped { allow_keywords, body, .. } => {
                if !seen.insert(p) {
                    return;
                }
                if *allow_keywords {
                    self.add_all_leading_keywords(body.get().copied().unwrap(), kws, seen, what);
                }
            }
            Future { body } => self.add_all_leading_keywords(body.get().copied().unwrap(), kws, seen, what),
            Sequence(ps) => {
                for (i, &q) in ps.iter().enumerate() {
                    let glued = what.literals && self.is_one_token(q) && ps.get(i + 1).is_some_and(|&r| matches!(self.nodes[r], WithOption(Opt::NoSkip, _)));
                    if !glued {
                        self.add_all_leading_keywords(q, kws, seen, what);
                    }
                    if !self.can_match_empty_inputs(q) {
                        break;
                    }
                }
            }
            Choice { alts: ps, .. } | Permuted { alts: ps, .. } => {
                for &q in ps {
                    self.add_all_leading_keywords(q, kws, seen, what);
                }
            }
            Optional(q) | Star(q) | Plus(q) | WithOption(_, q) | Nested(q) | NotNested(q) | NotEmpty(q)
            | Counting(q) | Once(q) => self.add_all_leading_keywords(*q, kws, seen, what),
            As { body, .. } | Marked { body, .. } | TestForKeyword { body, .. } | TestForCase { body, .. } => {
                self.add_all_leading_keywords(*body, kws, seen, what)
            }
            Limited { target, .. } | UpTo { target, .. } | Balancing { target, .. } => {
                self.add_all_leading_keywords(*target, kws, seen, what)
            }
            Keyword { word: t, .. } | Number { text: t, .. } | Token { text: t, .. } => {
                kws.insert(t.clone());
            }
            Dispatched { table, .. } => {
                for (k, &q) in table {
                    // The syntax after it can be left out further on.
                    let is_left_out = what.without.is_some() && {
                        let mut own = FastSet::default();
                        self.add_all_leading_keywords(q, &mut own, &mut seen.clone(), what);
                        !own.contains(k)
                    };
                    if !is_left_out {
                        kws.insert(k.clone());
                    }
                }
            }
            Literal { text, .. } => {
                if what.literals {
                    kws.insert(text.clone());
                }
            }
            Not(_) | At(_) | SkipTo(_) | Tree { .. } | Fail | Any { .. } | Eof { .. }
            | Tagged { .. } | Ranged { .. } | Native { .. } => {}
        }
    }

    /// Whether this matches a single token, if anything.
    fn is_one_token(&self, p: P) -> bool {
        match &self.nodes[p] {
            Node::Keyword { .. } | Node::Literal { .. } | Node::Token { .. } => true,
            Node::Choice { alts, .. } => alts.iter().all(|&q| self.is_one_token(q)),
            _ => false,
        }
    }

    pub fn allows_lookahead(&self, p: P) -> bool {
        self.allows_lookahead_guarded(p, &mut FastSet::default())
    }

    fn allows_lookahead_guarded(&self, p: P, visiting: &mut FastSet<P>) -> bool {
        use Node::*;
        if !visiting.insert(p) {
            // A cycle (left recursion). Java would recurse forever here.
            return false;
        }
        let r = match &self.nodes[p] {
            Scoped { body, .. } | Future { body } => self.allows_lookahead_guarded(body.get().copied().unwrap(), visiting),
            Sequence(ps) => {
                let mut r = true;
                for &q in ps {
                    if !self.can_match_empty_inputs(q) {
                        r = self.allows_lookahead_guarded(q, visiting);
                        break;
                    } else if !self.allows_lookahead_guarded(q, visiting) {
                        r = false;
                        break;
                    }
                }
                r
            }
            Choice { alts: ps, .. } | Permuted { alts: ps, .. } => {
                ps.iter().all(|&q| self.allows_lookahead_guarded(q, visiting))
            }
            Optional(q) | Star(q) | Plus(q) | WithOption(_, q) | Nested(q) | NotNested(q) | NotEmpty(q)
            | Counting(q) | Once(q) => self.allows_lookahead_guarded(*q, visiting),
            As { body, .. } | Marked { body, .. } | TestForKeyword { body, .. } | TestForCase { body, .. } => {
                self.allows_lookahead_guarded(*body, visiting)
            }
            Limited { target, .. } | UpTo { target, .. } | Balancing { target, .. } => {
                self.allows_lookahead_guarded(*target, visiting)
            }
            Keyword { .. } | Token { .. } | Dispatched { .. } => true,
            Number { .. } | Not(_) | At(_) | SkipTo(_) | Tree { .. } | Fail | Literal { .. } | Any { .. }
            | Eof { .. } | Tagged { .. } | Ranged { .. } | Native { .. } => false,
        };
        visiting.remove(&p);
        r
    }

    /// Whether `p` can match nothing. It depends on nothing else, so it is kept after the first
    /// time: the keywords in a scope asked it of the same nodes again and again (3.3 million
    /// calls while the 121 scopes of Micro Focus were read).
    pub fn can_match_empty_inputs(&self, p: P) -> bool {
        *self.starts_cache.can_match_empty[p].get_or_init(|| {
            #[cfg(test)]
            kept_tests::COMPUTED.set(kept_tests::COMPUTED.get() + 1);
            self.can_match_empty_guarded(p, &mut FastSet::default())
        })
    }

    fn can_match_empty_guarded(&self, p: P, visiting: &mut FastSet<P>) -> bool {
        use Node::*;
        if !visiting.insert(p) {
            return false;
        }
        let r = match &self.nodes[p] {
            Scoped { body, .. } | Future { body } => self.can_match_empty_guarded(body.get().copied().unwrap(), visiting),
            Sequence(ps) => ps.iter().all(|&q| self.can_match_empty_guarded(q, visiting)),
            Choice { alts: ps, .. } | Permuted { alts: ps, .. } => {
                ps.iter().any(|&q| self.can_match_empty_guarded(q, visiting))
            }
            Plus(q) | WithOption(_, q) | Nested(q) | NotNested(q) | Counting(q) | Once(q) => {
                self.can_match_empty_guarded(*q, visiting)
            }
            As { body, .. } | Marked { body, .. } => self.can_match_empty_guarded(*body, visiting),
            Limited { target, .. } | UpTo { target, .. } | Balancing { target, .. } => {
                self.can_match_empty_guarded(*target, visiting)
            }
            Optional(_) | Star(_) | Not(_) | At(_) | SkipTo(_) | NotEmpty(_) | Tree { .. } | Fail
            | Tagged { .. } | Ranged { .. } => true,
            Keyword { .. } | Token { .. } | Dispatched { .. } | Number { .. } | Literal { .. } | Any { .. }
            | Eof { .. } | Native { .. } | TestForKeyword { .. } | TestForCase { .. } => false,
        };
        visiting.remove(&p);
        r
    }

    /// What there must be in a text for `p` to match it. Asking this first is
    /// much cheaper than a parse, when most texts will not match.
    pub fn needed(&self, p: P) -> Needed {
        self.needed_guarded(p, &mut FastSet::default()).simplify()
    }

    fn needed_guarded(&self, p: P, visiting: &mut FastSet<P>) -> Needed {
        use Node::*;
        if !visiting.insert(p) {
            return Needed::Nothing;
        }
        let needed = match &self.nodes[p] {
            Scoped { body, .. } | Future { body } => self.needed_guarded(body.get().copied().unwrap(), visiting),
            Sequence(ps) => {
                let all = ps.iter().map(|&q| self.needed_guarded(q, visiting));
                let mut all: Vec<Needed> = all.filter(|n| !matches!(n, Needed::Nothing)).collect();
                match all.len() {
                    0 => Needed::Nothing,
                    1 => all.remove(0),
                    _ => Needed::All(all),
                }
            }
            Choice { alts: ps, .. } | Permuted { alts: ps, .. } => {
                let mut any = Vec::new();
                for &q in ps {
                    match self.needed_guarded(q, visiting) {
                        Needed::Nothing => {
                            any.clear();
                            break;
                        }
                        needed => any.push(needed),
                    }
                }
                if any.is_empty() {
                    Needed::Nothing
                } else {
                    Needed::Any(any)
                }
            }
            Plus(q) | WithOption(_, q) | Nested(q) | NotNested(q) | NotEmpty(q) | Counting(q) | Once(q) | At(q) => {
                self.needed_guarded(*q, visiting)
            }
            As { body, .. } | Marked { body, .. } | TestForKeyword { body, .. } | TestForCase { body, .. } => {
                self.needed_guarded(*body, visiting)
            }
            Limited { target, .. } | UpTo { target, .. } | Balancing { target, .. } => {
                self.needed_guarded(*target, visiting)
            }
            Keyword { word: t, .. } | Literal { text: t, .. } | Token { text: t, .. } | Number { text: t, .. } => {
                Needed::Text(t.to_uppercase())
            }
            Dispatched { table, .. } => Needed::Any(table.keys().map(|k| Needed::Text(k.to_uppercase())).collect()),
            Optional(_) | Star(_) | Not(_) | SkipTo(_) | Tree { .. } | Fail | Any { .. } | Eof { .. }
            | Tagged { .. } | Ranged { .. } | Native { .. } => Needed::Nothing,
        };
        visiting.remove(&p);
        needed
    }

    /// A short description of a parser, for traces and debugging
    /// (mirrors the Java `toString`s).
    pub fn describe(&self, p: P) -> String {
        use Node::*;
        match &self.nodes[p] {
            Scoped { name, .. } => format!("def {}", name),
            Future { body } => format!("&{}", self.describe(body.get().copied().unwrap())),
            Sequence(_) => "(...)".into(),
            Choice { .. } => "(...|...)".into(),
            Permuted { .. } => "!(...|...)".into(),
            Optional(_) => "[...]".into(),
            Star(_) => "...*".into(),
            Plus(_) => "...+".into(),
            Not(q) => format!("%not {}", self.describe(*q)),
            At(q) => format!("%at {}", self.describe(*q)),
            SkipTo(q) => format!("--> {}", self.describe(*q)),
            WithOption(o, _) => format!("option {:?}", o),
            Marked { mark, .. } => format!("{} ...", mark),
            As { name, .. } => format!("... %as {}", name),
            Limited { target, limiter } => {
                format!("%limit {} %by {}", self.describe(*target), self.describe(*limiter))
            }
            UpTo { target, .. } => format!("%match ({}) %upto ...", self.describe(*target)),
            Balancing { pairs, .. } => format!("%balancing <{} pairs> ...", pairs.len()),
            Nested(_) => "%nested".into(),
            NotNested(_) => "%notnested".into(),
            NotEmpty(q) => format!("%notEmpty {}", self.describe(*q)),
            Counting(q) => format!("%counting {}", self.describe(*q)),
            Once(q) => format!("%once {}", self.describe(*q)),
            Keyword { word, .. } => format!("keyword {}", word),
            Literal { text, .. } => format!("literal {}", text),
            Token { text, .. } => format!("token {}", text),
            Number { text, .. } => format!("number {}", text),
            Any { .. } => "_".into(),
            Eof { .. } => "eof".into(),
            Tagged { tag, .. } => format!("@{}", tag),
            Ranged { begin, end, .. } => format!("<{}..{}>", begin, end),
            TestForKeyword { accept, .. } => (if *accept { "keyword" } else { "no keyword" }).into(),
            TestForCase { uppercase, for_all, .. } => match (uppercase, for_all) {
                (true, true) => "all uppercase".into(),
                (true, false) => "some lowercase".into(),
                (false, true) => "all lowercase".into(),
                (false, false) => "some uppercase".into(),
            },
            Dispatched { .. } => "$(...|...)".into(),
            Tree { namespace, name, .. } => match namespace {
                Some(ns) => format!("<{}:{}>", ns, name),
                None => format!("<{}>", name),
            },
            Fail => "%%fail%%".into(),
            Native { name, .. } => name.to_string(),
        }
    }
}

/// What there must be in a text for a parser to match it (see
/// [`Grammars::needed`]). A text may have all of this and still not match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Needed {
    /// Nothing that we know of.
    Nothing,
    /// This, in upper case, somewhere in the text.
    Text(String),
    All(Vec<Needed>),
    Any(Vec<Needed>),
}

impl Needed {
    /// Does the text have what is needed? It must be in upper case.
    pub fn is_in(&self, text: &str) -> bool {
        match self {
            Needed::Nothing => true,
            Needed::Text(t) => text.contains(t.as_str()),
            Needed::All(all) => all.iter().all(|n| n.is_in(text)),
            Needed::Any(any) => any.iter().any(|n| n.is_in(text)),
        }
    }

    /// The same test for every text, with fewer checks: nested `All` and `Any` joined, what is
    /// written more than once written once, and a text which all the alternatives of an `Any`
    /// need asked first (`$` of the eight `$` directives of the Directives grammar, which was
    /// asked eight times where it was not).
    pub fn simplify(self) -> Needed {
        use Needed::*;
        match self {
            All(v) => {
                let mut out: Vec<Needed> = Vec::new();
                for c in v {
                    let c = c.simplify();
                    if let All(inner) = c {
                        for i in inner {
                            if !out.contains(&i) {
                                out.push(i);
                            }
                        }
                    } else if c != Nothing && !out.contains(&c) {
                        out.push(c);
                    }
                }
                match out.len() {
                    0 => Nothing,
                    1 => out.pop().expect("one"),
                    _ => All(out),
                }
            }
            Any(v) => {
                let mut out: Vec<Needed> = Vec::new();
                for c in v {
                    let c = c.simplify();
                    match c {
                        // One alternative needing nothing: so does the whole.
                        Nothing => return Nothing,
                        Any(inner) => {
                            for i in inner {
                                if !out.contains(&i) {
                                    out.push(i);
                                }
                            }
                        }
                        other => {
                            if !out.contains(&other) {
                                out.push(other);
                            }
                        }
                    }
                }
                match out.len() {
                    0 => Nothing,
                    1 => out.pop().expect("one"),
                    _ => {
                        if let Some(common) = common_text(&out) {
                            let rest: Vec<Needed> = out.iter().map(|c| without(c, &common)).collect();
                            return All(vec![common, Any(rest)]).simplify();
                        }
                        Any(out)
                    }
                }
            }
            other => other,
        }
    }
}

/// A text which every alternative needs, each in its `All`.
fn common_text(alternatives: &[Needed]) -> Option<Needed> {
    let candidates: Vec<&Needed> = match &alternatives[0] {
        Needed::Text(_) => vec![&alternatives[0]],
        Needed::All(v) => v.iter().filter(|c| matches!(c, Needed::Text(_))).collect(),
        _ => Vec::new(),
    };
    let needed = |c: &Needed, text: &Needed| match c {
        Needed::Text(_) => c == text,
        Needed::All(v) => v.contains(text),
        _ => false,
    };
    candidates.into_iter().find(|text| alternatives.iter().all(|c| needed(c, text))).cloned()
}

/// The alternative, with a text which it needs left out.
fn without(alternative: &Needed, text: &Needed) -> Needed {
    match alternative {
        Needed::All(v) => {
            let mut rest: Vec<Needed> = v.iter().filter(|c| *c != text).cloned().collect();
            match rest.len() {
                0 => Needed::Nothing,
                1 => rest.pop().expect("one"),
                _ => Needed::All(rest),
            }
        }
        _ => Needed::Nothing,
    }
}

impl fmt::Debug for Grammars {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Grammars({} grammars, {} nodes)", self.grammars.len(), self.nodes.len())
    }
}

// ---------------------------------------------------------------------------
// Builder
// ---------------------------------------------------------------------------

struct RuleDef {
    name: Arc<str>,
    visibility: Visibility,
    allow_keywords: bool,
    body: Expr,
    /// Plain `FutureParser` (Fluent helper) instead of a scoped rule.
    helper: bool,
}

struct GrammarDef {
    key: String,
    behavior: Box<dyn GrammarBehavior + Send + Sync>,
    rules: Vec<(String, RuleDef)>,
    keyword_rule: Option<String>,
}

#[derive(Debug)]
pub struct BuildError(pub String);

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BuildError {}

/// Collects grammar definitions, then links them into [`Grammars`].
pub struct GrammarsBuilder {
    defs: Vec<GrammarDef>,
    optimize: bool,
}

impl Default for GrammarsBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl GrammarsBuilder {
    pub fn new() -> GrammarsBuilder {
        GrammarsBuilder { defs: Vec::new(), optimize: true }
    }

    /// Switch the choice / permutation optimizer on or off
    /// (`koopa.optimize`).
    pub fn optimize(mut self, on: bool) -> Self {
        self.optimize = on;
        self
    }

    /// Registers a new grammar under the given key.
    pub fn grammar(&mut self, key: &str, behavior: Box<dyn GrammarBehavior + Send + Sync>) -> Gid {
        assert!(self.defs.iter().all(|d| d.key != key), "duplicate grammar {}", key);
        self.defs.push(GrammarDef { key: key.to_string(), behavior, rules: Vec::new(), keyword_rule: None });
        self.defs.len() - 1
    }

    /// Defines (or redefines) a scoped rule. `qualified` is the key used for
    /// references (`outer$inner` for nested rules), `name` the node name.
    pub fn rule(
        &mut self,
        g: Gid,
        qualified: &str,
        name: &str,
        visibility: Visibility,
        allow_keywords: bool,
        body: Expr,
    ) {
        let def = RuleDef { name: name.into(), visibility, allow_keywords, body, helper: false };
        self.put(g, qualified, def);
    }

    /// A public, keyword-allowing rule whose name is its key.
    pub fn simple_rule(&mut self, g: Gid, name: &str, body: Expr) {
        self.rule(g, name, name, Visibility::Public, true, body)
    }

    /// An unscoped helper definition (Fluent `defineHelper`).
    pub fn helper(&mut self, g: Gid, name: &str, body: Expr) {
        let def = RuleDef { name: name.into(), visibility: Visibility::Private, allow_keywords: true, body, helper: true };
        self.put(g, name, def);
    }

    fn put(&mut self, g: Gid, key: &str, def: RuleDef) {
        let rules = &mut self.defs[g].rules;
        if let Some(existing) = rules.iter_mut().find(|(k, _)| k == key) {
            existing.1 = def;
        } else {
            rules.push((key.to_string(), def));
        }
    }

    /// Which rule acts as the grammar's keyword parser. Defaults to `_`.
    pub fn keyword_rule(&mut self, g: Gid, rule: &str) {
        self.defs[g].keyword_rule = Some(rule.to_string());
    }

    pub fn finish(self) -> Result<Grammars, BuildError> {
        let mut l = Linker { nodes: Vec::new(), by_key: HashMap::new(), choices: Vec::new(), rule: "".into() };
        for (g, def) in self.defs.iter().enumerate() {
            l.by_key.insert(def.key.clone(), g);
        }
        // Pass 1: placeholders for all rules.
        let mut tables: Vec<HashMap<String, P>> = Vec::new();
        for (g, def) in self.defs.iter().enumerate() {
            let mut table = HashMap::new();
            for (key, rule) in &def.rules {
                let node = if rule.helper {
                    Node::Future { body: OnceLock::new() }
                } else {
                    Node::Scoped {
                        grammar: g,
                        name: rule.name.clone(),
                        visibility: rule.visibility,
                        allow_keywords: rule.allow_keywords,
                        body: OnceLock::new(),
                    }
                };
                table.insert(key.clone(), l.push(node));
            }
            tables.push(table);
        }
        // Pass 2: bodies.
        for (g, def) in self.defs.iter().enumerate() {
            for (key, rule) in &def.rules {
                l.rule = rule.name.clone();
                let body = l
                    .lower(&rule.body, g, &tables)
                    .map_err(|e| BuildError(format!("grammar {}, rule {}: {}", def.key, key, e.0)))?;
                let p = tables[g][key];
                match &l.nodes[p] {
                    Node::Scoped { body: b, .. } | Node::Future { body: b } => {
                        let _ = b.set(body);
                    }
                    _ => unreachable!(),
                }
            }
        }
        // Keyword parsers.
        let mut grammars = Vec::new();
        for (g, (def, rules)) in self.defs.into_iter().zip(tables).enumerate() {
            let keyword = match &def.keyword_rule {
                Some(r) => *rules
                    .get(r)
                    .ok_or_else(|| BuildError(format!("{}: unknown keyword rule {}", def.key, r)))?,
                None => l.push(Node::Any { grammar: g }),
            };
            grammars.push(GrammarInfo { key: def.key, behavior: def.behavior, rules, keyword });
        }
        let choices = std::mem::take(&mut l.choices);
        let n = l.nodes.len();
        let mut gs = Grammars {
            nodes: l.nodes,
            grammars,
            by_key: l.by_key,
            optimized: Vec::new(),
            node_names: Vec::new(),
            keywords_in_scope: Vec::new(),
            keywords: FastSet::default(),
            words: OnceLock::new(),
            starts_cache: StartsCache::default(),
        };
        gs.optimized = vec![None; n];
        // The optimizer asks these for the same nodes again and again.
        gs.starts_cache.can_match_empty.resize_with(n, OnceLock::new);
        normalise_texts(&mut gs);
        if self.optimize {
            for p in choices {
                optimize_node(&mut gs, p);
            }
        }
        let n = gs.nodes.len();
        gs.optimized.resize(n, None);
        gs.keywords_in_scope = (0..n).map(|_| OnceLock::new()).collect();
        // What a node can match does not depend on the optimizer, so the answers stay.
        let kept = std::mem::take(&mut gs.starts_cache.can_match_empty);
        gs.starts_cache = StartsCache::new(n);
        gs.starts_cache.can_match_empty = kept;
        for node in &gs.nodes {
            match node {
                Node::Keyword { word: t, .. } | Node::Number { text: t, .. } | Node::Token { text: t, .. } => {
                    gs.keywords.insert(t.clone());
                }
                Node::Dispatched { table, .. } => gs.keywords.extend(table.keys().cloned()),
                _ => {}
            }
        }
        gs.node_names = gs
            .nodes
            .iter()
            .map(|node| match node {
                Node::Scoped { grammar, name, .. } | Node::As { grammar, name, .. } => {
                    Some((gs.grammars[*grammar].behavior.namespace().to_string(), name.to_string()))
                }
                _ => None,
            })
            .collect();
        Ok(gs)
    }
}

struct Linker {
    nodes: Vec<Node>,
    by_key: HashMap<String, Gid>,
    choices: Vec<P>,
    /// The rule being lowered.
    rule: Arc<str>,
}

impl Linker {
    fn push(&mut self, n: Node) -> P {
        self.nodes.push(n);
        self.nodes.len() - 1
    }

    /// Whether this is `++ ...` or `[++ ...]`.
    fn follows_without_space(&self, p: P) -> bool {
        match &self.nodes[p] {
            Node::WithOption(Opt::NoSkip, _) => true,
            Node::Optional(q) => matches!(self.nodes[*q], Node::WithOption(Opt::NoSkip, _)),
            _ => false,
        }
    }

    /// Something is to stand right behind what `p` matches, so the quoted words at its end need not
    /// be whole words (design/grammar-files.md, Where a quoted word ends). A rule which is named
    /// there stays as it is: it stands in other places too.
    fn glue(&mut self, p: P) {
        let ends = match &mut self.nodes[p] {
            Node::Literal { glued, .. } => {
                *glued = true;
                return;
            }
            Node::Choice { alts, .. } | Node::Permuted { alts, .. } => alts.clone(),
            Node::Sequence(ps) => ps.last().copied().into_iter().collect(),
            Node::Optional(q) | Node::WithOption(_, q) | Node::Marked { body: q, .. } | Node::As { body: q, .. } => vec![*q],
            _ => return,
        };
        for q in ends {
            self.glue(q);
        }
    }

    fn lower_all(&mut self, es: &[Expr], g: Gid, t: &[HashMap<String, P>]) -> Result<Vec<P>, BuildError> {
        es.iter().map(|e| self.lower(e, g, t)).collect()
    }

    fn lower(&mut self, e: &Expr, g: Gid, t: &[HashMap<String, P>]) -> Result<P, BuildError> {
        // Texts are normalised to comparable form by `normalise_texts`
        // after linking.
        Ok(match e {
            Expr::Ref(name) => match t[g].get(&**name) {
                Some(&p) => p,
                // Zero-argument methods of KoopaGrammar which grammar files
                // may call as if they were rules.
                None => match &**name {
                    "eof" => self.push(Node::Eof { grammar: g }),
                    "any" => self.push(Node::Any { grammar: g }),
                    "todo" => self.push(Node::Fail),
                    _ => return Err(BuildError(format!("grammar #{}: unknown rule `{}`", g, name))),
                },
            },
            Expr::Helper(name) => *t[g]
                .get(&**name)
                .ok_or_else(|| BuildError(format!("grammar #{}: unknown helper `{}`", g, name)))?,
            Expr::Ext(gk, name) => {
                let og = *self.by_key.get(&**gk).ok_or_else(|| BuildError(format!("unknown grammar `{}`", gk)))?;
                *t[og]
                    .get(&**name)
                    .ok_or_else(|| BuildError(format!("grammar {}: unknown rule `{}`", gk, name)))?
            }
            Expr::Scoped { name, body } => {
                let p = self.push(Node::Scoped {
                    grammar: g,
                    name: name.clone(),
                    visibility: Visibility::Public,
                    allow_keywords: true,
                    body: OnceLock::new(),
                });
                let b = self.lower(body, g, t)?;
                if let Node::Scoped { body, .. } = &self.nodes[p] {
                    let _ = body.set(b);
                }
                p
            }
            Expr::Seq(es) => {
                let ps = self.lower_all(es, g, t)?;
                for pair in ps.windows(2) {
                    if self.follows_without_space(pair[1]) {
                        self.glue(pair[0]);
                    }
                }
                self.push(Node::Sequence(ps))
            }
            Expr::Choice(es) => {
                let alts = self.lower_all(es, g, t)?;
                let p = self.push(Node::Choice { alts, grammar: Some(g) });
                self.choices.push(p);
                p
            }
            Expr::Permuted(es) => {
                let alts = self.lower_all(es, g, t)?;
                let p = self.push(Node::Permuted { alts, grammar: Some(g) });
                self.choices.push(p);
                p
            }
            Expr::Optional(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::Optional(q))
            }
            Expr::Star(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::Star(q))
            }
            Expr::Plus(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::Plus(q))
            }
            Expr::Not(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::Not(q))
            }
            Expr::At(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::At(q))
            }
            Expr::SkipTo(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::SkipTo(q))
            }
            Expr::WithOption(o, e) => {
                let q = self.lower(e, g, t)?;
                // `++ A ++ B` is one sequence, and `++` stands before each part of it.
                if let (Opt::NoSkip, Expr::Seq(_), Node::Sequence(ps)) = (*o, &**e, &self.nodes[q]) {
                    for p in ps[..ps.len().saturating_sub(1)].to_vec() {
                        self.glue(p);
                    }
                }
                self.push(Node::WithOption(*o, q))
            }
            Expr::Marked(mark, e) => {
                let body = self.lower(e, g, t)?;
                let mark = match mark {
                    MarkDef::Dialects { dialects, except, .. } => MarkDef::Dialects { dialects: dialects.clone(), except: *except, rule: self.rule.clone() },
                    MarkDef::Access(a) => MarkDef::Access(*a),
                };
                self.push(Node::Marked { mark, body })
            }
            Expr::As(name, e) => {
                let body = self.lower(e, g, t)?;
                self.push(Node::As { grammar: g, name: name.clone(), body })
            }
            Expr::Limited(a, b) => {
                let target = self.lower(a, g, t)?;
                let limiter = self.lower(b, g, t)?;
                self.push(Node::Limited { target, limiter })
            }
            Expr::UpTo(a, b) => {
                let target = self.lower(a, g, t)?;
                let limiter = self.lower(b, g, t)?;
                self.push(Node::UpTo { target, limiter })
            }
            Expr::Balancing(pairs, target) => {
                let mut ps = Vec::new();
                for (o, c) in pairs {
                    let o = self.lower(o, g, t)?;
                    let c = self.lower(c, g, t)?;
                    ps.push((o, c));
                }
                let target = self.lower(target, g, t)?;
                self.push(Node::Balancing { grammar: g, target, pairs: ps })
            }
            Expr::Nested(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::Nested(q))
            }
            Expr::NotNested(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::NotNested(q))
            }
            Expr::NotEmpty(e) => {
                let q = self.lower(e, g, t)?;
                self.push(Node::NotEmpty(q))
            }
            Expr::Keyword(s) => self.push(Node::Keyword { grammar: g, word: s.clone() }),
            Expr::Literal(s) => self.push(Node::Literal { grammar: g, text: s.clone(), glued: false }),
            Expr::Token(s) => self.push(Node::Token { grammar: g, text: s.clone() }),
            Expr::Number(s) => self.push(Node::Number { grammar: g, text: s.clone() }),
            Expr::Any => self.push(Node::Any { grammar: g }),
            Expr::Eof => self.push(Node::Eof { grammar: g }),
            Expr::Tagged(tag) => self.push(Node::Tagged { grammar: g, tag: *tag }),
            Expr::Ranged(b, e) => self.push(Node::Ranged { grammar: g, begin: *b, end: *e }),
            Expr::NotAKeyword(e) => {
                let body = self.lower(e, g, t)?;
                self.push(Node::TestForKeyword { grammar: g, accept: false, body })
            }
            Expr::TestForCase(up, all, e) => {
                let body = self.lower(e, g, t)?;
                self.push(Node::TestForCase { grammar: g, uppercase: *up, for_all: *all, body })
            }
            Expr::Dispatched(entries) => {
                let mut table = FastMap::default();
                for (k, e) in entries {
                    let q = self.lower(e, g, t)?;
                    table.insert(k.clone(), q);
                }
                self.push(Node::Dispatched { grammar: g, table })
            }
            Expr::Tree(ns, name, body) => {
                let body = match body {
                    Some(b) => Some(self.lower(b, g, t)?),
                    None => None,
                };
                self.push(Node::Tree { namespace: ns.clone(), name: name.clone(), body })
            }
            Expr::Todo => self.push(Node::Fail),
            Expr::Native(name, f) => self.push(Node::Native { grammar: g, name: name.clone(), f: f.clone() }),
        })
    }
}

/// Normalises texts to the grammar's comparable form. Called once after
/// linking (comparable text depends on the grammar's case sensitivity).
fn normalise_texts(gs: &mut Grammars) {
    let case_sensitive: Vec<bool> = gs.grammars.iter().map(|g| g.behavior.is_case_sensitive()).collect();
    let norm = |g: Gid, s: &Arc<str>| -> Arc<str> {
        if case_sensitive[g] {
            s.clone()
        } else {
            s.to_uppercase().into()
        }
    };
    for n in gs.nodes.iter_mut() {
        match n {
            Node::Keyword { grammar, word } => *word = norm(*grammar, word),
            Node::Literal { grammar, text, .. } | Node::Token { grammar, text } | Node::Number { grammar, text } => {
                *text = norm(*grammar, text)
            }
            Node::Dispatched { grammar, table } => {
                let g = *grammar;
                *table = table.drain().map(|(k, v)| (norm(g, &k), v)).collect();
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Optimizer (`koopa.core.parsers.Optimizer`, `OptimizingChoice`,
// `OptimizingPermuted`)
// ---------------------------------------------------------------------------

/// How many of the first alternatives can be chosen by their leading
/// keywords alone. An alternative that can match empty input also matches
/// when none of its keywords comes next, so dispatch would wrongly skip
/// it: counting stops there, and it and the rest are tried in order.
fn count_leading_lookahead(gs: &Grammars, ps: &[P]) -> usize {
    let mut count = 0;
    for &p in ps {
        if gs.allows_lookahead(p) && !gs.can_match_empty_inputs(p) {
            count += 1;
        } else {
            return count;
        }
    }
    count
}

fn dispatch_table(gs: &mut Grammars, g: Gid, ps: &[P]) -> P {
    let mut order: Vec<Arc<str>> = Vec::new();
    let mut mapping: HashMap<Arc<str>, Vec<P>> = HashMap::new();
    for &p in ps {
        let mut kws = FastSet::default();
        gs.add_all_leading_keywords(p, &mut kws, &mut FastSet::default(), &Collect::default());
        for kw in kws {
            let entry = mapping.entry(kw.clone()).or_insert_with(|| {
                order.push(kw.clone());
                Vec::new()
            });
            entry.push(p);
        }
    }
    let mut table: FastMap<Arc<str>, P> = FastMap::default();
    for kw in order {
        let choices = mapping.remove(&kw).unwrap();
        let q = if choices.len() == 1 {
            choices[0]
        } else {
            push_node(gs, Node::Choice { alts: choices, grammar: None })
        };
        table.insert(kw, q);
    }
    push_node(gs, Node::Dispatched { grammar: g, table })
}

fn push_node(gs: &mut Grammars, n: Node) -> P {
    gs.nodes.push(n);
    gs.optimized.push(None);
    gs.starts_cache.can_match_empty.push(OnceLock::new());
    gs.nodes.len() - 1
}

fn optimize_node(gs: &mut Grammars, p: P) {
    let (alts, g, permuted) = match &gs.nodes[p] {
        Node::Choice { alts, grammar: Some(g) } => (alts.clone(), *g, false),
        Node::Permuted { alts, grammar: Some(g) } => (alts.clone(), *g, true),
        _ => return,
    };
    let count = count_leading_lookahead(gs, &alts);
    let replacement = if !permuted {
        if count == alts.len() {
            Some(dispatch_table(gs, g, &alts))
        } else if count > 2 {
            let mut reduced = vec![dispatch_table(gs, g, &alts[..count])];
            reduced.extend_from_slice(&alts[count..]);
            Some(push_node(gs, Node::Choice { alts: reduced, grammar: None }))
        } else {
            None
        }
    } else if count == alts.len() {
        let onces: Vec<P> = alts.iter().map(|&a| push_node(gs, Node::Once(a))).collect();
        let d = dispatch_table(gs, g, &onces);
        let plus = push_node(gs, Node::Plus(d));
        Some(push_node(gs, Node::Counting(plus)))
    } else if count > 2 {
        let onces: Vec<P> = alts.iter().map(|&a| push_node(gs, Node::Once(a))).collect();
        let mut reduced = vec![dispatch_table(gs, g, &onces[..count])];
        reduced.extend_from_slice(&alts[count..]);
        let c = push_node(gs, Node::Choice { alts: reduced, grammar: None });
        let plus = push_node(gs, Node::Plus(c));
        Some(push_node(gs, Node::Counting(plus)))
    } else {
        None
    };
    gs.optimized[p] = replacement;
}


#[cfg(test)]
mod kept_tests {
    use super::dsl::*;
    use super::*;
    use std::cell::Cell;

    thread_local! {
        /// How often it was worked out whether a node can match nothing.
        pub static COMPUTED: Cell<usize> = const { Cell::new(0) };
    }

    /// Whether a node can match nothing is worked out once, also while the grammars are built, and it is
    /// what it is without the optimizer.
    #[test]
    fn whether_a_node_can_match_nothing_is_worked_out_once() {
        let build = |optimize: bool| {
            let mut b = GrammarsBuilder::new().optimize(optimize);
            let g = b.grammar("g", Box::new(BasicBehavior { namespace: "g".into(), case_sensitive: false }));
            b.simple_rule(g, "empty", optional(vec![keyword("A")]));
            b.simple_rule(g, "full", seq(vec![r("empty"), keyword("B")]));
            b.simple_rule(g, "again", choice(vec![r("again"), r("empty")]));
            for i in 0..20 {
                let own = keyword(&format!("K{i}"));
                b.simple_rule(g, &format!("choice{i}"), choice(vec![own, r("full"), seq(vec![r("full"), r("empty")]), r("again")]));
            }
            b.finish().unwrap()
        };
        COMPUTED.set(0);
        let g = build(true);
        let asked = g.starts_cache.can_match_empty.iter().filter(|c| c.get().is_some()).count();
        assert!(asked > 20, "the optimizer asks: {asked}");
        assert_eq!(COMPUTED.get(), asked);

        let plain = build(false);
        for (name, &p) in &g.grammars[0].rules {
            assert_eq!(g.can_match_empty_inputs(p), plain.can_match_empty_inputs(plain.grammars[0].rules[name]), "{name}");
        }
        let empty = |name: &str| g.can_match_empty_inputs(g.rule("g", name).unwrap());
        assert!(empty("empty") && !empty("full") && empty("again"));
    }
}

#[cfg(test)]
mod needed_tests {
    use super::Needed::{self, All, Any, Nothing, Text};

    fn text(t: &str) -> Needed {
        Text(t.to_string())
    }

    /// `simplify` answers the same for every text, with what all alternatives need asked once.
    #[test]
    fn needed_simplifies() {
        let dollar = Any(vec![
            All(vec![text("$"), text("SET")]),
            All(vec![text("$"), text("DISPLAY")]),
            All(vec![text("$"), Any(vec![text("ELSE-IF"), text("ELIF")])]),
            All(vec![text("$"), text("IF")]),
        ]);
        let cbl = Any(vec![Any(vec![text("CBL"), text("PROCESS")]), Any(vec![text("CBL"), text("PROCESS")])]);
        let needed = Any(vec![All(vec![text(">"), text(">")]), dollar, cbl, text("EJECT"), All(vec![text("ENTER"), text(".")])]);
        let simplified = needed.clone().simplify();
        assert_ne!(simplified, needed);
        for t in ["$SET X", "$DISPLAY", "$ELIF", "$IF", "$ELSE-IF", ">>", ">", "CBL", "CBL PROCESS", "CBL CONTROL", "PROCESS", "EJECT", "ENTER.", "MOVE A TO B."] {
            assert_eq!(needed.is_in(t), simplified.is_in(t), "{t}");
        }
        // The eight `$` directives ask `$` once, not eight times.
        let Any(alts) = &simplified else { panic!("not an Any") };
        let dollar = alts.iter().find(|a| matches!(a, All(v) if v.first() == Some(&text("$")))).expect("the $ directives");
        assert!(matches!(dollar, All(v) if v.len() == 2));
        // A text which is needed twice is asked once (an `Any` within one is joined with it).
        assert_eq!(alts.iter().filter(|a| **a == text("CBL")).count(), 1);
        assert!(alts.contains(&text("PROCESS")));
        // Nothing, and one alternative.
        assert_eq!(All(vec![Nothing, text("A")]).simplify(), text("A"));
        assert_eq!(Any(vec![Nothing, text("A")]).simplify(), Nothing);
        assert_eq!(Any(vec![text("A"), text("A")]).simplify(), text("A"));
    }
}
