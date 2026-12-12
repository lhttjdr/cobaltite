//! The parse runtime (`Parse`, `Stack`, `BaseStream`, `LimitedStream`,
//! `HoldingTarget` and the `matches` logic of all parser combinators).
//!
//! All mutable parse state lives in [`Parse`]; the parser graph
//! ([`Grammars`]) is immutable. This lets combinators which re-enter the
//! parser from within stream operations (limiters, balancers) work without
//! shared mutable objects.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use crate::data::{same_opt, Data, DataKey, DialectMark, DialectUse, Position, TokenRef};
use crate::grammar::{Gid, Grammars, Node, Opt, Visibility, P};
use crate::sources::Source;
use crate::targets::{CompositeTarget, Target, WaterTagger};
use crate::trees::TreeSource;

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
}

struct Balancer {
    grammar: Gid,
    /// (open, close) parsers, evaluated as closures over `head`.
    pairs: Vec<(P, P)>,
    head: Head,
    pushed: Vec<Match>,
    popped: Vec<Match>,
    open: Vec<usize>,
}

struct Limiter {
    id: u64,
    parser: P,
    head: Head,
}

// ---------------------------------------------------------------------------
// Parse
// ---------------------------------------------------------------------------

/// Follows the `StartOnly` and `EndOnly` markers in accepted data.
#[derive(Default)]
struct DialectUses {
    uses: Vec<DialectUse>,
    /// The marks we are in: the use, once its first token is known.
    open: Vec<(Rc<DialectMark>, Option<usize>)>,
    last: Option<TokenRef>,
}

impl DialectUses {
    fn start(&mut self, mark: Rc<DialectMark>) {
        self.open.push((mark, None));
    }

    fn end(&mut self) {
        // Something without text, e.g. a missing period. It goes by what is
        // before it.
        if let (Some((mark, None)), Some(t)) = (self.open.pop(), &self.last) {
            let within = self.open.last().and_then(|o| o.1);
            self.uses.push(DialectUse { mark, first: t.clone(), last: t.clone(), within });
        }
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
        self.last = Some(t.clone());
    }
}

pub struct Parse<'g> {
    pub grammars: &'g Grammars,
    head: Head,
    /// Unshared frames, kept for reuse by `push_frame`.
    frame_pool: Vec<Rc<Frame>>,
    messages: Rc<RefCell<Messages>>,
    options: HashSet<Opt>,
    final_position: Position,
    final_frame: Head,

    // Flow / BaseStream
    source: Box<dyn Source>,
    downstream: WaterTagger<CompositeTarget>,
    dialects: DialectUses,
    pending: VecDeque<Data>,
    delayed: Vec<Data>,
    bookmarks: Vec<(usize, Vec<Data>)>,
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
    keyword_memo: HashMap<DataKey, Rc<str>>,
    keyword_memo_keep: Vec<Data>,
}

const NO_KEYWORD: &str = "";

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
            options: HashSet::new(),
            final_position: Position::zero(),
            final_frame: None,
            source,
            downstream: WaterTagger::new(CompositeTarget::default()),
            dialects: DialectUses::default(),
            pending: VecDeque::new(),
            delayed: Vec::new(),
            bookmarks: Vec::new(),
            active_bookmarks: 0,
            limiters: Vec::new(),
            next_limiter_id: 0,
            limits_enabled: true,
            balancers: Vec::new(),
            observers: Vec::new(),
            notifications_in_progress: false,
            counters: Vec::new(),
            keyword_memo: HashMap::new(),
            keyword_memo_keep: Vec::new(),
        }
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
        &mut *self.source
    }

    pub fn messages(&self) -> std::cell::RefMut<'_, Messages> {
        self.messages.borrow_mut()
    }

    pub fn shared_messages(&self) -> Rc<RefCell<Messages>> {
        self.messages.clone()
    }

    pub fn final_position(&self) -> &Position {
        &self.final_position
    }

    /// The accepted text which only some dialects have, in order.
    pub fn dialect_uses(&self) -> &[DialectUse] {
        &self.dialects.uses
    }

    /// The stack at the point of the furthest successful match, as rule
    /// names from innermost to outermost.
    pub fn final_rule_stack(&self) -> Vec<String> {
        frames(&self.final_frame)
            .filter_map(|f| match f.item {
                FrameItem::Parser(p) => self.grammars.scoped_name(p).map(String::from),
                _ => None,
            })
            .collect()
    }

    /// Finishes the parse: closes the source and notifies targets.
    pub fn done(&mut self) {
        self.source.close();
        self.downstream.done();
    }

    pub fn is_set(&self, opt: Opt) -> bool {
        self.options.contains(&opt)
    }

    pub fn set(&mut self, opt: Opt, on: bool) {
        if on {
            self.options.insert(opt);
        } else {
            self.options.remove(&opt);
        }
    }

    // -- stack --------------------------------------------------------------

    pub fn head(&self) -> &Head {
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
        for f in frames(&self.head) {
            if let FrameItem::Parser(mut p) = f.item {
                loop {
                    if !g.allows_keywords(p) {
                        return false;
                    }
                    if g.is_keyword_in_scope(p, word) {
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

    /// `Stack.isMatching(names...)`.
    pub fn is_matching(&self, names: &[&str]) -> bool {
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

    /// The name of the innermost scoped rule.
    pub fn scope_name(&self) -> Option<&str> {
        frames(&self.head).find_map(|f| match f.item {
            FrameItem::Parser(p) => self.grammars.scoped_name(p),
            _ => None,
        })
    }

    fn find_balancer(&self) -> Option<usize> {
        frames(&self.head).find_map(|f| match f.item {
            FrameItem::Balancer(b) => Some(b),
            _ => None,
        })
    }

    fn find_counter(&self) -> Option<usize> {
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
            let d = self.source.next()?;
            self.source.unshift(d.clone());
            Some(d)
        }
    }

    fn base_forward(&mut self) -> Option<Data> {
        self.insert_delayed_markers();
        loop {
            let d = self.source.next()?;
            if d.is_marker() {
                self.insert(d);
                continue;
            }
            self.holding_push(d.clone());
            return Some(d);
        }
    }

    fn base_skip(&mut self) -> Option<Data> {
        loop {
            let d = self.source.next()?;
            if d.is_marker() {
                self.insert(d);
                continue;
            }
            if let Data::Token(t) = &d {
                t.set_skipped(true);
            }
            self.holding_push(d.clone());
            return Some(d);
        }
    }

    /// `Stream.insert(marker)`.
    pub fn insert(&mut self, marker: Data) {
        if matches!(marker, Data::Start(_) | Data::StartOnly(_)) {
            self.delayed.push(marker);
        } else {
            self.insert_delayed_markers();
            self.holding_push(marker);
        }
    }

    fn insert_delayed_markers(&mut self) {
        if self.delayed.is_empty() {
            return;
        }
        let delayed = std::mem::take(&mut self.delayed);
        for m in delayed {
            self.holding_push(m);
        }
    }

    /// `Stream.rewind(data)`: pops everything up to and including `data`,
    /// and returns only `data` to the source.
    pub fn rewind_data(&mut self, data: &Data) {
        loop {
            let Some(d) = self.holding_pop() else { return };
            if !d.same(data) {
                continue;
            }
            if let Data::Token(t) = &d {
                t.set_skipped(false);
            }
            if !d.is_marker() {
                self.source.unshift(d);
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
            self.delayed.clear();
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
            self.source.unshift(d);
        }
    }

    /// `Stream.commit()`.
    pub fn commit(&mut self) {
        if self.active_bookmarks > 0 {
            self.active_bookmarks -= 1;
        } else {
            debug_assert!(self.delayed.is_empty());
            while let Some(d) = self.pending.pop_front() {
                match d {
                    Data::StartOnly(mark) => self.dialects.start(mark),
                    Data::EndOnly(_) => self.dialects.end(),
                    d => {
                        if let Data::Token(t) = &d {
                            self.dialects.token(t);
                        }
                        self.downstream.push(d)
                    }
                }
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
        let b = self.grammars.behavior(g);
        let mut s = String::new();
        for d in self.since_bookmark() {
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
        self.pending.iter().rev().find_map(|d| d.as_token())
    }

    // -- holding target ---------------------------------------------------------

    fn holding_push(&mut self, data: Data) {
        let token = match &data {
            Data::Token(t) if !t.is_skipped() => Some(t.clone()),
            _ => None,
        };
        self.pending.push_back(data);
        if let Some(token) = token {
            if !self.notifications_in_progress && !self.observers.is_empty() {
                self.notifications_in_progress = true;
                for b in self.observers.clone() {
                    self.balancer_pushed(b, &token);
                }
                self.notifications_in_progress = false;
            }
        }
    }

    fn holding_pop(&mut self) -> Option<Data> {
        let last = self.pending.pop_back()?;
        if !self.notifications_in_progress && !self.observers.is_empty() {
            if let Data::Token(t) = &last {
                if !t.is_skipped() {
                    let t = t.clone();
                    self.notifications_in_progress = true;
                    for b in self.observers.clone() {
                        self.balancer_popping(b, &t);
                    }
                    self.notifications_in_progress = false;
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
        let ids: Vec<u64> = self.limiters.iter().map(|l| l.id).collect();
        for id in ids {
            let Some(idx) = self.limiters.iter().position(|l| l.id == id) else { continue };
            let (parser, head) = (self.limiters[idx].parser, self.limiters[idx].head.clone());
            self.bookmark();
            let hit = self.accepts_closure(parser, head);
            self.rewind();
            if hit {
                at_limit = true;
                if let Some(idx) = self.limiters.iter().position(|l| l.id == id) {
                    let l = self.limiters.remove(idx);
                    self.limiters.insert(0, l);
                }
                break;
            }
        }
        self.limits_enabled = true;
        at_limit
    }

    fn add_limiter(&mut self, parser: P) -> u64 {
        let id = self.next_limiter_id;
        self.next_limiter_id += 1;
        self.limiters.insert(0, Limiter { id, parser, head: self.head.clone() });
        id
    }

    fn remove_limiter(&mut self, id: u64) {
        if let Some(idx) = self.limiters.iter().position(|l| l.id == id) {
            self.limiters.remove(idx);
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
        let text = text.map(|t| gs.comparable_text(g, t));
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
            if let Some(t) = self.last_token() {
                let start = t.start().clone();
                if self.final_position.position_in_file < start.position_in_file {
                    self.final_position = start;
                    self.final_frame = self.head.clone();
                }
            }
        }
        accepted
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
                self.match_scoped(p, *grammar, *visibility, body.get())
            }
            Node::Future { body } => self.matches(body.get()),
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
                for &q in alts {
                    self.bookmark();
                    if self.accepts(q) {
                        self.commit();
                        return true;
                    }
                    self.rewind();
                }
                false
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
                self.bookmark();
                if self.accepts(*q) {
                    self.commit();
                } else {
                    self.rewind();
                }
                true
            }
            Node::Star(q) => {
                loop {
                    self.bookmark();
                    if !self.accepts(*q) {
                        self.rewind();
                        break;
                    }
                    self.commit();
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
                loop {
                    self.bookmark();
                    if !self.accepts(*q) {
                        self.rewind();
                        break;
                    }
                    self.commit();
                }
                true
            }
            Node::Not(q) => {
                self.bookmark();
                let accepted = !self.accepts(*q);
                self.rewind();
                accepted
            }
            Node::At(q) => {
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
            Node::Only { mark, body } => {
                self.bookmark();
                self.insert(Data::StartOnly(mark.clone()));
                if self.accepts(*body) {
                    // Starts are delayed until there is something to put in
                    // them: this one is still there if there was nothing.
                    // With %at, it is that nothing which gets marked.
                    let nothing = matches!(self.delayed.last(), Some(Data::StartOnly(m)) if Rc::ptr_eq(m, mark));
                    if nothing && !matches!(gs.node(*body), Node::At(_)) {
                        self.delayed.pop();
                    } else {
                        self.insert(Data::EndOnly(mark.clone()));
                    }
                    self.commit();
                    true
                } else {
                    self.rewind();
                    false
                }
            }
            Node::As { body, .. } => {
                let n = gs.node_name(p).expect("As nodes are named").clone();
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
                let balanced = self.find_balancer().map(|b| self.is_balanced(b)).unwrap_or(false);
                if balanced {
                    return false;
                }
                self.accepts(*q)
            }
            Node::NotNested(q) => {
                let balanced = self.find_balancer().map(|b| self.is_balanced(b)).unwrap_or(true);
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
                self.skip_all(*grammar);
                let kw = gs.grammar(*grammar).keyword;
                self.match_program_text(*grammar, kw, |gs, _, text| gs.comparable_eq(*grammar, text, word))
            }
            Node::Literal { grammar, text } => {
                self.skip_other(*grammar, Some(text));
                match self.forward() {
                    Some(Data::Token(t)) => {
                        gs.comparable_eq(*grammar, t.text(), text) || self.rest_of_literal(*grammar, t.text(), text)
                    }
                    _ => false,
                }
            }
            Node::Token { grammar, text } => {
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
                if &*keyword == NO_KEYWORD {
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

    fn match_scoped(&mut self, p: P, g: Gid, visibility: Visibility, body: P) -> bool {
        let n = self.grammars.node_name(p).expect("scoped nodes are named").clone();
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
        let goes_on = matches!(self.peek(), Some(Data::Token(t))
            if t.has_tag(crate::data::Tag::WORD) || t.has_tag(crate::data::Tag::NUMBER) || matches!(t.text(), "-" | "_"));
        seen == *text && !goes_on
    }

    fn get_keyword(&mut self, g: Gid) -> Rc<str> {
        let peek = self.peek();
        let key = peek.as_ref().map(|d| d.identity()).unwrap_or(DataKey::None);
        if let Some(k) = self.keyword_memo.get(&key) {
            return k.clone();
        }
        let kw = self.grammars.grammar(g).keyword;
        self.bookmark();
        let keyword: Rc<str> = if self.accepts(kw) {
            let text = self.program_text_from_bookmark(g);
            self.grammars.comparable_text(g, &text).into()
        } else {
            NO_KEYWORD.into()
        };
        self.rewind();
        if let Some(d) = peek {
            self.keyword_memo_keep.push(d);
        }
        self.keyword_memo.insert(key, keyword.clone());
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
        let b = alloc(
            &mut self.balancers,
            Balancer {
                grammar: g,
                pairs: pairs.to_vec(),
                head: self.head.clone(),
                pushed: Vec::new(),
                popped: Vec::new(),
                open: Vec::new(),
            },
        );
        // HoldingTarget.addObserver
        self.observers.push(b);
        if !self.notifications_in_progress {
            self.notifications_in_progress = true;
            let last = self.last_token().cloned().map(Data::Token);
            self.balancer_start(b, last);
            self.notifications_in_progress = false;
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
        }
        self.balancers[b] = None;
        accepted
    }

    fn bal(&self, b: usize) -> &Balancer {
        self.balancers[b].as_ref().unwrap()
    }

    fn bal_mut(&mut self, b: usize) -> &mut Balancer {
        self.balancers[b].as_mut().unwrap()
    }

    fn balancer_try_closing(&mut self, b: usize) -> bool {
        let bal = self.bal(b);
        let Some(&pair) = bal.open.last() else { return false };
        let (close, head) = (bal.pairs[pair].1, bal.head.clone());
        self.bookmark();
        let could_close = self.accepts_closure(close, head);
        self.rewind();
        could_close
    }

    fn balancer_try_opening(&mut self, b: usize, pair: usize) -> bool {
        let bal = self.bal(b);
        let (open, head) = (bal.pairs[pair].0, bal.head.clone());
        self.bookmark();
        let could_open = self.accepts_closure(open, head);
        self.rewind();
        could_open
    }

    fn balancer_detect(&mut self, b: usize, data: Option<Data>) {
        if self.balancer_try_closing(b) {
            let pair = *self.bal(b).open.last().unwrap();
            self.balancer_push(b, Match { data, kind: Kind::Close, pair });
        } else {
            for pair in 0..self.bal(b).pairs.len() {
                if self.balancer_try_opening(b, pair) {
                    self.balancer_push(b, Match { data, kind: Kind::Open, pair });
                    break;
                }
            }
        }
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
        let bal = self.bal_mut(b);
        while let Some(top) = bal.pushed.last() {
            if !same_opt(top.data.as_ref(), Some(&d)) {
                break;
            }
            let m = bal.pushed.pop().unwrap();
            match m.kind {
                Kind::Open => {
                    bal.open.pop();
                }
                Kind::Close => bal.open.push(m.pair),
            }
            bal.popped.push(m);
        }
    }

    fn balancer_recycle(&mut self, b: usize, d: &Data) {
        let bal = self.bal_mut(b);
        while let Some(top) = bal.popped.last() {
            if !same_opt(top.data.as_ref(), Some(d)) {
                break;
            }
            let m = bal.popped.pop().unwrap();
            match m.kind {
                Kind::Open => bal.open.push(m.pair),
                Kind::Close => {
                    bal.open.pop();
                }
            }
            bal.pushed.push(m);
        }
    }

    fn balancer_push(&mut self, b: usize, m: Match) {
        let bal = self.bal_mut(b);
        match m.kind {
            Kind::Open => bal.open.push(m.pair),
            Kind::Close => {
                let p = bal.open.pop();
                debug_assert_eq!(p, Some(m.pair));
            }
        }
        bal.pushed.push(m);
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
