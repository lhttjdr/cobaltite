//! The hierarchic databases, and where each PCB is in them. What calls do is after
//! "DL/I calls reference" in IMS Application Programming APIs, and "Current position in
//! the database after each call" in IMS Application Programming.

use std::cmp::Ordering;

use crate::dli::{Database, Rule, Segment};

/// A segment in a database.
#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub kind: usize,
    pub data: Vec<u8>,
    pub parent: Option<usize>,
    /// Those of each type together, in the order of the types, and the twins in their order.
    pub children: Vec<usize>,
    pub is_alive: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Tree {
    pub nodes: Vec<Node>,
    pub roots: Vec<usize>,
    /// A root was added where its key does not tell, as with a randomizing routine.
    pub has_new_roots: bool,
}

/// Where a PCB is, for the next call which goes on from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cursor {
    Start,
    /// Right after the segment: the next one can be its first dependent.
    After(usize),
    /// Right after the segment and all its dependents.
    Past(usize),
    Before(usize),
    End,
}

/// Where the position is among the segments under a parent.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Here {
    pub at: usize,
    /// The segment before or behind which that is.
    pub of: usize,
}

/// The insert rule for a segment after its command codes F and L, or FIRST and LAST; `None` if both are there and each overrides the
/// rule. F overrides HERE, L overrides FIRST and HERE (IMS 13 Application Programming APIs SC19-3647-01, pp. 28, 218, 220), F with LAST:
/// "Rule overrides" (IMS/VS 1.2 Application Programming Reference SH20-9026-4, p. 3.5).
pub(crate) fn rule_after(rule: Rule, first: bool, last: bool) -> Option<Rule> {
    match (rule, first, last) {
        (Rule::Here, true, true) => None,
        (Rule::Here, true, false) => Some(Rule::First),
        (Rule::Here | Rule::First, _, true) => Some(Rule::Last),
        (rule, ..) => Some(rule),
    }
}

/// What a PCB has established.
#[derive(Clone, Debug)]
pub(crate) struct Position {
    /// A segment for each level, from the root down.
    pub path: Vec<usize>,
    pub cursor: Cursor,
    pub parentage: Option<usize>,
    /// P or SETPARENT set the parentage, which "is not affected by ISRT, DLET, or REPL calls" then (SC19-3647-01, p. 222).
    pub parent_by_code: bool,
    /// What the last Get Hold retrieved, for DLET and REPL, as long as no other call came for the PCB.
    pub held: Vec<usize>,
    /// The type of the last segment which was retrieved, for GA and GK.
    pub last: Option<usize>,
}

impl Default for Position {
    fn default() -> Position {
        Position { path: Vec::new(), cursor: Cursor::Start, parentage: None, parent_by_code: false, held: Vec::new(), last: None }
    }
}

/// A comparison in a qualification, on bytes as they are.
#[derive(Clone, Debug)]
pub(crate) struct Test {
    pub start: usize,
    pub operator: Ordering2,
    pub value: Vec<u8>,
    pub is_key: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ordering2 {
    Equal,
    NotEqual,
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
}

impl Ordering2 {
    fn holds(self, o: Ordering) -> bool {
        match self {
            Ordering2::Equal => o.is_eq(),
            Ordering2::NotEqual => o.is_ne(),
            Ordering2::Greater => o.is_gt(),
            Ordering2::GreaterOrEqual => o.is_ge(),
            Ordering2::Less => o.is_lt(),
            Ordering2::LessOrEqual => o.is_le(),
        }
    }
}

/// What a call asks for at one level of the hierarchy.
#[derive(Clone, Debug, Default)]
pub(crate) struct Level {
    pub kind: usize,
    /// Sets of tests with AND, between which there is OR. Empty if it is not qualified.
    pub tests: Vec<Vec<Test>>,
    /// F and L, or FIRST and LAST.
    pub first: bool,
    pub last: bool,
    /// D, or INTO and FROM of a parent: it is moved as well.
    pub moved: bool,
    /// N: it is not replaced.
    pub kept: bool,
    /// P, or SETPARENT.
    pub sets_parent: bool,
    /// Only this one, if its parent is that of the call: by U, V or the position.
    pub pinned: Option<usize>,
    /// U, and V or CURRENT.
    pub here: bool,
    pub current: bool,
    /// Q, LOCKED or LOCKCLASS, with the class.
    pub lock: Option<u8>,
    /// C, or KEYS: the concatenated key, instead of tests.
    pub concatenated: Option<Vec<u8>>,
    /// It is in the call, not only assumed.
    pub is_given: bool,
}

/// How a search ended which found nothing.
pub(crate) struct Missed {
    /// The segments on the path which satisfied the call, the last one of each level.
    pub path: Vec<usize>,
    pub cursor: Cursor,
    /// It came to the end of the database, and nothing limited the search.
    pub at_end: bool,
}

pub type Status = [u8; 2];

impl Tree {
    pub fn new(d: &Database) -> Result<Tree, String> {
        let mut t = Tree { nodes: Vec::new(), roots: Vec::new(), has_new_roots: false };
        let mut path: Vec<usize> = Vec::new();
        for (kind, data) in &d.records {
            let s = &d.segments[*kind];
            path.truncate(s.level - 1);
            let parent = match s.parent {
                None => None,
                Some(p) => match path.last() {
                    Some(&n) if t.nodes[n].kind == p => Some(n),
                    _ => return Err(format!("in the records of {}, a segment {} is not after a segment {}", d.name, s.name, d.segments[p].name)),
                },
            };
            let at = match t.place(d, parent, *kind, data, None, false) {
                Ok(at) => at,
                Err(_) => return Err(format!("in the records of {}, two segments {} have the same key under the same parent", d.name, s.name)),
            };
            let n = t.add(parent, *kind, data.clone(), at);
            path.push(n);
        }
        t.has_new_roots = false;
        Ok(t)
    }

    pub fn alive(&self, n: usize) -> bool {
        self.nodes[n].is_alive
    }

    fn list(&self, parent: Option<usize>) -> &[usize] {
        match parent {
            Some(p) => &self.nodes[p].children,
            None => &self.roots,
        }
    }

    /// The segments of a type under a parent.
    pub fn twins(&self, parent: Option<usize>, kind: usize) -> Vec<usize> {
        self.list(parent).iter().copied().filter(|&c| self.nodes[c].kind == kind).collect()
    }

    pub fn key<'t>(&'t self, d: &Database, n: usize) -> Option<&'t [u8]> {
        let k = d.segments[self.nodes[n].kind].key.as_ref()?;
        self.nodes[n].data.get(k.start..k.start + k.length)
    }

    /// The keys of a segment and of those above it.
    pub fn concatenated_key(&self, d: &Database, path: &[usize]) -> Vec<u8> {
        path.iter().filter_map(|&n| self.key(d, n)).flatten().copied().collect()
    }

    /// Where it is in the hierarchic order.
    fn order(&self, n: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut at = n;
        loop {
            let parent = self.nodes[at].parent;
            out.push(self.list(parent).iter().position(|&c| c == at).expect("it is under its parent"));
            match parent {
                Some(p) => at = p,
                None => break,
            }
        }
        out.reverse();
        out
    }

    /// The segments which can be next after a cursor are those whose order is not below this.
    pub fn bound(&self, c: Cursor) -> Vec<usize> {
        match c {
            Cursor::Start => Vec::new(),
            Cursor::After(n) => {
                let mut o = self.order(n);
                o.push(0);
                o
            }
            Cursor::Past(n) => {
                let mut o = self.order(n);
                *o.last_mut().expect("it has one") += 1;
                o
            }
            Cursor::Before(n) => self.order(n),
            Cursor::End => vec![usize::MAX],
        }
    }

    /// The later of two cursors.
    pub fn later(&self, a: Cursor, b: Cursor) -> Cursor {
        if self.bound(a) >= self.bound(b) { a } else { b }
    }

    /// Whether n is d or below it.
    pub fn is_under(&self, n: usize, d: usize) -> bool {
        std::iter::successors(Some(n), |&x| self.nodes[x].parent).any(|x| x == d)
    }

    /// Where the next one is, after a segment and its dependents.
    pub fn next_after(&self, n: usize) -> Cursor {
        let mut at = n;
        loop {
            let parent = self.nodes[at].parent;
            let list = self.list(parent);
            let i = list.iter().position(|&c| c == at).expect("it is under its parent");
            if let Some(&next) = list.get(i + 1) {
                return Cursor::Before(next);
            }
            match parent {
                Some(p) => at = p,
                None => return Cursor::End,
            }
        }
    }

    /// The next segment in hierarchic order from a cursor on, among those which the PCB
    /// can see, and under a segment if it is given.
    pub fn next_in_order(&self, from: Cursor, sensitive: &[usize], under: Option<usize>) -> Option<usize> {
        let bound = self.bound(from);
        let mut stack: Vec<usize> = match under {
            Some(u) => self.nodes[u].children.iter().rev().copied().collect(),
            None => self.roots.iter().rev().copied().collect(),
        };
        while let Some(n) = stack.pop() {
            if !sensitive.contains(&self.nodes[n].kind) {
                continue;
            }
            let order = self.order(n);
            let mut past = order.clone();
            *past.last_mut().expect("it has one") += 1;
            if past <= bound {
                continue;
            }
            if order >= bound {
                return Some(n);
            }
            stack.extend(self.nodes[n].children.iter().rev());
        }
        None
    }

    /// A segment, and those above it from its root down.
    pub fn path_to(&self, n: usize) -> Vec<usize> {
        let mut path: Vec<usize> = std::iter::successors(Some(n), |&x| self.nodes[x].parent).collect();
        path.reverse();
        path
    }

    /// Whether a segment of its type under the parent has no key, or the same key as a new one with this data, which is not unique: only
    /// then an insert rule decides where the new one goes.
    pub fn has_equals(&self, d: &Database, parent: Option<usize>, kind: usize, data: &[u8]) -> bool {
        let s = &d.segments[kind];
        let key = s.key.as_ref().map(|k| &data[k.start..k.start + k.length]);
        !(s.is_unique && key.is_some()) && self.twins(parent, kind).iter().any(|&t| self.key(d, t) == key)
    }

    /// Where a new segment of a type goes under a parent: its place among the
    /// children. Err with the one which has the same unique key. The rule comes with the place for HERE, and with the segment at
    /// which the position is.
    pub fn place(&self, d: &Database, parent: Option<usize>, kind: usize, data: &[u8], rule: Option<(Rule, Option<Here>)>, random: bool) -> Result<usize, usize> {
        let list = self.list(parent);
        let s = &d.segments[kind];
        let key = s.key.as_ref().map(|k| &data[k.start..k.start + k.length]);
        let twins: Vec<(usize, usize)> = list.iter().enumerate().filter(|(_, &c)| self.nodes[c].kind == kind).map(|(i, &c)| (i, c)).collect();
        // After those of the types before it.
        let first_place = list.iter().position(|&c| self.nodes[c].kind >= kind).unwrap_or(list.len());
        let end = twins.last().map_or(first_place, |t| t.0 + 1);
        if parent.is_none() && random {
            let equals: Vec<(usize, usize)> = twins.iter().copied().filter(|t| self.key(d, t.1) == key).collect();
            let (Some(first), Some(last)) = (equals.first(), equals.last()) else { return Ok(end) };
            if s.is_unique && key.is_some() {
                return Err(first.1);
            }
            // The rules hold among those with an equal key (SC19-3647-01, pp. 27-28).
            return Ok(match rule {
                Some((Rule::First, _)) => first.0,
                Some((Rule::Here, here)) => here.filter(|h| equals.iter().any(|t| t.1 == h.of)).map_or(first.0, |h| h.at),
                Some((Rule::Last, _)) | None => last.0 + 1,
            });
        }
        let (rule, here) = rule.map_or((Rule::Last, None), |(rule, here)| (rule, here.map(|h| h.at)));
        match key {
            Some(key) => {
                let compare = |c: usize| self.key(d, c).expect("it has a key").cmp(key);
                if s.is_unique {
                    if let Some(&(_, same)) = twins.iter().find(|t| compare(t.1).is_eq()) {
                        return Err(same);
                    }
                }
                let low = twins.iter().find(|t| compare(t.1).is_ge()).map_or(end, |t| t.0);
                let high = twins.iter().find(|t| compare(t.1).is_gt()).map_or(end, |t| t.0);
                Ok(match rule {
                    Rule::First => low,
                    Rule::Last => high,
                    Rule::Here => here.filter(|&h| (low..=high).contains(&h)).unwrap_or(low),
                })
            }
            None => Ok(match rule {
                Rule::First => twins.first().map_or(first_place, |t| t.0),
                Rule::Last => end,
                Rule::Here => here.filter(|&h| h >= first_place && h <= end).unwrap_or(twins.first().map_or(first_place, |t| t.0)),
            }),
        }
    }

    pub fn add(&mut self, parent: Option<usize>, kind: usize, data: Vec<u8>, at: usize) -> usize {
        let n = self.nodes.len();
        self.nodes.push(Node { kind, data, parent, children: Vec::new(), is_alive: true });
        match parent {
            Some(p) => self.nodes[p].children.insert(at, n),
            None => self.roots.insert(at, n),
        }
        n
    }

    /// Takes a segment out with its dependents. Gives its place.
    pub fn remove(&mut self, n: usize) -> usize {
        let parent = self.nodes[n].parent;
        let list = match parent {
            Some(p) => &mut self.nodes[p].children,
            None => &mut self.roots,
        };
        let i = list.iter().position(|&c| c == n).expect("it is under its parent");
        list.remove(i);
        let mut stack = vec![n];
        while let Some(x) = stack.pop() {
            self.nodes[x].is_alive = false;
            stack.extend(self.nodes[x].children.iter().copied());
        }
        i
    }
}

/// Whether the data of a segment satisfies the tests.
pub(crate) fn satisfies(data: &[u8], tests: &[Vec<Test>]) -> bool {
    let one = |t: &Test| match data.get(t.start..t.start + t.value.len()) {
        Some(field) => t.operator.holds(field.cmp(&t.value[..])),
        // Not in a segment of variable length which is shorter.
        None => false,
    };
    tests.is_empty() || tests.iter().any(|all| all.iter().all(one))
}

/// The highest key which can satisfy the tests, and whether it can be equal.
fn upper_limit(tests: &[Vec<Test>]) -> Option<(&[u8], bool)> {
    let mut out: Option<(&[u8], bool)> = None;
    for all in tests {
        let mut limit: Option<(&[u8], bool)> = None;
        for t in all.iter().filter(|t| t.is_key) {
            let this = match t.operator {
                Ordering2::Equal | Ordering2::LessOrEqual => (&t.value[..], true),
                Ordering2::Less => (&t.value[..], false),
                _ => continue,
            };
            limit = Some(match limit {
                Some(l) if (l.0, l.1) <= (this.0, this.1) => l,
                _ => this,
            });
        }
        let limit = limit?;
        out = Some(match out {
            Some(o) if (o.0, o.1) >= (limit.0, limit.1) => o,
            _ => limit,
        });
    }
    out
}

/// Whether only one segment under a parent can satisfy them: its unique key is equal.
fn is_one(segment: &Segment, tests: &[Vec<Test>]) -> bool {
    segment.is_unique && tests.len() == 1 && tests[0].iter().any(|t| t.is_key && t.operator == Ordering2::Equal)
}

/// Finds a path down the levels, as GU, GN and GNP do.
pub(crate) struct Search<'a> {
    pub tree: &'a Tree,
    pub database: &'a Database,
    pub levels: &'a [Level],
    pub best: Vec<usize>,
    pub cursor: Option<Cursor>,
    pub at_end: bool,
    /// How many levels are above those of the search.
    pub above: usize,
    pub problem: Option<String>,
}

impl Search<'_> {
    /// Gives the path, or how it ended.
    pub fn run(tree: &Tree, database: &Database, levels: &[Level], parent: Option<usize>, above: Vec<usize>, from: Cursor) -> Result<Vec<usize>, (Missed, Option<String>)> {
        let mut s = Search { tree, database, levels, best: above.clone(), cursor: None, at_end: false, above: above.len(), problem: None };
        let bound = tree.bound(from);
        if s.seek(0, parent, &bound) {
            return Ok(s.best);
        }
        let cursor = tree.later(s.cursor.unwrap_or(from), from);
        Err((Missed { path: s.best, cursor, at_end: s.at_end && parent.is_none() }, s.problem))
    }

    fn seek(&mut self, k: usize, parent: Option<usize>, bound: &[usize]) -> bool {
        let tree = self.tree;
        let level = &self.levels[k];
        let segment = &self.database.segments[level.kind];
        let mut twins = tree.twins(parent, level.kind);
        if let Some(p) = level.pinned.filter(|&p| tree.alive(p) && tree.nodes[p].parent == parent) {
            twins = vec![p];
        }
        let from: &[usize] = if level.first { &[] } else { bound };
        let is_last = k + 1 == self.levels.len();
        let admits = |t: usize| {
            let order = tree.order(t);
            if is_last {
                order.as_slice() >= from
            } else {
                let mut past = order;
                *past.last_mut().expect("it has one") += 1;
                past.as_slice() > from
            }
        };
        let mut list: Vec<usize> = twins.into_iter().filter(|&t| admits(t)).collect();
        if level.last {
            list = list.into_iter().rev().find(|&t| satisfies(&tree.nodes[t].data, &level.tests)).into_iter().collect();
        }
        let is_sorted = segment.key.is_some() && !(parent.is_none() && (self.database.is_random() || tree.has_new_roots));
        let limit = if is_sorted { upper_limit(&level.tests) } else { None };
        let is_pinned = level.pinned.is_some_and(|p| tree.alive(p) && tree.nodes[p].parent == parent) || level.last || is_one(segment, &level.tests);
        let (mut examined, mut stopped) = (None, None);
        for (i, &t) in list.iter().enumerate() {
            if let (Some((high, equal)), Some(key)) = (limit, tree.key(self.database, t)) {
                if key > high || (key == high && !equal) {
                    stopped = Some(t);
                    break;
                }
            }
            examined = Some(t);
            if !satisfies(&tree.nodes[t].data, &level.tests) {
                continue;
            }
            let k_above = self.above + k;
            self.best.truncate(k_above);
            self.best.push(t);
            if is_last {
                return true;
            }
            if self.seek(k + 1, Some(t), from) {
                return true;
            }
            if is_pinned || self.problem.is_some() {
                return false;
            }
            if parent.is_none() && tree.has_new_roots && i + 1 < list.len() {
                self.problem = Some("not supported: going on to the next root, whose order the description does not tell, as the roots are not in the order of their keys".into());
                return false;
            }
        }
        self.cursor = Some(match (stopped, examined) {
            (Some(s), _) => Cursor::Before(s),
            (None, Some(e)) => Cursor::Past(e),
            (None, None) => self.place_of_kind(parent, level.kind),
        });
        if k + self.above == 0 && stopped.is_none() && !is_pinned {
            self.at_end = true;
        }
        false
    }

    /// Where segments of a type would be under a parent.
    fn place_of_kind(&self, parent: Option<usize>, kind: usize) -> Cursor {
        let list = match parent {
            Some(p) => &self.tree.nodes[p].children,
            None => return Cursor::End,
        };
        match list.iter().find(|&&c| self.tree.nodes[c].kind > kind) {
            Some(&c) => Cursor::Before(c),
            None => match list.last() {
                Some(&c) => Cursor::Past(c),
                None => Cursor::After(parent.expect("it is not a root")),
            },
        }
    }
}
