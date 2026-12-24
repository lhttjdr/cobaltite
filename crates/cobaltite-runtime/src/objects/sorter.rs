//! [MF] How a SortedCollection puts its elements in order, "in an order determined by a sort
//! method" (clsrtd00 of Server Express 4.0 SP2). Which elements are compared, in which order,
//! and where an element goes beside one which the sort method puts neither before nor after it,
//! no page tells; srtdclln.cbl of Personal COBOL for Windows 1.1 (1996) settles it:
//!
//! - "add" looks for the place by halves ("indexForInserting"), asking whether each element
//!   there comes before the new one, and puts it after those which do: after equal elements.
//! - "addAll" adds the elements at the end, and "reSort" and "setSortMethod" leave them as they
//!   are, then each sorts the whole collection by its quicksort ("sort").
//!
//! The sort method is asked about two elements whether the first comes before the second: the
//! default one sends "lessThanOrEqual" to the first with the second ("defaultSortMethod"), the
//! method of "setSortMethod" gets both (opfwcl, rhclex05). [`Sorter`] does that one question at a
//! time, as the interpreter and compiled programs enter a method written in COBOL for each.

use super::{compare_characters, dbcs_branch, decide, value_order, wrong, Intrinsic, Library, Policy, Template};

/// What a SortedCollection does next.
pub enum Step {
    /// Asks the sort method whether the first of these elements comes before the second.
    Ask(usize, usize),
    /// The elements in order.
    Done(Vec<usize>),
}

/// [MF] A sort of a SortedCollection, by srtdclln.cbl.
pub struct Sorter {
    elements: Vec<usize>,
    work: Work,
    asked: Option<Asked>,
}

enum Work {
    /// "indexForInserting": the element goes between `i` and `j`, indices of `elements`.
    Insert { element: usize, i: isize, j: isize },
    /// "sort": the ranges of indices still to sort, the last first, and the one which is split
    /// now.
    Sort { ranges: Vec<(isize, isize)>, split: Option<Split> },
}

/// The range from `i` to `j` split by `pivot`, which was at `mid`: those from `i + 1` to `k`
/// come before it, and those to `n` were asked about.
#[derive(Clone, Copy)]
struct Split {
    i: isize,
    j: isize,
    mid: isize,
    pivot: usize,
    n: isize,
    k: isize,
}

#[derive(Clone, Copy)]
enum Asked {
    /// Whether the element at this index comes before the new one.
    Insert(isize),
    /// Whether the one at `j` comes before the one at `i`, of a range of two.
    Pair(isize, isize),
    /// Whether the one at `n` of the split comes before the pivot.
    Split,
}

impl Sorter {
    /// "add" of `element` to `elements`, which are in order.
    pub fn inserting(elements: Vec<usize>, element: usize) -> Sorter {
        let j = elements.len() as isize - 1;
        Sorter { elements, work: Work::Insert { element, i: 0, j }, asked: None }
    }

    /// The sort of all of `elements`.
    pub fn sorting(elements: Vec<usize>) -> Sorter {
        let j = elements.len() as isize - 1;
        Sorter { elements, work: Work::Sort { ranges: vec![(0, j)], split: None }, asked: None }
    }

    /// What to do next, with the answer of the sort method to the last [`Step::Ask`]: 1 is
    /// true.
    pub fn next(&mut self, answer: Option<bool>) -> Step {
        if let Some(asked) = self.asked.take() {
            let first = answer.expect("the sort method was asked");
            self.answered(asked, first);
        }
        let e = &mut self.elements;
        match &mut self.work {
            Work::Insert { element, i, j } => {
                if *i <= *j {
                    let k = (*i + *j).div_euclid(2);
                    self.asked = Some(Asked::Insert(k));
                    return Step::Ask(e[k as usize], *element);
                }
                e.insert(*i as usize, *element);
                Step::Done(std::mem::take(e))
            }
            Work::Sort { ranges, split } => loop {
                if let Some(s) = split {
                    if s.n < s.j {
                        s.n += 1;
                        self.asked = Some(Asked::Split);
                        return Step::Ask(e[s.n as usize], s.pivot);
                    }
                    let s = split.take().expect("a split");
                    e[s.i as usize] = e[s.k as usize];
                    e[s.k as usize] = s.pivot;
                    // The other part first, then this one goes on.
                    let range = ranges.last_mut().expect("the range which was split");
                    if s.mid < s.k {
                        range.1 = s.k - 1;
                        ranges.push((s.k + 1, s.j));
                    } else {
                        range.0 = s.k + 1;
                        ranges.push((s.i, s.k - 1));
                    }
                    continue;
                }
                let Some(&(i, j)) = ranges.last() else { return Step::Done(std::mem::take(e)) };
                if j - i <= 1 {
                    ranges.pop();
                    if j - i == 1 {
                        self.asked = Some(Asked::Pair(i, j));
                        return Step::Ask(e[j as usize], e[i as usize]);
                    }
                    continue;
                }
                let mid = (i + j).div_euclid(2);
                let pivot = e[mid as usize];
                e[mid as usize] = e[i as usize];
                *split = Some(Split { i, j, mid, pivot, n: i, k: i });
            },
        }
    }

    fn answered(&mut self, asked: Asked, first: bool) {
        match (asked, &mut self.work) {
            (Asked::Insert(k), Work::Insert { i, j, .. }) => match first {
                true => *i = k + 1,
                false => *j = k - 1,
            },
            (Asked::Pair(i, j), _) => {
                if first {
                    self.elements.swap(i as usize, j as usize);
                }
            }
            (Asked::Split, Work::Sort { split: Some(s), .. }) => {
                if first {
                    s.k += 1;
                    if s.k != s.n {
                        self.elements.swap(s.n as usize, s.k as usize);
                    }
                }
            }
            _ => unreachable!("the answer is to what was asked"),
        }
    }

    /// The whole sort, with `first` as the sort method.
    pub fn sorted_by<E>(mut self, mut first: impl FnMut(usize, usize) -> Result<bool, E>) -> Result<Vec<usize>, E> {
        let mut answer = None;
        loop {
            match self.next(answer) {
                Step::Done(elements) => return Ok(elements),
                Step::Ask(a, b) => answer = Some(first(a, b)?),
            }
        }
    }
}

/// [MF] Whether the data `a` of a SortedCollection "ofValues" comes before `b`: the default sort
/// method sends "lessThanOrEqualbyLengthValue" of the template (srtdclln.cbl), which compares
/// characters of cobolpicx as COBOL does (picx.cbl, see [`compare_characters`]) and numbers by
/// [`value_order`]. Of cobolpicx, "lessThanByLengthValue" and "equalbyLengthValue", which
/// "lessThanOrEqualByLengthValue" sends (intrnsic.cbl), ask DBCSCharacterArray the length of `b`
/// in a double-byte environment (picx.cbl), so [`dbcs_branch`] with `environment`, the rule
/// run.dbcs-environment.
pub fn value_comes_first(t: Template, a: &[u8], b: &[u8], is_little: bool, environment: Option<bool>) -> Result<bool, String> {
    if t.intrinsic == Intrinsic::PicX {
        let asks = "picx.cbl of Personal COBOL for Windows 1.1 asks \"StringLengthInBytes\" of DBCSCharacterArray in \"lessThanByLengthValue\" and \"equalbyLengthValue\"";
        dbcs_branch(environment, "\"lessThanOrEqualByLengthValue\" of cobolpicx, which a SortedCollection sends (srtdclln.cbl)", asks, &[b], false)?;
        return Ok(compare_characters(a, b).is_le());
    }
    if a.len() > 8 {
        return wrong(format!("not supported: a SortedCollection of values of {} bytes, more than 8", a.len()));
    }
    Ok(value_order(t.intrinsic, a, is_little) <= value_order(t.intrinsic, b, is_little))
}

/// [MF] "lessThanOrEqual" of a CharacterArray or ByteArray `receiver` with `other`, named
/// `name`, which the default sort method sends to an element (srtdclln.cbl): as the class
/// library answers it of a CharacterArray, a ByteArray or an instance of cobolpicx (clchar10,
/// clbyar0z, chararry.cbl). None if `receiver` is neither.
pub fn characters_come_first(policy: &Policy, receiver: &Library, other: Option<&Library>, name: &str) -> Option<Result<bool, String>> {
    let Library::Characters(characters, _) = receiver else { return None };
    Some(match other {
        Some(Library::Characters(c, _)) => Ok(compare_characters(characters, c).is_le()),
        Some(Library::Value(t, bytes)) if t.intrinsic == Intrinsic::PicX => Ok(compare_characters(characters, bytes).is_le()),
        Some(Library::Undefined(_, t)) => wrong(decide("UOO036", policy, format!("not supported: \"lessThanOrEqual\" with {name}, {} whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)", t.a()))),
        _ => wrong(format!("not supported: \"lessThanOrEqual\" with {name}, which does not refer to a CharacterArray, a ByteArray or an instance of cobolpicx")),
    })
}
