//! Where CICS goes from a command which fails, or which receives a key: to the labels of HANDLE
//! CONDITION, AID and ABEND (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 314 to
//! 320, 418, 424; Application Programming Guide SC34-7401-00, pp. 361 to 366, 372, 819).
//!
//! Which of them may be active at a command is found along the control flow: a [`Fact`] for what a
//! HANDLE, IGNORE, PUSH or POP says, from the statement on until another one ends it. The ways to the
//! labels are ways of that flow too, so this is done until there are no further ones.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::OnceLock;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{Case, Flow, StepId, StepKind};
use cobaltite_semantics::text_of;

use super::control::Node;

/// What is said for a condition, a key or an abend.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
enum Action {
    /// Nothing was said: for a condition ERROR counts.
    Absent,
    /// IGNORE, a name without a label, or a label which is not known: control goes to no label.
    Nowhere,
    Label(StepId),
    /// HANDLE ABEND LABEL which was cancelled, or is executed: until RESET.
    Off(StepId),
}

/// The name, what is said for it, and by how many PUSH HANDLE it is suspended.
type Fact = (String, Action, u8);

/// More PUSH HANDLE than these are not told apart.
const DEEPEST: u8 = 8;

const ERROR: &str = "ERROR";
const ABEND: &str = "ABEND";
const FILENOTFOUND: &str = "FILENOTFOUND";
/// Not a name: its fact tells how many PUSH HANDLE there were since the start of the program.
const BOTTOM: &str = "";

/// The words of a command, without their values.
struct Command {
    words: Vec<String>,
}

fn command(statement: &Rc<Tree>) -> Option<Command> {
    fn below(node: &Rc<Tree>) -> Option<Rc<Tree>> {
        if node.is_node_named("cicsStatement") {
            return Some(node.clone());
        }
        node.children().iter().find_map(below)
    }
    // Without comments: their words are no options.
    let exec = statement.children().into_iter().find(|c| c.is_node_named("execCICSStatement"))?;
    let text = text_of(&*below(&exec)?).to_uppercase();
    let mut words: Vec<String> = Vec::new();
    let (mut depth, mut is_open) = (0, false);
    let mut quote = None;
    for c in text.chars() {
        let is_word = depth == 0 && (c.is_alphanumeric() || c == '-' || c == '_');
        match c {
            _ if quote.is_some() => quote = quote.filter(|&q| q != c),
            '\'' | '"' => quote = Some(c),
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if is_word && is_open => words.last_mut().expect("one is open").push(c),
            _ if is_word => words.push(c.to_string()),
            _ => {}
        }
        is_open = is_word && quote.is_none();
    }
    // "equivalent to FILENOTFOUND" (CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1, p. 98).
    words.iter_mut().filter(|w| *w == "DSIDERR").for_each(|w| *w = FILENOTFOUND.to_string());
    (!words.is_empty()).then_some(Command { words })
}

/// The words of each command and its conditions, in brackets those for which ERROR does not stand: `cics_conditions.tsv`.
fn table() -> &'static [(Vec<&'static str>, Vec<&'static str>)] {
    static TABLE: OnceLock<Vec<(Vec<&str>, Vec<&str>)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let lines = include_str!("cics_conditions.tsv").lines().filter(|l| !l.starts_with('#'));
        lines
            .map(|l| {
                let mut columns = l.split('\t');
                let words = columns.next().unwrap_or_default().split(' ').collect();
                (words, columns.nth(1).unwrap_or_default().split_whitespace().collect())
            })
            .collect()
    })
}

/// Whether a condition is one of a command in the table, or the one for all.
fn is_known(name: &str) -> bool {
    static NAMES: OnceLock<HashSet<&str>> = OnceLock::new();
    let names = NAMES.get_or_init(|| table().iter().flat_map(|(_, all)| all).map(|c| c.trim_matches(['(', ')'])).collect());
    name == ERROR || names.contains(name)
}

/// Whether a statement is a HANDLE or IGNORE CONDITION with a condition which no command in the table has.
pub(crate) fn names_unknown_condition(statement: &Rc<Tree>) -> bool {
    let Some(c) = command(statement) else { return false };
    let is_option = |w: &str| ["RESP", "RESP2", "NOHANDLE"].contains(&w);
    (c.is("HANDLE", "CONDITION") || c.is("IGNORE", "CONDITION")) && c.words[2..].iter().any(|w| !is_option(w) && !is_known(w))
}

/// The HANDLE ABEND RESET to which control can come from an entry of the program without a HANDLE ABEND with LABEL or PROGRAM before
/// it. If this program is the one of a HANDLE ABEND PROGRAM, such a RESET makes that exit active again, and the next abend enters
/// the program once more (SC34-7401-00, p. 372). After one of its own the exit is a label or another program.
///
/// `flow` still has the ways to the labels. A declarative section is entered by itself, at a statement which fails, so what stands before
/// it is not known. What follows a PERFORM counts only if control comes to the end of its last procedure. Which exit a POP HANDLE brings
/// back is not followed: with a PUSH or POP HANDLE in the program each RESET counts which is reached.
pub(crate) fn resets_of_outside(flow: &Flow) -> Vec<StepId> {
    let commands: Vec<Option<Command>> = flow.steps.iter().map(|s| if let StepKind::Statement(t) = &s.kind { command(t) } else { None }).collect();
    let is_abend = |c: &Command| c.is("HANDLE", ABEND);
    if !commands.iter().flatten().any(|c| is_abend(c) && c.has("RESET")) {
        return Vec::new();
    }
    let has_stack = commands.iter().flatten().any(|c| c.is("PUSH", "HANDLE") || c.is("POP", "HANDLE"));
    let (mut seen, mut todo, mut found) = (vec![false; flow.steps.len()], flow.entries.clone(), Vec::new());
    todo.extend(flow.declaratives.iter().map(|&d| flow.procedures[d].0));
    while let Some(at) = todo.pop() {
        if std::mem::replace(&mut seen[at], true) {
            continue;
        }
        if let Some(c) = commands[at].as_ref().filter(|c| is_abend(c)) {
            if c.has("RESET") {
                found.push(at);
            } else if !has_stack && (c.has("LABEL") || c.has("PROGRAM")) {
                continue;
            }
        }
        match flow.steps[at].kind {
            // What follows it comes after the end of its last procedure.
            StepKind::Perform { first, .. } => {
                todo.push(flow.procedures[first].0);
                continue;
            }
            StepKind::End(p) => {
                let performs = flow.steps.iter().filter(|s| matches!(s.kind, StepKind::Perform { last, .. } if last == p));
                todo.extend(performs.flat_map(|s| s.next.iter().copied()));
            }
            StepKind::Statement(_) | StepKind::Start(_) | StepKind::Round(_) | StepKind::Finish => {}
        }
        todo.extend(flow.steps[at].next.iter().copied());
    }
    found.sort_unstable();
    found
}

impl Command {
    fn has(&self, word: &str) -> bool {
        self.words.iter().any(|w| w == word)
    }

    fn is(&self, first: &str, second: &str) -> bool {
        self.words[0] == first && self.words.get(1).is_some_and(|w| w == second)
    }

    /// Its conditions, `None` if they are not known.
    fn conditions(&self) -> Option<&'static [&'static str]> {
        // INQUIRE is also of the system programming interface: there a second word is no option of a command which is here.
        let is_second = |w: &&str| self.words[0] != "INQUIRE" || self.words.get(1).is_some_and(|x| x == w);
        let of = table().iter().filter(|(words, _)| words[0] == self.words[0] && words[1..].iter().all(|w| self.has(w)) && words.get(1).is_none_or(is_second));
        of.max_by_key(|(words, _)| words.len()).map(|x| &x.1[..])
    }

    /// Control comes back whatever happens, but for an abend.
    fn is_exempt(&self) -> bool {
        ["RESP", "RESP2", "NOHANDLE"].iter().any(|w| self.has(w))
    }

    /// Whether the task may end in it: with a condition, by ABEND, or in the program which LINK starts.
    fn may_abend(&self) -> bool {
        if self.words[0] == ABEND {
            return !self.has("CANCEL");
        }
        self.conditions().is_none_or(|c| !c.is_empty())
    }
}

/// The HANDLE CONDITION, AID, ABEND, IGNORE CONDITION, PUSH and POP HANDLE of a statement, with the
/// labels that its names have.
struct Handling {
    labels: Vec<(String, StepId)>,
}

pub(crate) struct Handles {
    commands: HashMap<StepId, Command>,
    handling: HashMap<StepId, Handling>,
    /// All names for which a statement of the program says something.
    names: BTreeSet<String>,
}

/// A set of facts by their numbers in [`Facts`].
type Bits = Vec<u64>;

/// Adds the others to a set; whether there were new ones.
fn add(to: &mut Bits, others: &Bits) -> bool {
    if to.len() < others.len() {
        to.resize(others.len(), 0);
    }
    let mut is_more = false;
    for (a, b) in to.iter_mut().zip(others) {
        is_more |= *b & !*a != 0;
        *a |= *b;
    }
    is_more
}

/// The numbers of the facts of a program: a set of them is at each statement.
#[derive(Default)]
struct Facts {
    all: Vec<Fact>,
    numbers: HashMap<Fact, usize>,
    /// An active exit for abends, the same one while it is executed, and its label.
    exits: Vec<(usize, usize, StepId)>,
}

impl Facts {
    fn number(&mut self, fact: &Fact) -> usize {
        if let Some(&n) = self.numbers.get(fact) {
            return n;
        }
        let n = self.all.len();
        self.all.push(fact.clone());
        self.numbers.insert(fact.clone(), n);
        if let (name, Action::Label(l), 0) = fact {
            if name == ABEND {
                let off = self.number(&(name.clone(), Action::Off(*l), 0));
                self.exits.push((n, off, *l));
            }
        }
        n
    }

    fn set(&mut self, facts: &BTreeSet<Fact>) -> Bits {
        let mut bits = Bits::new();
        for n in facts.iter().map(|f| self.number(f)) {
            put(&mut bits, n);
        }
        bits
    }

    fn of(&self, bits: &Bits) -> BTreeSet<Fact> {
        self.all.iter().enumerate().filter(|(n, _)| has(bits, *n)).map(|(_, f)| f.clone()).collect()
    }

    /// While the exit for abends is executed, it is not active.
    fn without_exit(&self, bits: &Bits) -> Bits {
        let mut out = bits.clone();
        for &(exit, off, _) in self.exits.iter().filter(|e| has(bits, e.0)) {
            out[exit / 64] &= !(1 << (exit % 64));
            put(&mut out, off);
        }
        out
    }
}

fn put(bits: &mut Bits, n: usize) {
    if bits.len() <= n / 64 {
        bits.resize(n / 64 + 1, 0);
    }
    bits[n / 64] |= 1 << (n % 64);
}

fn has(bits: &Bits, n: usize) -> bool {
    bits.get(n / 64).is_some_and(|w| w >> (n % 64) & 1 != 0)
}

/// How control goes from one node to another.
#[derive(Clone, Copy)]
struct By {
    went_on: bool,
    failed: bool,
}

impl By {
    fn of(cases: &BTreeSet<String>) -> By {
        By {
            went_on: cases.iter().any(|c| !c.starts_with("cics:")),
            failed: cases.iter().any(|c| c.starts_with("cics:") && c != "cics:ABEND"),
        }
    }
}

/// How control goes through a program.
pub(crate) struct Ways<'a> {
    pub nodes: &'a [Node],
    pub entries: &'a [Node],
    pub edges: &'a Edges,
    /// The first nodes of each label.
    pub labels: HashMap<StepId, Vec<Node>>,
}

/// The edges between nodes, with their cases.
pub(crate) type Edges = BTreeMap<(Node, Node), BTreeSet<String>>;

/// What is active at each node.
struct Active {
    facts: Facts,
    at: HashMap<Node, Bits>,
}

/// From where all of these nodes are reached: those to which none of the others leads, and all of a loop to which nothing
/// outside of it leads. It does not depend on their order.
fn sources(nodes: &[Node], next: impl Fn(Node) -> Vec<Node>) -> Vec<Node> {
    let is_one: HashSet<Node> = nodes.iter().copied().collect();
    let mut after: HashMap<Node, Vec<Node>> = HashMap::new();
    let mut before: HashMap<Node, Vec<Node>> = HashMap::new();
    for &n in nodes {
        for to in next(n).into_iter().filter(|to| is_one.contains(to)) {
            after.entry(n).or_default().push(to);
            before.entry(to).or_default().push(n);
        }
    }
    // The nodes in the order in which a walk in depth is done with them.
    let of = |ways: &HashMap<Node, Vec<Node>>, n: Node, i: usize| ways.get(&n).and_then(|all| all.get(i)).copied();
    let (mut seen, mut done) = (HashSet::new(), Vec::new());
    for &n in nodes {
        if !seen.insert(n) {
            continue;
        }
        let mut path = vec![(n, 0)];
        while let Some((at, i)) = path.last_mut() {
            *i += 1;
            match of(&after, *at, *i - 1) {
                Some(to) if seen.insert(to) => path.push((to, 0)),
                Some(_) => {}
                None => {
                    done.push(*at);
                    path.pop();
                }
            }
        }
    }
    let walk = |from: Node, ways: &HashMap<Node, Vec<Node>>, seen: &mut HashSet<Node>| {
        let mut all = vec![from];
        seen.insert(from);
        let mut i = 0;
        while i < all.len() {
            let there = ways.get(&all[i]).into_iter().flatten().copied().filter(|&n| seen.insert(n)).collect::<Vec<_>>();
            all.extend(there);
            i += 1;
        }
        all
    };
    // Of those which no earlier one of these leads to, the last done is in a loop to which nothing leads, or alone.
    let (mut reached, mut out) = (HashSet::new(), Vec::new());
    for &n in done.iter().rev() {
        if !reached.contains(&n) {
            walk(n, &after, &mut reached);
            out.extend(walk(n, &before, &mut HashSet::new()));
        }
    }
    out
}

/// The key of a HANDLE AID; a condition of the same name is another one.
fn key(name: &str) -> String {
    format!("AID {name}")
}

impl Handles {
    /// `None` if the program has no labels for CICS. The ways from each HANDLE to its labels are
    /// taken out of the flow.
    pub fn take(flow: &mut Flow) -> Option<Handles> {
        let has_labels = flow.steps.iter().any(|s| s.cases.iter().any(|c| matches!(c.1, Case::Cics(_))));
        if !has_labels {
            return None;
        }
        let mut all = Handles { commands: HashMap::new(), handling: HashMap::new(), names: BTreeSet::from([ERROR.to_string(), ABEND.to_string()]) };
        for (at, s) in flow.steps.iter_mut().enumerate() {
            let StepKind::Statement(t) = &s.kind else { continue };
            let Some(c) = command(t) else { continue };
            let mut labels = Vec::new();
            s.cases.retain(|(to, case)| match case {
                Case::Cics(name) => {
                    let name = if name == "DSIDERR" { FILENOTFOUND } else { name.as_str() };
                    labels.push((name.to_string(), *to));
                    false
                }
                _ => true,
            });
            let next: Vec<StepId> = s.cases.iter().map(|x| x.0).collect();
            s.next.retain(|n| next.contains(n));
            if c.is("HANDLE", "CONDITION") || c.is("IGNORE", "CONDITION") {
                all.names.extend(c.words[2..].iter().cloned());
            } else if c.is("HANDLE", "AID") {
                all.names.extend(c.words[2..].iter().map(|w| key(w)));
            }
            if c.words.get(1).is_some_and(|w| w == "HANDLE") || matches!(&c.words[0][..], "HANDLE" | "IGNORE") {
                all.handling.insert(at, Handling { labels });
            }
            all.commands.insert(at, c);
        }
        Some(all)
    }

    /// What is active when the program starts.
    fn start(&self) -> BTreeSet<Fact> {
        self.names.iter().map(|n| (n.clone(), Action::Absent, 0)).chain([(BOTTOM.to_string(), Action::Absent, 0)]).collect()
    }

    /// What is active after a statement.
    fn after(&self, node: Node, before: &BTreeSet<Fact>) -> BTreeSet<Fact> {
        let Node::Statement(step) = node else { return before.clone() };
        let (Some(c), Some(h)) = (self.commands.get(&step), self.handling.get(&step)) else { return before.clone() };
        let mut now = before.clone();
        let says = |now: &mut BTreeSet<Fact>, name: String, word: &str| {
            now.retain(|f| f.2 != 0 || f.0 != name);
            let labels = h.labels.iter().filter(|l| l.0 == word).map(|l| Action::Label(l.1));
            let mut all: Vec<Action> = labels.collect();
            if all.is_empty() {
                all.push(Action::Nowhere);
            }
            now.extend(all.into_iter().map(|a| (name.clone(), a, 0)));
        };
        if c.words[0] == "PUSH" {
            now = before.iter().map(|(n, a, level)| (n.clone(), *a, (level + 1).min(DEEPEST))).collect();
            now.extend(self.names.iter().map(|n| (n.clone(), Action::Absent, 0)));
        } else if c.words[0] == "POP" {
            // Without a PUSH before it, it fails and changes nothing.
            let is_bottom = before.contains(&(BOTTOM.to_string(), Action::Absent, 0));
            now.retain(|f| is_bottom && f.2 == 0 || f.2 == DEEPEST);
            now.extend(before.iter().filter(|f| f.2 > 0).map(|(n, a, level)| (n.clone(), *a, level - 1)));
        } else if c.is("HANDLE", ABEND) {
            if c.has("PROGRAM") || c.has("LABEL") {
                says(&mut now, ABEND.to_string(), ABEND);
            } else {
                let is_reset = c.has("RESET");
                let turned = |a: Action| match a {
                    Action::Off(l) if is_reset => Action::Label(l),
                    Action::Label(l) if !is_reset => Action::Off(l),
                    a => a,
                };
                now = before.iter().map(|(n, a, level)| (n.clone(), if n == ABEND && *level == 0 { turned(*a) } else { *a }, *level)).collect();
            }
        } else if c.is("HANDLE", "AID") {
            c.words[2..].iter().for_each(|w| says(&mut now, key(w), w));
        } else {
            c.words.get(2..).unwrap_or_default().iter().for_each(|w| says(&mut now, w.clone(), if c.words[0] == "IGNORE" { BOTTOM } else { w }));
        }
        now
    }

    /// The labels to which control may go from a command, with the case.
    fn labels(&self, step: StepId, active: &BTreeSet<Fact>) -> Vec<(StepId, Case)> {
        let Some(c) = self.commands.get(&step) else { return Vec::new() };
        let conditions = c.conditions();
        // One of which no page tells can be at any command, but for those which only say what is done.
        let is_any = |name: &str| !is_known(name) && !self.handling.contains_key(&step);
        let can_have = |name: &str| is_any(name) || conditions.is_none_or(|all| all.iter().any(|c| c.trim_matches(['(', ')']) == name));
        // Whether it has one for which nothing may be said.
        let is_open = |c: &str| !c.starts_with('(') && (!self.names.contains(c) || active.contains(&(c.to_string(), Action::Absent, 0)));
        let is_error = || conditions.is_none_or(|all| all.iter().any(|c| is_open(c)));
        let mut out = Vec::new();
        for (name, action, level) in active {
            let (Action::Label(to), 0) = (action, level) else { continue };
            let goes = match name.strip_prefix("AID ") {
                // "HANDLE AID applies only to RECEIVE commands in the same program."
                Some(_) => c.words[0] == "RECEIVE" && !c.is_exempt(),
                None if name == ABEND => c.may_abend(),
                None if name == ERROR => !c.is_exempt() && is_error(),
                None => !c.is_exempt() && can_have(name),
            };
            if goes {
                out.push((*to, Case::Cics(name.strip_prefix("AID ").unwrap_or(name).to_string())));
            }
        }
        out
    }

    /// The steps of the labels of HANDLE.
    pub fn label_steps(&self) -> BTreeSet<StepId> {
        self.handling.values().flat_map(|h| h.labels.iter().map(|l| l.1)).collect()
    }

    /// Adds the ways from the commands to the labels, for what is active at them as control goes along `ways`: from the
    /// entries of the program on; then also from what is not reached from there, with a label only if control gets to it;
    /// then from all that is left. Whether there were further ones: only then the next `phase` counts.
    pub fn link(&self, flow: &mut Flow, ways: &Ways, phase: usize) -> bool {
        let mut next: HashMap<Node, Vec<(Node, By)>> = HashMap::new();
        for ((a, b), cases) in ways.edges {
            next.entry(*a).or_default().push((*b, By::of(cases)));
        }
        let mut found = Active { facts: Facts::default(), at: HashMap::new() };
        self.follow(ways.entries, &next, ways, &mut found);
        for i in 0..phase {
            let left: Vec<Node> = ways.nodes.iter().copied().filter(|n| !found.at.contains_key(n)).collect();
            let all_of = |n: Node| {
                let labels = match n {
                    Node::Statement(s) if i == 0 => self.handling.get(&s).map(|h| &h.labels[..]).unwrap_or_default(),
                    _ => &[],
                };
                let labels = labels.iter().flat_map(|l| ways.labels[&l.1].iter().copied());
                next.get(&n).into_iter().flatten().map(|x| x.0).chain(labels).collect::<Vec<_>>()
            };
            self.follow(&sources(&left, all_of), &next, ways, &mut found);
        }
        self.add_ways(flow, &found)
    }

    /// What is active from these nodes on. It does not change what is known of the nodes before.
    fn follow(&self, from: &[Node], next: &HashMap<Node, Vec<(Node, By)>>, ways: &Ways, found: &mut Active) {
        let known: HashSet<Node> = found.at.keys().copied().collect();
        let start = found.facts.set(&self.start());
        let mut todo: VecDeque<Node> = from.iter().copied().collect();
        let mut waits: HashSet<Node> = from.iter().copied().collect();
        found.at.extend(from.iter().map(|&n| (n, start.clone())));
        while let Some(node) = todo.pop_front() {
            waits.remove(&node);
            let before = found.at[&node].clone();
            let is_handling = matches!(node, Node::Statement(s) if self.handling.contains_key(&s));
            let after = if is_handling { found.facts.set(&self.after(node, &found.facts.of(&before))) } else { before.clone() };
            let mut goes: Vec<(Node, &Bits)> = Vec::new();
            for &(to, by) in next.get(&node).into_iter().flatten() {
                goes.extend(by.went_on.then_some((to, &after)));
                // A command which fails does nothing.
                goes.extend(by.failed.then_some((to, &before)));
            }
            // Any statement may end with a program check, and then the exit for abends is executed, which is not active in itself
            // (SC34-7401-00, p. 372).
            let ended = found.facts.without_exit(&before);
            let exits = found.facts.exits.iter().filter(|e| matches!(node, Node::Statement(_)) && has(&before, e.0));
            goes.extend(exits.flat_map(|e| &ways.labels[&e.2]).map(|&to| (to, &ended)));
            for (to, facts) in goes {
                if known.contains(&to) {
                    continue;
                }
                let is_new = !found.at.contains_key(&to);
                if (add(found.at.entry(to).or_default(), facts) || is_new) && waits.insert(to) {
                    todo.push_back(to);
                }
            }
        }
    }

    fn add_ways(&self, flow: &mut Flow, found: &Active) -> bool {
        let mut is_more = false;
        for (&node, bits) in &found.at {
            let Node::Statement(step) = node else { continue };
            if !self.commands.contains_key(&step) {
                continue;
            }
            for way in self.labels(step, &found.facts.of(bits)) {
                let s = &mut flow.steps[step];
                if !s.cases.contains(&way) {
                    if !s.next.contains(&way.0) {
                        s.next.push(way.0);
                    }
                    s.cases.push(way);
                    is_more = true;
                }
            }
        }
        is_more
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conditions(text: &str) -> Option<&'static [&'static str]> {
        let words: Vec<String> = text.split(' ').map(String::from).collect();
        Command { words }.conditions()
    }

    /// SC34-7402-00: the longest form which a command has counts (pp. 444, 600, 671, 687).
    #[test]
    fn conditions_by_the_words_of_a_command() {
        assert!(conditions("READ FILE INTO RIDFLD").unwrap().contains(&"NOTFND"));
        assert!(!conditions("SEND CONTROL ERASE").unwrap().contains(&"LENGERR"));
        assert!(conditions("START TRANSID CHANNEL").unwrap().contains(&"CHANNELERR"));
        assert!(!conditions("START TRANSID FROM").unwrap().contains(&"CHANNELERR"));
        assert!(conditions("XCTL PROGRAM").unwrap().contains(&"PGMIDERR"));
        assert!(conditions("ACQUIRE PROCESSTYPE PROCESS").unwrap().contains(&"PROCESSERR"));
        assert_eq!(conditions("ASKTIME ABSTIME"), Some(&[][..]));
        // Of the system programming interface, which has another manual.
        assert_eq!(conditions("INQUIRE FILE"), None);
        assert_eq!(conditions("ACQUIRE TERMINAL"), None);
        assert_eq!(conditions("INQUIRE TASK ACTIVITYID"), None);
        assert!(conditions("INQUIRE ACTIVITYID EVENT").is_some());
    }

    /// The default action of SC34-7402-00: a condition which does not end the task is not one for ERROR (p. 318), and the same
    /// condition may end it in another command.
    #[test]
    fn conditions_which_do_not_end_the_task() {
        let goes_on = [
            ("ENQ", "ENQBUSY"),
            ("WRITE JOURNALNAME", "NOJBUFSP"),
            ("GETMAIN", "NOSTG"),
            ("READQ TD", "QBUSY"),
            ("ALLOCATE", "SESSBUSY"),
            ("ALLOCATE", "SYSBUSY"),
            ("RECEIVE", "EOC"),
            ("RECEIVE", "RDATT"),
            ("RECEIVE", "SIGNAL"),
            ("RECEIVE MAP", "EOC"),
            ("RECEIVE MAP", "RDATT"),
            ("SEND CONTROL", "WRBRK"),
            ("SEND PAGE", "RETPAGE"),
            ("DELAY", "EXPIRED"),
            ("SEND MAP", "OVERFLOW"),
            ("WAIT SIGNAL", "SIGNAL"),
            ("ROUTE", "RTEFAIL"),
            ("ROUTE", "RTESOME"),
            ("WRITEQ TS", "NOSPACE"),
            ("LINK", "RESUNAVAIL"),
            ("RECEIVE PARTN", "LENGERR"),
        ];
        for (command, name) in goes_on {
            assert!(conditions(command).unwrap().contains(&&format!("({name})")[..]), "{command} {name}");
        }
        // Pages 191, 863 and 844.
        for (command, name) in [("DUMP TRANSACTION", "NOSTG"), ("WRITEQ TS", "IOERR"), ("WRITE", "NOSPACE")] {
            assert!(conditions(command).unwrap().contains(&name), "{command} {name}");
        }
    }

    /// SC33-0512-1, p. 283, for INVTSREQ; no page has the last ones.
    #[test]
    fn conditions_which_a_command_has() {
        assert!(conditions("RETRIEVE INTO").unwrap().contains(&"INVTSREQ"));
        assert!(["ERROR", "NOTFND", "EOC", "INVTSREQ", FILENOTFOUND].iter().all(|n| is_known(n)));
        assert!(!["NOTFOUND", "RESP", ""].iter().any(|n| is_known(n)));
    }

    #[test]
    fn sources_do_not_depend_on_the_order() {
        // 1 leads to 2, 3 and 4 are a loop which leads to 5, 6 is alone.
        let next = |n: Node| match n {
            Node::Statement(1) => vec![Node::Statement(2)],
            Node::Statement(3) => vec![Node::Statement(4)],
            Node::Statement(4) => vec![Node::Statement(3), Node::Statement(5)],
            _ => Vec::new(),
        };
        let mut nodes: Vec<Node> = (1..7).map(Node::Statement).collect();
        for _ in 0..2 {
            assert_eq!(sources(&nodes, next).into_iter().collect::<BTreeSet<_>>(), [1, 3, 4, 6].map(Node::Statement).into());
            nodes.reverse();
        }
    }

    /// Each line has a page, names in order, and no command twice.
    #[test]
    fn the_table_of_conditions_is_in_order() {
        let lines: Vec<&str> = include_str!("cics_conditions.tsv").lines().filter(|l| !l.starts_with('#')).collect();
        assert!(lines.windows(2).all(|w| w[0].split('\t').next() < w[1].split('\t').next()));
        for l in lines {
            let columns: Vec<&str> = l.split('\t').collect();
            assert!(columns.len() == 3 && columns[1].starts_with(|c: char| c.is_ascii_digit()), "{l}");
            let names: Vec<&str> = columns[2].split_whitespace().map(|n| n.strip_prefix('(').and_then(|n| n.strip_suffix(')')).unwrap_or(n)).collect();
            assert!(names.is_sorted() && names.iter().all(|n| n.len() > 2), "{l}");
        }
    }
}
