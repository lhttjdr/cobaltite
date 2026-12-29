//! Keeps what came of matching some rules, the units, for when the same file
//! is parsed again after a change (see [`Parse::keeping`]).
//!
//! What a unit matches depends on nothing but
//!
//! - the things in the stream which were looked at, also those after its end.
//!   Of a token this is the text, the tags and the columns;
//! - the rules it is in, for these tell which words are keywords;
//! - whether there is something to skip.
//!
//! A unit is only used again if all of these are the same as before. So it does
//! not matter what was changed: whatever a COPY, REPLACE or directive does, shows
//! in the stream. The stream itself is always read in full, and the new tokens
//! are put in the tree, so positions are right without further ado.
//!
//! [`Parse::keeping`]: crate::parse::Parse::keeping

use std::any::Any;
use std::collections::BTreeSet;
use std::rc::Rc;

use crate::data::{Data, TokenRef};
use crate::decimal_comma::DecimalComma;
use crate::grammar::P;
use crate::names::Names;
use crate::sources::{Source, Unseen};
use crate::trees::Tree;
use crate::util::{FastMap, FastSet};

#[derive(Clone)]
pub(crate) enum Step {
    /// The next thing from the source, skipped or not.
    Read { skipped: bool },
    Marker(Data),
}

/// The rules inside of a unit, innermost first.
pub(crate) type Inside = Rc<[P]>;

/// Where rules in a unit matched something, for the final position of the parse.
#[derive(Clone)]
pub(crate) struct Furthest {
    /// The rules around the first one which matched nothing, right after the
    /// last token before the unit.
    pub before: Option<Inside>,
    /// The last token of the rule which came furthest, counted from the start
    /// of the unit, and the rules around that one.
    pub item: Option<(usize, Inside)>,
    pub is_before_first: bool,
}

/// What came of matching a rule at some place.
pub(crate) struct Unit {
    /// The rules it is in, innermost first.
    pub stack: Rc<[P]>,
    pub no_skip: bool,
    /// How many things it looked at. The end of the stream counts as one.
    pub seen: usize,
    /// What it put in the stream, or `None` if it did not match.
    pub matched: Option<Box<[Step]>>,
    pub asked_stack: bool,
    pub asked_balance: bool,
    pub furthest: Furthest,
}

/// What is kept of a parse for the next one.
#[derive(Default)]
pub struct Kept {
    /// Everything in the stream.
    pub(crate) items: Vec<Data>,
    /// By place in the stream.
    pub(crate) units: FastMap<(usize, P), Vec<Rc<Unit>>>,
    /// Those which were used again in the last parse.
    pub(crate) reused: usize,
    /// See [`Parse::with_names`](crate::parse::Parse::with_names).
    pub(crate) names: Option<Rc<Names>>,
    /// See [`Parse::with_statements`](crate::parse::Parse::with_statements).
    pub(crate) statements: Rc<BTreeSet<Rc<str>>>,
    /// See [`Parse::with_decimal_comma`](crate::parse::Parse::with_decimal_comma).
    pub(crate) decimal_comma: Option<Rc<DecimalComma>>,
    /// See [`Parse::with_placeholders`](crate::parse::Parse::with_placeholders).
    pub(crate) placeholders: bool,
    /// See [`Parse::with_picture_end`](crate::parse::Parse::with_picture_end).
    pub(crate) picture_end: crate::decimal_comma::PictureEnd,
}

impl Kept {
    /// How many units the last parse took over, and how many there are.
    pub fn counts(&self) -> (usize, usize) {
        (self.reused, self.units.values().map(Vec::len).sum())
    }

    /// What is still right when there are other things in the stream. `decimal_comma` tells where
    /// DECIMAL-POINT IS COMMA is in force in the new stream: a unit whose tokens now have another
    /// decimal point than before is not used again, as when an END PROGRAM moved (T0341).
    pub(crate) fn moved_to(self, items: Vec<Data>, decimal_comma: Option<Rc<DecimalComma>>) -> Kept {
        let point = |d: &Option<Rc<DecimalComma>>, item: Option<&Data>| match (d, item.and_then(Data::as_token)) {
            (Some(d), Some(t)) => Some(d.of(t)),
            _ => None,
        };
        let plain = |d: &Option<Rc<DecimalComma>>| d.as_ref().is_none_or(|d| d.is_plain());
        let both_plain = plain(&self.decimal_comma) && plain(&decimal_comma);
        let (old, new) = (self.items.len(), items.len());
        let shortest = old.min(new);
        let mut before = Alike::default();
        while before.len() < shortest && before.add(&self.items[before.len()], &items[before.len()]) {}
        let mut after = Alike::default();
        while before.len() + after.len() < shortest {
            let n = after.len() + 1;
            if !after.add(&self.items[old - n], &items[new - n]) {
                break;
            }
        }
        let (mut same_before, same_after) = (before.len(), after.len());
        if same_before == old && old == new {
            // The end of the stream is the same as well.
            same_before += 1;
        }
        let mut units: FastMap<(usize, P), Vec<Rc<Unit>>> = FastMap::default();
        units.reserve(self.units.len());
        for ((at, p), list) in self.units {
            for unit in list {
                let end = at + unit.seen;
                let place = if end <= same_before && before.is_moved_as_one(at, end.min(old)) {
                    at
                // Of these, the first one is the last thing in the stream.
                } else if at + same_after >= old && after.is_moved_as_one(old - end.min(old), old - at) {
                    at + new - old
                } else {
                    continue;
                };
                let same_points = || {
                    (0..unit.seen).all(|k| point(&self.decimal_comma, self.items.get(at + k)) == point(&decimal_comma, items.get(place + k)))
                };
                if !both_plain && !same_points() {
                    continue;
                }
                units.entry((place, p)).or_default().push(unit);
            }
        }
        Kept { items, units, reused: 0, names: self.names, statements: self.statements, decimal_comma, placeholders: self.placeholders, picture_end: self.picture_end }
    }
}

/// Things which are the same in two streams.
#[derive(Default)]
struct Alike {
    /// For each, how often the distance changed over which tokens were moved,
    /// up to there. It is not the same for a file and the copybooks in it.
    moves: Vec<u32>,
    distance: Option<i32>,
}

impl Alike {
    fn len(&self) -> usize {
        self.moves.len()
    }

    /// Adds two things, unless they are not the same.
    fn add(&mut self, old: &Data, new: &Data) -> bool {
        if !is_alike(old, new) {
            return false;
        }
        let mut moves = self.moves.last().copied().unwrap_or(0);
        if let (Data::Token(old), Data::Token(new)) = (old, new) {
            let distance = Some(new.start().position_in_file - old.start().position_in_file);
            if distance != self.distance {
                self.distance = distance;
                moves += 1;
            }
        }
        self.moves.push(moves);
        true
    }

    /// Whether the tokens in a range were all moved over the same distance.
    /// Only then is the one which is furthest in the file still the same one.
    fn is_moved_as_one(&self, start: usize, end: usize) -> bool {
        start >= end || self.moves[start] == self.moves[end - 1]
    }
}

/// Whether the parser cannot tell two things apart.
fn is_alike(a: &Data, b: &Data) -> bool {
    match (a, b) {
        (Data::Token(a), Data::Token(b)) => is_token_alike(a, b),
        (Data::Tree(a), Data::Tree(b)) => is_tree_alike(a, b),
        _ => false,
    }
}

fn is_token_alike(a: &TokenRef, b: &TokenRef) -> bool {
    // Not `tags()`: the tokens of a parse before are tagged `LAND` or `WATER` by its
    // `WaterTagger` while it goes on, as it sets the tag on the shared token itself.
    a.fixed_tags() == b.fixed_tags()
        && a.text() == b.text()
        && a.start().column() == b.start().column()
        && a.end().column() == b.end().column()
}

fn is_tree_alike(a: &Rc<Tree>, b: &Rc<Tree>) -> bool {
    let is_alike = match (a.data(), b.data()) {
        (Data::Token(a), Data::Token(b)) => is_token_alike(a, b),
        (a, b) => a.same(b),
    };
    is_alike && a.child_count() == b.child_count() && a.children().iter().zip(b.children()).all(|(a, b)| is_tree_alike(a, &b))
}

/// For each thing in a stream, how many there are up to it which are in there
/// more than once. Empty if there are none. REPLACING can put the same token in
/// several places, and then the parser marks it as skipped in all of them.
pub(crate) fn repeated(items: &[Data]) -> Vec<u32> {
    let key = |d: &Data| d.as_token().map(|t| Rc::as_ptr(t) as *const () as usize);
    let mut seen = FastSet::default();
    let mut twice = FastSet::default();
    seen.reserve(items.len());
    twice.extend(items.iter().filter_map(key).filter(|&k| !seen.insert(k)));
    if twice.is_empty() {
        return Vec::new();
    }
    let mut count = 0;
    let is_twice = |d: &Data| key(d).is_some_and(|k| twice.contains(&k));
    items.iter().map(|d| { count += u32::from(is_twice(d)); count }).collect()
}

/// All that came from another source, which is kept for the next time.
pub(crate) struct Items {
    items: Rc<Vec<Data>>,
    next: usize,
    unseen: Unseen,
    from: Box<dyn Source>,
}

impl Items {
    pub fn new(items: Rc<Vec<Data>>, from: Box<dyn Source>) -> Items {
        Items { items, next: 0, unseen: Unseen::default(), from }
    }
}

impl Source for Items {
    fn next(&mut self) -> Option<Data> {
        if let Some(d) = self.unseen.pop() {
            return Some(d);
        }
        let d = self.items.get(self.next)?.clone();
        self.next += 1;
        Some(d)
    }

    fn unshift(&mut self, data: Data) {
        let is_last = self.unseen.is_empty() && self.next > 0 && self.items[self.next - 1].same(&data);
        if is_last {
            self.next -= 1;
        } else {
            self.unseen.push(data);
        }
    }

    fn close(&mut self) {
        self.from.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.from.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
