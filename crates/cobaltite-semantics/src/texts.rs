//! What text an item can have at some step of a program, as far as the program
//! itself tells: from literals which are moved to it or put together by STRING,
//! with gaps for what comes from elsewhere.
//!
//! It goes back from that step to wherever the item was given a value last.
//! As [`Flow`] does not look at conditions, there can be several such places.

use std::cell::{Cell as Shared, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::calls::text_in;
use crate::flow::{StepId, StepKind};
use crate::syntax::*;
use crate::uses::{self, Use};
use crate::*;

/// Stands for text which is not known, of any length.
pub(crate) const HOLE: char = '\u{FFFC}';

/// So many different texts are followed up.
const MOST: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cell {
    Char(char),
    /// One character which is not known.
    Any,
    /// The same, as it was not given a value.
    Unset,
    /// Any number of characters.
    Gap,
}

use Cell::{Any, Char, Gap, Unset};

type Text = Vec<Cell>;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Question {
    Before(ItemId, StepId),
    Built(StepId),
}

pub(crate) struct Texts<'a> {
    p: &'a Program,
    programs: &'a [Program],
    id: ProgramId,
    targets: HashMap<*const Tree, Target>,
    back: Back,
    /// What is being worked out, and whether that needed itself.
    open: RefCell<HashMap<Question, bool>>,
    /// How much more to try.
    left: Shared<usize>,
    /// Whether the SQL is that of Pro*COBOL, and whether VARCHAR=YES (G 4-21, 14-31).
    oracle: bool,
    varchar: bool,
}

/// Where an item is given a value.
struct Writes<'a> {
    at: BTreeMap<StepId, Vec<&'a Use>>,
    /// It may also happen elsewhere.
    elsewhere: bool,
}

/// A part of a STRING statement, and up to what it is taken.
struct Part {
    node: Rc<Tree>,
    until: Until,
}

#[derive(Clone)]
enum Until {
    Size,
    Text(Rc<Tree>),
}

struct Build {
    parts: Vec<Part>,
    into: Rc<Tree>,
    pointer: Option<Rc<Tree>>,
}

/// What a name stands for, by the resolved names of a program: that of a node, or of the first one in it.
pub(crate) fn target_in(targets: &HashMap<*const Tree, Target>, node: &Rc<Tree>) -> Option<Target> {
    if let Some(&t) = targets.get(&Rc::as_ptr(node)) {
        return Some(t);
    }
    let skip = ["subscript", "referenceModifier", "qualifier"];
    let inside = node.children().into_iter().filter(|c| c.is_node() && !skip.iter().any(|s| c.is_node_named(s)));
    inside.into_iter().find_map(|c| target_in(targets, &c))
}

impl<'a> Texts<'a> {
    pub fn new(programs: &'a [Program], id: ProgramId, oracle: bool, varchar: bool) -> Texts<'a> {
        let p = &programs[id];
        let resolved = |r: &Reference| if let Outcome::Resolved(t) = r.outcome { Some((Rc::as_ptr(&r.node), t)) } else { None };
        Texts {
            p,
            programs,
            id,
            targets: p.references.iter().filter_map(resolved).collect(),
            back: Back::new(&p.flow),
            open: RefCell::default(),
            left: Shared::new(0),
            oracle,
            varchar,
        }
    }

    /// What a name refers to, outside of its subscripts and qualifiers.
    pub fn target(&self, node: &Rc<Tree>) -> Option<Target> {
        target_in(&self.targets, node)
    }

    /// Whether the two items of a group are those of a VARCHAR: PIC X(n) VARYING, or the
    /// implicit group at level 49 which is one only with VARCHAR=YES, or for another precompiler
    /// than Pro*COBOL (G 4-21, 14-31).
    fn is_varying(&self, group: ItemId, length: ItemId, text: ItemId) -> bool {
        let items = &self.p.items;
        let varying_clause = items[length].is_varying_part() && items[text].is_varying_part();
        let implicit = items[length].level == 49
            && items[text].level == 49
            && items[group].level <= 48
            && (!self.oracle || self.varchar);
        varying_clause || implicit
    }

    /// What can be in an item when a step is executed. `None` stands for a text
    /// of which nothing is known. Never empty.
    pub fn at(&self, name: &Rc<Tree>, step: StepId) -> Vec<Option<String>> {
        self.left.set(1000);
        let found = match self.target(name) {
            Some(Target { program, definition: Definition::Item(i) }) if program == self.id => {
                // Of a VARCHAR, which has its length first, only the text.
                let text = match self.p.items[i].children[..] {
                    [length, text] if self.is_varying(i, length, text) => text,
                    _ => i,
                };
                self.before(text, step)
            }
            Some(Target { program, definition: Definition::Constant(c) }) => {
                text_in(&self.programs[program].constants[c].value).map(|t| vec![known(&t)]).unwrap_or_default()
            }
            _ => Vec::new(),
        };
        let mut out = Vec::new();
        for t in found {
            // The program would not use an item which is still empty.
            if t.iter().all(|c| matches!(c, Unset | Char(' '))) {
                continue;
            }
            let text = render(&t);
            if !out.contains(&text) {
                out.push(text);
            }
        }
        if out.is_empty() {
            out.push(None);
        }
        out
    }

    /// Answers a question, which can depend on its own answer in a loop.
    fn ask(&self, question: Question, answer: impl FnOnce() -> Vec<Text>) -> Vec<Text> {
        if let Some(again) = self.open.borrow_mut().get_mut(&question) {
            *again = true;
            return Vec::new();
        }
        if self.left.get() == 0 {
            return vec![vec![Gap]];
        }
        self.left.set(self.left.get() - 1);
        self.open.borrow_mut().insert(question, false);
        let mut out = answer();
        if self.open.borrow_mut().remove(&question) == Some(true) {
            match question {
                // Each round adds something to the end.
                Question::Built(_) => {
                    let longer: Vec<Text> = out.iter().map(|t| t.iter().copied().chain([Gap]).collect()).collect();
                    out.extend(longer);
                }
                Question::Before(..) => out.push(vec![Gap]),
            }
        }
        few(out)
    }

    /// What is in an item right before a step.
    fn before(&self, item: ItemId, step: StepId) -> Vec<Text> {
        self.ask(Question::Before(item, step), || self.contents(item, step))
    }

    fn contents(&self, item: ItemId, step: StepId) -> Vec<Text> {
        let x = &self.p.items[item];
        let Some(size) = self.size(item) else { return vec![vec![Gap]] };
        if self.is_in_table(item) || !(x.is_group() || is_text(x)) {
            return vec![vec![Any; size]];
        }
        let writes = self.writes(item);
        let (steps, from_start) = self.back.last(step, |s| writes.at.contains_key(&s));
        let is_initialize = |s: StepId| self.statement(s).is_some_and(|s| s.is_node_named("initializeStatement"));
        if x.is_group() {
            let in_parts = |s: &StepId| is_initialize(*s) || writes.at[s].iter().any(|u| !self.contains(u.item, item));
            if from_start || steps.iter().any(in_parts) {
                return self.parts_of(item, step);
            }
        }
        let mut out: Vec<Text> = steps.iter().flat_map(|&s| self.after(item, size, s, &writes.at[&s])).collect();
        if from_start {
            out.push(self.initial(item, size));
            // It can still have what it got in an earlier call.
            if x.section == Section::WorkingStorage && !self.p.is_initial {
                let others = writes.at.iter().filter(|(s, _)| !steps.contains(s));
                out.extend(others.flat_map(|(&s, w)| self.after(item, size, s, w)));
            }
        }
        let record = &self.p.items[self.p.record_of(item)];
        if writes.elsewhere || record.external || !self.p.flow.complete || !self.p.gaps.is_empty() {
            out.push(vec![Gap]);
        }
        out
    }

    /// The items in a group, one after the other.
    fn parts_of(&self, group: ItemId, step: StepId) -> Vec<Text> {
        let at = |i: ItemId| self.p.items[i].layout.map(|l| l.offset as usize);
        let Some(start) = at(group) else { return vec![vec![Gap]] };
        let mut out = vec![Vec::new()];
        let mut end = start;
        for &c in self.p.items[group].children.iter().filter(|&&c| self.p.items[c].redefines.is_none()) {
            let (Some(offset), Some(size)) = (at(c), self.size(c)) else { return vec![vec![Gap]] };
            let slack = vec![vec![Any; offset.saturating_sub(end)]];
            out = each(&each(&out, &slack), &self.before(c, step));
            end = offset + size;
        }
        out
    }

    /// Bytes, with all occurrences.
    fn size(&self, item: ItemId) -> Option<usize> {
        // Not worth it for longer ones.
        self.p.items[item].layout.filter(|l| !l.moves && l.total() <= 40_000).map(|l| l.total() as usize)
    }

    fn is_in_table(&self, mut item: ItemId) -> bool {
        loop {
            let x = &self.p.items[item];
            if x.occurs.is_some() || x.level == 66 {
                return true;
            }
            let Some(parent) = x.parent else { return false };
            item = parent;
        }
    }

    fn contains(&self, group: ItemId, mut item: ItemId) -> bool {
        while item != group {
            let Some(parent) = self.p.items[item].parent else { return false };
            item = parent;
        }
        true
    }

    fn writes(&self, item: ItemId) -> Writes<'a> {
        let mut out = Writes { at: BTreeMap::new(), elsewhere: false };
        for u in uses::of_storage(self.p, item).filter(|u| !matches!(u.access, Access::Read | Access::Length)) {
            // Its address may be used anywhere; not by a procedure or block of PL/SQL.
            let is_then = u.step.filter(|_| u.program == self.id).and_then(|s| self.statement(s)).is_some_and(|s| crate::embedded::changes_only_then(&s));
            out.elsewhere |= u.access == Access::Any && u.argument.is_none() && !u.in_out && !is_then;
            match u.step {
                Some(s) if u.program == self.id => out.at.entry(s).or_default().push(u),
                _ => out.elsewhere = true,
            }
        }
        out
    }

    fn initial(&self, item: ItemId, size: usize) -> Text {
        let x = &self.p.items[item];
        if !matches!(x.section, Section::WorkingStorage | Section::LocalStorage) {
            return vec![Any; size];
        }
        let mut of = item;
        loop {
            let y = &self.p.items[of];
            if let Some(value) = &y.value {
                let (Some(whole), Some(offset)) = (self.size(of), self.offset_in(of, item)) else { return vec![Gap] };
                return match self.literal(value, y.value_clause.as_ref().unwrap_or(&y.node), whole) {
                    Some(t) => slice(&fit(t, whole), offset, size),
                    None => vec![Any; size],
                };
            }
            let Some(parent) = y.parent else { return vec![Unset; size] };
            of = parent;
        }
    }

    fn offset_in(&self, group: ItemId, item: ItemId) -> Option<usize> {
        let at = |i: ItemId| self.p.items[i].layout.map(|l| l.offset);
        at(item)?.checked_sub(at(group)?).map(|o| o as usize)
    }

    /// The kind of statement a step is.
    fn statement(&self, step: StepId) -> Option<Rc<Tree>> {
        let StepKind::Statement(s) = &self.p.flow.steps[step].kind else { return None };
        s.children().into_iter().find(|c| c.is_node())
    }

    /// What a statement which changes an item leaves in it.
    fn after(&self, item: ItemId, size: usize, step: StepId, uses: &[&Use]) -> Vec<Text> {
        let found = match uses {
            [u] if self.contains(u.item, item) => self.change(item, size, step, u),
            _ => None,
        };
        found.unwrap_or_else(|| vec![vec![Any; size]])
    }

    /// `None` if it is not known.
    fn change(&self, item: ItemId, size: usize, step: StepId, u: &Use) -> Option<Vec<Text>> {
        let s = self.statement(step)?;
        let whole = &self.p.items[u.item];
        let (length, offset) = (self.size(u.item)?, self.offset_in(u.item, item)?);
        if !whole.is_group() && !is_text(whole) {
            return None;
        }
        let texts = match s.name()? {
            "moveStatement" => {
                let to = s.children_named("identifier").into_iter().find(|i| is_within(&u.node, i))?;
                let given = match s.child_named("literal") {
                    Some(l) => vec![self.literal(&text_of(&l), &l, length)?],
                    None => self.value(&s.child_named("sending")?, step),
                };
                if first_below(&to, "subscript").is_some() {
                    return None;
                }
                match first_below(&to, "referenceModifier") {
                    None => given.into_iter().map(|t| fit(t, length)).collect(),
                    Some(m) => {
                        let (start, n) = part(&m, length)?;
                        let mut out = Vec::new();
                        for old in self.before(u.item, step) {
                            for t in &given {
                                let mut new = slice(&old, 0, start);
                                new.extend(fit(t.clone(), n));
                                new.extend(slice(&old, start + n, length - start - n));
                                out.push(new);
                            }
                        }
                        out
                    }
                }
            }
            "stringStatement" => {
                let into = build(&s)?.into;
                if first_below(&into, "subscript").is_some() || first_below(&into, "referenceModifier").is_some() || !is_within(&u.node, &into) {
                    return None;
                }
                // It leaves the rest as it was, which is blank in a program
                // which works.
                self.built(step).into_iter().map(|t| fit(t, length)).collect()
            }
            "initializeStatement" if !["toValue", "replacing", "toDefault"].iter().any(|n| s.has_child(n)) => {
                return is_text(&self.p.items[item]).then(|| vec![vec![Char(' '); size]]);
            }
            _ => return None,
        };
        // Where something is after a gap is not known, unless all is taken.
        Some(if (offset, size) == (0, length) { texts } else { texts.iter().map(|t| slice(t, offset, size)).collect() })
    }

    /// What a STRING statement has written up to its end, with what is before
    /// where its pointer starts.
    fn built(&self, step: StepId) -> Vec<Text> {
        self.ask(Question::Built(step), || {
            let Some(b) = self.statement(step).and_then(|s| build(&s)) else { return vec![vec![Gap]] };
            let mut out = match &b.pointer {
                None => vec![Vec::new()],
                Some(pointer) => self.up_to(pointer, &b.into, step),
            };
            for part in &b.parts {
                let mut texts = self.value(&part.node, step);
                if let Until::Text(node) = &part.until {
                    let until = match &self.value(node, step)[..] {
                        [t] => t.iter().map(|c| if let Char(c) = c { Some(*c) } else { None }).collect::<Option<String>>(),
                        _ => None,
                    };
                    texts = texts.iter().map(|t| until.as_ref().map_or_else(|| vec![Gap], |u| cut(t, u))).collect();
                }
                out = few(each(&out, &few(texts)));
            }
            out
        })
    }

    /// What is in an item before the position which a pointer has.
    fn up_to(&self, pointer: &Rc<Tree>, into: &Rc<Tree>, step: StepId) -> Vec<Text> {
        let unknown = || vec![vec![Gap]];
        let own = |n: &Rc<Tree>| match self.target(n) {
            Some(Target { program, definition: Definition::Item(i) }) if program == self.id => Some(i),
            _ => None,
        };
        let (Some(counter), Some(item)) = (own(pointer), own(into)) else { return unknown() };
        let Some(size) = self.size(item) else { return unknown() };
        let from = |n: usize| match n {
            1 => vec![Vec::new()],
            n if n > 1 && n <= size => self.before(item, step).iter().map(|t| slice(t, 0, n - 1)).collect(),
            _ => unknown(),
        };
        let writes = self.writes(counter);
        let (steps, from_start) = self.back.last(step, |s| writes.at.contains_key(&s));
        let mut out = Vec::new();
        for s in steps {
            let Some(statement) = self.statement(s).filter(|_| writes.at[&s].len() == 1) else { return unknown() };
            let moved = statement.child_named("literal").filter(|_| statement.is_node_named("moveStatement"));
            if let Some(n) = moved.and_then(|l| text_of(&l).parse().ok()) {
                out.extend(from(n));
                continue;
            }
            // It goes on where another one ended, if that is still there.
            let before = build(&statement).filter(|b| own(&b.into) == Some(item));
            let is_there = || {
                let of_item = self.writes(item);
                self.back.last(step, |s| of_item.at.contains_key(&s)).0.contains(&s)
            };
            match before.and_then(|b| b.pointer) {
                Some(p) if own(&p) == Some(counter) && is_there() => out.extend(self.built(s)),
                _ => out.push(vec![Gap]),
            }
        }
        if from_start {
            let value = self.p.items[counter].value.as_ref().and_then(|v| v.parse().ok());
            out.extend(value.map_or_else(unknown, from));
        }
        if writes.elsewhere {
            out.push(vec![Gap]);
        }
        out
    }

    /// The text of a literal, which is at `node`; a figurative constant is repeated up to `size`.
    fn literal(&self, source: &str, node: &Tree, size: usize) -> Option<Text> {
        let is_quote = ["QUOTE", "QUOTES"].iter().any(|w| source.eq_ignore_ascii_case(w));
        match self.p.settings_at(node).rules.run.quote_is_apostrophe {
            Some(true) if is_quote => Some(vec![Char('\''); size]),
            _ => literal(source, size),
        }
    }

    /// The value of a literal, or of what an identifier stands for.
    fn value(&self, node: &Rc<Tree>, step: StepId) -> Vec<Text> {
        let unknown = || vec![vec![Gap]];
        if node.is_node_named("literal") {
            return vec![self.literal(&text_of(node), node, 1).unwrap_or_else(|| vec![Gap])];
        }
        if let Some(f) = ["function", "functionWithoutKeyword"].iter().find_map(|n| first_below(node, n)) {
            let is_trim = first_below(&f, "functionName").is_some_and(|n| name_of(&n) == "TRIM");
            let arguments = all_below(&f, "argument");
            let given = arguments.first().and_then(|a| a.child_named("identifier").or_else(|| a.child_named("literal")));
            let (Some(a), true, None) = (given, is_trim, first_below(node, "referenceModifier")) else { return unknown() };
            let (first, last) = (!says(&f, "TRAILING"), !says(&f, "LEADING"));
            return self.value(&a, step).into_iter().map(|t| trim(t, first, last)).collect();
        }
        let modifier = first_below(node, "referenceModifier");
        match self.target(node) {
            Some(Target { program, definition: Definition::Constant(c) }) if modifier.is_none() => {
                {
                    let constant = &self.programs[program].constants[c];
                    vec![self.literal(&constant.value, &constant.node, 1).unwrap_or_else(|| vec![Gap])]
                }
            }
            Some(Target { program, definition: Definition::Item(i) }) if program == self.id => {
                let Some(l) = self.p.items[i].layout else { return unknown() };
                let is_element = first_below(node, "subscript").is_some();
                let texts = if is_element { vec![vec![Any; l.size.min(40_000) as usize]] } else { self.before(i, step) };
                match modifier {
                    None => texts,
                    Some(m) => match part(&m, l.size as usize) {
                        Some((start, n)) => texts.iter().map(|t| slice(t, start, n)).collect(),
                        None => unknown(),
                    },
                }
            }
            _ => unknown(),
        }
    }
}

// -- texts -------------------------------------------------------------------

fn known(text: &str) -> Text {
    text.chars().map(Char).collect()
}

fn render(text: &Text) -> Option<String> {
    let mut out = String::new();
    for c in text {
        match c {
            Char(c) => out.push(*c),
            _ if out.ends_with(HOLE) => {}
            _ => out.push(HOLE),
        }
    }
    let out = out.trim_end();
    out.contains(|c| c != HOLE && c != ' ').then(|| out.to_string())
}

fn literal(source: &str, size: usize) -> Option<Text> {
    match source.to_uppercase().as_str() {
        "SPACE" | "SPACES" => Some(vec![Char(' '); size]),
        "ZERO" | "ZEROS" | "ZEROES" => Some(vec![Char('0'); size]),
        "QUOTE" | "QUOTES" => Some(vec![Char('"'); size]),
        n if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => Some(known(n)),
        _ => text_in(source).map(|t| known(&t)),
    }
}

fn gap_in(text: &Text) -> usize {
    text.iter().position(|c| *c == Gap).unwrap_or(usize::MAX)
}

/// As it is in an item of that size.
fn fit(mut text: Text, size: usize) -> Text {
    let is_known = gap_in(&text) >= size.min(text.len());
    if is_known {
        text.resize(size, Char(' '));
    }
    text
}

fn slice(text: &Text, start: usize, size: usize) -> Text {
    let gap = gap_in(text);
    if size == 0 {
        Vec::new()
    } else if start + size <= gap {
        let mut out: Text = text.iter().skip(start).take(size).copied().collect();
        out.resize(size, Char(' '));
        out
    } else {
        text.iter().take(gap).skip(start).copied().chain([Gap]).collect()
    }
}

/// Up to some other text in it.
fn cut(text: &Text, until: &str) -> Text {
    let until: Vec<char> = until.chars().collect();
    if until.is_empty() {
        return text.clone();
    }
    for i in 0..text.len() {
        let mut here = until.iter().zip(&text[i..]).map(|(u, c)| if let Char(c) = c { Some(u == c) } else { None });
        let fits = i + until.len() <= text.len();
        match here.find(|same| *same != Some(true)) {
            None if fits => return text[..i].to_vec(),
            // It may be in what is not known.
            Some(None) => return text[..i].iter().copied().chain([Gap]).collect(),
            _ => {}
        }
    }
    text.clone()
}

fn trim(text: Text, first: bool, last: bool) -> Text {
    let blank = |c: &Cell| *c == Char(' ');
    let start = if first { text.iter().take_while(|c| blank(c)).count() } else { 0 };
    let end = if last { text.iter().rev().take_while(|c| blank(c)).count() } else { 0 };
    let mut out = text.get(start..(text.len() - end).max(start)).unwrap_or_default().to_vec();
    // What is not known may have blanks as well.
    let is_open = |c: Option<&Cell>| c.is_some_and(|c| !matches!(c, Char(_) | Gap));
    if first && is_open(out.first()) {
        out[0] = Gap;
    }
    if last && is_open(out.last()) {
        *out.last_mut().unwrap() = Gap;
    }
    out
}

/// Each of some texts, with each of others after it.
fn each(first: &[Text], then: &[Text]) -> Vec<Text> {
    if first.len() * then.len() > 4 * MOST {
        return vec![vec![Gap]];
    }
    first.iter().flat_map(|a| then.iter().map(move |b| a.iter().chain(b).copied().collect())).collect()
}

fn few(mut texts: Vec<Text>) -> Vec<Text> {
    let mut seen = Vec::new();
    texts.retain(|t| !seen.contains(t) && {
        seen.push(t.clone());
        seen.len() <= MOST + 1
    });
    if texts.len() > MOST { vec![vec![Gap]] } else { texts }
}

// -- syntax ------------------------------------------------------------------

fn is_text(x: &DataItem) -> bool {
    let is_plain = |p: &Picture| matches!(p.category, Category::Alphabetic | Category::Alphanumeric);
    !x.is_group() && x.usage == Usage::Display && !x.justified && x.picture.as_ref().is_some_and(is_plain)
}

pub(crate) fn is_within(node: &Rc<Tree>, outer: &Rc<Tree>) -> bool {
    let mut at = Some(node.clone());
    while let Some(n) = at {
        if Rc::ptr_eq(&n, outer) {
            return true;
        }
        at = n.parent();
    }
    false
}

/// Where a reference modifier starts, from 0, and how long it is. `None` for one which leaves the item.
pub(crate) fn part(modifier: &Rc<Tree>, size: usize) -> Option<(usize, usize)> {
    let text = text_of(modifier);
    let (start, length) = text.strip_prefix('(')?.strip_suffix(')')?.split_once(':')?;
    let start = start.trim().parse::<usize>().ok()?.checked_sub(1)?;
    let length = match length.trim() {
        "" => size.checked_sub(start)?,
        n => n.parse().ok()?,
    };
    (start.checked_add(length)? <= size).then_some((start, length))
}

fn build(statement: &Rc<Tree>) -> Option<Build> {
    if !statement.is_node_named("stringStatement") {
        return None;
    }
    let mut parts: Vec<Part> = Vec::new();
    let mut without = 0;
    let (mut into, mut pointer) = (None, None);
    let mut word = String::new();
    for c in statement.children() {
        if let Some(t) = c.token() {
            match t.text().to_uppercase().as_str() {
                // Counts for all parts since the last one.
                "SIZE" => {
                    without = parts.len();
                    word.clear();
                }
                w @ ("DELIMITED" | "INTO" | "POINTER") => word = w.to_string(),
                _ => {}
            }
        } else if c.is_node_named("identifier") || c.is_node_named("literal") {
            match word.as_str() {
                "DELIMITED" => {
                    parts[without..].iter_mut().for_each(|p| p.until = Until::Text(c.clone()));
                    without = parts.len();
                    word.clear();
                }
                "INTO" => into = Some(c),
                "POINTER" => pointer = Some(c),
                _ => parts.push(Part { node: c, until: Until::Size }),
            }
        }
    }
    Some(Build { parts, into: into?, pointer })
}

/// Whether whatever an item has right before a step was put there by statements of the
/// program for which `is_it` holds: none of its values can be the initial one, nor come
/// from elsewhere. Only for a program of which the flow is known in full.
pub(crate) fn only_set_by(p: &Program, id: ProgramId, item: ItemId, step: StepId, is_it: impl Fn(StepId, &Use) -> bool) -> bool {
    let record = &p.items[p.record_of(item)];
    if !p.flow.complete || !p.gaps.is_empty() || record.external || record.global || p.items[item].global {
        return false;
    }
    let mut at: BTreeMap<StepId, Vec<&Use>> = BTreeMap::new();
    let statement = |s: StepId| {
        let StepKind::Statement(s) = &p.flow.steps[s].kind else { return None };
        s.children().into_iter().find(|c| c.is_node())
    };
    for u in uses::of_storage(p, item).filter(|u| !matches!(u.access, Access::Read | Access::Length)) {
        // Its address may be used anywhere, as in `Texts::writes`; not by a procedure or
        // block of PL/SQL.
        let is_then = u.step.filter(|_| u.program == id).and_then(statement).is_some_and(|s| crate::embedded::changes_only_then(&s));
        if u.access == Access::Any && u.argument.is_none() && !u.in_out && !is_then {
            return false;
        }
        match u.step {
            Some(s) if u.program == id => at.entry(s).or_default().push(u),
            _ => return false,
        }
    }
    let (steps, from_start) = Back::new(&p.flow).last(step, |s| at.contains_key(&s));
    !from_start && !steps.is_empty() && steps.iter().all(|s| at[s].iter().all(|u| is_it(*s, u)))
}

// -- backwards ---------------------------------------------------------------

/// The [`Flow`] the other way round.
struct Back {
    /// For each step those which it can follow directly.
    before: Vec<Vec<StepId>>,
    /// For each step the PERFORMs after the return of which it comes.
    returns: Vec<Vec<StepId>>,
    /// For each PERFORM the end of its range.
    ends: HashMap<StepId, StepId>,
    /// For the start of a section or paragraph: the PERFORMs of it.
    performs: HashMap<StepId, Vec<StepId>>,
    entries: HashSet<StepId>,
}

impl Back {
    fn new(flow: &Flow) -> Back {
        let falls = flow.reach().falls_through;
        let none = || vec![Vec::new(); flow.steps.len()];
        let mut b =
            Back { before: none(), returns: none(), ends: HashMap::new(), performs: HashMap::new(), entries: flow.entries.iter().copied().collect() };
        for (i, s) in flow.steps.iter().enumerate() {
            match s.kind {
                StepKind::Perform { first, last } => {
                    s.next.iter().for_each(|&n| b.returns[n].push(i));
                    b.ends.insert(i, flow.procedures[last].1);
                    b.performs.entry(flow.procedures[first].0).or_default().push(i);
                }
                StepKind::End(p) if !falls[p] => {}
                _ => s.next.iter().for_each(|&n| b.before[n].push(i)),
            }
        }
        b
    }

    /// The last steps before one for which something holds, and whether the
    /// start of the program can come before it without any of them.
    fn last(&self, step: StepId, is_one: impl Fn(StepId) -> bool) -> (BTreeSet<StepId>, bool) {
        let mut found = BTreeSet::new();
        let mut from_start = false;
        // Along with the PERFORM of which we are in the range, if it got there
        // from after that.
        let mut seen: HashSet<(StepId, Option<StepId>)> = HashSet::new();
        let mut todo = vec![(step, None)];
        while let Some((s, within)) = todo.pop() {
            let mut before: Vec<(StepId, Option<StepId>)> = self.before[s].iter().map(|&b| (b, within)).collect();
            before.extend(self.returns[s].iter().map(|&p| (self.ends[&p], Some(p))));
            let performs = self.performs.get(&s).map(|p| p.as_slice()).unwrap_or_default();
            match within {
                Some(p) if performs.contains(&p) => before.push((p, None)),
                Some(_) if !before.is_empty() => {}
                _ => before.extend(performs.iter().map(|&p| (p, None))),
            }
            from_start |= before.is_empty() || self.entries.contains(&s);
            for b in before {
                if is_one(b.0) {
                    found.insert(b.0);
                } else if seen.insert(b) {
                    todo.push(b);
                }
            }
        }
        (found, from_start)
    }
}
