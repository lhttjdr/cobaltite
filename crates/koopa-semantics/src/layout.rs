//! Second pass: where each item is, and how long it is.

use crate::storage::{size_of, sync_alignment};
use crate::syntax::has_text;
use crate::*;

pub(crate) fn compute(p: &mut Program, dialect: Dialect) {
    let records: Vec<ItemId> =
        (0..p.items.len()).filter(|&i| p.items[i].parent.is_none() && p.items[i].level != 66).collect();
    let mut l = Layouter { p, dialect };
    for r in records {
        l.place(r, Some(0), false);
    }
    l.renamed();
}

struct Layouter<'a> {
    p: &'a mut Program,
    dialect: Dialect,
}

impl Layouter<'_> {
    /// Lays out an item at `offset`. The sizes of its parts are worked out
    /// (and problems reported) even if the offset is not known.
    fn place(&mut self, id: ItemId, offset: Option<u64>, moves: bool) -> Option<u64> {
        let size = if self.p.items[id].is_group() { self.group(id, offset, moves) } else { self.elementary(id) };
        let occurrences = match self.p.items[id].occurs {
            None => Some(1),
            Some(o) => {
                if o.max.is_none() {
                    let node = self.p.items[id].node.clone();
                    self.p.issue(Certainty::Unsure, &node, "the number of occurrences is not known".into());
                }
                o.max
            }
        };
        if let (Some(offset), Some(size), Some(occurrences)) = (offset, size, occurrences) {
            self.p.items[id].layout = Some(Layout { offset, size, occurrences, moves });
        }
        size
    }

    fn elementary(&mut self, id: ItemId) -> Option<u64> {
        let item = &self.p.items[id];
        let node = item.node.clone();
        let name = item.name.clone().unwrap_or_else(|| "FILLER".into());
        // Clauses we do not handle, or text the grammar skipped.
        let odd = ["typedefClause", "typeNameTypeClause", "sameAsClause", "anyLengthClause", "groupUsageClause"]
            .into_iter()
            .find(|c| node.has_child(c));
        if let Some(c) = odd {
            self.p.issue(Certainty::Unsure, &node, format!("the length of {name} is not known: {c} is not supported"));
            return None;
        }
        if node.child_named("unknown").is_some_and(|u| has_text(&u)) {
            let text = format!("the length of {name} is not known: part of this entry was not understood");
            self.p.issue(Certainty::Unsure, &node, text);
            return None;
        }
        if item.picture.is_none() && !item.usage.is_self_describing() && node.has_child("pictureClause") {
            return None; // Reported when parsing the picture.
        }
        if item.synchronized && self.dialect != Dialect::Ibm && sync_alignment(&item.usage, 8) > 1 {
            let text = format!("where {name} is aligned depends on compiler settings (SYNCHRONIZED)");
            self.p.issue(Certainty::Unsure, &node, text);
            return None;
        }
        let item = &self.p.items[id];
        match size_of(item.picture.as_ref(), &item.usage, item.sign, self.dialect) {
            Ok(n) => Some(n),
            Err(e) => {
                let sure = self.p.gaps.is_empty() && !matches!(item.usage, Usage::Other(_));
                let certainty = if sure { Certainty::Sure } else { Certainty::Unsure };
                self.p.issue(certainty, &node, format!("the length of {name} is not known: {e}"));
                None
            }
        }
    }

    fn group(&mut self, id: ItemId, start: Option<u64>, moves: bool) -> Option<u64> {
        let children = self.p.items[id].children.clone();
        let mut next = start;
        let mut moves = moves;
        for &c in &children {
            let (at, moved) = match self.p.items[c].redefines {
                Some(t) => {
                    let l = self.p.items[t].layout;
                    (l.map(|l| l.offset), l.is_some_and(|l| l.moves))
                }
                None if self.p.items[c].after_gap => (None, moves),
                None => (next.map(|n| n.next_multiple_of(self.leading_alignment(c))), moves),
            };
            self.place(c, at, moved);
            let end = self.p.items[c].layout.map(|l| l.offset + l.total());
            next = match (next, end) {
                (Some(n), Some(e)) => Some(n.max(e)),
                _ => None,
            };
            moves |= self.has_variable_table(c);
        }
        if self.p.items[id].incomplete {
            return None;
        }
        let size = next? - start?;
        // The occurrences of a table have to be aligned as well.
        if self.p.items[id].occurs.is_some() {
            return Some(size.next_multiple_of(self.largest_alignment(id)));
        }
        Some(size)
    }

    fn has_variable_table(&self, id: ItemId) -> bool {
        let item = &self.p.items[id];
        item.occurs.is_some_and(|o| o.variable) || item.children.iter().any(|&c| self.has_variable_table(c))
    }

    fn alignment(&self, id: ItemId) -> u64 {
        let item = &self.p.items[id];
        if !item.synchronized {
            return 1;
        }
        size_of(item.picture.as_ref(), &item.usage, item.sign, self.dialect)
            .map(|s| sync_alignment(&item.usage, s))
            .unwrap_or(1)
    }

    /// Slack bytes needed by the first item of a group go before the group.
    fn leading_alignment(&self, id: ItemId) -> u64 {
        match self.p.items[id].children.first() {
            Some(&c) => self.leading_alignment(c),
            None => self.alignment(id),
        }
    }

    fn largest_alignment(&self, id: ItemId) -> u64 {
        let item = &self.p.items[id];
        if item.is_group() {
            item.children.iter().map(|&c| self.largest_alignment(c)).max().unwrap_or(1)
        } else {
            self.alignment(id)
        }
    }

    /// Level 66 items cover what they rename.
    fn renamed(&mut self) {
        for i in 0..self.p.items.len() {
            let Some((first, last)) = self.p.items[i].renames else { continue };
            let (Some(a), Some(b)) = (self.p.items[first].layout, self.p.items[last].layout) else { continue };
            let end = b.offset + b.total();
            if end >= a.offset {
                self.p.items[i].layout =
                    Some(Layout { offset: a.offset, size: end - a.offset, occurrences: 1, moves: a.moves });
            }
        }
    }
}
