//! Each place of a name in the grammar has an answer or is told as `form` (design/reads.md, "The
//! test over the grammar"): the walk goes from each statement down to each name, keeps the rules
//! on the way, and asks `by_place`.

use std::cell::RefCell;
use std::rc::Rc;
use std::collections::{BTreeMap, BTreeSet};

use std::path::Path;
use std::sync::Arc;

use cobaltite_core::grammar::{Expr, Visibility};
use cobaltite_core::trees::Tree;
use cobaltite_kg::loader::{GrammarDef, RuleDef};
use cobaltite_parser::{CobolParser, Dialect as Syntax, ParserConfig, SourceFormat};
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::{analyze, by_place, Access, Answer, Dialect, Directives, Model, Options, Place, Rules};

const GRAMMAR: &str = include_str!("../../cobaltite-grammars/kg/Cobol.kg");

/// The rules which the walk does not enter: a nested statement has its own walk, some are one word, and
/// functions and values of managed code have their names in kinds of name of their own. A
/// `managedExpression` is entered where a statement itself has it (COMPUTE of Micro Focus). The name
/// after LENGTH OF inside a literal is measured wherever the literal stands, and RDS-032 asks that
/// of each tree instead: walking each literal of the grammar makes the walk too big to be made.
const STOP_REFS: [&str; 19] = [
    "literal", "literalValue", "alphanumericLiteral", "integerLiteral", "numericLiteral", "figurativeConstant", "statement",
    "nestedStatement", "cobolWord", "word", "plainLiteral", "zero", "justAName", "managedExpression", "function",
    "functionWithoutKeyword", "anonymousMethod", "creation", "concatenation",
];
const LEFT_REFS: [&str; 13] = [
    "databaseStatement", "declareStatement", "identifiedByStatement", "selectStatement", "specialNameStatement",
    "somethingFollowingAStatement", "nestedCopyStatement", "searchWithoutStatement", "searchAllWithoutStatement",
    "execSQLStatement", "execCICSStatement", "execHTMLStatement", "execTextDataStatement",
];

/// The statements of `Cobol.kg`: the public rules which end in `Statement`, but for the ones which
/// are not COBOL statements of a program (design/reads.md).
fn is_statement(name: &str) -> bool {
    const LEFT: [&str; 6] =
        ["selectStatement", "specialNameStatement", "databaseStatement", "declareStatement", "identifiedByStatement", "compiler"];
    name.ends_with("Statement") && !LEFT.iter().any(|l| name.starts_with(l) || name == *l)
}

/// The rules whose body is a single `justAName`: each is a name of an item or none, by `names.tsv`.
fn just_a_name_rules(def: &GrammarDef) -> Vec<String> {
    def.rules.iter().filter(|r| matches!(&r.body, Expr::Ref(n) if n.as_ref() == "justAName")).map(|r| r.qualified.clone()).collect()
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Key {
    at: usize,
    rule: String,
    words: String,
    number: usize,
    kind: String,
}

impl Key {
    fn name(&self) -> String {
        let mut s = self.rule.clone();
        if !self.words.is_empty() {
            s.push(' ');
            s.push_str(&self.words);
        }
        s.push_str(&format!(" {} {}", self.number, self.kind));
        s
    }
}

#[derive(Clone, Debug)]
struct Way {
    statement: String,
    place: Place,
    key: Key,
    before: Arc<BTreeSet<u32>>,
    ats: String,
}

const F_FROM: u16 = 1 << 0;
const F_UPDATE: u16 = 1 << 1;
const F_REPLACING: u16 = 1 << 2;
const F_CONVERTING: u16 = 1 << 3;
const F_GIVING: u16 = 1 << 4;
const F_TO: u16 = 1 << 5;
const F_UP: u16 = 1 << 6;
const F_DOWN: u16 = 1 << 7;
const F_CORRESPONDING: u16 = 1 << 8;
const F_PROGRAM: u16 = 1 << 9;
const F_LENGTH: u16 = 1 << 10;
const F_CD: u16 = 1 << 11;
const F_ALONE: u16 = 1 << 12;

fn bits_to_facts(mut m: u16) -> BTreeSet<&'static str> {
    const ALL: [(&str, u16); 13] = [
        ("ALONE", F_ALONE),
        ("CD", F_CD),
        ("CONVERTING", F_CONVERTING),
        ("CORRESPONDING", F_CORRESPONDING),
        ("DOWN", F_DOWN),
        ("FROM", F_FROM),
        ("GIVING", F_GIVING),
        ("LENGTH", F_LENGTH),
        ("PROGRAM_ADDRESS", F_PROGRAM),
        ("REPLACING", F_REPLACING),
        ("TO", F_TO),
        ("UP", F_UP),
        ("UPDATE", F_UPDATE),
    ];
    let mut out = BTreeSet::new();
    for (n, b) in ALL {
        if m & b != 0 {
            out.insert(n);
            m &= !b;
        }
    }
    out
}

fn tag_bit(name: &str) -> u16 {
    match name {
        "giving" => F_GIVING,
        "to" => F_TO,
        "up" => F_UP,
        "down" => F_DOWN,
        "corresponding" => F_CORRESPONDING,
        "replacingPhrase" => F_REPLACING,
        "convertingPhrase" => F_CONVERTING,
        "updatePhrase" => F_UPDATE,
        _ => 0,
    }
}

/// The phrases of the walk, each with a number: the states keep the numbers. The walk is made once
/// and read by every test, so the table is one for all threads.
static PHRASES: std::sync::Mutex<(Vec<Vec<String>>, BTreeMap<Vec<String>, u32>)> = std::sync::Mutex::new((Vec::new(), BTreeMap::new()));

fn intern(words: Vec<String>) -> u32 {
    let mut p = PHRASES.lock().unwrap();
    if let Some(&n) = p.1.get(&words) {
        return n;
    }
    let n = p.0.len() as u32;
    p.0.push(words.clone());
    p.1.insert(words, n);
    n
}

fn phrase_of(n: u32) -> Vec<String> {
    PHRASES.lock().unwrap().0[n as usize].clone()
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct LState {
    words: Vec<String>,
    seen: BTreeSet<u32>,
    full: Vec<String>,
    run: Vec<String>,
    number: u8,
    facts: u16,
}

impl LState {
    fn new() -> LState {
        LState { words: Vec::new(), seen: BTreeSet::new(), full: Vec::new(), run: Vec::new(), number: 0, facts: 0 }
    }
    fn key(&self) -> (String, u8, u16) {
        let run2: Vec<String> = self.run.iter().rev().take(2).rev().cloned().collect();
        (run2.join(" "), self.number, self.facts)
    }
    fn keyword(&mut self, w: &str, local: &str) {
        let up = w.trim().to_uppercase();
        if !up.chars().any(|c| c.is_alphabetic()) {
            return;
        }
        for part in up.split_whitespace() {
            if self.number > 0 {
                self.run = vec![part.to_string()];
            } else {
                self.run.push(part.to_string());
                if self.run.len() > 2 {
                    self.run.remove(0);
                }
            }
            self.words.push(part.to_string());
            self.full.push(part.to_string());
            self.number = 0;
            self.facts |= match part {
                "FROM" => F_FROM,
                "UPDATE" => F_UPDATE,
                "REPLACING" => F_REPLACING,
                "CONVERTING" => F_CONVERTING,
                "PROGRAM" if local == "addressOf" => F_PROGRAM,
                _ => 0,
            };
        }
    }
    fn operand(&mut self) {
        if !self.full.is_empty() {
            let full = std::mem::take(&mut self.full);
            self.seen.insert(intern(full));
        }
        self.number = (self.number + 1).min(3);
    }
}

#[derive(Clone)]
enum Trans {
    Place { kind: String, key: Key, words: Vec<String>, seen: BTreeSet<u32>, number: usize, next: Option<String>, facts: u16, possible: u16, need: bool },
    Rule { name: String, qualified: Option<String>, tag: Option<Rc<Expr>>, at: usize, run: Vec<String>, words: Vec<String>, seen: BTreeSet<u32>, facts: u16, possible: u16, need: bool },
}

impl Trans {
    fn need(&self) -> bool {
        match self {
            Trans::Place { need, .. } | Trans::Rule { need, .. } => *need,
        }
    }
    fn words(&self) -> &Vec<String> {
        match self {
            Trans::Place { words, .. } | Trans::Rule { words, .. } => words,
        }
    }
    fn id(&self) -> String {
        match self {
            Trans::Place { kind, key, number, next, facts, possible, .. } => format!("{}|P|{kind}|{}|{}|{number}|{:?}|{facts}|{possible}", self.need(), key.at, key.name(), next),
            Trans::Rule { name, qualified, tag, at, run, words, facts, possible, .. } => {
                let t = tag.as_ref().map_or(0, |e| Rc::as_ptr(e) as usize);
                format!("{}|R|{name}|{}|{t}|{facts}|{possible}|{at}|{}|{}", self.need(), qualified.as_deref().unwrap_or(""), words.join(" "), run.join(" "))
            }
        }
    }
}

type LSet = BTreeMap<(String, u8, u16), LState>;

/// A place of a statement, as the model counts them: not a name within another kind of name or
/// within an expression, and not the formal parameter of a prototype (design/reads.md).
/// The walk stops at the first kind of name on a way, so the parts of a name are not places of their
/// own. A formal parameter and a bare word are no names of items.
fn place_in_scope(rules: &[String], kind: &str) -> bool {
    kind != "justAName"
        && !(rules.len() >= 2 && rules[rules.len() - 2] == "formalParameter")
        && !rules[1..rules.len().saturating_sub(1)].iter().any(|r| cobaltite_semantics::is_name_kind(r))
}


fn insert_state(set: &mut LSet, mut st: LState) {
    let k = st.key();
    match set.get_mut(&k) {
        Some(old) if old.words.len() <= st.words.len() => {
            old.seen.extend(st.seen);
        }
        Some(old) => {
            st.seen.extend(old.seen.iter().cloned());
            *old = st;
        }
        None => {
            set.insert(k, st);
        }
    }
}

struct Walker<'a> {
    rules: BTreeMap<String, &'a RuleDef>,
    kinds: BTreeSet<String>,
    parents: BTreeMap<String, String>,
    can_place: BTreeSet<String>,
    masks: BTreeMap<String, BTreeSet<u16>>,
    memo: RefCell<BTreeMap<String, Rc<Vec<Rc<Trans>>>>>,
}

impl<'a> Walker<'a> {
    fn new(def: &'a GrammarDef, items: &BTreeSet<String>) -> Walker<'a> {
        let mut rules: BTreeMap<String, &'a RuleDef> = BTreeMap::new();
        let mut parents = BTreeMap::new();
        for r in &def.rules {
            if let Some((parent, _)) = r.qualified.rsplit_once('$') {
                parents.insert(r.qualified.clone(), parent.to_string());
            }
            rules.insert(r.qualified.clone(), r);
        }
        let mut kinds: BTreeSet<String> = cobaltite_semantics::NAME_KINDS.iter().map(|s| s.to_string()).collect();
        kinds.extend(items.iter().cloned());
        let mut w = Walker { rules, kinds, parents, can_place: BTreeSet::new(), masks: BTreeMap::new(), memo: RefCell::new(BTreeMap::new()) };
        let mut can = BTreeSet::new();
        loop {
            let mut changed = false;
            for (q, r) in &w.rules {
                if !can.contains(q) && w.expr_has_place(&r.body, &can, q) {
                    can.insert(q.clone());
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        w.can_place = can;
        for q in w.rules.keys() {
            w.masks.insert(q.clone(), BTreeSet::from([0u16]));
        }
        loop {
            let mut changed = false;
            let keys: Vec<String> = w.rules.keys().cloned().collect();
            for q in keys {
                let r = w.rules[&q];
                let local = r.name.clone();
                let new = w.masks_of(&r.body, q.as_str(), &local, 0);
                let old = w.masks.get(&q).cloned().unwrap_or_default();
                if new != old {
                    w.masks.insert(q, new);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        w
    }

    fn expr_has_place(&self, e: &Expr, can: &BTreeSet<String>, scope: &str) -> bool {
        match e {
            Expr::Ref(n) => {
                let n = n.as_ref();
                if self.kinds.contains(n) {
                    return true;
                }
                if STOP_REFS.contains(&n) || LEFT_REFS.contains(&n) {
                    return false;
                }
                can.contains(n) || self.find(scope, n).is_some_and(|r| can.contains(&r.qualified))
            }
            Expr::Ext(_, _) | Expr::Any | Expr::Eof | Expr::Todo | Expr::Native(_, _) | Expr::Ranged(_, _) | Expr::Tagged(_)
            | Expr::Keyword(_) | Expr::Literal(_) | Expr::Token(_) | Expr::Number(_) | Expr::Not(_) | Expr::At(_) | Expr::SkipTo(_) => false,
            Expr::Seq(v) | Expr::Choice(v) | Expr::Permuted(v) => v.iter().any(|x| self.expr_has_place(x, can, scope)),
            Expr::Dispatched(v) => v.iter().any(|(_, x)| self.expr_has_place(x, can, scope)),
            Expr::Optional(b)
            | Expr::Star(b)
            | Expr::Plus(b)
            | Expr::Marked(_, b)
            | Expr::WithOption(_, b)
            | Expr::Nested(b)
            | Expr::NotNested(b)
            | Expr::NotEmpty(b)
            | Expr::NotAKeyword(b)
            | Expr::TestForCase(_, _, b)
            | Expr::Scoped { body: b, .. }
            | Expr::As(_, b) => self.expr_has_place(b, can, scope),
            Expr::Tree(_, _, b) => b.as_deref().is_some_and(|x| self.expr_has_place(x, can, scope)),
            Expr::Limited(t, l) | Expr::UpTo(t, l) => self.expr_has_place(t, can, scope) || self.expr_has_place(l, can, scope),
            Expr::Balancing(pairs, t) => {
                self.expr_has_place(t, can, scope) || pairs.iter().any(|(a, b)| self.expr_has_place(a, can, scope) || self.expr_has_place(b, can, scope))
            }
            Expr::Helper(n) => self.find(scope, n).is_some_and(|r| self.expr_has_place(&r.body, can, &r.qualified)),
        }
    }

    fn find(&self, from: &str, name: &str) -> Option<&'a RuleDef> {
        let mut scope = Some(from.to_string());
        while let Some(s) = scope {
            let cand = format!("{s}${name}");
            if let Some(r) = self.rules.get(&cand) {
                return Some(*r);
            }
            scope = self.parents.get(&s).cloned();
        }
        self.rules.get(name).copied()
    }

    fn masks_of(&self, e: &Expr, scope: &str, local: &str, depth: usize) -> BTreeSet<u16> {
        if depth > 24 {
            return BTreeSet::from([0]);
        }
        fn combine(a: &BTreeSet<u16>, b: &BTreeSet<u16>) -> BTreeSet<u16> {
            let mut out = BTreeSet::new();
            for x in a {
                for y in b {
                    out.insert(x | y);
                }
            }
            out
        }
        match e {
            Expr::Keyword(w) | Expr::Literal(w) => {
                let mut s = LState::new();
                if w.chars().any(|c| c.is_alphabetic()) {
                    s.keyword(w, local);
                }
                BTreeSet::from([s.facts])
            }
            Expr::As(name, body) => {
                let b = self.masks_of(body, scope, local, depth + 1);
                let logic = tag_bit(name);
                if logic != 0 {
                    b.iter().map(|x| x | logic).collect()
                } else {
                    b
                }
            }
            Expr::Tree(_, name, body) => match body {
                Some(bd) => {
                    let b = self.masks_of(bd, scope, local, depth + 1);
                    let logic = tag_bit(name);
                    if logic != 0 {
                        b.iter().map(|x| x | logic).collect()
                    } else {
                        b
                    }
                }
                None => BTreeSet::from([0]),
            },
            Expr::Ref(n) => {
                let n = n.as_ref();
                if self.kinds.contains(n) || STOP_REFS.contains(&n) || LEFT_REFS.contains(&n) {
                    return BTreeSet::from([0]);
                }
                if n == "cdName" {
                    return BTreeSet::from([F_CD]);
                }
                if let Some(m) = self.masks.get(n) {
                    return m.clone();
                }
                if let Some(r) = self.find(scope, n) {
                    if let Some(m) = self.masks.get(&r.qualified) {
                        return m.clone();
                    }
                }
                BTreeSet::from([0])
            }
            Expr::Seq(v) => {
                let mut acc = BTreeSet::from([0u16]);
                for x in v {
                    let m = self.masks_of(x, scope, local, depth + 1);
                    acc = combine(&acc, &m);
                }
                acc
            }
            Expr::Choice(v) | Expr::Permuted(v) => {
                let mut acc = BTreeSet::new();
                for x in v {
                    acc.extend(self.masks_of(x, scope, local, depth + 1));
                }
                if acc.len() > 32 {
                    acc = acc.into_iter().take(32).collect();
                }
                acc
            }
            Expr::Dispatched(v) => {
                let mut acc = BTreeSet::new();
                for (_, x) in v {
                    acc.extend(self.masks_of(x, scope, local, depth + 1));
                }
                if acc.len() > 32 {
                    acc = acc.into_iter().take(32).collect();
                }
                acc
            }
            Expr::Optional(b) | Expr::Star(b) => {
                let mut acc = self.masks_of(b, scope, local, depth + 1);
                acc.insert(0);
                acc
            }
            Expr::Plus(b)
            | Expr::Marked(_, b)
            | Expr::WithOption(_, b)
            | Expr::Nested(b)
            | Expr::NotNested(b)
            | Expr::NotEmpty(b)
            | Expr::NotAKeyword(b)
            | Expr::TestForCase(_, _, b)
            | Expr::Scoped { body: b, .. } => self.masks_of(b, scope, local, depth + 1),
            Expr::Limited(t, _) | Expr::UpTo(t, _) | Expr::Balancing(_, t) => self.masks_of(t, scope, local, depth + 1),
            Expr::Helper(n) => self.find(local, n).map_or(BTreeSet::from([0]), |r| self.masks_of(&r.body, &r.qualified, &r.name, depth + 1)),
            _ => BTreeSet::from([0]),
        }
    }

    fn first_keyword(&self, e: &Expr, scope: &str, _local: &str) -> Option<String> {
        let mut cur = e;
        for _ in 0..24 {
            match cur {
                Expr::Keyword(w) => return Some(w.trim().to_uppercase()),
                Expr::Seq(parts) => cur = parts.first()?,
                Expr::Choice(alts) | Expr::Permuted(alts) => cur = alts.first()?,
                Expr::Optional(b)
                | Expr::Star(b)
                | Expr::Plus(b)
                | Expr::Marked(_, b)
                | Expr::WithOption(_, b)
                | Expr::NotAKeyword(b)
                | Expr::TestForCase(_, _, b) => cur = b,
                Expr::As(_, b) | Expr::Tree(_, _, Some(b)) => cur = b,
                Expr::Ref(name) => cur = &self.find(scope, name.as_ref())?.body,
                _ => return None,
            }
        }
        None
    }

    fn walk_set(&self, e: &Expr, qualified: &str, local: &str, states: LSet, out: &mut Vec<Rc<Trans>>, depth: usize) -> LSet {
        if depth > 24 || states.is_empty() {
            return states;
        }
        match e {
            Expr::Keyword(w) => {
                let mut res = LSet::new();
                for (_, mut s) in states {
                    s.keyword(w, local);
                    insert_state(&mut res, s);
                }
                res
            }
            Expr::Literal(w) if w.chars().any(|c| c.is_alphabetic()) => {
                let mut res = LSet::new();
                for (_, mut s) in states {
                    s.keyword(w, local);
                    insert_state(&mut res, s);
                }
                res
            }
            Expr::Literal(_) => states,
            Expr::Token(_) | Expr::Number(_) => {
                let mut res = LSet::new();
                for (_, mut s) in states {
                    s.operand();
                    insert_state(&mut res, s);
                }
                res
            }
            Expr::Seq(parts) => {
                let mut st = states;
                for (i, part) in parts.iter().enumerate() {
                    let next_kw = parts.get(i + 1).and_then(|p| self.first_keyword(p, qualified, local));
                    let mut suffix_union = 0u16;
                    for rest in &parts[i + 1..] {
                        for m in self.masks_of(rest, qualified, local, 0) {
                            suffix_union |= m;
                        }
                    }
                    let need = parts[i + 1..].iter().any(|rest| {
                        let m = self.masks_of(rest, qualified, local, 0);
                        !m.is_empty() && m.iter().all(|m| m & (F_TO | F_UP | F_DOWN) != 0)
                    });
                    let start = out.len();
                    st = self.walk_set(part, qualified, local, st, out, depth + 1);
                    for t in out[start..].iter_mut() {
                        let changed = match t.as_ref() {
                            Trans::Place { possible, next, .. } => {
                                (possible | suffix_union) != *possible || (next_kw.is_some() && next.is_none())
                            }
                            Trans::Rule { possible, .. } => (possible | suffix_union) != *possible,
                        };
                        if need && !t.need() {
                            let mut c = (**t).clone();
                            match &mut c {
                                Trans::Place { need, .. } | Trans::Rule { need, .. } => *need = true,
                            }
                            *t = Rc::new(c);
                        }
                        if changed {
                            let mut c = (**t).clone();
                            match &mut c {
                                Trans::Place { possible, next, .. } => {
                                    *possible |= suffix_union;
                                    if let Some(kw) = &next_kw {
                                        if next.is_none() {
                                            *next = Some(kw.clone());
                                        }
                                    }
                                }
                                Trans::Rule { possible, .. } => *possible |= suffix_union,
                            }
                            *t = Rc::new(c);
                        }
                    }
                }
                st
            }
            Expr::Permuted(alts) => {
                let mut all = states;
                for _ in 0..2 {
                    let from = all.clone();
                    for a in alts {
                        for (_, s) in self.walk_set(a, qualified, local, from.clone(), out, depth + 1) {
                            insert_state(&mut all, s);
                        }
                    }
                }
                all
            }
            Expr::Choice(alts) => {
                let mut res = LSet::new();
                for a in alts {
                    let r = self.walk_set(a, qualified, local, states.clone(), out, depth + 1);
                    for (_, s) in r {
                        insert_state(&mut res, s);
                    }
                }
                res
            }
            Expr::Optional(b) => {
                let mut res = states.clone();
                let r = self.walk_set(b, qualified, local, states, out, depth + 1);
                for (_, s) in r {
                    insert_state(&mut res, s);
                }
                res
            }
            Expr::Star(b) | Expr::Plus(b) => {
                let mut all = if matches!(e, Expr::Star(_)) { states.clone() } else { LSet::new() };
                let mut frontier = self.walk_set(b, qualified, local, states, out, depth + 1);
                for (_, s) in frontier.clone() {
                    insert_state(&mut all, s);
                }
                for _ in 0..6 {
                    if frontier.is_empty() {
                        break;
                    }
                    let next = self.walk_set(b, qualified, local, frontier.clone(), out, depth + 1);
                    let mut new_state = false;
                    for (k, s) in next.clone() {
                        if all.get(&k).is_none_or(|a| !s.seen.is_subset(&a.seen)) {
                            new_state = true;
                        }
                        insert_state(&mut all, s);
                    }
                    if !new_state {
                        break;
                    }
                    frontier = next;
                }
                all
            }
            Expr::Not(_) | Expr::At(_) | Expr::SkipTo(_) => states,
            Expr::WithOption(_, b)
            | Expr::Marked(_, b)
            | Expr::Nested(b)
            | Expr::NotNested(b)
            | Expr::NotEmpty(b)
            | Expr::NotAKeyword(b)
            | Expr::TestForCase(_, _, b)
            | Expr::Scoped { body: b, .. } => self.walk_set(b, qualified, local, states, out, depth + 1),
            Expr::Limited(t, _) | Expr::UpTo(t, _) | Expr::Balancing(_, t) => self.walk_set(t, qualified, local, states, out, depth + 1),
            Expr::Dispatched(entries) => {
                let mut res = LSet::new();
                for (_, b) in entries {
                    let r = self.walk_set(b, qualified, local, states.clone(), out, depth + 1);
                    for (_, s) in r {
                        insert_state(&mut res, s);
                    }
                }
                res
            }
            // The tagged forms of managed code (AWAIT, RUN, METHOD) are not entered either.
            Expr::As(_, _) if local == "managedExpression" => self.emit_operand(states),
            Expr::As(name, body) => self.emit_rule(name.as_ptr() as usize, name, None, Some(Rc::new(body.as_ref().clone())), qualified, states, out),
            Expr::Tree(_, name, body) => match body {
                Some(b) => self.emit_rule(name.as_ptr() as usize, name, None, Some(Rc::new(b.as_ref().clone())), qualified, states, out),
                None => {
                    let mut res = LSet::new();
                    for (_, mut s) in states {
                        s.operand();
                        insert_state(&mut res, s);
                    }
                    res
                }
            },
            Expr::Ref(name) => self.ref_set(name, qualified, local, states, out, depth),
            Expr::Ext(_, name) => self.ref_set(name, qualified, local, states, out, depth),
            Expr::Helper(name) => match self.find(qualified, name) {
                Some(r) => self.walk_set(&r.body, &r.qualified, local, states, out, depth + 1),
                None => states,
            },
            Expr::Any | Expr::Eof | Expr::Todo | Expr::Native(_, _) | Expr::Ranged(_, _) | Expr::Tagged(_) => states,
        }
    }

    fn emit_rule(&self, at: usize, name: &str, qualified: Option<&str>, tag: Option<Rc<Expr>>, _qualified_context: &str, states: LSet, out: &mut Vec<Rc<Trans>>) -> LSet {
        let child_enabled = qualified.is_some_and(|q| self.can_place.contains(q)) || tag.is_some();
        let mut res = LSet::new();
        for (_, mut s) in states {
            if child_enabled {
                out.push(Rc::new(Trans::Rule {
                    name: name.to_string(),
                    qualified: qualified.map(String::from),
                    tag: tag.clone(),
                    at,
                    run: s.run.clone(),
                    words: s.words.clone(),
                    seen: s.seen.clone(),
                    facts: s.facts,
                    possible: 0,
                    need: false,
                }));
            }
            s.operand();
            s.facts |= tag_bit(name) & !(F_TO | F_UP | F_DOWN);
            insert_state(&mut res, s);
        }
        res
    }

    fn ref_set(&self, name: &str, qualified: &str, local: &str, states: LSet, out: &mut Vec<Rc<Trans>>, depth: usize) -> LSet {
        if self.kinds.contains(name) {
            let mut res = LSet::new();
            for (_, s) in states {
                let mut o = s;
                let before = o.seen.clone();
                o.operand();
                let number = o.number as usize;
                let run2: Vec<String> = o.run.iter().rev().take(2).rev().cloned().collect();
                let key = Key { at: name.as_ptr() as usize, rule: local.to_string(), words: run2.join(" "), number, kind: name.to_string() };
                out.push(Rc::new(Trans::Place {
                    kind: name.to_string(),
                    key,
                    words: o.words.clone(),
                    seen: before.clone(),
                    number,
                    next: None,
                    facts: o.facts,
                    possible: 0,
                    need: false,
                }));
                insert_state(&mut res, o);
            }
            return res;
        }
        if name == "cdName" {
            let mut res = LSet::new();
            for (_, mut s) in states {
                s.facts |= F_CD;
                s.operand();
                insert_state(&mut res, s);
            }
            return res;
        }
        if LEFT_REFS.contains(&name) || STOP_REFS.contains(&name) && !(name == "managedExpression" && local.ends_with("Statement")) {
            let mut res = LSet::new();
            for (_, mut s) in states {
                s.operand();
                insert_state(&mut res, s);
            }
            return res;
        }
        let Some(rule) = self.find(qualified, name) else {
            let mut res = LSet::new();
            for (_, mut s) in states {
                s.operand();
                insert_state(&mut res, s);
            }
            return res;
        };
        // Of a `managedExpression` which a statement has, only the names which it has itself: the
        // forms of managed code inside of it are not walked from there.
        if local == "managedExpression" && rule.visibility == Visibility::Public {
            return self.emit_operand(states);
        }
        if matches!(&rule.body, Expr::Ref(b) if b.as_ref() == "justAName") {
            return self.emit_operand(states);
        }
        // A rule without a node of its own is walked also with no place in it: its words are words of
        // the phrase (ROUNDED, METHOD).
        if !self.can_place.contains(&rule.qualified) && rule.visibility == Visibility::Public {
            return self.emit_operand(states);
        }
        match rule.visibility {
            Visibility::Public => self.emit_rule(name.as_ptr() as usize, &rule.name, Some(&rule.qualified), None, qualified, states, out),
            Visibility::Private | Visibility::Hiding => self.walk_set(&rule.body, &rule.qualified, local, states, out, depth + 1),
        }
    }

    fn emit_operand(&self, states: LSet) -> LSet {
        let mut res = LSet::new();
        for (_, mut s) in states {
            s.operand();
            insert_state(&mut res, s);
        }
        res
    }

    fn level(&self, key: &str, body: &Expr, qualified: &str, local: &str) -> Rc<Vec<Rc<Trans>>> {
        let found = { self.memo.borrow().get(key).cloned() };
        if let Some(v) = found {
            return v;
        }
        let mut states = LSet::new();
        insert_state(&mut states, LState::new());
        let mut trans: Vec<Rc<Trans>> = Vec::new();
        let _ = self.walk_set(body, qualified, local, states, &mut trans, 0);
        Self::dedupe_trans(&mut trans);
        let rc = Rc::new(trans);
        self.memo.borrow_mut().insert(key.to_string(), rc.clone());
        rc
    }

    fn dedupe_trans(trans: &mut Vec<Rc<Trans>>) {
        if trans.len() <= 1 {
            return;
        }
        let mut map: BTreeMap<String, Rc<Trans>> = BTreeMap::new();
        for t in trans.drain(..) {
            let id = t.id();
            match map.get(&id) {
                Some(old) => {
                    let short = if t.words().len() < old.words().len() { &t } else { old };
                    let mut c = (**short).clone();
                    let other = if t.words().len() < old.words().len() { old } else { &t };
                    match (&mut c, other.as_ref()) {
                        (Trans::Place { seen, .. }, Trans::Place { seen: more, .. }) => {
                            seen.extend(more.iter().cloned());
                        }
                        (Trans::Rule { seen, .. }, Trans::Rule { seen: more, .. }) => seen.extend(more.iter().cloned()),
                        _ => unreachable!(),
                    }
                    map.insert(id, Rc::new(c));
                }
                None => {
                    map.insert(id, t);
                }
            }
        }
        trans.extend(map.into_values());
    }

    fn ways_in(&self, start: &RuleDef, statement: &str, out: &mut Vec<Way>) {
        let mut chain = vec![start.name.clone()];
        let mut seen = vec![start.qualified.clone()];
        let level = self.level(&format!("rule|{}", start.qualified), &start.body, &start.qualified, &start.name);
        if std::env::var_os("T1268_PROGRESS").is_some() {
            eprintln!("  level {} trans={}", start.qualified, level.len());
        }
        let mut done = Vec::new();
        let mut visited: BTreeSet<String> = BTreeSet::new();
        self.dfs_levels(&level, &mut chain, &[], &BTreeSet::new(), &[], "", false, 0, 0, statement, &mut seen, &mut done, &mut visited, 0);
        if std::env::var_os("T1268_PROGRESS").is_some() {
            eprintln!("  dfs {} done={}", start.qualified, done.len());
        }
        let mut seen_ids: BTreeSet<(String, String, String, String)> = BTreeSet::new();
        for w in done {
            let id = (w.statement.clone(), format!("{} {} {}", path_of(&w), w.key.name(), w.ats), w.place.facts.iter().copied().collect::<Vec<_>>().join(","), w.place.words.join(" "));
            if seen_ids.insert(id) {
                out.push(w);
            }
        }
    }

    fn dfs_levels(&self, level: &[Rc<Trans>], chain: &mut Vec<String>, outer: &[String], outer_seen: &BTreeSet<u32>, outer_run: &[String], outer_at: &str, outer_need: bool, inherited: u16, inherited_possible: u16, statement: &str, seen: &mut Vec<String>, out: &mut Vec<Way>, visited: &mut BTreeSet<String>, depth: usize) {
        if depth > 8 {
            return;
        }
        {
            for t in level.iter() {
                match t.as_ref() {
                    Trans::Place { kind, key, words, seen: before, number, next, facts, possible, need } => {
                        let base = inherited | *facts;
                        let poss = inherited_possible | *possible;
                        let mut variants = vec![base];
                        if statement == "enterStatement" && kind == "arithmeticExpression" {
                            variants.push(base | F_ALONE);
                        }
                        let may: Vec<u16> = (0..12u16).map(|b| 1u16 << b).filter(|&bit| poss & bit != 0 && base & bit == 0).collect();
                        for (i, &bit) in may.iter().enumerate() {
                            variants.push(base | bit);
                            variants.extend(may[i + 1..].iter().map(|other| base | bit | other));
                        }
                        let mut rules = chain.clone();
                        rules.push(kind.clone());
                        if !place_in_scope(&rules, kind) {
                            continue;
                        }
                        let all: Vec<&str> = outer.iter().chain(words).map(String::as_str).collect();
                        let measured = matches!(all.as_slice(), [.., "LENGTH" | "BYTE-LENGTH"] | [.., "LENGTH" | "BYTE-LENGTH", "OF" | "IN"]);
                        if measured && *number == 1 && kind == "identifier" {
                            for v in variants.iter_mut() {
                                *v |= F_LENGTH;
                            }
                        }
                        if outer_need || *need {
                            variants.retain(|v| v & (F_TO | F_UP | F_DOWN) != 0);
                        }
                        let before: Arc<BTreeSet<u32>> = Arc::new(outer_seen.union(before).cloned().collect());
                        for v in variants {
                            out.push(Way {
                                statement: statement.to_string(),
                                place: Place { rules: rules.clone(), words: outer.iter().chain(words).cloned().collect(), phrase: if key.words.is_empty() { outer_run.to_vec() } else { key.words.split_whitespace().map(String::from).collect() }, number: *number, next: next.clone(), facts: bits_to_facts(v), mark: None },
                                key: key.clone(),
                                before: before.clone(),
                                ats: format!("{outer_at}/{}", key.at),
                            });
                        }
                    }
                    Trans::Rule { name, qualified, tag, at, run, words, seen: before, facts, possible, need } => {
                        let below: Vec<String> = outer.iter().chain(words).cloned().collect();
                        let below_seen: BTreeSet<u32> = outer_seen.union(before).cloned().collect();
                        let below_run: Vec<String> = if run.is_empty() { outer_run.to_vec() } else { run.clone() };
                        let below_at = format!("{outer_at}/{at}");
                        let mut f = inherited | *facts;
                        if qualified.is_some() {
                            f |= tag_bit(name) & !(F_TO | F_UP | F_DOWN);
                        }
                        let mut p = inherited_possible | *possible;
                        let tag_id = tag.as_ref().map_or(0, |e| Rc::as_ptr(e) as usize);
                        let vkey = format!("{below_at}|{below_run:?}|{outer_need}|{need}|{chain:?}|{below:?}|{name}|{tag_id}|{}|{f}|{p}", qualified.as_deref().unwrap_or(""));
                        if !visited.insert(vkey) {
                            continue;
                        }
                        chain.push(name.clone());
                        if let Some(q) = qualified {
                            if !seen.contains(q) {
                                if let Some(rule) = self.rules.get(q) {
                                    seen.push(q.clone());
                                    let lv = self.level(&format!("rule|{q}"), &rule.body, q, &rule.name);
                                    self.dfs_levels(&lv, chain, &below, &below_seen, &below_run, &below_at, outer_need || *need, f, p, statement, seen, out, visited, depth + 1);
                                    seen.pop();
                                }
                            }
                        } else if let Some(rx) = tag {
                            f |= tag_bit(name);
                            p |= tag_bit(name);
                            let key = format!("tag|{name}|{:p}", Rc::as_ptr(rx));
                            if !seen.contains(&key) {
                                seen.push(key.clone());
                                let lv = self.level(&key, rx.as_ref(), "", name);
                                self.dfs_levels(&lv, chain, &below, &below_seen, &below_run, &below_at, outer_need || *need, f, p, statement, seen, out, visited, depth + 1);
                                seen.pop();
                            }
                        }
                        chain.pop();
                    }
                }
            }
        }
    }
}

fn statement_ways(def: &GrammarDef, items: &BTreeSet<String>, filter: impl Fn(&str) -> bool) -> Vec<Way> {
    let w = Walker::new(def, items);
    let mut ways = Vec::new();
    for rule in def.rules.iter().filter(|r| !r.qualified.contains('$') && is_statement(&r.qualified) && r.visibility == Visibility::Public && filter(&r.qualified)) {
        if std::env::var_os("T1268_PROGRESS").is_some() {
            eprintln!("walking {}", rule.qualified);
        }
        w.ways_in(rule, &rule.name, &mut ways);
    }
    ways
}


// -- the files of the test ---------------------------------------------------

const FORMS: &str = include_str!("forms/forms.tsv");
const OPEN: &str = include_str!("forms/open-places.tsv");
const ANSWERS: &str = include_str!("forms/answers.tsv");
const NAMES: &str = include_str!("forms/names.tsv");
const UNSHOWN: &str = include_str!("forms/unshown.tsv");
const FACTS_DIFFER: &str = include_str!("forms/facts-differ.tsv");

fn rows(text: &'static str, cols: usize) -> Vec<Vec<&'static str>> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let r: Vec<&str> = l.split('\t').collect();
            assert_eq!(r.len(), cols, "{l}");
            r
        })
        .collect()
}

fn items_from_names() -> BTreeSet<String> {
    rows(NAMES, 3).into_iter().filter(|r| r[1] == "item").map(|r| r[0].to_string()).collect()
}

fn kinds() -> BTreeSet<String> {
    let mut k: BTreeSet<String> = cobaltite_semantics::NAME_KINDS.iter().map(|s| s.to_string()).collect();
    k.extend(items_from_names());
    k
}

const TEMPLATE: &str = r#"IDENTIFICATION DIVISION.
PROGRAM-ID. %s.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
SELECT F1 ASSIGN TO "f1" ORGANIZATION SEQUENTIAL FILE STATUS FS1.
SELECT F2 ASSIGN TO "f2" ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K2 ALTERNATE RECORD KEY A2 WITH DUPLICATES FILE STATUS FS2.
SELECT F3 ASSIGN TO "f3" ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY RK3 FILE STATUS FS3.
SELECT F4 ASSIGN TO "f4" ORGANIZATION SEQUENTIAL.
SELECT S1 ASSIGN TO "s1".
SELECT S2 ASSIGN TO "s2".
DATA DIVISION.
FILE SECTION.
FD F1.
01 R1. 05 R1A PIC X(4). 05 R1B PIC X(4).
FD F2.
01 R2. 05 K2 PIC X(4). 05 A2 PIC X(4). 05 D2 PIC X(4).
FD F3.
01 R3. 05 R3A PIC X(4).
FD F4 RECORD VARYING FROM 1 TO 9 DEPENDING ON L4 LINAGE IS LN4 LINES.
01 R4 PIC X(9).
SD S1.
01 SR1. 05 SK1 PIC X(4). 05 SD1 PIC X(4).
SD S2 RECORD VARYING FROM 1 TO 9 DEPENDING ON LS2.
01 SR2. 05 SK2 PIC X(4). 05 FILLER PIC X(5).
WORKING-STORAGE SECTION.
01 FS1 PIC XX. 01 FS2 PIC XX. 01 FS3 PIC XX. 01 RK3 PIC 9(4). 01 L4 PIC 9(4). 01 LN4 PIC 9(4). 01 LS2 PIC 9(4).
01 A PIC X(4) VALUE "AAAA". 01 B PIC X(4) VALUE "BBBB". 01 C PIC X(4) VALUE "CCCC". 01 D PIC X(4) VALUE "DDDD".
01 N PIC 9(4) VALUE 1. 01 M PIC 9(4) VALUE 2. 01 O PIC 9(4) VALUE 3. 01 Q PIC 9(4) VALUE 4. 01 I PIC 9(4) VALUE 1. 01 J PIC 9(4) VALUE 1.
01 G1. 05 X PIC X(4). 05 Y PIC X(4). 01 G2. 05 X PIC X(4). 05 Z PIC X(4).
01 TG. 05 T PIC X(4) OCCURS 5 INDEXED BY IX.
01 UG. 05 U PIC X(4) OCCURS 5.
01 KG. 05 KT OCCURS 5 ASCENDING KEY KK INDEXED BY KX. 10 KK PIC X(4). 10 KV PIC X(4).
01 NV PIC 9(4) VALUE 2.
01 VG. 05 V PIC X(4) OCCURS 1 TO 5 DEPENDING ON NV.
01 WG. 05 NW PIC 9(4) VALUE 2. 05 W PIC X(4) OCCURS 1 TO 5 DEPENDING ON NW.
01 RD PIC X(4). 01 RDN REDEFINES RD PIC 9(4).
01 BG PIC X(99). 01 DOCU PIC X(99).
01 P1 POINTER. 01 P2 POINTER.
01 SW PIC X. 88 SW-ON VALUE "Y".
%sLINKAGE SECTION.
01 L1 PIC X(4). 01 L2 PIC X(4).
%sPROCEDURE DIVISION%s.
MAIN-P.
%s
.
END-P.
STOP RUN.
Q-P.
EXIT.
"#;

fn program_for(name: &str, items: &str, statement: &str) -> String {
    let extra = if items.trim().is_empty() || items.trim() == "-" { String::new() } else { format!("{}\n", items.replace("; ", "\n")) };
    let mut cd = String::new();
    if statement.contains("CDI") || statement.contains("CDO") || statement.contains("CDX") {
        cd.push_str("COMMUNICATION SECTION.\nCD CDI FOR INPUT.\nCD CDO FOR OUTPUT.\nCD CDX FOR I-O.\n");
    }
    let mut text = TEMPLATE.to_string();
    let mut proc_extra = String::new();
    if statement.contains("Q-S") {
        proc_extra.push_str("\nQ-S SECTION.\nQ-T.\nEXIT.\n");
    }
    text = text.replacen("%s", name, 1);
    text = text.replacen("%s", &extra, 1);
    text = text.replacen("%s", &cd, 1);
    text = text.replacen("%s", "", 1);
    text = text.replacen("%s", statement, 1);
    if !proc_extra.is_empty() {
        text.push_str(&proc_extra);
    }
    text
}

struct Setup {
    parser: CobolParser,
    options: Options,
}

fn setup(spec: &str) -> Setup {
    let mut parts = spec.split('+');
    let base = parts.next().unwrap();
    let extras: Vec<String> = parts.map(str::to_string).collect();
    let (dialect, syntax_name): (Dialect, Option<String>) = match base {
        "MF" => (Dialect::MicroFocus, None),
        "IBM" => (Dialect::Ibm, None),
        "GC" => (Dialect::GnuCobol, None),
        "RM" => (Dialect::Rm, None),
        "FUJITSU" => (Dialect::Fujitsu, None),
        "HITACHI" => (Dialect::Hitachi, None),
        "ACU" | "ILE" | "TANDEM" => (Dialect::MicroFocus, Some(base.to_string())),
        "ISO" => (Dialect::MicroFocus, Some("ISO:2002".to_string())),
        other => panic!("dialect {other}"),
    };
    let syntax = syntax_name.as_deref().map(|s| Syntax::from_name(s).unwrap_or_else(|| panic!("syntax {s}")));
    let mut rules = Rules::of(dialect);
    if let Some(name) = &syntax_name {
        rules = rules.with_syntax(name);
    }
    let lines: Vec<String> = extras
        .iter()
        .map(|e| match e.as_str() {
            "PREPROCESS(WINDOW1)" => "PREPROCESS(window1)".to_string(),
            other => other.to_string(),
        })
        .collect();
    let directives = Arc::new(Directives::gather(Path::new("."), None, None, &lines).unwrap_or_else(|e| panic!("directives {extras:?}: {e}")));
    let options = Options { rules, directives, ..Options::of(dialect) };
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: syntax, ..Default::default() }).unwrap();
    Setup { parser, options }
}

fn parse_program(setup: &Setup, name: &str, items: &str, statement: &str) -> Rc<Tree> {
    let source = program_for(name, items, statement);
    let results = setup.parser.parse_string(&source);
    assert!(results.valid, "{statement}: {:?}\n{source}", results.errors);
    results.tree.unwrap()
}

/// The uses of the items of the statement in MAIN-P, as `letter:NAME`, with `i` for implicit first.
fn main_uses(model: &Model) -> BTreeSet<String> {
    let p = &model.programs[0];
    let mut steps = BTreeSet::new();
    for (i, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(t) = &s.kind else { continue };
        let in_main = std::iter::successors(Some(t.clone()), |n| n.parent()).any(|n| {
            n.is_node_named("paragraph") && n.child_named("paragraphName").is_some_and(|name| name.all_text().trim().eq_ignore_ascii_case("MAIN-P"))
        });
        if in_main {
            steps.insert(i);
        }
    }
    let mut out = BTreeSet::new();
    for u in p.uses.iter().filter(|u| u.step.is_some_and(|s| steps.contains(&s)) || !u.implicit && std::iter::successors(Some(u.node.clone()), |n| n.parent()).any(|n| n.is_node_named("paragraph") && n.child_named("paragraphName").is_some_and(|name| name.all_text().trim().eq_ignore_ascii_case("MAIN-P")))) {
        let Some(name) = p.items[u.item].name.clone() else { continue };
        let letter = match u.access {
            Access::Read => "r",
            Access::Write => "w",
            Access::Update | Access::ReadWrite => "u",
            Access::Length => "l",
            Access::Any => "a",
        };
        out.insert(format!("{}{}:{}", if u.implicit { "i" } else { "" }, letter, name));
    }
    out
}

fn expected_uses(text: &str) -> BTreeSet<String> {
    let t = text.trim();
    if t == "-" || t.starts_with("no use") || t.is_empty() {
        return BTreeSet::new();
    }
    t.split_whitespace().map(str::to_string).collect()
}

fn tree_keys_in(kind: &Rc<Tree>, kinds: &BTreeSet<String>) -> Vec<(Key, Vec<String>)> {
    let mut out = Vec::new();
    let root_name = kind.name().unwrap_or_default().to_string();
    fn visit(node: &Rc<Tree>, kinds: &BTreeSet<String>, chain: &mut Vec<String>, out: &mut Vec<(Key, Vec<String>)>) {
        let rule = node.name().unwrap_or_default().to_string();
        let mut run: Vec<String> = Vec::new();
        let mut number = 0usize;
        for c in node.children() {
            if let Some(t) = c.token() {
                let text = t.text().trim().to_uppercase();
                if !text.is_empty() && !text.starts_with(['"', '\'']) && text.chars().any(|ch| ch.is_alphabetic()) {
                    for w in text.split_whitespace() {
                        if number > 0 {
                            run = vec![w.to_string()];
                        } else {
                            run.push(w.to_string());
                            if run.len() > 2 {
                                run.remove(0);
                            }
                        }
                        number = 0;
                    }
                }
            } else if c.is_node() {
                number += 1;
                let name = c.name().unwrap_or_default();
                if kinds.contains(name) {
                    let mut r = run.clone();
                    if r.len() > 2 {
                        r = r[r.len() - 2..].to_vec();
                    }
                    let key = Key { at: 0, rule: rule.clone(), words: r.join(" "), number: number.min(3), kind: name.to_string() };
                    let mut child_chain = chain.to_vec();
                    child_chain.push(name.to_string());
                    out.push((key, child_chain));
                } else if name != "statement" {
                    chain.push(name.to_string());
                    visit(&c, kinds, chain, out);
                    chain.pop();
                }
            }
        }
    }
    let chain = vec![root_name];
    let _ = &chain;
    // The root's own children are in the rule of the statement itself.
    let rule = kind.name().unwrap_or_default().to_string();
    let mut run: Vec<String> = Vec::new();
    let mut number = 0usize;
    for c in kind.children() {
        if let Some(t) = c.token() {
            let text = t.text().trim().to_uppercase();
            if !text.is_empty() && !text.starts_with(['"', '\'']) && text.chars().any(|ch| ch.is_alphabetic()) {
                for w in text.split_whitespace() {
                    if number > 0 {
                        run = vec![w.to_string()];
                    } else {
                        run.push(w.to_string());
                        if run.len() > 2 {
                            run.remove(0);
                        }
                    }
                    number = 0;
                }
            }
        } else if c.is_node() {
            number += 1;
            let name = c.name().unwrap_or_default();
            if kinds.contains(name) {
                let mut r = run.clone();
                if r.len() > 2 {
                    r = r[r.len() - 2..].to_vec();
                }
                let key = Key { at: 0, rule: rule.clone(), words: r.join(" "), number: number.min(3), kind: name.to_string() };
                out.push((key, vec![rule.clone(), name.to_string()]));
            } else if name != "statement" {
                let mut child_chain = vec![rule.clone(), name.to_string()];
                visit(&c, kinds, &mut child_chain, &mut out);
            }
        }
    }
    let _ = root_name;
    out
}

/// The statement kind node of the first statement of MAIN-P.
fn main_statement(tree: &Rc<Tree>) -> Option<Rc<Tree>> {
    fn find_paragraph(node: &Rc<Tree>) -> Option<Rc<Tree>> {
        if node.is_node_named("paragraph") {
            let is_main = node.child_named("paragraphName").is_some_and(|n| n.all_text().trim().eq_ignore_ascii_case("MAIN-P"));
            if is_main {
                return Some(node.clone());
            }
        }
        for c in node.children() {
            if c.is_node() {
                if let Some(p) = find_paragraph(&c) {
                    return Some(p);
                }
            }
        }
        None
    }
    fn first_statement(node: &Rc<Tree>) -> Option<Rc<Tree>> {
        for c in node.children() {
            if c.is_node() {
                if c.is_node_named("statement") {
                    return c.children().into_iter().find(|x| x.is_node());
                }
                if let Some(s) = first_statement(&c) {
                    return Some(s);
                }
            }
        }
        None
    }
    find_paragraph(tree).and_then(|p| first_statement(&p)).or_else(|| first_statement(tree))
}

fn walk_keys(ways: &[Way]) -> BTreeSet<(String, String)> {
    ways.iter().map(|w| (w.statement.clone(), w.key.name())).collect()
}

fn path_of(w: &Way) -> String {
    w.place.rules.join("/")
}

#[test]
fn rds_017_names_of_just_a_name_rules() {
    let def = cobaltite_kg::parse_grammar(&cobaltite_kg::kg_grammars(), "Cobol.kg", GRAMMAR).unwrap();
    let just = just_a_name_rules(&def);
    let table: BTreeMap<String, (String, String)> = rows(NAMES, 3).into_iter().map(|r| (r[0].to_string(), (r[1].to_string(), r[2].to_string()))).collect();
    let mut wrong = Vec::new();
    for r in &just {
        let name = r.rsplit('$').next().unwrap();
        match table.get(r).or_else(|| table.get(name)) {
            None => wrong.push(format!("{r}: not in names.tsv")),
            Some((class, reason)) if !["item", "none"].contains(&class.as_str()) => wrong.push(format!("{r}: class {class}")),
            Some((class, reason)) if class == "none" && reason.trim().is_empty() => wrong.push(format!("{r}: none without a reason")),
            _ => {}
        }
    }
    let defs: BTreeSet<String> = def.rules.iter().map(|r| r.qualified.clone()).collect();
    for r in table.keys() {
        if !defs.contains(r) {
            wrong.push(format!("{r}: no such rule in Cobol.kg"));
        }
    }
    // A new rule whose body is justAName fails until it is in the list.
    let added = GRAMMAR.replace("def dataName =", "def anewname =\n    justAName\nend\n\ndef dataName =");
    let d2 = cobaltite_kg::parse_grammar(&cobaltite_kg::kg_grammars(), "Cobol.kg", &added).unwrap();
    let in_list: BTreeSet<String> = table.keys().cloned().collect();
    let new: Vec<String> = just_a_name_rules(&d2).into_iter().filter(|r| !in_list.contains(r)).collect();
    assert!(new.iter().any(|r| r == "anewname"), "{new:?}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn rds_014_a_new_place_is_named_missing() {
    let check_new = |mutated: &str, expected: &str| {
        let def = cobaltite_kg::parse_grammar(&cobaltite_kg::kg_grammars(), "Cobol.kg", mutated).unwrap();
        let ways = statement_ways(&def, &items_from_names(), |_| true);
        let keys = walk_keys(&ways);
        assert!(keys.iter().any(|(_, k)| k.contains(expected)), "not named missing: {expected}\n{:?}", keys.iter().filter(|(_, k)| k.contains("retryPhrase")).collect::<Vec<_>>());
    };
    // RETRY FOR id id SECONDS: a second operand without a word.
    let retry = GRAMMAR.replace("| FOR (identifier | integer) SECONDS", "| FOR (identifier | integer) identifier SECONDS");
    check_new(&retry, "FOR 2");
    // UNSTRING ... [LEFTOVER IN id].
    let leftover_in = GRAMMAR.replace("[TALLYING [IN] identifier]", "[TALLYING [IN] identifier]\n    [LEFTOVER IN identifier]");
    check_new(&leftover_in, "unstringStatement LEFTOVER IN 1");
    // UNSTRING ... [LEFTOVER id].
    let leftover = GRAMMAR.replace("[TALLYING [IN] identifier]", "[TALLYING [IN] identifier]\n    [LEFTOVER identifier]");
    check_new(&leftover, "unstringStatement LEFTOVER 1");
}

#[test]
fn rds_015_lines_of_tallying_removed_are_named_missing() {
    let kinds = kinds();
    let def = cobaltite_kg::parse_grammar(&cobaltite_kg::kg_grammars(), "Cobol.kg", GRAMMAR).unwrap();
    let ways = statement_ways(&def, &items_from_names(), |_| true);
    let shown: BTreeSet<(String, String)> = walk_keys(&ways);
    let mut remaining = BTreeSet::new();
    for r in rows(FORMS, 6) {
        let setup = setup(r[0]);
        let tree = parse_program(&setup, "C000", r[1], r[2]);
        let kind = main_statement(&tree).expect("a statement");
        let stmt = kind.name().unwrap_or_default().to_string();
        let keys: BTreeSet<String> = tree_keys_in(&kind, &kinds).into_iter().map(|(k, _)| k.name()).collect();
        if keys.iter().any(|k| k == "unstringStatement TALLYING IN 1 identifier") {
            continue;
        }
        for k in keys {
            remaining.insert((stmt.clone(), k));
        }
    }
    let missing: Vec<String> = shown.difference(&remaining).filter(|(_, k)| k.contains("TALLYING IN")).map(|(_, k)| k.clone()).collect();
    assert!(missing.iter().any(|k| k == "unstringStatement TALLYING IN 1 identifier"), "{missing:?}");
}

/// The number of lines of unshown.tsv: it only goes down (design/reads.md, RDS-013).
const UNSHOWN_LINES: usize = 164;

/// A place of the grammar as the lists and answers name it: the statement, the rules down to the
/// name, then its phrase and number (design/reads.md, "Its name in the files and the tests").
type Name = (String, String, String);

#[derive(Default)]
struct Spot {
    /// The phrases and numbers which lead to it.
    keys: BTreeSet<(String, usize)>,
    /// What `by_place` answers, for each phrase and number and set of facts.
    answers: BTreeMap<(String, usize, String), BTreeSet<String>>,
}

impl Spot {
    fn is_open(&self) -> bool {
        self.answers.values().all(|a| a.iter().all(|x| x == "-"))
    }
}

/// The facts of a way, with AS where the word behind the name is AS.
fn facts_of(p: &Place) -> String {
    let mut f = facts_text(&p.facts);
    if p.next.as_deref() == Some("AS") {
        f = if f.is_empty() { "AS".to_string() } else { format!("{f},AS") };
    }
    f
}

fn places(ways: &[Way]) -> BTreeMap<Name, Spot> {
    // By the `Ref` on each step of the way first.
    let mut by_ref: BTreeMap<(String, String, String), Spot> = BTreeMap::new();
    for w in ways {
        let spot = by_ref.entry((w.statement.clone(), path_of(w), w.ats.clone())).or_default();
        spot.keys.insert((w.place.phrase.join(" "), w.place.number));
        spot.answers.entry((w.place.phrase.join(" "), w.place.number, facts_of(&w.place))).or_default().insert(answer_text(by_place(&w.place)));
    }
    // Two ways with the same rules and the same keys are one place.
    let mut merged: BTreeMap<(String, String, BTreeSet<(String, usize)>), Spot> = BTreeMap::new();
    for ((statement, path, _), spot) in by_ref {
        let into = merged.entry((statement, path, spot.keys.clone())).or_default();
        into.keys = spot.keys;
        for (facts, answers) in spot.answers {
            into.answers.entry(facts).or_default().extend(answers);
        }
    }
    let mut ordered: Vec<((String, String, BTreeSet<(String, usize)>), Spot)> = merged.into_iter().collect();
    ordered.sort_by_key(|((statement, path, keys), _)| {
        (statement.clone(), path.clone(), std::cmp::Reverse(keys.iter().map(|(p, _)| p.split_whitespace().count()).max().unwrap_or(0)), keys.clone())
    });
    let mut out = BTreeMap::new();
    let mut seen: BTreeMap<Name, usize> = BTreeMap::new();
    for ((statement, path, keys), spot) in ordered {
        let phrase = keys.iter().map(|(p, _)| p).max_by_key(|p| (p.split_whitespace().count(), p.len(), (*p).clone())).cloned().unwrap_or_default();
        let number = keys.iter().map(|(_, n)| *n).min().unwrap_or(1);
        let mut name = format!("{phrase} {number}").trim().to_string();
        let n = seen.entry((statement.clone(), path.clone(), name.clone())).or_insert(0);
        *n += 1;
        if *n > 1 {
            name = format!("{name}~{n}");
        }
        out.insert((statement, path, name), spot);
    }
    out
}

fn all_ways() -> &'static [Way] {
    // The walk takes long, and each test needs all of it: it is made once.
    static WAYS: std::sync::OnceLock<Vec<Way>> = std::sync::OnceLock::new();
    WAYS.get_or_init(walk_all)
}

fn walk_all() -> Vec<Way> {
    let def = cobaltite_kg::parse_grammar(&cobaltite_kg::kg_grammars(), "Cobol.kg", GRAMMAR).unwrap();
    statement_ways(&def, &items_from_names(), |_| true)
}

/// A name of a tree of a line of forms.tsv: its statement, its rules down to the first kind of
/// name, and its place.
struct InTree {
    statement: String,
    path: String,
    place: Place,
    line: Vec<&'static str>,
}

fn is_place_node(node: &Rc<Tree>) -> bool {
    std::iter::successors(Some(node.clone()), |n| n.parent()).take_while(|n| !n.is_node_named("statement")).any(|n| n.name().is_some_and(cobaltite_semantics::is_name_kind))
}

/// The names of the main statement of a model.
fn names_of(model: &Model, kind: &Rc<Tree>) -> Vec<(Rc<Tree>, Place)> {
    model.programs[0]
        .references
        .iter()
        .filter(|r| is_place_node(&r.node))
        .map(|r| {
            let place = cobaltite_semantics::place(&r.node);
            // What the analysis asks of the tree, bit by bit, is what the written place has.
            assert_eq!(cobaltite_semantics::answer_of(&r.node), by_place(&place), "{place:?}");
            (r.node.clone(), place)
        })
        .filter(|(_, p)| p.rules.first().is_some_and(|s| kind.is_node_named(s)))
        .collect()
}

fn path_of_tree(p: &Place) -> String {
    let end = p.rules.iter().skip(1).position(|r| cobaltite_semantics::is_name_kind(r)).map_or(p.rules.len(), |i| i + 2);
    p.rules[..end].join("/")
}

fn trees() -> Vec<InTree> {
    let mut out = Vec::new();
    for line in rows(FORMS, 6) {
        let setup = setup(line[0]);
        let tree = parse_program(&setup, "C000", line[1], line[2]);
        let kind = main_statement(&tree).expect("a statement");
        let statement = kind.name().unwrap_or_default().to_string();
        let model = analyze(&tree, setup.options.clone());
        for (_, place) in names_of(&model, &kind) {
            out.push(InTree { statement: statement.clone(), path: path_of_tree(&place), place, line: line.clone() });
        }
    }
    out
}

fn is_shown(name: &Name, spot: &Spot, shown: &BTreeSet<(String, String, String, usize)>) -> bool {
    spot.keys.iter().any(|(p, n)| shown.contains(&(name.0.clone(), name.1.clone(), p.clone(), *n)))
}

fn shown_of(trees: &[InTree]) -> BTreeSet<(String, String, String, usize)> {
    trees.iter().map(|t| (t.statement.clone(), t.path.clone(), t.place.phrase.join(" "), t.place.number)).collect()
}

fn named(n: &Name) -> String {
    format!("{}\t{}\t{}", n.0, n.1, n.2)
}

fn open_problems(places: &BTreeMap<Name, Spot>, list: &BTreeSet<Name>) -> Vec<String> {
    let mut wrong = Vec::new();
    for name in list {
        match places.get(name) {
            None => wrong.push(format!("no longer in the grammar, take it out: {}", named(name))),
            Some(s) if !s.is_open() => wrong.push(format!("has an answer, take it out: {}", named(name))),
            Some(_) => {}
        }
    }
    for (name, spot) in places {
        if spot.is_open() && !list.contains(name) {
            wrong.push(format!("no answer, and open-places.tsv has no line: {}", named(name)));
        }
        // No place has an answer with some words and none with others.
        for ((_, _, facts), answers) in &spot.answers {
            if answers.contains("-") && answers.len() > 1 {
                wrong.push(format!("answered and not for the same facts: {} {facts}: {answers:?}", named(name)));
            }
        }
    }
    wrong
}

fn open_list() -> BTreeSet<Name> {
    rows(OPEN, 4).into_iter().map(|r| (r[0].to_string(), r[1].to_string(), r[2].to_string())).collect()
}

#[test]
fn rds_016_open_list_is_exactly_the_places_without_an_answer() {
    let places = places(&all_ways());
    let list = open_list();
    let wrong = open_problems(&places, &list);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // A place with an answer on the list is named to take out.
    let answered = places.iter().find(|(_, s)| !s.is_open()).expect("an answered place").0.clone();
    let mut bad = list.clone();
    bad.insert(answered.clone());
    assert!(open_problems(&places, &bad).iter().any(|m| m.contains("has an answer, take it out") && m.contains(&named(&answered))));
    // A place without an answer, absent from the list, is named.
    let first = list.iter().next().expect("an open place").clone();
    let mut less = list.clone();
    less.remove(&first);
    assert!(open_problems(&places, &less).iter().any(|m| m.contains("no answer, and open-places.tsv has no line") && m.contains(&named(&first))));
}

#[test]
fn rds_012_forms_lines_have_the_uses_and_no_form() {
    let mut wrong = Vec::new();
    for r in rows(FORMS, 6) {
        let setup = setup(r[0]);
        let tree = parse_program(&setup, "C000", r[1], r[2]);
        let model = analyze(&tree, setup.options.clone());
        let actual = main_uses(&model);
        let expects_form = r[3].split_whitespace().any(|t| t == "form");
        let expected: BTreeSet<String> = expected_uses(r[3]).into_iter().filter(|t| t != "form").collect();
        let any_implicit = expected.iter().any(|t| t.starts_with('i'));
        let cmp_actual: BTreeSet<String> = actual.iter().filter(|t| any_implicit || !t.starts_with('i')).cloned().collect();
        if cmp_actual != expected {
            wrong.push(format!("{:?}: expected {expected:?}, found {cmp_actual:?}", r[2]));
        }
        let kind = main_statement(&tree).expect("a statement");
        let has_form = names_of(&model, &kind).iter().any(|(_, p)| by_place(p).is_none()) || has_skipped_text(&kind);
        if has_form != expects_form {
            wrong.push(format!("{:?}: form is {has_form}, the line says {expects_form}", r[2]));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn has_skipped_text(node: &Rc<Tree>) -> bool {
    for c in node.children() {
        if c.is_node_named("unknown") && c.tokens().iter().any(|t| t.text().chars().any(|ch| ch.is_alphanumeric())) {
            return true;
        }
        if c.is_node() && !c.is_node_named("statement") && has_skipped_text(&c) {
            return true;
        }
    }
    false
}

/// The places shown by no line which have an answer.
fn unshown_of(places: &BTreeMap<Name, Spot>, shown: &BTreeSet<(String, String, String, usize)>) -> BTreeSet<Name> {
    places.iter().filter(|(n, s)| !s.is_open() && !is_shown(n, s, shown)).map(|(n, _)| n.clone()).collect()
}

fn unshown_problems(places: &BTreeMap<Name, Spot>, shown: &BTreeSet<(String, String, String, usize)>, list: &BTreeSet<Name>) -> Vec<String> {
    let unshown = unshown_of(places, shown);
    let mut wrong: Vec<String> = unshown.difference(list).map(|n| format!("no line of forms.tsv shows it, and unshown.tsv has no line: {}", named(n))).collect();
    wrong.extend(list.difference(&unshown).map(|n| format!("shown, open or gone, take it out of unshown.tsv: {}", named(n))));
    wrong.extend(list.intersection(&open_list()).map(|n| format!("in unshown.tsv and in open-places.tsv: {}", named(n))));
    if list.len() != UNSHOWN_LINES {
        wrong.push(format!("unshown.tsv has {} lines, not {UNSHOWN_LINES}", list.len()));
    }
    wrong
}

#[test]
fn rds_013_and_019_each_place_is_shown_and_each_key_is_of_the_grammar() {
    let ways = all_ways();
    let places = places(&ways);
    let trees = trees();
    let shown = shown_of(&trees);
    let list: BTreeSet<Name> = rows(UNSHOWN, 3).into_iter().map(|r| (r[0].to_string(), r[1].to_string(), r[2].to_string())).collect();
    let mut wrong = unshown_problems(&places, &shown, &list);
    // Each place of a tree of forms.tsv is one of the walk, and `by_place` answers for it what it
    // answers for that place of the walk.
    let mut differ = BTreeSet::new();
    for t in &trees {
        let p = &t.place;
        // A name in a subscript or a reference modifier is read by the general rule, and no place; a
        // qualifier is none either. The names of the options of EXEC DLI are facts of the source,
        // not words of the grammar.
        let is_part = p.rules.iter().any(|r| r == "subscript" || r == "referenceModifier" || r == "qualifier" || r == "function" || r == "functionWithoutKeyword");
        let is_dli_option = ["KEYFEEDBACK", "FEEDBACKLEN", "SEGLENGTH", "LENGTH", "KEYS"].iter().any(|f| p.facts.contains(f))
            && p.rules.iter().any(|r| r == "execDLIStatement");
        if is_part || is_dli_option {
            continue;
        }
        // What `::` is applied to is only read, whatever stands there (GUID-DC9A6B61). That is a fact of the
        // name in the source, not of the grammar.
        if p.facts.contains("MEMBER_OWNER") {
            if by_place(p) != Some(Answer::Uses(Access::Read)) {
                wrong.push(format!("{:?}: {} is not read", t.line[2], t.path));
            }
            continue;
        }
        // A name inside a literal, or behind LENGTH OF inside a kind of name, is measured, and no place of the
        // walk (RDS-032).
        if is_measured_inside(p) {
            if by_place(p) != Some(Answer::Uses(Access::Length)) {
                wrong.push(format!("{:?}: {} is not measured", t.line[2], t.path));
            }
            continue;
        }
        let key = (p.phrase.join(" "), p.number);
        let of: Vec<&Spot> = places.iter().filter(|(n, s)| n.0 == t.statement && n.1 == t.path && s.keys.contains(&key)).map(|(_, s)| s).collect();
        if of.is_empty() {
            wrong.push(format!("{:?}: not a place of the walk: {} {:?}", t.line[2], t.path, key));
            continue;
        }
        // The answer of the tree is exactly that of the walk for the same name. The walk has the
        // facts which the alternative can have, so those of the tree are among them: where they are
        // not the same, the place is one of facts-differ.tsv.
        let got = BTreeSet::from([answer_text(by_place(p))]);
        let facts: BTreeSet<String> = facts_text(&p.facts).split(',').filter(|f| !f.is_empty()).map(String::from).collect();
        let tree_facts = facts_of(p);
        let same: Vec<(&String, &BTreeSet<String>)> =
            of.iter().flat_map(|s| s.answers.iter()).filter(|((phrase, number, _), _)| (phrase, number) == (&key.0, &key.1)).map(|((_, _, f), a)| (f, a)).collect();
        let exact: Vec<_> = same.iter().filter(|(f, _)| **f == tree_facts).collect();
        let found = if exact.is_empty() {
            differ.insert(format!("{}\t{}\t{} {}\t{tree_facts}", t.statement, t.path, key.0, key.1));
            same.iter().any(|(f, a)| facts.iter().all(|x| f.split(',').any(|w| w == x)) && **a == got)
        } else {
            exact.iter().all(|(_, a)| **a == got)
        };
        if !found {
            wrong.push(format!("{:?}: {} {:?} {tree_facts}: the tree gives {got:?}, the walk {:?}", t.line[2], t.path, key, same));
        }
    }
    let listed: BTreeSet<String> = rows(FACTS_DIFFER, 4).into_iter().map(|r| r.join("\t")).collect();
    wrong.extend(differ.difference(&listed).map(|d| format!("facts differ from those of the walk, and facts-differ.tsv has no line: {d}")));
    wrong.extend(listed.difference(&differ).map(|d| format!("a line of facts-differ.tsv which holds no more: {d}")));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// For each way, `ask` with each phrase which can stand earlier put in front of its words.
fn earlier_problems(ways: &[Way], ask: fn(&Place) -> Option<Answer>) -> BTreeSet<String> {
    let mut wrong = BTreeSet::new();
    for w in ways {
        let near = answer_text(ask(&w.place));
        for &n in w.before.iter() {
            let run = phrase_of(n);
            let mut far = w.place.clone();
            far.words = run.iter().chain(&w.place.words).cloned().collect();
            let far = answer_text(ask(&far));
            if far != near {
                wrong.insert(format!("{} {}: {near}, with {} in front {far}", w.statement, path_of(w), run.join(" ")));
            }
        }
    }
    wrong
}

/// The eight arms as they would be with a word asked anywhere before the name: the control of RDS-031.
fn arms_which_ask_any_word(p: &Place) -> Option<Answer> {
    let statement = p.rules.first().map(String::as_str).unwrap_or_default();
    let top = p.rules.get(1).map(String::as_str).unwrap_or_default();
    let has = |word: &str| p.words.iter().any(|w| w == word);
    let within = |rule: &str| p.rules.iter().any(|r| r == rule);
    let uses = |a: Access| Some(Answer::Uses(a));
    match statement {
        "receiveStatement" if has("BEFORE") => uses(Access::Read),
        "waitStatement" if !within("threadPointer") && !within("eventPointer") && (has("STATUS") || has("RETURNING")) => uses(Access::Write),
        "invokeStatement" if has("NAMED") => None,
        "writeStatement" | "rewriteStatement" if has("KEY") => uses(Access::Read),
        "setStatement" if matches!(top, "identifier" | "qualifiedDataName") && p.facts.contains("TO") => {
            uses(if has("SIZE") { Access::Update } else { Access::Write })
        }
        "freeStatement" if p.words.windows(2).any(|w| w[0] == "ADDRESS" && (w[1] == "OF" || w[1] == "IN")) => uses(Access::Any),
        "callStatement" if within("addressOf") || within("pointedAt") => {
            let program = p.words.iter().rev().find(|w| ["PROGRAM", "PROCEDURE", "FUNCTION"].contains(&w.as_str()));
            uses(if p.facts.contains("PROGRAM_ADDRESS") || program.is_some_and(|w| w == "PROGRAM") { Access::Read } else { Access::Any })
        }
        _ => by_place(p),
    }
}

#[test]
fn rds_031_a_phrase_which_stood_earlier_does_not_change_the_answer() {
    let ways = all_ways();
    let wrong = earlier_problems(&ways, by_place);
    assert!(wrong.is_empty(), "{}", wrong.into_iter().collect::<Vec<_>>().join("\n"));
    // Two ways with the same name and facts have one answer.
    let places = places(&ways);
    let two: Vec<String> = places.iter().flat_map(|(n, s)| s.answers.iter().filter(|(_, a)| a.len() > 1).map(move |(f, a)| format!("{} {f:?}: {a:?}", named(n)))).collect();
    assert!(two.is_empty(), "{}", two.join("\n"));
    // The arms which ask a word anywhere before the name are each named: by the words put in front,
    // or, for CALL, by two ways with one name and facts which get two answers.
    let told = earlier_problems(&ways, arms_which_ask_any_word);
    for statement in ["receiveStatement", "waitStatement", "invokeStatement", "writeStatement", "rewriteStatement", "setStatement", "freeStatement"] {
        assert!(told.iter().any(|m| m.starts_with(statement)), "{statement} is not named");
    }
    let mut answers: BTreeMap<(String, String, String, usize, String), BTreeSet<String>> = BTreeMap::new();
    for w in ways.iter().filter(|w| w.statement == "callStatement") {
        let key = (w.statement.clone(), path_of(w), w.place.phrase.join(" "), w.place.number, facts_of(&w.place));
        answers.entry(key).or_default().insert(answer_text(arms_which_ask_any_word(&w.place)));
    }
    assert!(answers.values().any(|a| a.len() > 1), "callStatement is not named");
}

#[test]
fn rds_022_one_rule_in_several_statements() {
    let ways = all_ways();
    let has = |s: &str, rule: &str| ways.iter().filter(|w| w.statement == s && w.place.rules.iter().any(|r| r == rule)).map(|w| by_place(&w.place)).collect::<Vec<_>>();
    let time_read = has("startStatement", "timeLimit");
    assert!(!time_read.is_empty() && time_read.iter().all(|a| matches!(a, Some(Answer::Uses(Access::Read)))), "{time_read:?}");
    let time_open = has("readStatement", "timeLimit");
    assert!(!time_open.is_empty() && time_open.iter().all(Option::is_none), "{time_open:?}");
    for s in ["openStatement", "readStatement", "writeStatement", "rewriteStatement", "deleteStatement"] {
        let retry = has(s, "retryPhrase");
        assert!(!retry.is_empty() && retry.iter().all(|a| matches!(a, Some(Answer::Uses(Access::Read)))), "{s}: {retry:?}");
        // A second operand of RETRY FOR N M SECONDS stays open.
        let second = Place {
            rules: vec![s.to_string(), "retryPhrase".into(), "identifier".into()],
            words: vec!["RETRY".into(), "FOR".into()],
            phrase: vec!["RETRY".into(), "FOR".into()],
            number: 2,
            next: None,
            facts: BTreeSet::new(),
            mark: None,
        };
        assert!(by_place(&second).is_none(), "{s} second operand: {:?}", by_place(&second));
    }
    // BY REFERENCE before the managed expression is not a mark of its argument A.
    let mut passed = Place {
        rules: ["invokeStatement", "identifier", "managedExpression", "memberAccess", "managedArguments", "managedArgument", "argument", "identifier"].iter().map(|s| s.to_string()).collect(),
        words: vec!["USING".into(), "BY".into(), "REFERENCE".into()],
        phrase: vec!["BY".into(), "REFERENCE".into()],
        number: 1,
        next: None,
        facts: BTreeSet::new(),
            mark: None,
    };
    assert!(matches!(by_place(&passed), Some(Answer::Uses(Access::Read))), "{:?}", by_place(&passed));
    passed.facts.insert("PASSED");
    assert!(matches!(by_place(&passed), Some(Answer::Uses(Access::Any))), "{:?}", by_place(&passed));
}

fn answer_text(a: Option<Answer>) -> String {
    match a {
        Some(Answer::Uses(Access::Read)) => "read".into(),
        Some(Answer::Uses(Access::Write)) => "write".into(),
        Some(Answer::Uses(Access::Update)) => "update".into(),
        Some(Answer::Uses(Access::ReadWrite)) => "readwrite".into(),
        Some(Answer::Uses(Access::Length)) => "length".into(),
        Some(Answer::Uses(Access::Any)) => "any".into(),
        Some(Answer::NoUse(r)) => format!("no-use: {r}"),
        None => "-".into(),
    }
}

fn facts_text(f: &BTreeSet<&'static str>) -> String {
    f.iter().copied().collect::<Vec<_>>().join(",")
}

/// The places whose answer is another one than the arms before the walk gave, one for each
/// change, with the words of its name and the answer now (design/reads.md, "What has an answer").
const CHANGED: [(&str, &str, &str); 15] = [
    ("setStatement", "setStatement/lengthOf/", "update"),
    ("acceptStatement", "/onException/", "write"),
    ("acceptStatement", "/cursorPhrase/", "readwrite"),
    ("jsonParseStatement", "SUPPRESS", "no-use"),
    ("enterStatement", "/mnemonicName/", "no-use"),
    ("acceptStatement", "/mnemonicName/", "read"),
    ("displayStatement", "uponClause/mnemonicName/", "read"),
    ("callStatement", "lengthOfLiteral/identifier", "length"),
    ("performStatement", "sectionArguments/sectionArgument/argument/arithmeticExpression", "read"),
    ("enterStatement", "/arithmeticExpression", "read"),
    ("receiveStatement", "BEFORE", "read"),
    ("waitStatement", "STATUS", "write"),
    ("enterStatement", "/identifier", "write"),
    ("startStatement", "indicatorsPhrase", "-"),
    ("replyStatement", "replyStatement/identifier", "-"),
];

fn written(places: &BTreeMap<Name, Spot>) -> Vec<String> {
    let mut out = Vec::new();
    for (name, spot) in places {
        for ((_, _, facts), answers) in &spot.answers {
            for a in answers {
                out.push(format!("{}\t{facts}\t{a}", named(name)));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[test]
fn rds_025_answers_are_as_written() {
    let places = places(&all_ways());
    let found = written(&places);
    if std::env::var_os("COBALTITE_WRITE_FORMS_ANSWERS").is_some() {
        let head = "# statement\tplace\tphrase and number\tfacts\tanswer (design/reads.md, RDS-025)\n";
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/forms/answers.tsv"), format!("{head}{}\n", found.join("\n"))).unwrap();
    }
    let table: BTreeSet<&str> = ANSWERS.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).collect();
    let now: BTreeSet<&str> = found.iter().map(String::as_str).collect();
    let mut wrong: Vec<String> = now.difference(&table).map(|l| format!("not in answers.tsv: {l}")).collect();
    wrong.extend(table.difference(&now).map(|l| format!("in answers.tsv, not of the walk: {l}")));
    for (statement, part, answer) in CHANGED {
        let has = places.iter().any(|(n, s)| {
            n.0 == statement && format!("{} {}", n.1, n.2).contains(part) && s.answers.values().any(|a| a.iter().any(|x| x.starts_with(answer)))
        });
        if !has {
            wrong.push(format!("the changed answer is gone: {statement} {part} {answer}"));
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn rds_029_no_use_has_a_reason_and_a_line() {
    let ways = all_ways();
    let open = open_list();
    let places = places(&ways);
    let trees = trees();
    let mut wrong = BTreeSet::new();
    for w in ways {
        let Some(Answer::NoUse(reason)) = by_place(&w.place) else { continue };
        let path = path_of(w);
        if reason.trim().is_empty() {
            wrong.insert(format!("NoUse without a reason: {} {path}", w.statement));
        }
        let key = (w.place.phrase.join(" "), w.place.number);
        if places.iter().any(|(n, s)| n.0 == w.statement && n.1 == path && s.keys.contains(&key) && open.contains(n)) {
            wrong.insert(format!("NoUse on the open list: {} {path}", w.statement));
        }
        for t in trees.iter().filter(|t| t.statement == w.statement && t.path == path && (t.place.phrase.join(" "), t.place.number) == key) {
            let r = &t.line;
            let has_reason = r[4].split("; ").any(|p| p.starts_with(&format!("{path}=no use:")) && p.split_once(':').is_some_and(|(_, rest)| !rest.trim().is_empty()));
            if !has_reason {
                wrong.insert(format!("a forms.tsv line shows a NoUse place without its reason: {} {path}\t{}\t{reason}", w.statement, r[2]));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.into_iter().collect::<Vec<_>>().join("\n"));
}

/// What a citation of a page has: a number of a page or an identifier of a page of a manual, or a
/// measurement of GnuCOBOL.
fn cites_a_page(text: &str) -> bool {
    const MARKS: [&str; 16] = [
        "p. ", "pp. ", "HRLHL", "HRCDR", "GUID-", "BKUI", "fac1", "djy1", "whp1", "rxe1", "la9s", "5REaL", "additional-topics-", "XVII-",
        "cobc 3.2", "dfhp",
    ];
    MARKS.iter().any(|m| text.contains(m))
}

#[test]
fn rds_030_every_answer_has_a_page() {
    let mut pieces: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for r in rows(FORMS, 6) {
        for piece in r[4].split("; ") {
            let Some((k, v)) = piece.split_once('=') else { continue };
            if let Some((stmt, path)) = k.split_once('/') {
                pieces.entry((stmt.to_string(), path.to_string())).or_default().insert(v.to_string());
            }
        }
    }
    let mut answered: BTreeMap<(String, String), BTreeSet<&str>> = BTreeMap::new();
    for r in rows(ANSWERS, 5) {
        if r[4] != "-" {
            let path = r[1].strip_prefix(&format!("{}/", r[0])).unwrap_or(r[1]);
            answered.entry((r[0].to_string(), path.to_string())).or_default().insert(r[4]);
        }
    }
    let mut wrong = BTreeSet::new();
    for (place, answers) in &answered {
        let (stmt, path) = place;
        let Some(texts) = pieces.get(place) else {
            wrong.insert(format!("{stmt} {path}: no line of forms.tsv shows this answer"));
            continue;
        };
        for text in texts {
            let holds = if text.starts_with("general rule:") {
                path.split('/').any(|x| ["arithmeticExpression", "condition", "subject", "object", "lengthOf", "byteLengthOf", "lengthOfLiteral"].contains(&x))
            } else if text.starts_with("no use:") {
                // A reason, not a page: of a name which is none of an item (RDS-029).
                answers.iter().any(|a| a.starts_with("no-use"))
            } else {
                // A page of another statement, or one which does not draw the phrase, is no page for an answer.
                cites_a_page(text) && !["no page", "not draw", "no such phrase", "table of new arms"].iter().any(|w| text.contains(w))
            };
            if !holds {
                wrong.insert(format!("{stmt} {path}: {answers:?} has as its page: {text:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.into_iter().collect::<Vec<_>>().join("\n"));
}

fn uses_mismatch(expected: &BTreeSet<String>, found: &BTreeSet<String>) -> Option<String> {
    if expected == found {
        None
    } else {
        Some(format!("expected {:?}, found {:?}", expected, found))
    }
}

#[test]
fn rds_020_a_wrong_answer_is_found() {
    // The arm of TALLYING gave Read instead of Update: the line with u:O fails.
    let expected: BTreeSet<String> = ["r:DOCU", "r:A", "w:C", "r:B", "u:O"].iter().map(|s| s.to_string()).collect();
    let wrong: BTreeSet<String> = ["r:DOCU", "r:A", "w:C", "r:B", "r:O"].iter().map(|s| s.to_string()).collect();
    let msg = uses_mismatch(&expected, &wrong).expect("a wrong answer is a difference");
    assert!(msg.contains("r:O") && msg.contains("u:O"), "{msg}");
    // A place without an arm is not on the open list: the check of the list finds it.
    let places = places(&all_ways());
    let list = open_list();
    let first = list.iter().next().expect("an open place").clone();
    let mut less = list.clone();
    less.remove(&first);
    assert!(open_problems(&places, &less).iter().any(|m| m.contains(&named(&first))));
}

#[test]
fn rds_028_facts_are_asked_both_ways() {
    let ways = all_ways();
    let has_facts = |s: &str, f: &str, want: bool| ways.iter().any(|w| w.statement == s && w.place.facts.contains(f) == want);
    assert!(has_facts("receiveStatement", "CD", true) && has_facts("receiveStatement", "CD", false));
    assert!(has_facts("addStatement", "GIVING", true) && has_facts("addStatement", "GIVING", false));
    assert!(has_facts("writeStatement", "FROM", true) && has_facts("writeStatement", "FROM", false));
    // Each is in answers.tsv as a way of its own.
    let table: Vec<(&str, &str)> = rows(ANSWERS, 5).into_iter().map(|r| (r[0], r[3])).collect();
    assert!(table.iter().any(|(s, f)| *s == "addStatement" && f.split(',').any(|x| x == "GIVING")));
    assert!(table.iter().any(|(s, f)| *s == "addStatement" && !f.split(',').any(|x| x == "GIVING")));
    assert!(table.iter().any(|(s, f)| *s == "writeStatement" && f.split(',').any(|x| x == "FROM")));
    assert!(table.iter().any(|(s, f)| *s == "receiveStatement" && f.split(',').any(|x| x == "CD")));
}

/// Whether the name is inside a literal, or behind LENGTH OF inside a kind of name.
fn is_measured_inside(p: &Place) -> bool {
    let first = p.rules.iter().skip(1).position(|r| cobaltite_semantics::is_name_kind(r)).map_or(p.rules.len(), |i| i + 1);
    p.rules.iter().any(|r| r == "literal") || p.rules.iter().skip(first + 1).any(|r| r == "lengthOf" || r == "byteLengthOf")
}

/// The names below a `name` or an `integer`, which the resolution of names has to walk into (LENGTH OF).
fn names_below(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children().into_iter().filter(|c| c.is_node()) {
        if c.is_node_named("identifier") {
            out.push(c);
        } else {
            names_below(&c, out);
        }
    }
}

/// The names of every statement of a tree which `place` gives a place: of each, the first node of a
/// kind of name on each way down, not through a nested statement.
fn names_in_statements(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>, statements: &mut Vec<String>) {
    fn below(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>, statements: &mut Vec<String>) {
        for c in node.children().into_iter().filter(|c| c.is_node()) {
            if c.name().is_some_and(cobaltite_semantics::is_name_kind) {
                out.push(c.clone());
            } else if c.is_node_named("statement") {
                names_in_statements(&c, out, statements);
            } else {
                below(&c, out, statements);
            }
        }
    }
    if node.is_node_named("statement") {
        for kind in node.children().into_iter().filter(|c| c.is_node()) {
            let name = kind.name().unwrap_or_default().to_string();
            // Embedded SQL, CICS and HTML have reasons of their own (design/reads.md).
            if is_statement(&name) && !LEFT_REFS.contains(&name.as_str()) {
                statements.push(name);
                below(&kind, out, statements);
            }
        }
    } else {
        for c in node.children().into_iter().filter(|c| c.is_node()) {
            names_in_statements(&c, out, statements);
        }
    }
}

fn programs_below(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let path = e.path();
        if path.is_dir() {
            programs_below(&path, out);
        } else if path.extension().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case("cbl") || x.eq_ignore_ascii_case("cob")) {
            out.push(path);
        }
    }
}

/// The walk is not checked only against its own lists: every statement and every name of the trees
/// of the programs of the tests is in it, with the rules, the words and the number which `place`
/// gives them.
#[test]
fn rds_032_the_walk_has_every_statement_and_name_of_the_test_programs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for d in ["apps/cobaltite-cli/tests", "crates/cobaltite-cobol/tests", "crates/cobaltite-interp/tests", "crates/cobaltite-parser/tests", "crates/cobaltite-semantics/tests"] {
        programs_below(&root.join(d), &mut files);
    }
    files.sort();
    assert!(files.len() > 2000, "{} programs", files.len());
    let ways = all_ways();
    let walked: BTreeSet<(String, String, String, usize)> =
        ways.iter().map(|w| (w.statement.clone(), path_of(w), w.place.phrase.join(" "), w.place.number)).collect();
    let def = cobaltite_kg::parse_grammar(&cobaltite_kg::kg_grammars(), "Cobol.kg", GRAMMAR).unwrap();
    let statements: BTreeSet<String> = def
        .rules
        .iter()
        .filter(|r| !r.qualified.contains('$') && is_statement(&r.qualified) && r.visibility == Visibility::Public)
        .map(|r| r.name.clone())
        // COPY is a rule of the preprocessor, and no name of it is that of an item.
        .chain(["copyStatement".to_string()])
        .collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let missing = std::sync::Mutex::new(BTreeMap::<String, String>::new());
    let names = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let setups: Vec<Vec<CobolParser>> = [SourceFormat::FIXED, SourceFormat::FREE]
                    .iter()
                    .map(|&format| {
                        [None, Some("MF"), Some("IBM"), Some("GC"), Some("ACU"), Some("RM"), Some("FUJITSU"), Some("HITACHI"), Some("TANDEM"), Some("ILE"), Some("ISO:2002")]
                            .iter()
                            .filter_map(|s| {
                                let dialect = s.and_then(Syntax::from_name);
                                Some(CobolParser::new(ParserConfig { format, dialect, ..Default::default() }).unwrap())
                            })
                            .collect()
                    })
                    .collect();
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(file) = files.get(i) else { break };
                    let source = String::from_utf8_lossy(&std::fs::read(file).unwrap()).into_owned();
                    for parser in setups.iter().flatten() {
                        let results = parser.parse_string(&source);
                        let Some(tree) = results.tree.filter(|_| results.valid) else { continue };
                        let (mut nodes, mut kinds) = (Vec::new(), Vec::new());
                        names_in_statements(&tree, &mut nodes, &mut kinds);
                        let mut lost = Vec::new();
                        lost.extend(kinds.into_iter().filter(|k| !statements.contains(k)).map(|k| format!("statement {k}")));
                        // What stands below a `name` or an `integer` is looked up as well.
                        let mut below = Vec::new();
                        for node in nodes.iter().filter(|n| n.is_node_named("name") || n.is_node_named("integer")) {
                            names_below(node, &mut below);
                        }
                        if !below.is_empty() {
                            let model = analyze(&tree, Options::of(Dialect::MicroFocus));
                            let is_known = |name: &Rc<Tree>| {
                                model.programs.iter().flat_map(|p| &p.references).any(|r| {
                                    std::iter::successors(Some(r.node.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, name))
                                })
                            };
                            lost.extend(below.iter().filter(|n| !is_known(n)).map(|n| {
                                let p = cobaltite_semantics::place(n);
                                format!("{}: a name below a kind of name is not looked up", p.rules.join("/"))
                            }));
                        }
                        for node in nodes {
                            let p = cobaltite_semantics::place(&node);
                            names.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(statement) = p.rules.first() else { continue };
                            let key = (statement.clone(), path_of_tree(&p), p.phrase.join(" "), p.number);
                            // What the analysis asks of the tree, bit by bit, is what the written place has.
                            let (asked, written) = (cobaltite_semantics::answer_of(&node), by_place(&p));
                            if asked != written {
                                lost.push(format!("{}\t{}\tthe tree gives {asked:?}, the written place {written:?}", key.0, key.1));
                            }
                            // A name inside a literal or behind LENGTH OF inside a kind of name is no place of the
                            // walk: it is measured, always.
                            if is_measured_inside(&p) {
                                if by_place(&p) != Some(Answer::Uses(Access::Length)) {
                                    lost.push(format!("{}\t{}\t[{}] {} is not measured", key.0, key.1, key.2, key.3));
                                }
                            } else if !walked.contains(&key) {
                                lost.push(format!("{}\t{}\t[{}] {}", key.0, key.1, key.2, key.3));
                            }
                        }
                        if !lost.is_empty() {
                            let mut m = missing.lock().unwrap();
                            for l in lost {
                                m.entry(l).or_insert_with(|| file.strip_prefix(&root).unwrap_or(file).display().to_string());
                            }
                        }
                    }
                }
            });
        }
    });
    let missing = missing.into_inner().unwrap();
    assert!(names.into_inner() > 100_000);
    let told: Vec<String> = missing.iter().map(|(m, f)| format!("{m}\t{f}")).collect();
    assert!(told.is_empty(), "{} places of trees are not in the walk:\n{}", told.len(), told.join("\n"));
}
