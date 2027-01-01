//! The parse runtime (`Parse`, `Stack`, `BaseStream`, `LimitedStream`,
//! `HoldingTarget` and the `matches` logic of all parser combinators).
//!
//! All mutable parse state lives in [`Parse`]; the parser graph
//! ([`Grammars`]) is immutable. This lets combinators which re-enter the
//! parser from within stream operations (limiters, balancers) work without
//! shared mutable objects.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::rc::Rc;

use crate::decimal_comma::{DecimalComma, DecimalPoint, PictureEnd};
use crate::data::{same_opt, Data, DataKey, DialectMark, DialectUse, Mark, NodeName, Position, Tag, Tags, TokenRef};
use crate::grammar::{Gid, Grammars, Node, Opt, Visibility, P};
pub use crate::kept::Kept;
use crate::names::Names;
use crate::kept::{repeated, Furthest, Inside, Items, Step, Unit};
use crate::sources::{NullSource, Source};
use crate::starts::Next;
use crate::targets::{CompositeTarget, Target, WaterTagger};
use crate::trees::TreeSource;
use crate::util::FastMap;

// ---------------------------------------------------------------------------
// Stack
// ---------------------------------------------------------------------------

/// What sits in a stack frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameItem {
    Parser(P),
    /// A `Closure` (limiters and balancing pairs).
    Closure(P),
    /// A `Balancing.Balancer`, by index into the parse's balancers.
    Balancer(usize),
    /// A `Counting.Counter`, by index into the parse's counters.
    Counter(usize),
}

pub struct Frame {
    pub item: FrameItem,
    pub up: Option<Rc<Frame>>,
}

/// The head of a stack. `None` is the base frame.
pub type Head = Option<Rc<Frame>>;

fn frames(head: &Head) -> impl Iterator<Item = &Frame> {
    let mut cur = head.as_deref();
    std::iter::from_fn(move || {
        let f = cur?;
        cur = f.up.as_deref();
        Some(f)
    })
}

fn find_balancer(head: &Head) -> Option<usize> {
    frames(head).find_map(|f| match f.item {
        FrameItem::Balancer(b) => Some(b),
        _ => None,
    })
}

// ---------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------

#[derive(Default, Debug)]
pub struct Messages {
    pub warnings: Vec<(Option<TokenRef>, String)>,
    pub errors: Vec<(Option<TokenRef>, String)>,
}

impl Messages {
    pub fn warn(&mut self, t: Option<TokenRef>, msg: impl Into<String>) {
        self.warnings.push((t, msg.into()))
    }

    pub fn error(&mut self, t: Option<TokenRef>, msg: impl Into<String>) {
        self.errors.push((t, msg.into()))
    }
}

// ---------------------------------------------------------------------------
// Balancers & counters
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Open,
    Close,
}

struct Match {
    data: Option<Data>,
    kind: Kind,
    pair: usize,
    number: u64,
}

/// Matches, the newest one last. Two of these have the same number only if the
/// same matches are in them.
struct Matches {
    list: Vec<Match>,
    /// The number of the list as it was before each match, and as it is now.
    numbers: Vec<u64>,
}

impl Matches {
    fn new(number: u64) -> Matches {
        Matches { list: Vec::new(), numbers: vec![number] }
    }

    fn last(&self) -> Option<&Match> {
        self.list.last()
    }

    fn number(&self) -> u64 {
        self.numbers[self.list.len()]
    }

    fn push(&mut self, m: Match, numbers: &mut Numbers) {
        self.numbers.push(numbers.of(self.number(), m.number));
        self.list.push(m);
    }

    fn pop(&mut self) -> Option<Match> {
        let m = self.list.pop()?;
        self.numbers.pop();
        Some(m)
    }
}

/// Gives out numbers, never the same one for two things.
#[derive(Default)]
struct Numbers {
    newest: u64,
    of_pairs: FastMap<(u64, u64), u64>,
}

impl Numbers {
    fn next(&mut self) -> u64 {
        self.newest += 1;
        self.newest
    }

    /// The number of two numbers together.
    fn of(&mut self, a: u64, b: u64) -> u64 {
        if let Some(&number) = self.of_pairs.get(&(a, b)) {
            return number;
        }
        if self.of_pairs.len() > MOST_FINDINGS {
            self.of_pairs.clear();
        }
        let number = self.next();
        self.of_pairs.insert((a, b), number);
        number
    }
}

struct Balancer {
    grammar: Gid,
    /// (open, close) parsers, evaluated as closures over `head`.
    pairs: Vec<(P, P)>,
    head: Head,
    pushed: Matches,
    popped: Matches,
    open: Vec<usize>,
}

/// What a balancer finding nothing came to (see `Parse::balancer_detect`).
struct NoPair {
    limiters: u64,
    limits_cleared: u64,
    seen: usize,
    asked_stack: bool,
    asked_balance: bool,
}

struct Limiter {
    id: u64,
    parser: P,
    head: Head,
}

// ---------------------------------------------------------------------------
// What was found out before
// ---------------------------------------------------------------------------

/// Everything on which depends what is next in the stream. The parser comes
/// back to the same place again and again, as it tries alternatives. At the
/// same `Place` it finds the same things.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Place {
    /// Counts the times that others may have changed the source.
    generation: usize,
    /// The number of things read from the source.
    position: usize,
    grammar: Gid,
    no_skip: bool,
    /// Which limits there are (see `Parse::limits_key`).
    limits: u64,
}

/// The first thing after a place which is not skipped.
#[derive(Clone)]
struct Ahead {
    /// The text in comparable form, if it is a token.
    text: Option<Rc<str>>,
    tags: Tags,
    /// Where it is.
    place: Place,
}

/// What the keyword parser of a grammar reads.
#[derive(Clone)]
struct Word {
    /// In comparable form, or "" if there is no word.
    text: Rc<str>,
    /// Of how many tokens it is made, if it is made of nothing else.
    tokens: Option<usize>,
}

/// What came of matching a rule at a place.
#[derive(Clone)]
struct Outcome {
    place: Place,
    /// What it put in the stream, or `None` if it did not match.
    matched: Option<Rc<[Step]>>,
    /// What the rules in it reached (see [`Reached`]), and the last token of that.
    before: Option<Seen>,
    is_before_first: bool,
    last: Option<(TokenRef, usize, Seen)>,
}

/// The rules around one which matched in a rule whose outcome is kept: those inside of
/// the rule, or all of them where the stack does not pass through the rule, as in a
/// limiter, which runs with the stack where the limit was set.
#[derive(Clone)]
enum Seen {
    Inside(Inside),
    Around(Around),
}

/// Everything on which depends whether the stream is at a limiter.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Limit {
    generation: usize,
    position: usize,
    no_skip: bool,
    limiter: u64,
    /// What the balancers remember (see `Parse::balance_number`).
    balance: u64,
}

type FirstToken = ((usize, usize, Gid, bool), (Option<Rc<str>>, Tags), usize);

/// Some recent findings, by position. Newer ones take the place of older ones:
/// the parser seldom goes far back. It starts small, as there are many short
/// parses.
struct Recent<T> {
    findings: Vec<Option<T>>,
    max_size: usize,
}

impl<T> Recent<T> {
    fn new(max_size: usize) -> Recent<T> {
        Recent { findings: Vec::new(), max_size }
    }

    fn get(&self, at: usize) -> Option<&T> {
        if self.findings.is_empty() {
            return None;
        }
        self.findings[at % self.findings.len()].as_ref()
    }

    fn put(&mut self, at: usize, value: T) {
        if at >= self.findings.len() && self.findings.len() < self.max_size {
            let size = (at + 1).next_power_of_two().clamp(16, self.max_size);
            self.findings.clear();
            self.findings.resize_with(size, || None);
        }
        let size = self.findings.len();
        self.findings[at % size] = Some(value);
    }
}

// ---------------------------------------------------------------------------
// Units
// ---------------------------------------------------------------------------

/// The rules which matched something so far, in the whole parse or in the unit
/// we are in.
#[derive(Clone, Default)]
struct Reached {
    /// What is in `pending` before this was there before the unit.
    from: usize,
    /// See [`Furthest`].
    before: Option<Around>,
    is_before_first: bool,
    /// The last token of the rule which came furthest, and which one it is in
    /// the stream.
    last: Option<(TokenRef, usize, Around)>,
}

/// The rules around one which matched.
#[derive(Clone, Default)]
struct Around {
    head: Head,
    /// Those in the unit which is at that head, if any.
    inside: Option<Inside>,
}

impl Reached {
    fn position(&self) -> i32 {
        self.last.as_ref().map_or(0, |(t, _, _)| t.start().position_in_file)
    }
}

/// For the next parse of the same file.
struct Keeper {
    kept: Kept,
    items: Rc<Vec<Data>>,
    /// See [`repeated`].
    repeated: Vec<u32>,
    /// The stack of the last unit: there are few different ones.
    stack: Rc<[P]>,
}

// ---------------------------------------------------------------------------
// Parse
// ---------------------------------------------------------------------------

/// Follows the markers about dialects in accepted data.
#[derive(Default)]
struct DialectUses {
    uses: Vec<DialectUse>,
    /// The marks we are in: the use, once its first token is known.
    open: Vec<(Rc<DialectMark>, Option<usize>)>,
    last: Option<TokenRef>,
    /// Marks without text before the first token, with how many marks they
    /// were in: they go by the token after them.
    waiting: Vec<(Rc<DialectMark>, usize)>,
    /// Marks without text in a source without any token, as an empty compilation group: no
    /// token comes after them.
    unplaced: Vec<Rc<DialectMark>>,
}

impl DialectUses {
    fn start(&mut self, mark: Rc<DialectMark>) {
        self.open.push((mark, None));
    }

    fn end(&mut self) {
        // Something without text, e.g. a missing period or a header which is
        // left out. It goes by what is before it, or at the start by what is
        // after it.
        if let Some((mark, None)) = self.open.pop() {
            match &self.last {
                Some(t) => {
                    let within = self.open.last().and_then(|o| o.1);
                    self.uses.push(DialectUse { mark, first: t.clone(), last: t.clone(), within });
                }
                None => self.waiting.push((mark, self.open.len())),
            }
        }
    }

    /// At the end of the data: what still waits has no token to go by.
    fn finish(&mut self) {
        self.unplaced.extend(std::mem::take(&mut self.waiting).into_iter().map(|(mark, _)| mark));
    }

    fn token(&mut self, t: &TokenRef) {
        if t.is_skipped() {
            return;
        }
        let mut within = None;
        for (mark, at) in &mut self.open {
            match at {
                Some(i) => self.uses[*i].last = t.clone(),
                None => {
                    *at = Some(self.uses.len());
                    self.uses.push(DialectUse { mark: mark.clone(), first: t.clone(), last: t.clone(), within });
                }
            }
            within = *at;
        }
        for (mark, depth) in std::mem::take(&mut self.waiting) {
            let within = depth.checked_sub(1).and_then(|d| self.open.get(d)).and_then(|o| o.1);
            self.uses.push(DialectUse { mark, first: t.clone(), last: t.clone(), within });
        }
        self.last = Some(t.clone());
    }
}

pub struct Parse<'g> {
    pub grammars: &'g Grammars,
    head: Head,
    /// Unshared frames, kept for reuse by `push_frame`.
    frame_pool: Vec<Rc<Frame>>,
    messages: Rc<RefCell<Messages>>,
    no_skip: bool,
    reached: Reached,

    // Flow / BaseStream
    source: Box<dyn Source>,
    downstream: WaterTagger<CompositeTarget>,
    dialects: DialectUses,
    pending: VecDeque<Data>,
    /// The last words of program text committed, newest last, at most [`COMMITTED_WORDS`].
    committed_words: VecDeque<Rc<str>>,
    delayed: Delayed,
    bookmarks: Vec<(usize, Delayed)>,
    active_bookmarks: usize,

    // LimitedStream
    limiters: Vec<Limiter>,
    next_limiter_id: u64,
    limits_enabled: bool,

    // HoldingTarget observers
    balancers: Vec<Option<Balancer>>,
    observers: Vec<usize>,
    notifications_in_progress: bool,

    counters: Vec<Option<HashMap<P, usize>>>,

    // WithKeyword memo.
    /// The word, and how many items it is (0 if there is none).
    keyword_memo: FastMap<DataKey, (Rc<str>, usize)>,
    keyword_memo_keep: Vec<Data>,

    // Findings. These never change what the parser does, only how long it takes.
    generation: usize,
    /// The number of things read from the source, less those put back.
    position: usize,
    aheads: Recent<(Place, Ahead)>,
    /// What [`Parse::first_token`] found, by generation, position, grammar
    /// and whether nothing gets skipped; and how far it read.
    first_tokens: Recent<FirstToken>,
    /// The words at places where nothing is left to skip. "" if there is none.
    words: Recent<(Place, Word)>,
    outcomes: FastMap<(usize, P), Outcome>,
    limits: FastMap<Limit, bool>,
    /// How often `limits` was cleared, and how often a limiter was tried.
    limits_cleared: u64,
    limits_tried: u64,
    /// Where none of these limiters is, as found in `limits` before it was
    /// cleared this often: by the place, the balance number and the limiters.
    no_limits: FastMap<(usize, usize, bool, u64), (u64, u64)>,
    /// Counts what trying something may do besides reading: stopping at a
    /// limiter, and taking note of a rule which matched.
    effects: u64,
    /// Where a balancer found nothing to open or close, as in `no_limits`
    /// and by the balancer, with how far it read and what it asked; by
    /// `usize::MAX` for where none of the balancers did.
    no_pairs: FastMap<(usize, usize, bool, bool, u64, usize), NoPair>,
    numbers: Numbers,
    /// The last [`Parse::balance_number`], after the numbers it was made of,
    /// and the `balancers_changed` it was made at.
    balance: (Vec<u64>, u64, u64),
    /// Counts the changes to what the balancers remember, to which there are,
    /// and to whether they are being told about a token.
    balancers_changed: u64,
    /// A number for the limiters there are, in their order.
    limiters_number: u64,
    /// Set when a parser looked at the stack or at what was accepted before,
    /// and when it looked at the pairs which are open. What it finds may then
    /// be different the next time.
    asked_stack: Cell<bool>,
    asked_balance: bool,
    /// Where a skip to a keyword or literal, with no limits, was tried and did not find it
    /// before the end of the source, by [`Parse::losses`], what it looked for and
    /// [`Opt::NoSkip`]: the positions from where it started to the end. A skip to it which
    /// starts in between fails as well, so it does so at once, instead of reading up to the end
    /// again. Positions only change their meaning when something is lost.
    skips_failed: FastMap<(usize, P, bool), (usize, usize)>,
    /// How often something was read from the source, also again after going back: a measure
    /// of the work, see [`Parse::reads`].
    reads: u64,

    // Units
    units: Vec<bool>,
    newest_generation: usize,
    /// How often something was lost from the source, or may have been.
    losses: usize,
    /// How much of the source was looked at. The end counts as one.
    seen: usize,
    keeper: Option<Keeper>,
    names: Option<Rc<Names>>,
    /// See [`Parse::with_statements`].
    statements: Rc<BTreeSet<Rc<str>>>,
    /// See [`Parse::with_decimal_comma`]; `None` where the source was not read for it.
    decimal_comma: Option<Rc<DecimalComma>>,
    /// See [`Parse::with_picture_end`].
    picture_end: PictureEnd,
    /// See [`Parse::with_placeholders`].
    placeholders: bool,
    /// See [`Parse::with_comments`].
    comments: Comments,
    /// The whole source, as the first of [`Parse::with_names`], [`Parse::with_statements`] and
    /// [`Parse::with_decimal_comma`] read it, for the others: each reading is kept as an `Items`
    /// which holds it, and reading that again would keep the source twice (0.7 MB for 3,000 lines).
    read: Option<Rc<Vec<Data>>>,
    /// Where the parse got to if nothing was matched at all.
    nowhere: Position,
    /// What this parse makes of the names and marks of the grammar: `Rc`s of its own, so that
    /// parsings on other threads do not touch the counts of what they all read.
    node_names_cache: RefCell<FastMap<P, Rc<NodeName>>>,
    mark_cache: RefCell<FastMap<P, Rc<Mark>>>,
}

const NO_KEYWORD: &str = "";

/// What the comments of the Identification Division are: see [`Parse::with_comments`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comments {
    /// What stands behind the program name is a comment, whatever it is: with PROGID-COMMENT of Micro Focus.
    pub behind_program_name: bool,
    /// The comment-entry of AUTHOR and its like goes on in area A, up to a header.
    pub in_area_a: bool,
    /// The dialect has the OPTIONS paragraph (GnuCOBOL and ISO 2002 and later), so `OPTIONS .` is a header where a comment ends.
    pub options_paragraph: bool,
}

/// As without a dialect: nothing is known which would end a comment-entry in area A, and no OPTIONS paragraph.
impl Default for Comments {
    fn default() -> Comments {
        Comments { behind_program_name: false, in_area_a: true, options_paragraph: false }
    }
}

/// How many findings of a kind we keep before starting all over. It was 10,000, which took 4.4 MB
/// of the heap of a parse of 3,000 lines (mostly `outcomes` and `no_pairs`, 1.2 MB each, and
/// `limits` and `no_limits`, 0.8 MB each); with 1,000 they take 0.4 MB, and the parse is no
/// slower (scan_mem, 0.408 s then 0.398 s for the 3,000-line program of the corpus).
const MOST_FINDINGS: usize = 1_000;

/// Rules which put more than this in the stream are not worth remembering:
/// these seldom get matched twice.
const MOST_STEPS: usize = 32;

/// Markers which wait for something to come after them. Each bookmark keeps
/// these, so they share what they have in common.
#[derive(Clone, Default)]
struct Delayed(Option<Rc<DelayedMarker>>);

struct DelayedMarker {
    marker: Data,
    before: Delayed,
    /// How many there are up to this one.
    count: usize,
}

impl Delayed {
    fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |d| d.count)
    }

    fn last(&self) -> Option<&Data> {
        self.0.as_ref().map(|d| &d.marker)
    }

    fn push(&mut self, marker: Data) {
        let count = self.len() + 1;
        let before = std::mem::take(self);
        self.0 = Some(Rc::new(DelayedMarker { marker, before, count }));
    }

    fn pop(&mut self) {
        if let Some(last) = self.0.take() {
            *self = last.before.clone();
        }
    }
}

impl<'g> Parse<'g> {
    pub fn new(grammars: &'g Grammars, source: Box<dyn Source>) -> Parse<'g> {
        Parse::with_messages(grammars, source, Rc::new(RefCell::new(Messages::default())))
    }

    fn with_messages(grammars: &'g Grammars, source: Box<dyn Source>, messages: Rc<RefCell<Messages>>) -> Parse<'g> {
        Parse {
            grammars,
            head: None,
            frame_pool: Vec::new(),
            messages,
            no_skip: false,
            reached: Reached::default(),
            source,
            downstream: WaterTagger::new(CompositeTarget::default()),
            dialects: DialectUses::default(),
            pending: VecDeque::new(),
            committed_words: VecDeque::new(),
            delayed: Delayed::default(),
            bookmarks: Vec::new(),
            active_bookmarks: 0,
            limiters: Vec::new(),
            next_limiter_id: 0,
            limits_enabled: true,
            balancers: Vec::new(),
            observers: Vec::new(),
            notifications_in_progress: false,
            counters: Vec::new(),
            keyword_memo: FastMap::default(),
            keyword_memo_keep: Vec::new(),
            generation: 0,
            position: 0,
            aheads: Recent::new(1024),
            first_tokens: Recent::new(1024),
            words: Recent::new(1024),
            outcomes: FastMap::default(),
            limits: FastMap::default(),
            limits_cleared: 0,
            limits_tried: 0,
            no_limits: FastMap::default(),
            effects: 0,
            no_pairs: FastMap::default(),
            numbers: Numbers::default(),
            balance: (Vec::new(), 0, u64::MAX),
            balancers_changed: 0,
            limiters_number: 0,
            node_names_cache: RefCell::new(FastMap::default()),
            mark_cache: RefCell::new(FastMap::default()),
            asked_stack: Cell::new(false),
            asked_balance: false,
            skips_failed: FastMap::default(),
            reads: 0,
            units: Vec::new(),
            newest_generation: 0,
            losses: 0,
            seen: 0,
            keeper: None,
            names: None,
            statements: Rc::default(),
            decimal_comma: None,
            picture_end: PictureEnd::default(),
            placeholders: true,
            comments: Comments::default(),
            read: None,
            nowhere: Position::zero(),
        }
    }

    /// Matches these rules by themselves: what was found out before about the
    /// tokens which they match, is not used in them. So what they match is sure
    /// to be the same each time, which [`Parse::keeping`] needs.
    ///
    /// Whoever compares two parses has to do this for both.
    pub fn with_units(mut self, rules: &[P]) -> Self {
        for &p in rules {
            if self.units.len() <= p {
                self.units.resize(p + 1, false);
            }
            self.units[p] = true;
        }
        self
    }

    /// Takes some words for names wherever only syntax of other dialects has them
    /// as keywords. `find` is given the whole source, which this reads. To be
    /// called before anything gets parsed.
    pub fn with_names(mut self, find: impl FnOnce(&[Data]) -> Option<Names>) -> Self {
        let items = self.read_source();
        self.names = find(&items).map(Rc::new);
        self
    }

    /// Words with which statements start that the source defines itself, as comparable
    /// texts. `find` is given the whole source, which this reads. To be called before
    /// anything gets parsed. A rule asks for them with [`Parse::at_defined_statement`].
    pub fn with_statements(mut self, find: impl FnOnce(&[Data]) -> BTreeSet<Rc<str>>) -> Self {
        let items = self.read_source();
        self.statements = Rc::new(find(&items));
        self
    }

    /// Both of [`Parse::with_names`] and [`Parse::with_statements`], from one reading of the source.
    pub fn with_names_and_statements(
        self,
        find_names: impl FnOnce(&[Data]) -> Option<Names>,
        find_statements: impl FnOnce(&[Data]) -> BTreeSet<Rc<str>>,
    ) -> Self {
        self.with_names(find_names).with_statements(find_statements)
    }

    /// Where `DECIMAL-POINT IS COMMA` is in force. `find` is given the whole source, which this
    /// reads. To be called before anything gets parsed. A rule asks for it with
    /// [`Parse::decimal_point_is_comma`]; without this it is known nowhere.
    pub fn with_decimal_comma(mut self, find: impl FnOnce(&[Data]) -> DecimalComma) -> Self {
        let items = self.read_source();
        self.decimal_comma = Some(Rc::new(find(&items)));
        self
    }

    /// Whether the comma is the decimal point of the next token, which this does not skip; `None`
    /// if that is not known (see [`Parse::with_decimal_comma`]).
    pub fn decimal_point_is_comma(&mut self) -> Option<bool> {
        let dpc = self.decimal_comma.clone()?;
        self.bookmark();
        let next = self.forward();
        self.rewind();
        match next.as_ref().and_then(Data::as_token).map_or(DecimalPoint::Period, |t| dpc.of(t)) {
            DecimalPoint::Comma => Some(true),
            DecimalPoint::Period => Some(false),
            DecimalPoint::Unknown => None,
        }
    }

    /// What a comma right between two digits is, where the period is the decimal point; `None`
    /// without [`Parse::with_decimal_comma`].
    pub fn comma_between_digits(&self) -> Option<crate::decimal_comma::CommaBetweenDigits> {
        self.decimal_comma.as_ref().map(|d| d.comma_between_digits)
    }

    /// Whether a sign with digits right after it starts a literal right after a name (see
    /// [`DecimalComma::sign_starts_literal`]); `false` without [`Parse::with_decimal_comma`].
    pub fn sign_starts_literal(&self) -> bool {
        self.decimal_comma.as_ref().is_some_and(|d| d.sign_starts_literal)
    }

    /// Where a picture with a comma or a period as its last symbol ends, which is up to the dialect. Apart from
    /// [`Parse::with_decimal_comma`], as it is known in a copybook parsed by itself too.
    pub fn with_picture_end(mut self, end: PictureEnd) -> Self {
        self.picture_end = end;
        self
    }

    /// See [`Parse::with_picture_end`].
    pub fn picture_end(&self) -> PictureEnd {
        self.picture_end
    }

    /// Whether there can be placeholders which COPY REPLACING or REPLACE has still to fill in, without this true. `find` is given the whole source,
    /// which this reads. To be called before anything gets parsed. A rule asks for it with [`Parse::has_placeholders`].
    pub fn with_placeholders(mut self, find: impl FnOnce(&[Data]) -> bool) -> Self {
        let items = self.read_source();
        self.placeholders = find(&items);
        self
    }

    /// What the comments of the Identification Division are, as the dialect and the directives in the source say, of which `find` is given
    /// the whole. To be called before anything gets parsed. The parser takes the syntax of every dialect, and looks at the marks when it
    /// is over, so a rule which has to know where a comment is asks for it with [`Parse::comments`]. What is kept of a parse, sentences and
    /// record descriptions, has no such comment.
    pub fn with_comments(mut self, find: impl FnOnce(&[Data]) -> Comments) -> Self {
        let items = self.read_source();
        self.comments = find(&items);
        self
    }

    /// See [`Parse::with_comments`].
    pub fn comments(&self) -> Comments {
        self.comments
    }

    /// See [`Parse::with_placeholders`].
    pub fn has_placeholders(&self) -> bool {
        self.placeholders
    }

    /// The whole source, which the first call reads and puts back.
    fn read_source(&mut self) -> Rc<Vec<Data>> {
        if let Some(items) = &self.read {
            return items.clone();
        }
        let items = Rc::new(self.read_all());
        let source = std::mem::replace(&mut self.source, Box::new(NullSource::default()));
        self.source = Box::new(Items::new(items.clone(), source));
        self.read = Some(items.clone());
        items
    }

    /// Whether the next word is one of those given to [`Parse::with_statements`].
    pub fn at_defined_statement(&mut self, g: Gid) -> bool {
        if self.statements.is_empty() {
            return false;
        }
        self.skip_all(g);
        let word = self.get_keyword(g);
        self.statements.contains(&word)
    }

    fn read_all(&mut self) -> Vec<Data> {
        // The source gives no size: a `Vec` grown as the source gives gives back its spare room at
        // the end, so it is as large as what is read.
        let mut items = Vec::new();
        while let Some(data) = self.source.next() {
            items.push(data);
        }
        items.shrink_to_fit();
        items
    }

    /// Keeps what comes of matching the units, for [`Parse::take_kept`], and uses
    /// what was kept by an earlier parse with the same grammars. To be called
    /// before anything gets parsed, but after [`Parse::with_names`] and
    /// [`Parse::with_statements`]; reads the whole source.
    pub fn keeping(mut self, before: Option<Kept>) -> Self {
        // This reading takes the place of the one before.
        self.read = None;
        let items = self.read_all();
        if items.iter().any(Data::is_marker) {
            // The parser does not count these, so it does not know where it is.
            self.losses += 1;
        }
        let source = std::mem::replace(&mut self.source, Box::new(NullSource::default()));
        let repeated = repeated(&items);
        let is_same = |k: &Kept| match (&k.names, &self.names) {
            (None, None) => true,
            (Some(a), Some(b)) => a.is_same(b),
            _ => false,
        };
        let is_same = |k: &Kept| is_same(k) && k.statements == self.statements && k.placeholders == self.placeholders && k.picture_end == self.picture_end && k.decimal_comma.is_some() == self.decimal_comma.is_some();
        let mut kept = before.filter(is_same).unwrap_or_default().moved_to(items.clone(), self.decimal_comma.clone());
        kept.names = self.names.clone();
        kept.statements = self.statements.clone();
        kept.placeholders = self.placeholders;
        kept.picture_end = self.picture_end;
        let items = Rc::new(items);
        self.source = Box::new(Items::new(items.clone(), source));
        self.keeper = Some(Keeper { kept, items, repeated, stack: Rc::from([]) });
        self
    }

    pub fn take_kept(&mut self) -> Option<Kept> {
        self.keeper.take().map(|k| k.kept)
    }

    /// A parse over another source sharing this parse's messages.
    pub fn of_nested(&self, source: Box<dyn Source>) -> Parse<'g> {
        Parse::with_messages(self.grammars, source, self.messages.clone())
    }

    /// Adds a target which receives all accepted data.
    pub fn to(mut self, target: Box<dyn Target>) -> Self {
        self.add_target(target);
        self
    }

    pub fn add_target(&mut self, target: Box<dyn Target>) {
        self.downstream.target.targets.push(target)
    }

    pub fn target<T: Target>(&self) -> Option<&T> {
        self.downstream.target.get::<T>()
    }

    pub fn target_mut<T: Target>(&mut self) -> Option<&mut T> {
        self.downstream.target.get_mut::<T>()
    }

    pub fn take_target<T: Target>(&mut self) -> Option<Box<T>> {
        self.downstream.target.take::<T>()
    }

    pub fn source_mut(&mut self) -> &mut dyn Source {
        self.lose();
        &mut *self.source
    }

    pub fn messages(&self) -> std::cell::RefMut<'_, Messages> {
        self.messages.borrow_mut()
    }

    pub fn shared_messages(&self) -> Rc<RefCell<Messages>> {
        self.messages.clone()
    }

    /// How often something was read from the source, also again after the parser went back:
    /// grows with the size of the source, unless something is read again and again.
    pub fn reads(&self) -> u64 {
        self.reads
    }

    pub fn final_position(&self) -> &Position {
        self.reached.last.as_ref().map_or(&self.nowhere, |(t, _, _)| t.start())
    }

    /// The accepted text which only some dialects have, in order.
    pub fn dialect_uses(&self) -> &[DialectUse] {
        &self.dialects.uses
    }

    /// The marks of accepted syntax without text in a source without any token, as an empty
    /// compilation group, once the parse is done.
    pub fn unplaced_dialect_uses(&self) -> &[Rc<DialectMark>] {
        &self.dialects.unplaced
    }

    /// The stack at the point of the furthest successful match, as rule
    /// names from innermost to outermost.
    pub fn final_rule_stack(&self) -> Vec<String> {
        let Some((_, _, around)) = &self.reached.last else { return Vec::new() };
        let inside = around.inside.iter().flat_map(|i| i.iter().copied());
        inside.chain(rules(&around.head)).filter_map(|p| self.grammars.scoped_name(p).map(String::from)).collect()
    }

    /// Finishes the parse: closes the source and notifies targets.
    pub fn done(&mut self) {
        self.dialects.finish();
        self.source.close();
        self.downstream.done();
    }

    pub fn is_set(&self, opt: Opt) -> bool {
        match opt {
            Opt::NoSkip => self.no_skip,
        }
    }

    pub fn set(&mut self, opt: Opt, on: bool) {
        match opt {
            Opt::NoSkip => self.no_skip = on,
        }
    }

    // -- stack --------------------------------------------------------------

    pub fn head(&self) -> &Head {
        self.asked_stack.set(true);
        &self.head
    }

    fn push_frame(&mut self, item: FrameItem) {
        let up = self.head.take();
        // Reuse a frame allocation when one is available.
        let frame = match self.frame_pool.pop() {
            Some(mut f) => {
                let slot = Rc::get_mut(&mut f).expect("pooled frames are unshared");
                slot.item = item;
                slot.up = up;
                f
            }
            None => Rc::new(Frame { item, up }),
        };
        self.head = Some(frame);
    }

    fn pop_frame(&mut self) {
        let mut f = self.head.take().expect("stack underflow");
        match Rc::get_mut(&mut f) {
            // Nobody else holds on to this frame: recycle it.
            Some(slot) => {
                self.head = slot.up.take();
                self.frame_pool.push(f);
            }
            None => self.head = f.up.clone(),
        }
    }

    pub fn stack_is_empty(&self) -> bool {
        self.head.is_none()
    }

    /// `Stack.isKeyword`.
    pub fn is_keyword(&self, word: &str) -> bool {
        let g = self.grammars;
        let is_statement = self.statements.contains(word);
        if !is_statement && !g.is_keyword_anywhere(word) {
            return false;
        }
        self.asked_stack.set(true);
        let names = self.names.as_deref().filter(|n| n.has(word));
        if names.is_some_and(|n| n.is_free(word)) {
            return false;
        }
        for f in frames(&self.head) {
            if let FrameItem::Parser(mut p) = f.item {
                loop {
                    if !g.allows_keywords(p) {
                        return false;
                    }
                    // Elsewhere, as in the prototypes themselves, it is a word like any other.
                    if is_statement && (g.is_matching(p, "sentence") || g.is_matching(p, "statement")) {
                        return true;
                    }
                    if names.map_or_else(|| g.is_keyword_in_scope(p, word), |n| n.is_keyword_in_scope(g, p, word)) {
                        return true;
                    }
                    match g.future_body(p) {
                        Some(b) => p = b,
                        None => break,
                    }
                }
            }
        }
        false
    }

    /// Whether a word is a keyword in the scope of the innermost rule of this name, as with
    /// [`Parse::is_keyword`], for the dialect, but only there, and also where the grammar
    /// compares the word by its text alone.
    pub fn is_keyword_of(&self, rule: &str, word: &str) -> bool {
        let g = self.grammars;
        self.asked_stack.set(true);
        let names = self.names.as_deref().filter(|n| n.has(word));
        if names.is_some_and(|n| n.is_free(word)) {
            return false;
        }
        let Some(p) = frames(&self.head).find_map(|f| match f.item {
            FrameItem::Parser(p) if g.is_matching(p, rule) => Some(p),
            _ => None,
        }) else {
            return false;
        };
        names.map_or_else(|| g.is_keyword_in_scope(p, word), |n| n.is_keyword_in_scope(g, p, word))
    }

    /// `Stack.isMatching(names...)`.
    pub fn is_matching(&self, names: &[&str]) -> bool {
        self.asked_stack.set(true);
        let g = self.grammars;
        let mut it = frames(&self.head).peekable();
        for name in names {
            loop {
                match it.peek() {
                    None => return false,
                    Some(f) => {
                        let m = matches!(f.item, FrameItem::Parser(p) if g.is_matching(p, name));
                        if m {
                            break;
                        }
                        it.next();
                    }
                }
            }
        }
        true
    }

    /// Which of these rules, or names given with `name: ..`, is the innermost one.
    pub fn innermost<'n>(&self, names: &[&'n str]) -> Option<&'n str> {
        self.asked_stack.set(true);
        frames(&self.head).find_map(|f| match f.item {
            FrameItem::Parser(p) => names.iter().copied().find(|n| self.grammars.is_matching(p, n)),
            _ => None,
        })
    }

    /// The name of the innermost scoped rule.
    pub fn scope_name(&self) -> Option<&str> {
        self.asked_stack.set(true);
        frames(&self.head).find_map(|f| match f.item {
            FrameItem::Parser(p) => self.grammars.scoped_name(p),
            _ => None,
        })
    }

    fn find_counter(&self) -> Option<usize> {
        self.asked_stack.set(true);
        frames(&self.head).find_map(|f| match f.item {
            FrameItem::Counter(c) => Some(c),
            _ => None,
        })
    }

    // -- base stream ----------------------------------------------------------

    fn limits_active(&self) -> bool {
        self.limits_enabled && !self.limiters.is_empty()
    }

    /// `Stream.forward()`.
    pub fn forward(&mut self) -> Option<Data> {
        if self.limits_active() {
            self.limited_forward(false)
        } else {
            self.base_forward()
        }
    }

    /// `Stream.skip()`.
    pub fn skip(&mut self) -> Option<Data> {
        self.base_skip()
    }

    /// `Stream.peek()`.
    pub fn peek(&mut self) -> Option<Data> {
        if self.limits_active() {
            self.bookmark();
            let d = self.limited_forward(true);
            self.rewind();
            d
        } else {
            let d = self.read()?;
            self.source.unshift(d.clone());
            Some(d)
        }
    }

    fn read(&mut self) -> Option<Data> {
        self.reads += 1;
        self.seen = self.seen.max(self.position + 1);
        self.source.next()
    }

    /// Others may have changed the source, or the parser itself did.
    fn lose(&mut self) {
        self.losses += 1;
        self.start_generation();
    }

    fn start_generation(&mut self) {
        self.newest_generation += 1;
        self.generation = self.newest_generation;
    }

    fn base_forward(&mut self) -> Option<Data> {
        self.insert_delayed_markers();
        loop {
            let d = self.read()?;
            if d.is_marker() {
                self.insert(d);
                continue;
            }
            self.position += 1;
            self.holding_push(d.clone());
            return Some(d);
        }
    }

    fn base_skip(&mut self) -> Option<Data> {
        loop {
            let d = self.read()?;
            if d.is_marker() {
                self.insert(d);
                continue;
            }
            self.position += 1;
            if let Data::Token(t) = &d {
                t.set_skipped(true);
            }
            self.holding_push(d.clone());
            return Some(d);
        }
    }

    /// `Stream.insert(marker)`.
    /// The end of a mark around nothing waits with its start, so that it does
    /// not put the starts which were delayed before what is skipped next.
    pub fn insert(&mut self, marker: Data) {
        let around_nothing = |m: &Rc<Mark>, delayed: &Delayed| {
            let mut d = &delayed.0;
            while let Some(last) = d {
                if matches!(&last.marker, Data::StartMark(s) if Rc::ptr_eq(s, m)) {
                    return true;
                }
                d = &last.before.0;
            }
            false
        };
        if matches!(marker, Data::Start(_) | Data::StartMark(_))
            || matches!(&marker, Data::EndMark(m) if around_nothing(m, &self.delayed))
        {
            self.delayed.push(marker);
        } else {
            self.insert_delayed_markers();
            self.holding_push(marker);
        }
    }

    fn insert_delayed_markers(&mut self) {
        let delayed = std::mem::take(&mut self.delayed);
        self.push_delayed(&delayed);
    }

    fn push_delayed(&mut self, delayed: &Delayed) {
        if let Some(last) = &delayed.0 {
            self.push_delayed(&last.before);
            self.holding_push(last.marker.clone());
        }
    }

    /// `Stream.rewind(data)`: pops everything up to and including `data`,
    /// and returns only `data` to the source.
    pub fn rewind_data(&mut self, data: &Data) {
        loop {
            let Some(d) = self.holding_pop() else { return };
            if !d.same(data) {
                if !d.is_marker() {
                    // This one is gone.
                    self.lose();
                }
                continue;
            }
            if let Data::Token(t) = &d {
                t.set_skipped(false);
            }
            if !d.is_marker() {
                self.unread(d);
            }
            break;
        }
    }

    /// `Stream.bookmark()`.
    pub fn bookmark(&mut self) {
        let state = (self.pending.len(), self.delayed.clone());
        if self.active_bookmarks < self.bookmarks.len() {
            self.bookmarks[self.active_bookmarks] = state;
        } else {
            self.bookmarks.push(state);
        }
        self.active_bookmarks += 1;
    }

    /// `Stream.rewind()`.
    pub fn rewind(&mut self) {
        if self.active_bookmarks > 0 {
            self.active_bookmarks -= 1;
            let (pos, markers) = std::mem::take(&mut self.bookmarks[self.active_bookmarks]);
            self.delayed = markers;
            self.rewind_to(pos);
        } else {
            self.delayed = Delayed::default();
            self.rewind_to(0);
        }
    }

    fn rewind_to(&mut self, position: usize) {
        while self.pending.len() > position {
            let d = self.holding_pop().unwrap();
            if d.is_marker() {
                continue;
            }
            if let Data::Token(t) = &d {
                t.set_skipped(false);
            }
            self.unread(d);
        }
    }

    fn unread(&mut self, d: Data) {
        self.source.unshift(d);
        match self.position.checked_sub(1) {
            Some(position) => self.position = position,
            // More than was read: somebody else did.
            None => self.lose(),
        }
    }

    /// `Stream.commit()`.
    pub fn commit(&mut self) {
        if self.active_bookmarks > 0 {
            self.active_bookmarks -= 1;
        } else {
            debug_assert!(self.delayed.len() == 0);
            while let Some(d) = self.pending.pop_front() {
                match &d {
                    Data::StartMark(mark) => {
                        if let Mark::Dialects(mark) = &**mark {
                            self.dialects.start(mark.clone());
                            continue;
                        }
                    }
                    Data::EndMark(mark) => {
                        if let Mark::Dialects(_) = &**mark {
                            self.dialects.end();
                            continue;
                        }
                    }
                    Data::Token(t) => {
                        self.dialects.token(t);
                        if is_program_word(t) {
                            if self.committed_words.len() == COMMITTED_WORDS {
                                self.committed_words.pop_front();
                            }
                            self.committed_words.push_back(t.text().trim().into());
                        }
                    }
                    _ => {}
                }
                self.downstream.push(d)
            }
        }
    }

    fn bookmark_position(&self) -> Option<usize> {
        if self.active_bookmarks == 0 {
            return None;
        }
        let (pos, markers) = &self.bookmarks[self.active_bookmarks - 1];
        Some(pos + markers.len())
    }

    /// Everything pushed since the last bookmark (`fromBookmarkIterator`).
    pub fn since_bookmark(&self) -> impl Iterator<Item = &Data> {
        let pos = self.bookmark_position().unwrap_or(self.pending.len());
        self.pending.range(pos.min(self.pending.len())..)
    }

    /// The program text of everything since the last bookmark
    /// (`Streams.getProgramTextFromBookmark`).
    pub fn program_text_from_bookmark(&self, g: Gid) -> String {
        self.program_text_from(g, self.bookmark_position().unwrap_or(self.pending.len()))
    }

    fn program_text_from(&self, g: Gid, position: usize) -> String {
        let b = self.grammars.behavior(g);
        let mut s = String::new();
        for d in self.pending.range(position.min(self.pending.len())..) {
            if let Data::Token(t) = d {
                if b.is_program_text(d) {
                    s.push_str(t.text());
                }
            }
        }
        s
    }

    /// The last token accepted so far (`HoldingTarget.peekAtLastToken`).
    pub fn last_token(&self) -> Option<&TokenRef> {
        self.asked_stack.set(true);
        self.last_pushed_token()
    }

    /// The token before [`Parse::last_token`], skipped or not, if it is in the unit which is being
    /// parsed.
    pub fn token_before_last(&self) -> Option<&TokenRef> {
        self.asked_stack.set(true);
        self.pending.iter().rev().filter_map(|d| d.as_token()).nth(1)
    }

    /// Whether program text, not comments or blanks, was accepted since the last commit at the
    /// top: in the unit which is being parsed.
    pub fn accepted_program_text(&self) -> bool {
        self.asked_stack.set(true);
        self.pending.iter().filter_map(|d| d.as_token()).any(is_program_word)
    }

    /// The last words of program text accepted before here, committed or not, oldest first: at
    /// most [`COMMITTED_WORDS`]. None at the start of the source.
    pub fn last_program_words(&self) -> Vec<Rc<str>> {
        self.asked_stack.set(true);
        // Only the last ones are kept: those before them need no `Rc` of their own (this is asked
        // with all of `pending`, which is long).
        let mut pending: Vec<&str> = Vec::new();
        for d in self.pending.iter().rev() {
            if let Some(t) = d.as_token() {
                if is_program_word(t) {
                    pending.push(t.text().trim());
                    if pending.len() == COMMITTED_WORDS {
                        break;
                    }
                }
            }
        }
        pending.reverse();
        let kept = COMMITTED_WORDS.saturating_sub(pending.len());
        let committed = self.committed_words.len().saturating_sub(kept);
        let mut words: Vec<Rc<str>> = self.committed_words.iter().skip(committed).cloned().collect();
        words.extend(pending.into_iter().map(Rc::from));
        words
    }

    fn last_pushed_token(&self) -> Option<&TokenRef> {
        self.pending.iter().rev().find_map(|d| d.as_token())
    }

    // -- holding target ---------------------------------------------------------

    fn holding_push(&mut self, data: Data) {
        // Only when somebody listens is the token told about, and held while it is in `pending`.
        let notify = !self.notifications_in_progress && !self.observers.is_empty();
        let token = match &data {
            Data::Token(t) if notify && !t.is_skipped() => Some(t.clone()),
            _ => None,
        };
        self.pending.push_back(data);
        if let Some(token) = token {
            self.notifications_in_progress = true;
            self.balancers_changed += 1;
            self.notify_pushed(&token);
            self.notifications_in_progress = false;
            self.balancers_changed += 1;
        }
    }

    fn holding_pop(&mut self) -> Option<Data> {
        let last = self.pending.pop_back()?;
        if !self.notifications_in_progress && !self.observers.is_empty() {
            if let Data::Token(t) = &last {
                if !t.is_skipped() {
                    let t = t.clone();
                    self.notifications_in_progress = true;
                    self.balancers_changed += 1;
                    for i in 0..self.observers.len() {
                        self.balancer_popping(self.observers[i], &t);
                    }
                    self.notifications_in_progress = false;
                    self.balancers_changed += 1;
                }
            }
        }
        Some(last)
    }

    // -- limited stream -----------------------------------------------------------

    fn limited_forward(&mut self, skip: bool) -> Option<Data> {
        if !self.limiters.is_empty() && self.stream_is_at_a_limiter() {
            return None;
        }
        if skip {
            self.base_skip()
        } else {
            self.base_forward()
        }
    }

    fn stream_is_at_a_limiter(&mut self) -> bool {
        self.limits_enabled = false;
        let mut at_limit = false;
        // Trying one may add others, but these are gone again afterwards.
        // What the balancers remember only changes when a limiter is tried.
        let mut balance = self.balance_number();
        let place = (self.generation, self.position, self.is_set(Opt::NoSkip), balance);
        if let Some(&(known, cleared)) = self.no_limits.get(&place) {
            if cleared == self.limits_cleared && known == self.limiters_number {
                self.limits_enabled = true;
                return false;
            }
        }
        let tried = self.limits_tried;
        for idx in 0..self.limiters.len() {
            if self.is_at_limiter(idx, &mut balance) {
                at_limit = true;
                self.effects += 1;
                let l = self.limiters.remove(idx);
                self.limiters.insert(0, l);
                self.renumber_limiters();
                break;
            }
        }
        self.limits_enabled = true;
        // When all of them were known, they all are the next time.
        if !at_limit && tried == self.limits_tried {
            if self.no_limits.len() > MOST_FINDINGS {
                self.no_limits.clear();
            }
            self.no_limits.insert(place, (self.limiters_number, self.limits_cleared));
        }
        at_limit
    }

    /// Is the stream at this limiter? `balance` is the [`Parse::balance_number`]
    /// as it is, and afterwards.
    fn is_at_limiter(&mut self, idx: usize, balance: &mut u64) -> bool {
        let Limiter { id: limiter, parser, ref head } = self.limiters[idx];
        let head = head.clone();
        let before = *balance;
        let (generation, position, no_skip) = (self.generation, self.position, self.is_set(Opt::NoSkip));
        let limit = Limit { generation, position, no_skip, limiter, balance: before };
        if let Some(&hit) = self.limits.get(&limit) {
            return hit;
        }
        if self.closure_rules_out(parser, &head) {
            return false;
        }
        self.limits_tried += 1;
        self.bookmark();
        let hit = self.accepts_closure(parser, head);
        self.rewind();
        // Balancers may have noticed something. They should do so again the
        // next time, even if that gives the same answer.
        *balance = self.balance_number();
        if *balance == before {
            if self.limits.len() > MOST_FINDINGS {
                self.limits.clear();
                self.limits_cleared += 1;
            }
            self.limits.insert(limit, hit);
        }
        hit
    }

    /// A number for all that the balancers remember. 0 if there are none.
    ///
    /// They remember what they found at each token which came by, also when the
    /// parser went back, and what they find depends on the limits at that time.
    /// So even an attempt which is bound to fail can make a difference.
    fn balance_number(&mut self) -> u64 {
        if self.observers.is_empty() {
            return 0;
        }
        // Most of the time, it is the same as the last time.
        fn parts<'a, 'g>(this: &'a Parse<'g>) -> impl Iterator<Item = u64> + 'a {
            let numbers = this.observers.iter().map(|&b| this.balancers[b].as_ref().unwrap());
            std::iter::once(this.notifications_in_progress as u64)
                .chain(numbers.flat_map(|b| [b.pushed.number(), b.popped.number()]))
        }
        if self.balance.2 == self.balancers_changed {
            debug_assert!(parts(self).eq(self.balance.0.iter().copied()), "a change to the balancers went unnoticed");
            return self.balance.1;
        }
        let same = {
            let mut known = self.balance.0.iter().copied();
            known.next() == Some(self.notifications_in_progress as u64)
                && self.observers.iter().all(|&b| {
                    let bal = self.balancers[b].as_ref().unwrap();
                    known.next() == Some(bal.pushed.number()) && known.next() == Some(bal.popped.number())
                })
                && known.next().is_none()
        };
        if same {
            self.balance.2 = self.balancers_changed;
            return self.balance.1;
        }
        let mut parts: Vec<u64> = parts(self).collect();
        let mut number = parts[0];
        for &part in &parts[1..] {
            number = self.numbers.of(number, part);
        }
        std::mem::swap(&mut self.balance.0, &mut parts);
        self.balance.1 = number;
        self.balance.2 = self.balancers_changed;
        number
    }

    /// Is there a balancer which notices every token that comes by?
    fn balancers_listen(&self) -> bool {
        !self.observers.is_empty() && !self.notifications_in_progress
    }

    /// A number for the limits there are now: 0 if none apply, and `None` if
    /// these depend on more than where we are.
    fn limits_key(&self) -> Option<u64> {
        if self.balancers_listen() {
            return None;
        }
        if !self.limits_active() {
            return Some(0);
        }
        if self.limiters.iter().any(|l| self.grammars.uses_balance(l.parser)) {
            return None;
        }
        // Limiters only come and go in pairs, so the newest one tells what
        // the others are.
        self.limiters.iter().map(|l| l.id).max().map(|id| id + 1)
    }

    fn place(&self, grammar: Gid) -> Option<Place> {
        Some(Place {
            generation: self.generation,
            position: self.position,
            grammar,
            no_skip: self.is_set(Opt::NoSkip),
            limits: self.limits_key()?,
        })
    }

    /// Looks at what comes next, after skipping.
    fn look_ahead(&mut self, g: Gid) -> Option<Ahead> {
        let from = self.place(g)?;
        if let Some((_, ahead)) = self.aheads.get(from.position).filter(|(p, _)| *p == from) {
            return Some(ahead.clone());
        }
        let asked_before = self.asked_stack.replace(false);
        self.bookmark();
        self.skip_all(g);
        let place = Place { position: self.position, ..from };
        let next = self.peek();
        self.rewind();
        let ahead = match &next {
            Some(Data::Token(t)) => {
                Ahead { text: Some(self.grammars.comparable_text(g, t.text()).into()), tags: t.tags(), place }
            }
            _ => Ahead { text: None, tags: Tags::EMPTY, place },
        };
        if !self.asked_stack.get() {
            self.aheads.put(from.position, (from, ahead.clone()));
        }
        self.asked_stack.set(self.asked_stack.get() || asked_before);
        Some(ahead)
    }

    fn known_word(&self, place: &Place) -> Option<&Word> {
        self.words.get(place.position).filter(|(p, _)| p == place).map(|(_, w)| w)
    }

    /// Runs the keyword parser of the grammar, when there is nothing left to
    /// skip. Gives the word, or "" if there is none.
    fn read_word(&mut self, g: Gid) -> Rc<str> {
        let place = self.place(g);
        if let Some(Word { text, tokens: Some(count) }) = place.and_then(|p| self.known_word(&p)).cloned() {
            self.reach_word(g, count);
            for _ in 0..count {
                self.forward();
            }
            return text;
        }
        let asked_before = self.asked_stack.replace(false);
        let balance_asked_before = std::mem::replace(&mut self.asked_balance, false);
        // What was delayed comes first.
        let position = self.pending.len() + self.delayed.len();
        let text: Rc<str> = if self.accepts(self.grammars.grammar(g).keyword) {
            self.grammars.comparable_text(g, &self.program_text_from(g, position)).into()
        } else {
            NO_KEYWORD.into()
        };
        if let Some(place) = place.filter(|_| !self.asked_stack.get() && !self.asked_balance) {
            let read = self.pending.range(position.min(self.pending.len())..);
            let only_tokens = read.clone().all(|d| d.as_token().is_some_and(|t| !t.is_skipped()));
            let tokens = (!text.is_empty() && only_tokens).then_some(read.len());
            self.words.put(place.position, (place, Word { text: text.clone(), tokens }));
        }
        self.asked_stack.set(self.asked_stack.get() || asked_before);
        self.asked_balance |= balance_asked_before;
        text
    }

    /// The name of the node a `Scoped` or `As` parser produces, made once for this parse.
    fn node_name(&self, p: P) -> Rc<NodeName> {
        if let Some(n) = self.node_names_cache.borrow().get(&p).cloned() {
            return n;
        }
        let (namespace, name) = self.grammars.node_name(p).expect("the node has a name");
        let n = NodeName::new(namespace, name);
        self.node_names_cache.borrow_mut().insert(p, n.clone());
        n
    }

    /// The mark of a `Marked` parser, made once for this parse.
    fn node_mark(&self, p: P) -> Rc<Mark> {
        if let Some(m) = self.mark_cache.borrow().get(&p).cloned() {
            return m;
        }
        let m = Rc::new(self.grammars.node_mark(p).expect("the node has a mark").to_mark());
        self.mark_cache.borrow_mut().insert(p, m.clone());
        m
    }

    /// Is it certain that `p` does not match here, going by the first token?
    fn rules_out(&mut self, p: P) -> bool {
        let Some((g, starts)) = self.grammars.must_start(p) else { return false };
        let Some(ahead) = self.look_ahead(g) else { return false };
        !starts.fits(&self.next(&ahead))
    }

    /// Is it certain that the closure of `p` at `head` does not match here,
    /// going by the first token? Unlike [`Parse::rules_out`] this also tells
    /// where limiters apply: a limiter which stops the stream before that
    /// token stops `p` too. Only where trying would not tell the balancers
    /// about the tokens it reads, as they remember what they found then; not
    /// trying changes the trees (`embedded_select_with_a_subquery`).
    fn closure_rules_out(&mut self, p: P, head: &Head) -> bool {
        if self.balancers_listen() {
            return false;
        }
        let Some((g, starts)) = self.grammars.must_start(p) else { return false };
        let (text, tags) = self.first_token(g, head);
        !starts.fits_token(text.as_deref(), tags)
    }

    /// The text, in comparable form, and the tags of the token which comes
    /// next after skipping, as for a parser of the closure at `head`. Limits do
    /// not stop it. All limiters and balancers ask for it at each token, so it
    /// is kept for the place, unless skipping asked about more than that.
    fn first_token(&mut self, g: Gid, head: &Head) -> (Option<Rc<str>>, Tags) {
        let place = (self.generation, self.position, g, self.is_set(Opt::NoSkip));
        let known = self.first_tokens.get(self.position).filter(|(at, ..)| *at == place);
        if let Some((found, seen)) = known.map(|(_, found, seen)| (found.clone(), *seen)) {
            self.seen = self.seen.max(seen);
            return found;
        }
        let seen = std::mem::take(&mut self.seen);
        let asked_stack = self.asked_stack.replace(false);
        let asked_balance = std::mem::take(&mut self.asked_balance);
        let limits_enabled = std::mem::replace(&mut self.limits_enabled, false);
        let at_matching = std::mem::replace(&mut self.head, head.clone());
        self.bookmark();
        self.skip_all(g);
        let next = self.peek();
        self.rewind();
        self.head = at_matching;
        self.limits_enabled = limits_enabled;
        let found = match &next {
            Some(Data::Token(t)) => (Some(self.grammars.comparable_text(g, t.text()).into()), t.tags()),
            _ => (None, Tags::EMPTY),
        };
        if !self.asked_stack.get() && !self.asked_balance {
            self.first_tokens.put(self.position, (place, found.clone(), self.seen));
        }
        self.seen = self.seen.max(seen);
        self.asked_stack.set(self.asked_stack.get() || asked_stack);
        self.asked_balance |= asked_balance;
        found
    }

    fn next<'a>(&'a self, ahead: &'a Ahead) -> Next<'a> {
        Next { text: ahead.text.as_deref(), tags: ahead.tags, word: self.known_word(&ahead.place).map(|w| &*w.text) }
    }

    /// Does what matching a rule did before, at the same place.
    fn replay(&mut self, steps: &[Step]) {
        for step in steps {
            match step {
                Step::Read { skipped: false } => {
                    self.forward();
                }
                Step::Read { skipped: true } => {
                    self.skip();
                }
                Step::Marker(marker) => self.insert(marker.clone()),
            }
        }
    }

    /// What was put in the stream since there were this many things in it, and
    /// this many delayed markers. `None` if it is not worth keeping, not
    /// complete, or not clear.
    fn steps_since(&self, pending: usize, delayed: usize) -> Option<Rc<[Step]>> {
        let added = self.pending.range(pending..);
        if added.len() == 0 && self.delayed.len() == delayed {
            return Some(Rc::from([]));
        }
        if added.len() > delayed + MOST_STEPS || self.delayed.len() > 0 {
            return None;
        }
        // Things other than tokens do not tell whether they were skipped.
        if added.clone().any(|d| !d.is_marker() && d.as_token().is_none()) {
            return None;
        }
        // The markers which were delayed before are in there too. Only what got
        // skipped comes before these.
        let before = added.clone().position(|d| d.is_marker()).unwrap_or(added.len());
        let step = |d: &Data| match d {
            d if d.is_marker() => Step::Marker(d.clone()),
            d => Step::Read { skipped: d.as_token().is_some_and(|t| t.is_skipped()) },
        };
        Some(added.clone().take(before).chain(added.skip(before + delayed)).map(step).collect())
    }

    fn add_limiter(&mut self, parser: P) -> u64 {
        let id = self.next_limiter_id;
        self.next_limiter_id += 1;
        self.limiters.insert(0, Limiter { id, parser, head: self.head.clone() });
        self.renumber_limiters();
        id
    }

    fn renumber_limiters(&mut self) {
        let mut number = 0;
        for i in 0..self.limiters.len() {
            number = self.numbers.of(number, self.limiters[i].id);
        }
        self.limiters_number = number;
    }

    fn remove_limiter(&mut self, id: u64) {
        if let Some(idx) = self.limiters.iter().position(|l| l.id == id) {
            self.limiters.remove(idx);
            self.renumber_limiters();
        }
    }

    // -- skipping -------------------------------------------------------------

    /// `Grammar.skipAll`.
    pub fn skip_all(&mut self, g: Gid) {
        self.skip_other(g, None)
    }

    /// `Grammar.skipOther`.
    pub fn skip_other(&mut self, g: Gid, text: Option<&str>) {
        let gs = self.grammars;
        let text = text.map(|t| gs.comparable_cow(g, t));
        let text = text.as_deref();
        loop {
            let Some(d) = self.peek() else { return };
            if !gs.is_program_text(g, &d) {
                self.skip();
                continue;
            }
            if self.is_set(Opt::NoSkip) {
                return;
            }
            if let (Some(text), Data::Token(t)) = (text, &d) {
                if gs.comparable_eq(g, t.text(), text) {
                    return;
                }
            }
            if gs.behavior(g).can_be_skipped(&d, Some(self)) {
                self.skip();
                continue;
            }
            return;
        }
    }

    // -- matching ---------------------------------------------------------------

    /// `ParserCombinator.accepts`.
    pub fn accepts(&mut self, p: P) -> bool {
        let scoped = matches!(self.grammars.node(p), Node::Scoped { .. });
        self.push_frame(FrameItem::Parser(p));
        let accepted = self.matches(p);
        self.pop_frame();
        if self.stack_is_empty() {
            self.commit();
        }
        if accepted && scoped {
            self.reach_last();
        }
        accepted
    }

    /// Takes note of a rule which matched, up to the last token in `pending`.
    fn reach_last(&mut self) {
        if let Some(i) = self.pending.iter().rposition(|d| d.as_token().is_some()) {
            self.reach(i, None);
        }
    }

    /// A word read again, which is known already, after `count` items: takes note of it as
    /// the keyword parser did when it read the word first, if it is a rule. Whether it counts
    /// for how far the parse got must not depend on whether it was read before, as in a
    /// `%not` or in a unit, which keep apart what their matches reach.
    fn reach_word(&mut self, g: Gid, count: usize) {
        if count == 0 || !matches!(self.grammars.node(self.grammars.grammar(g).keyword), Node::Scoped { .. }) {
            return;
        }
        self.bookmark();
        for _ in 0..count {
            self.forward();
        }
        self.reach_last();
        self.rewind();
    }

    /// Takes note of a rule which matched, with the last token at `i` in
    /// `pending`. It is in the rules on the stack, and in others `inside` of
    /// these.
    fn reach(&mut self, i: usize, inside: Option<&Inside>) {
        let around = Around { head: self.head.clone(), inside: inside.cloned() };
        self.reach_at(i, around);
    }

    /// As [`Parse::reach`], in the rules `around`.
    fn reach_at(&mut self, i: usize, around: Around) {
        self.effects += 1;
        let around = || around.clone();
        if i < self.reached.from {
            if self.reached.before.is_none() {
                self.reached.before = Some(around());
                self.reached.is_before_first = self.reached.last.is_none();
            }
            return;
        }
        let Data::Token(t) = &self.pending[i] else { return };
        if self.reached.position() < t.start().position_in_file {
            let after = self.pending.range(i + 1..).filter(|d| !d.is_marker()).count();
            self.reached.last = Some((t.clone(), self.position.saturating_sub(after + 1), around()));
        }
    }

    /// As [`Parse::reach`], for a token which is not in `pending` any more.
    fn reach_item(&mut self, t: &TokenRef, item: usize, inside: &Inside) {
        if self.reached.position() < t.start().position_in_file {
            let around = Around { head: self.head.clone(), inside: Some(inside.clone()) };
            self.reached.last = Some((t.clone(), item, around));
        }
    }

    /// `Closure.accepts`: runs `p` with the stack as it was when the closure
    /// was created.
    fn accepts_closure(&mut self, p: P, head: Head) -> bool {
        self.push_frame(FrameItem::Closure(p));
        let at_matching = std::mem::replace(&mut self.head, head);
        let accepted = self.accepts(p);
        self.head = at_matching;
        self.pop_frame();
        if self.stack_is_empty() {
            self.commit();
        }
        accepted
    }

    fn matches(&mut self, p: P) -> bool {
        let gs = self.grammars;
        match gs.node(p) {
            Node::Scoped { grammar, visibility, body, .. } => {
                self.match_scoped(p, *grammar, *visibility, body.get().copied().unwrap())
            }
            Node::Future { body } => self.matches(body.get().copied().unwrap()),
            Node::Sequence(ps) => {
                for &q in ps {
                    if !self.accepts(q) {
                        return false;
                    }
                }
                true
            }
            Node::Choice { alts, .. } => {
                if let Some(o) = gs.optimized[p] {
                    return self.accepts(o);
                }
                let table = gs.choice_table(p);
                let ahead = table.and_then(|t| self.look_ahead(t.grammar));
                let mut i = 0;
                loop {
                    if let (Some(table), Some(ahead)) = (table, &ahead) {
                        // The first alternative to read the word here tells
                        // us about the rest of them.
                        i = table.next(i, &self.next(ahead)).unwrap_or(alts.len());
                    }
                    let Some(&q) = alts.get(i) else { return false };
                    self.bookmark();
                    if self.accepts(q) {
                        self.commit();
                        return true;
                    }
                    self.rewind();
                    i += 1;
                }
            }
            Node::Permuted { alts, .. } => {
                if let Some(o) = gs.optimized[p] {
                    return self.accepts(o);
                }
                let mut remaining = alts.clone();
                let mut i = 0;
                while i < remaining.len() {
                    self.bookmark();
                    if self.accepts(remaining[i]) {
                        self.commit();
                        remaining.remove(i);
                        i = 0;
                    } else {
                        self.rewind();
                        i += 1;
                    }
                }
                remaining.len() < alts.len()
            }
            Node::Optional(q) => {
                if self.rules_out(*q) {
                    return true;
                }
                self.bookmark();
                if self.accepts(*q) {
                    self.commit();
                } else {
                    self.rewind();
                }
                true
            }
            Node::Star(q) => {
                while !self.rules_out(*q) {
                    let before = self.position;
                    self.bookmark();
                    if !self.accepts(*q) {
                        self.rewind();
                        break;
                    }
                    self.commit();
                    if self.position == before {
                        self.repeated_nothing();
                        break;
                    }
                }
                true
            }
            Node::Plus(q) => {
                self.bookmark();
                if !self.accepts(*q) {
                    self.rewind();
                    return false;
                }
                self.commit();
                while !self.rules_out(*q) {
                    let before = self.position;
                    self.bookmark();
                    if !self.accepts(*q) {
                        self.rewind();
                        break;
                    }
                    self.commit();
                    if self.position == before {
                        self.repeated_nothing();
                        break;
                    }
                }
                true
            }
            Node::Not(q) => {
                if self.rules_out(*q) {
                    return true;
                }
                // What matches of the syntax which must not come here is not how far the
                // parse got: a message after it would name the rule which was ruled out.
                // (Words read in it still count where they are read again: see `reach_word`.)
                let reached = self.reached.clone();
                self.bookmark();
                let accepted = !self.accepts(*q);
                self.rewind();
                self.reached = reached;
                accepted
            }
            Node::At(q) => {
                if self.rules_out(*q) {
                    return false;
                }
                self.bookmark();
                let accepted = self.accepts(*q);
                self.rewind();
                accepted
            }
            Node::SkipTo(q) => self.match_skip_to(*q),
            Node::WithOption(opt, q) => {
                let original = self.is_set(*opt);
                self.set(*opt, true);
                let accepted = self.accepts(*q);
                self.set(*opt, original);
                accepted
            }
            Node::Marked { body, .. } => {
                if self.is_name_instead(p) {
                    return false;
                }
                self.bookmark();
                let mark = self.node_mark(p);
                self.insert(Data::StartMark(mark.clone()));
                if self.accepts(*body) {
                    // Starts are delayed until there is something to put in
                    // them: this one is still there if there was nothing.
                    // With %at, it is that nothing which gets marked.
                    let nothing = matches!(self.delayed.last(), Some(Data::StartMark(m)) if Rc::ptr_eq(m, &mark));
                    if nothing && !matches!(gs.node(*body), Node::At(_)) {
                        self.delayed.pop();
                    } else {
                        self.insert(Data::EndMark(mark));
                    }
                    self.commit();
                    true
                } else {
                    self.rewind();
                    false
                }
            }
            Node::As { body, .. } => {
                let n = self.node_name(p);
                self.bookmark();
                self.insert(Data::Start(n.clone()));
                if self.accepts(*body) {
                    self.insert(Data::End(n));
                    self.commit();
                    true
                } else {
                    self.rewind();
                    false
                }
            }
            Node::Limited { target, limiter } => {
                let id = self.add_limiter(*limiter);
                let accepted = self.accepts(*target);
                self.remove_limiter(id);
                accepted
            }
            Node::UpTo { target, limiter } => {
                let id = self.add_limiter(*limiter);
                let accepted = self.accepts(*target);
                self.remove_limiter(id);
                if !accepted {
                    return false;
                }
                if self.peek().is_none() {
                    return true;
                }
                self.bookmark();
                let at_limiter = self.accepts(*limiter);
                self.rewind();
                at_limiter
            }
            Node::Balancing { grammar, target, pairs } => self.match_balancing(*grammar, *target, pairs),
            Node::Nested(q) => {
                self.asked_balance = true;
                let balanced = find_balancer(&self.head).map(|b| self.is_balanced(b)).unwrap_or(false);
                if balanced {
                    return false;
                }
                self.accepts(*q)
            }
            Node::NotNested(q) => {
                self.asked_balance = true;
                let balanced = find_balancer(&self.head).map(|b| self.is_balanced(b)).unwrap_or(true);
                if !balanced {
                    return false;
                }
                self.accepts(*q)
            }
            Node::NotEmpty(q) => {
                let Some(initial) = self.peek() else { return false };
                if !self.accepts(*q) {
                    return false;
                }
                let fin = self.peek();
                !same_opt(fin.as_ref(), Some(&initial))
            }
            Node::Counting(q) => {
                let idx = alloc(&mut self.counters, HashMap::new());
                self.push_frame(FrameItem::Counter(idx));
                let accepted = self.accepts(*q);
                self.pop_frame();
                if self.stack_is_empty() {
                    self.commit();
                }
                self.counters[idx] = None;
                accepted
            }
            Node::Once(q) => {
                let c = self.find_counter().expect("%once outside %counting");
                let count = self.counters[c].as_ref().unwrap().get(&p).copied().unwrap_or(0);
                if count >= 1 {
                    return false;
                }
                let accepted = self.accepts(*q);
                if accepted {
                    *self.counters[c].as_mut().unwrap().entry(p).or_insert(0) += 1;
                }
                accepted
            }
            Node::Keyword { grammar, word } => {
                if self.is_absent(*grammar, word) {
                    return false;
                }
                self.skip_all(*grammar);
                let known = self.place(*grammar).and_then(|p| self.known_word(&p).cloned());
                // Another word. Where it is not only tokens, nothing tells how far it goes: it is
                // read again below, which takes note of it as the first time.
                if let Some(count) = known.filter(|w| *w.text != **word).and_then(|w| w.tokens) {
                    self.reach_word(*grammar, count);
                    return false;
                }
                self.bookmark();
                if *self.read_word(*grammar) == **word {
                    self.commit();
                    true
                } else {
                    self.rewind();
                    false
                }
            }
            Node::Literal { grammar, text, glued } => {
                if self.is_absent(*grammar, text) {
                    return false;
                }
                self.skip_other(*grammar, Some(text));
                match self.forward() {
                    // C0 and PROGRAM_X are several tokens, of which the first is the word C or PROGRAM.
                    Some(Data::Token(t)) if gs.comparable_eq(*grammar, t.text(), text) => {
                        *glued || !text.ends_with(char::is_alphabetic) || !self.goes_on(false)
                    }
                    Some(Data::Token(t)) => self.rest_of_literal(*grammar, t.text(), text),
                    _ => false,
                }
            }
            Node::Token { grammar, text } => {
                if self.is_absent(*grammar, text) {
                    return false;
                }
                self.skip_all(*grammar);
                match self.forward() {
                    Some(Data::Token(t)) => gs.comparable_eq(*grammar, t.text(), text),
                    _ => false,
                }
            }
            Node::Number { grammar, text } => {
                self.skip_all(*grammar);
                match self.forward() {
                    Some(Data::Token(t)) => t.has_tag(crate::data::Tag::NUMBER) && **text == *t.text(),
                    _ => false,
                }
            }
            Node::Any { grammar } => {
                self.skip_all(*grammar);
                self.forward().is_some()
            }
            Node::Eof { grammar } => {
                self.skip_all(*grammar);
                self.forward().is_none()
            }
            Node::Tagged { grammar, tag } => {
                self.skip_all(*grammar);
                matches!(self.peek(), Some(Data::Token(t)) if t.has_tag(*tag))
            }
            Node::Ranged { grammar, begin, end } => {
                self.skip_all(*grammar);
                let Some(Data::Token(t)) = self.peek() else { return false };
                let start = t.start().column();
                if *begin >= 0 && start < *begin {
                    return false;
                }
                let stop = t.end().column();
                !(*end >= 0 && stop > *end)
            }
            Node::TestForKeyword { grammar, accept, body } => {
                self.skip_all(*grammar);
                let accept = *accept;
                let g = *grammar;
                if *body == gs.grammar(g).keyword {
                    self.bookmark();
                    let word = self.read_word(g);
                    if &*word == NO_KEYWORD || self.is_keyword(&word) != accept {
                        self.rewind();
                        return false;
                    }
                    self.commit();
                    return true;
                }
                self.match_program_text(g, *body, move |gs, parse, text| {
                    parse.is_keyword(&gs.comparable_text(g, text)) == accept
                })
            }
            Node::TestForCase { grammar, uppercase, for_all, body } => {
                self.skip_all(*grammar);
                let (up, all) = (*uppercase, *for_all);
                self.match_program_text(*grammar, *body, move |_, _, text| match (up, all) {
                    (true, true) => text == text.to_uppercase(),
                    (true, false) => text != text.to_uppercase(),
                    (false, true) => text == text.to_lowercase(),
                    (false, false) => text != text.to_lowercase(),
                })
            }
            Node::Dispatched { grammar, table } => {
                self.skip_all(*grammar);
                let keyword = self.get_keyword(*grammar);
                if &*keyword == NO_KEYWORD || self.is_absent(*grammar, &keyword) {
                    return false;
                }
                match table.get(&*keyword) {
                    Some(&q) => self.accepts(q),
                    None => false,
                }
            }
            Node::Tree { namespace, name, body } => self.match_tree(namespace.as_deref(), name, *body),
            Node::Fail => false,
            Node::Native { grammar, f, .. } => {
                let f = f.clone();
                f(self, *grammar)
            }
        }
    }

    /// Matches a rule, or does the same as the last time if that was here.
    fn match_scoped(&mut self, p: P, g: Gid, visibility: Visibility, body: P) -> bool {
        // Balancers need to see everything which comes by.
        let place = if self.observers.is_empty() { self.place(g) } else { None };
        let Some(place) = place else { return self.match_rule(p, g, visibility, body) };
        let start = self.position;
        let last_before = self.pending.iter().rposition(|d| d.as_token().is_some());
        if let Some(outcome) = self.outcomes.get(&(place.position, p)).filter(|o| o.place == place).cloned() {
            if let Some(steps) = &outcome.matched {
                self.replay(steps);
            }
            // What the rules in it reached counts again, as with a unit: the first time may
            // have been in a `%not`, which keeps it apart.
            self.reach_outcome(&outcome, start, last_before);
            return outcome.matched.is_some();
        }
        let (pending, delayed) = (self.pending.len(), self.delayed.len());
        let asked_before = self.asked_stack.replace(false);
        let balance_asked_before = std::mem::replace(&mut self.asked_balance, false);
        let reached = std::mem::replace(&mut self.reached, Reached { from: pending, ..Reached::default() });
        let accepted = self.match_rule(p, g, visibility, body);
        let found = std::mem::replace(&mut self.reached, reached);
        let mut outcome = Outcome {
            place,
            matched: None,
            before: found.before.map(|a| self.seen_from_here(a)),
            is_before_first: found.is_before_first,
            last: found.last.map(|(t, item, a)| (t, item.saturating_sub(start), self.seen_from_here(a))),
        };
        self.reach_outcome(&outcome, start, last_before);
        if !self.asked_stack.get() && !self.asked_balance {
            let matched = accepted.then(|| self.steps_since(pending, delayed));
            if !matches!(matched, Some(None)) {
                if self.outcomes.len() > MOST_FINDINGS {
                    self.outcomes.clear();
                }
                outcome.matched = matched.flatten();
                self.outcomes.insert((place.position, p), outcome);
            }
        }
        self.asked_stack.set(self.asked_stack.get() || asked_before);
        self.asked_balance |= balance_asked_before;
        accepted
    }

    fn match_rule(&mut self, p: P, g: Gid, visibility: Visibility, body: P) -> bool {
        let is_unit = self.units.get(p) == Some(&true);
        // What others do with the tokens must not matter to a unit.
        let is_alone = || self.limiters.is_empty() && self.observers.is_empty() && !self.notifications_in_progress;
        if is_unit && is_alone() && frames(&self.head).all(|f| matches!(f.item, FrameItem::Parser(_))) {
            return self.match_unit(p, g, visibility, body);
        }
        self.match_body(p, g, visibility, body)
    }

    /// Matches a unit, or takes what came of it in the parse before.
    fn match_unit(&mut self, p: P, g: Gid, visibility: Visibility, body: P) -> bool {
        let start = self.position;
        let last_before = self.pending.iter().rposition(|d| d.as_token().is_some());
        let stack = self.keeper.as_mut().map(|k| {
            if !k.stack.iter().copied().eq(rules(&self.head)) {
                k.stack = rules(&self.head).collect();
            }
            k.stack.clone()
        });
        let no_skip = self.no_skip;
        if let (Some(stack), Some(k), 0) = (&stack, &mut self.keeper, self.losses) {
            let mut known = k.kept.units.get(&(start, p)).into_iter().flatten();
            if let Some(unit) = known.find(|u| u.no_skip == no_skip && u.stack == *stack).cloned() {
                k.kept.reused += 1;
                self.redo(&unit, start, last_before);
                return unit.matched.is_some();
            }
        }

        let (pending, delayed) = (self.pending.len(), self.delayed.len());
        let (generation, losses) = (self.generation, self.losses);
        self.start_generation();
        let keyword_memo = std::mem::take(&mut self.keyword_memo);
        let seen_before = std::mem::replace(&mut self.seen, start);
        let reached = std::mem::replace(&mut self.reached, Reached { from: pending, ..Reached::default() });
        let asked_stack_before = self.asked_stack.replace(false);
        let asked_balance_before = std::mem::replace(&mut self.asked_balance, false);

        let accepted = self.match_body(p, g, visibility, body);

        let found = std::mem::replace(&mut self.reached, reached);
        let seen = self.seen - start;
        self.seen = self.seen.max(seen_before);
        self.keyword_memo = keyword_memo;
        if self.losses == losses {
            self.generation = generation;
        } else {
            self.start_generation();
        }
        let furthest = Furthest {
            before: found.before.map(|a| inside(&a, &self.head)),
            item: found.last.as_ref().map(|(_, item, a)| (item.saturating_sub(start), inside(a, &self.head))),
            is_before_first: found.is_before_first,
        };
        self.reach_furthest(&furthest, start, last_before, found.last.map(|(t, _, _)| t));
        if let Some(stack) = stack.filter(|_| self.losses == 0) {
            let matched = if accepted { self.steps_of_unit(pending, delayed).map(Some) } else { Some(None) };
            let k = self.keeper.as_mut().expect("there is a stack");
            // How many of these come before a place.
            let last = k.repeated.len().saturating_sub(1);
            let repeated = |i: usize| i.checked_sub(1).and_then(|i| k.repeated.get(i.min(last)).copied()).unwrap_or(0);
            if let Some(matched) = matched.filter(|_| repeated(start) == repeated(start + seen)) {
                let (asked_stack, asked_balance) = (self.asked_stack.get(), self.asked_balance);
                let unit = Unit { stack, no_skip, seen, matched, asked_stack, asked_balance, furthest };
                k.kept.units.entry((start, p)).or_default().push(Rc::new(unit));
            }
        }
        self.asked_stack.set(self.asked_stack.get() || asked_stack_before);
        self.asked_balance |= asked_balance_before;
        accepted
    }

    /// Does all that matching a unit would do.
    fn redo(&mut self, unit: &Unit, start: usize, last_before: Option<usize>) {
        self.replay(unit.matched.as_deref().unwrap_or_default());
        self.seen = self.seen.max(start + unit.seen);
        let last = unit.furthest.item.as_ref().and_then(|(i, _)| {
            let items = &self.keeper.as_ref()?.items;
            items.get(start + i)?.as_token().cloned()
        });
        self.reach_furthest(&unit.furthest, start, last_before, last);
        self.asked_stack.set(self.asked_stack.get() || unit.asked_stack);
        self.asked_balance |= unit.asked_balance;
    }

    /// Where rules matched, seen from the rule at the top of the stack.
    fn seen_from_here(&self, around: Around) -> Seen {
        let here = self.head.as_deref().map(|f| f as *const Frame);
        if here.is_none() || frames(&around.head).any(|f| Some(f as *const Frame) == here) {
            Seen::Inside(inside(&around, &self.head))
        } else {
            Seen::Around(around)
        }
    }

    fn around_of(&self, seen: &Seen) -> Around {
        match seen {
            Seen::Inside(inside) => Around { head: self.head.clone(), inside: Some(inside.clone()) },
            Seen::Around(around) => around.clone(),
        }
    }

    /// As [`Parse::reach_furthest`], for a rule whose outcome is kept.
    fn reach_outcome(&mut self, o: &Outcome, start: usize, last_before: Option<usize>) {
        let before = last_before.zip(o.before.as_ref());
        if let (Some((i, seen)), true) = (before, o.is_before_first) {
            let around = self.around_of(seen);
            self.reach_at(i, around);
        }
        if let Some((t, i, seen)) = &o.last {
            if self.reached.position() < t.start().position_in_file {
                let around = self.around_of(seen);
                self.reached.last = Some((t.clone(), start + i, around));
            }
        }
        if let (Some((i, seen)), false) = (before, o.is_before_first) {
            let around = self.around_of(seen);
            self.reach_at(i, around);
        }
    }

    /// What the rules in a unit reached, seen from outside.
    fn reach_furthest(&mut self, f: &Furthest, start: usize, last_before: Option<usize>, last: Option<TokenRef>) {
        let before = last_before.zip(f.before.as_ref());
        if let (Some((i, inside)), true) = (before, f.is_before_first) {
            self.reach(i, Some(inside));
        }
        if let (Some((i, inside)), Some(t)) = (&f.item, &last) {
            self.reach_item(t, start + i, inside);
        }
        if let (Some((i, inside)), false) = (before, f.is_before_first) {
            self.reach(i, Some(inside));
        }
    }

    /// As [`Parse::steps_since`], but for a unit, however much it is.
    fn steps_of_unit(&self, pending: usize, delayed: usize) -> Option<Box<[Step]>> {
        let added = self.pending.range(pending..);
        if added.len() == 0 {
            return (self.delayed.len() == delayed).then(Box::default);
        }
        if self.delayed.len() > 0 {
            return None;
        }
        let before = added.clone().position(|d| d.is_marker()).unwrap_or(added.len());
        // Trees do not tell whether they were skipped. But only what was
        // skipped can be before the markers which were delayed.
        let step = |(i, d): (usize, &Data)| match d {
            d if d.is_marker() => Step::Marker(d.clone()),
            d => Step::Read { skipped: d.as_token().map_or(i < before, |t| t.is_skipped()) },
        };
        let mark = |&(i, _): &(usize, &Data)| !(before..before + delayed).contains(&i);
        Some(added.enumerate().filter(mark).map(step).collect())
    }

    /// A repetition whose last turn read nothing: another turn would do the same, without end.
    /// The repetition stops there. A grammar should not let it happen, so tests are told which.
    fn repeated_nothing(&self) {
        debug_assert!(false, "a repetition took nothing at {}, in {}", self.position, {
            let names: Vec<String> = rules(&self.head).filter_map(|q| self.grammars.node_name(q).map(|(_, name)| name.to_string())).collect();
            names.join(" < ")
        });
    }

    fn match_body(&mut self, p: P, g: Gid, visibility: Visibility, body: P) -> bool {
        let n = self.node_name(p);
        self.bookmark();
        if visibility.adds_markers() {
            self.insert(Data::Start(n.clone()));
        }
        let accepted = self.accepts(body);
        if accepted {
            if visibility.allows_markers_to_be_hidden() {
                if !self.marker_becomes_hidden(g) {
                    self.insert(Data::End(n));
                }
            } else if visibility.adds_markers() {
                self.insert(Data::End(n));
            }
            self.commit();
        } else {
            self.rewind();
        }
        accepted
    }

    /// `Scoped.markerBecomesHidden`.
    fn marker_becomes_hidden(&mut self, g: Gid) -> bool {
        let Some(pos) = self.bookmark_position() else { return false };
        let b = self.grammars.behavior(g);
        let mut depth = 0i32;
        let mut count = 0;
        let mut idx = self.pending.len();
        while idx > pos {
            idx -= 1;
            let next = &self.pending[idx];
            match next {
                Data::End(_) => depth += 1,
                Data::Start(_) => {
                    depth -= 1;
                    if depth < 0 {
                        if count != 1 {
                            return false;
                        }
                        self.pending.remove(idx);
                        return true;
                    } else if depth == 0 {
                        count += 1;
                        if count > 1 {
                            return false;
                        }
                    }
                }
                _ => {
                    if depth == 0 && b.is_program_text(next) && !b.can_be_skipped(next, Some(self)) {
                        count += 1;
                        if count > 1 {
                            return false;
                        }
                    }
                }
            }
        }
        count == 1
    }

    fn match_skip_to(&mut self, q: P) -> bool {
        // Without limits, whether a keyword or literal is at a place depends only on the tokens
        // there, unless skipping asks the stack or the balancers. Then one which is not found
        // after one place is not found after a later one either.
        let plain = matches!(self.grammars.node(q), Node::Keyword { .. } | Node::Literal { .. });
        let key = (plain && self.limits_key() == Some(0)).then(|| (self.losses, q, self.is_set(Opt::NoSkip)));
        if let Some(key) = key {
            if let Some(&(_, to)) = self.skips_failed.get(&key).filter(|&&(from, to)| (from..=to).contains(&self.position)) {
                // As if it had read up to the end again: what came of it depends on all of that.
                self.seen = self.seen.max(to + 1);
                return false;
            }
        }
        let start = self.position;
        let asked_stack = self.asked_stack.replace(false);
        let asked_balance = std::mem::take(&mut self.asked_balance);
        let found = self.skip_to(q);
        let independent = !self.asked_stack.get() && !self.asked_balance;
        self.asked_stack.set(self.asked_stack.get() || asked_stack);
        self.asked_balance |= asked_balance;
        if let Some(key) = key.filter(|key| !found && independent && key.0 == self.losses) {
            if self.skips_failed.len() > MOST_FINDINGS {
                self.skips_failed.clear();
            }
            let (from, to) = (start, self.position);
            let range = match self.skips_failed.get(&key) {
                // Overlapping ranges have the same end, the end of the source.
                Some(&(f, t)) if f <= to && from <= t => (f.min(from), t.max(to)),
                _ => (from, to),
            };
            self.skips_failed.insert(key, range);
        }
        found
    }

    fn skip_to(&mut self, q: P) -> bool {
        let mut in_water = false;
        self.bookmark();
        while !self.accepts(q) {
            self.rewind();
            if !in_water {
                self.insert(Data::InWater);
                in_water = true;
            }
            let skipped = self.forward();
            if skipped.is_none() {
                if matches!(self.grammars.node(q), Node::Eof { .. }) {
                    self.bookmark();
                    break;
                }
                return false;
            }
            self.bookmark();
        }
        self.rewind();
        if in_water {
            self.insert(Data::OnLand);
        }
        true
    }

    /// `TestProgramText.matchesAfterSkipped` (skipping already done).
    fn match_program_text(
        &mut self,
        g: Gid,
        body: P,
        test: impl FnOnce(&Grammars, &Parse<'_>, &str) -> bool,
    ) -> bool {
        self.bookmark();
        if !self.accepts(body) {
            self.rewind();
            return false;
        }
        let text = self.program_text_from_bookmark(g);
        if !test(self.grammars, self, &text) {
            self.rewind();
            false
        } else {
            self.commit();
            true
        }
    }

    /// `WithKeyword.getKeyword`, memoized per parse and stream position.
    /// Words with digits in them, like POINTER-32, are several tokens. This is for what comes
    /// after the first one.
    fn rest_of_literal(&mut self, g: Gid, first: &str, text: &str) -> bool {
        // Most literals are a single token, so don't waste time on these.
        if !text.bytes().any(|b| b.is_ascii_digit()) {
            return false;
        }
        let text = self.grammars.comparable_text(g, text);
        let mut seen = self.grammars.comparable_text(g, first).to_string();
        while seen.len() < text.len() && text.starts_with(&seen) {
            let Some(Data::Token(t)) = self.forward() else { return false };
            seen.push_str(&self.grammars.comparable_text(g, t.text()));
        }
        // Not if it is just the start of a longer word.
        seen == *text && !self.goes_on(true)
    }

    /// Whether the word which was just read goes on, so that it is only the start of a longer one,
    /// on this line or over a continuation. `hyphen`: a hyphen counts too. Behind letters it does
    /// not: one which belongs to the word is in the same token, and that of `PTR->F` does not.
    fn goes_on(&mut self, hyphen: bool) -> bool {
        use crate::data::Tag;
        let is_part = |t: &TokenRef| t.has_any_tag(&[Tag::WORD, Tag::NUMBER]) || t.text() == "_" || (hyphen && t.text() == "-");
        match self.peek() {
            // A continuation: the tokens from the end of the text to that of the next line.
            Some(Data::Token(t)) if t.has_tag(Tag::SKIPPED) => {}
            Some(Data::Token(t)) => return is_part(&t),
            _ => return false,
        }
        self.bookmark();
        let goes_on = loop {
            match self.forward() {
                Some(Data::Token(t)) if t.has_tag(Tag::SKIPPED) => {}
                Some(Data::Token(t)) => break is_part(&t),
                _ => break false,
            }
        };
        self.rewind();
        goes_on
    }

    /// Whether no syntax with this word is there, see [`Names::with_absent`].
    fn is_absent(&self, g: Gid, word: &str) -> bool {
        self.names.as_deref().is_some_and(|n| n.is_absent(g, word))
    }

    /// Whether there is a name where this syntax would start with a keyword.
    fn is_name_instead(&mut self, p: P) -> bool {
        let Some(names) = self.names.clone() else { return false };
        let Some(words) = names.starts_of(p) else { return false };
        // It can come after a space which nothing skipped yet.
        self.bookmark();
        self.skip_all(names.grammar);
        let keyword = self.get_keyword(names.grammar);
        self.rewind();
        words.contains(&*keyword)
    }

    fn get_keyword(&mut self, g: Gid) -> Rc<str> {
        let peek = self.peek();
        let key = peek.as_ref().map(|d| d.identity()).unwrap_or(DataKey::None);
        if let Some((k, count)) = self.keyword_memo.get(&key).cloned() {
            self.reach_word(g, count);
            return k;
        }
        self.bookmark();
        let before = self.position;
        let keyword = self.read_word(g);
        let count = if &*keyword == NO_KEYWORD { 0 } else { self.position - before };
        self.rewind();
        if let Some(d) = peek {
            self.keyword_memo_keep.push(d);
        }
        self.keyword_memo.insert(key, (keyword.clone(), count));
        keyword
    }

    fn match_tree(&mut self, namespace: Option<&str>, name: &str, body: Option<P>) -> bool {
        let Some(Data::Tree(t)) = self.forward() else { return false };
        if !t.is_node() || t.name() != Some(name) {
            return false;
        }
        if let Some(ns) = namespace {
            if t.namespace() != Some(ns) {
                return false;
            }
        }
        let Some(body) = body else { return true };
        let mut nested = self.of_nested(Box::new(TreeSource::new(t)));
        if !nested.accepts(body) {
            return false;
        }
        nested.forward().is_none()
    }

    // -- balancing ----------------------------------------------------------------

    fn match_balancing(&mut self, g: Gid, target: P, pairs: &[(P, P)]) -> bool {
        self.asked_balance = true;
        let pushed = Matches::new(self.numbers.next());
        let popped = Matches::new(self.numbers.next());
        let b = alloc(
            &mut self.balancers,
            Balancer {
                grammar: g,
                pairs: pairs.to_vec(),
                head: self.head.clone(),
                pushed,
                popped,
                open: Vec::new(),
            },
        );
        // HoldingTarget.addObserver
        self.observers.push(b);
        self.balancers_changed += 1;
        if !self.notifications_in_progress {
            self.notifications_in_progress = true;
            self.balancers_changed += 1;
            let last = self.last_pushed_token().cloned().map(Data::Token);
            self.balancer_start(b, last);
            self.notifications_in_progress = false;
            self.balancers_changed += 1;
        }
        // Balancer.accepts
        self.push_frame(FrameItem::Balancer(b));
        let accepted = self.accepts(target);
        self.pop_frame();
        if self.stack_is_empty() {
            self.commit();
        }
        if let Some(i) = self.observers.iter().position(|&o| o == b) {
            self.observers.remove(i);
            self.balancers_changed += 1;
        }
        self.balancers[b] = None;
        accepted
    }

    fn bal(&self, b: usize) -> &Balancer {
        self.balancers[b].as_ref().unwrap()
    }

    fn balancer_try_closing(&mut self, b: usize) -> bool {
        let bal = self.bal(b);
        let Some(&pair) = bal.open.last() else { return false };
        let (close, head) = (bal.pairs[pair].1, bal.head.clone());
        if self.closure_rules_out(close, &head) {
            return false;
        }
        self.bookmark();
        let could_close = self.accepts_closure(close, head);
        self.rewind();
        could_close
    }

    fn balancer_try_opening(&mut self, b: usize, pair: usize) -> bool {
        let bal = self.bal(b);
        let (open, head) = (bal.pairs[pair].0, bal.head.clone());
        if self.closure_rules_out(open, &head) {
            return false;
        }
        self.bookmark();
        let could_open = self.accepts_closure(open, head);
        self.rewind();
        could_open
    }

    /// Looks for what opens or closes a pair here. Where nothing did, the
    /// same comes of it as long as all it depends on is the same: the tokens,
    /// the limiters and the balancers. Then it does what it did again, without
    /// trying, if it did nothing more than reading and asking.
    fn balancer_detect(&mut self, b: usize, data: Option<Data>) {
        let balance = self.balance_number();
        let no_skip = self.is_set(Opt::NoSkip);
        let place = (self.generation, self.position, no_skip, self.limits_enabled, balance, b);
        if let Some(known) = self.no_pairs.get(&place) {
            if known.limits_cleared == self.limits_cleared && known.limiters == self.limiters_number {
                self.seen = self.seen.max(known.seen);
                self.asked_stack.set(self.asked_stack.get() || known.asked_stack);
                self.asked_balance |= known.asked_balance;
                return;
            }
        }
        let (effects, tried, messages) = (self.effects, self.limits_tried, self.message_count());
        let seen = std::mem::take(&mut self.seen);
        let asked_stack = self.asked_stack.replace(false);
        let asked_balance = std::mem::take(&mut self.asked_balance);
        let found = if self.balancer_try_closing(b) {
            let pair = *self.bal(b).open.last().unwrap();
            self.balancer_push(b, data, Kind::Close, pair);
            true
        } else {
            let opened = (0..self.bal(b).pairs.len()).find(|&pair| self.balancer_try_opening(b, pair));
            if let Some(pair) = opened {
                self.balancer_push(b, data, Kind::Open, pair);
            }
            opened.is_some()
        };
        let known = NoPair {
            limiters: self.limiters_number,
            limits_cleared: self.limits_cleared,
            seen: self.seen,
            asked_stack: self.asked_stack.get(),
            asked_balance: self.asked_balance,
        };
        self.seen = self.seen.max(seen);
        self.asked_stack.set(known.asked_stack || asked_stack);
        self.asked_balance |= asked_balance;
        let alike = (self.generation, self.effects, self.limits_tried, self.message_count()) == (place.0, effects, tried, messages);
        if !found && alike {
            if self.no_pairs.len() > MOST_FINDINGS {
                self.no_pairs.clear();
            }
            self.no_pairs.insert(place, known);
        }
    }

    /// Tells the balancers about a token which was read. Where none of them
    /// found anything, the same comes of it as long as all it depends on is
    /// the same, as in [`Parse::balancer_detect`]: then telling them only
    /// does again what it did besides reading.
    fn notify_pushed(&mut self, token: &TokenRef) {
        let balance = self.balance_number();
        let no_skip = self.is_set(Opt::NoSkip);
        let place = (self.generation, self.position, no_skip, self.limits_enabled, balance, usize::MAX);
        if let Some(known) = self.no_pairs.get(&place) {
            if known.limits_cleared == self.limits_cleared && known.limiters == self.limiters_number {
                self.seen = self.seen.max(known.seen);
                self.asked_stack.set(self.asked_stack.get() || known.asked_stack);
                self.asked_balance |= known.asked_balance;
                return;
            }
        }
        let before = (self.balancers_changed, self.effects, self.limits_tried, self.message_count());
        let seen = std::mem::take(&mut self.seen);
        let asked_stack = self.asked_stack.replace(false);
        let asked_balance = std::mem::take(&mut self.asked_balance);
        for i in 0..self.observers.len() {
            self.balancer_pushed(self.observers[i], token);
        }
        let known = NoPair {
            limiters: self.limiters_number,
            limits_cleared: self.limits_cleared,
            seen: self.seen,
            asked_stack: self.asked_stack.get(),
            asked_balance: self.asked_balance,
        };
        self.seen = self.seen.max(seen);
        self.asked_stack.set(known.asked_stack || asked_stack);
        self.asked_balance |= asked_balance;
        let after = (self.balancers_changed, self.effects, self.limits_tried, self.message_count());
        if self.generation == place.0 && before == after {
            if self.no_pairs.len() > MOST_FINDINGS {
                self.no_pairs.clear();
            }
            self.no_pairs.insert(place, known);
        }
    }

    fn message_count(&self) -> usize {
        let messages = self.messages.borrow();
        messages.warnings.len() + messages.errors.len()
    }

    fn balancer_start(&mut self, b: usize, last: Option<Data>) {
        self.balancer_detect(b, last);
    }

    /// Is this something a matcher would actually see: program text which
    /// can not be skipped ?
    fn is_significant(&self, g: Gid, d: &Data) -> bool {
        let behavior = self.grammars.behavior(g);
        behavior.is_program_text(d) && !behavior.can_be_skipped(d, Some(self))
    }

    fn balancer_pushed(&mut self, b: usize, token: &TokenRef) {
        let g = self.bal(b).grammar;
        let d = Data::Token(token.clone());
        if !self.is_significant(g, &d) {
            return;
        }
        let seen_before = self.bal(b).popped.last().is_some_and(|top| same_opt(top.data.as_ref(), Some(&d)));
        if seen_before {
            self.balancer_recycle(b, &d);
        } else {
            self.balancer_detect(b, Some(d));
        }
    }

    fn balancer_popping(&mut self, b: usize, token: &TokenRef) {
        let g = self.bal(b).grammar;
        let d = Data::Token(token.clone());
        if !self.is_significant(g, &d) {
            return;
        }
        let bal = self.balancers[b].as_mut().unwrap();
        while bal.pushed.last().is_some_and(|top| same_opt(top.data.as_ref(), Some(&d))) {
            let m = bal.pushed.pop().unwrap();
            match m.kind {
                Kind::Open => {
                    bal.open.pop();
                }
                Kind::Close => bal.open.push(m.pair),
            }
            bal.popped.push(m, &mut self.numbers);
            self.balancers_changed += 1;
        }
    }

    fn balancer_recycle(&mut self, b: usize, d: &Data) {
        let bal = self.balancers[b].as_mut().unwrap();
        while bal.popped.last().is_some_and(|top| same_opt(top.data.as_ref(), Some(d))) {
            let m = bal.popped.pop().unwrap();
            match m.kind {
                Kind::Open => bal.open.push(m.pair),
                Kind::Close => {
                    bal.open.pop();
                }
            }
            bal.pushed.push(m, &mut self.numbers);
            self.balancers_changed += 1;
        }
    }

    fn balancer_push(&mut self, b: usize, data: Option<Data>, kind: Kind, pair: usize) {
        let number = self.numbers.next();
        let bal = self.balancers[b].as_mut().unwrap();
        match kind {
            Kind::Open => bal.open.push(pair),
            Kind::Close => {
                let p = bal.open.pop();
                debug_assert_eq!(p, Some(pair));
            }
        }
        bal.pushed.push(Match { data, kind, pair, number }, &mut self.numbers);
        self.balancers_changed += 1;
    }

    fn was_just_closed(&self, b: usize) -> bool {
        let Some(last) = self.bal(b).pushed.last() else { return false };
        if last.kind != Kind::Close {
            return false;
        }
        let g = self.bal(b).grammar;
        let anchor = last.data.as_ref();
        let newest = self.pending.iter().rev().find(|d| self.is_significant(g, d));
        if same_opt(anchor, newest) {
            return true;
        }
        // The match may itself be anchored on a skippable token. Then it only
        // holds for as long as nothing significant got pushed after it.
        match anchor {
            Some(a) if a.as_token().is_some() && !self.is_significant(g, a) => !self
                .pending
                .iter()
                .rev()
                .find(|d| newest.is_some_and(|n| d.same(n)) || d.same(a))
                .is_some_and(|d| newest.is_some_and(|n| d.same(n))),
            _ => false,
        }
    }

    fn is_balanced(&self, b: usize) -> bool {
        self.bal(b).open.is_empty() && !self.was_just_closed(b)
    }
}

/// The rules on a stack.
fn rules(head: &Head) -> impl Iterator<Item = P> + '_ {
    frames(head).filter_map(|f| match f.item {
        FrameItem::Parser(p) => Some(p),
        _ => None,
    })
}

/// The rules around something in a unit, up to the unit itself, which is at
/// `head`.
fn inside(around: &Around, head: &Head) -> Inside {
    let unit = head.as_deref().map(|f| f as *const Frame);
    let up_to_unit = frames(&around.head).take_while(|f| Some(*f as *const Frame) != unit);
    let of_rules = up_to_unit.filter_map(|f| match f.item {
        FrameItem::Parser(p) => Some(p),
        _ => None,
    });
    around.inside.iter().flat_map(|i| i.iter().copied()).chain(of_rules).collect()
}

/// Allocates a slot in a slab-like vector.
fn alloc<T>(v: &mut Vec<Option<T>>, value: T) -> usize {
    if let Some(i) = v.iter().position(|s| s.is_none()) {
        v[i] = Some(value);
        i
    } else {
        v.push(Some(value));
        v.len() - 1
    }
}

/// How many words [`Parse::last_program_words`] keeps.
const COMMITTED_WORDS: usize = 4;

/// Whether the token is a word of program text: not skipped, not a comment, not blank.
fn is_program_word(t: &TokenRef) -> bool {
    !t.is_skipped() && t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && !t.text().trim().is_empty()
}
