//! The bytes which statements write and read, and the writes of one storage cut into pieces. A write is cut where a write that
//! surely gives its bytes a value begins or ends, so that such a write ends each piece either whole or not at all.

use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::{initialized, is_of_old_contents, Program, Use};

use crate::shared::{part, range};

/// The first byte and the one after the last, in the record.
pub(crate) type Bytes = (u64, u64);

/// The most runs of bytes for one INITIALIZE. Above that it is one write which ends no earlier one.
const MOST_RUNS: usize = 256;

pub(crate) fn meet(a: Bytes, b: Bytes) -> bool {
    a.0 < b.1 && b.0 < a.1
}

/// The bytes of what a use names, and whether literals tell them for one element of a table or for a part of an item. None where
/// they are not known. A command of CICS can write more than the item, as its LENGTH says: no part there.
pub(crate) fn named(p: &Program, u: &Use) -> (Option<Bytes>, bool) {
    let exact = if u.implicit && !is_of_old_contents(u) || u.node.ancestor("cicsStatement").is_some() { None } else { part(p, u) };
    let bytes = exact.or_else(|| range(p, u.item)).filter(|(from, to)| from < to);
    (bytes, exact.is_some() && bytes.is_some())
}

/// Whether a use which is an update stands for a read and a write of one place: `ADD 1 TO T(1)`. `MOVE T(1) TO T(2)` is an update
/// of T as well, and reads another element.
pub(crate) fn is_one_place(u: &Use) -> bool {
    // Only the statement of the use itself: it can be in the ON SIZE ERROR of an ADD.
    let own = std::iter::successors(Some(u.node.clone()), |n| n.parent()).take_while(|n| !n.is_node_named("statement")).last();
    let names = ["addStatement", "subtractStatement", "multiplyStatement", "divideStatement", "inspectStatement"];
    own.is_some_and(|s| names.iter().any(|n| s.is_node_named(n)) && !s.has_child("giving"))
}

/// For a write of a group, whose bytes are `at`, with tables of which an item outside of the group counts the occurrences
/// (`counted_from_outside`): the byte from which it may leave what is there.
pub(crate) fn counted_from(p: &Program, group: usize, tables: &[usize], at: Bytes) -> u64 {
    let of = |i: usize| p.items[i].layout.map(|l| (l.offset, l.size));
    let first = |&table: &usize| {
        let ((start, _), (offset, size)) = (of(group)?, of(table)?);
        Some(offset - start + p.items[table].occurs?.min.unwrap_or(0).saturating_mul(size) + at.0)
    };
    tables.iter().map(|t| first(t).unwrap_or(at.0)).min().unwrap_or(at.1).clamp(at.0, at.1)
}

/// For an INITIALIZE of a group: the bytes which it gives a value, in runs, each with whether it surely does; those of FILLER and
/// of items with REDEFINES are not among them (HRLHLHPDF90B). None for other statements, and where they cannot be told; `at`:
/// the bytes of the group; `user`: the program with the statement.
pub(crate) fn initialized_runs(p: &Program, user: &Program, u: &Use, at: Bytes) -> Option<Vec<(Bytes, bool)>> {
    let StepKind::Statement(t) = &user.flow.steps[u.step?].kind else { return None };
    let statement = t.child_named("initializeStatement").filter(|_| p.items[u.item].is_group())?;
    let start = p.items[u.item].layout?.offset;
    let mut out: Vec<(Bytes, bool)> = Vec::new();
    for (item, is_sure) in initialized(p, u.item, &statement) {
        let own = p.items[item].layout.filter(|l| !l.moves && l.bits.is_none())?;
        // The tables around the item in the group, from the inner one on, with the item itself.
        let tables = std::iter::successors(Some(item), |&i| p.items[i].parent).take_while(|&i| i != u.item).filter(|&i| p.items[i].occurs.is_some());
        let mut runs = vec![(own.offset, own.offset + own.size)];
        let mut is_sure = is_sure;
        for table in tables {
            let entry = p.items[table].layout?;
            // Only the elements which the item of DEPENDING ON counts get a value.
            is_sure &= !p.items[table].occurs.is_some_and(|o| o.variable);
            // One which has its elements next to each other is one run.
            if let [(from, to)] = runs[..] {
                if to - from == entry.size {
                    runs = vec![(from, from + entry.total())];
                    continue;
                }
            }
            if (runs.len() as u64).saturating_mul(entry.occurrences) > MOST_RUNS as u64 {
                return None;
            }
            runs = (0..entry.occurrences).flat_map(|n| runs.iter().map(move |&(from, to)| (from + n * entry.size, to + n * entry.size)).collect::<Vec<_>>()).collect();
        }
        out.extend(runs.into_iter().filter(|(from, to)| from < to).map(|(from, to)| ((from - start + at.0, to - start + at.0), is_sure)));
        if out.len() > MOST_RUNS * 16 {
            return None;
        }
    }
    out.sort();
    let mut joined: Vec<(Bytes, bool)> = Vec::new();
    for (bytes, is_sure) in out {
        match joined.last_mut() {
            Some((last, sure)) if *sure == is_sure && bytes.0 <= last.1 => last.1 = last.1.max(bytes.1),
            _ => joined.push((bytes, is_sure)),
        }
    }
    (joined.len() <= MOST_RUNS).then_some(joined)
}

/// The places where the writes of one storage are cut.
#[derive(Default)]
pub(crate) struct Cuts(Vec<u64>);

impl Cuts {
    /// `sure`: the bytes of the writes which surely give them a value.
    pub fn new(sure: impl Iterator<Item = Bytes>) -> Cuts {
        let mut all: Vec<u64> = sure.flat_map(|(from, to)| [from, to]).collect();
        all.sort_unstable();
        all.dedup();
        Cuts(all)
    }

    /// The numbers of the sections which some bytes are in: the first one and the one after the last.
    pub fn sections(&self, (from, to): Bytes) -> (usize, usize) {
        let of = |byte: u64| self.0.partition_point(|&cut| cut <= byte);
        (of(from), of(to - 1) + 1)
    }

    /// The bytes of `of` in one section, which is one of [`Cuts::sections`].
    pub fn within(&self, section: usize, of: Bytes) -> Bytes {
        let from = section.checked_sub(1).map_or(0, |i| self.0[i]);
        let to = self.0.get(section).copied().unwrap_or(u64::MAX);
        (from.max(of.0), to.min(of.1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_and_sections() {
        let cuts = Cuts::new([(2, 4), (4, 6)].into_iter());
        assert_eq!(cuts.sections((0, 8)), (0, 4));
        assert_eq!(cuts.sections((2, 4)), (1, 2));
        assert_eq!(cuts.sections((3, 5)), (1, 3));
        let of = |section| cuts.within(section, (1, 8));
        assert_eq!([of(0), of(1), of(2), of(3)], [(1, 2), (2, 4), (4, 6), (6, 8)]);
        // Without a cut all is one section.
        assert_eq!(Cuts::default().sections((0, 8)), (0, 1));
        assert_eq!(Cuts::default().within(0, (1, 8)), (1, 8));
    }

    #[test]
    fn bytes_meet() {
        assert!(meet((0, 4), (3, 5)));
        assert!(!meet((0, 4), (4, 8)));
    }
}
