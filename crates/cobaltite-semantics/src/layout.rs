//! Second pass: where each item is, and how long it is.

use std::collections::HashMap;

use cobaltite_rules::unspecified::registry;
use cobaltite_rules::{AfterTable, Bits, Boundaries, Placing, Rules};

use crate::calls::text_in;
use crate::picture::PictureSettings;
use crate::storage::{has_untold_boundary, size_of, sync_alignment, NoSize};
use crate::syntax::{has_text, name_of};
use crate::*;
use crate::ids;

pub(crate) fn compute(p: &mut Program, rules: &Rules) {
    let records: Vec<ItemId> =
        (0..p.items.len()).filter(|&i| p.items[i].parent.is_none() && p.items[i].level != 66).collect();
    let mut l = Layouter { p, rules, bits: HashMap::new(), table_alignment: 1 };
    for r in records {
        l.place(r, Some(0), false);
    }
    l.renamed();
}

/// The bytes of a literal of characters: `"abc"` or `X"4142"`, or `Z"abc"` of Micro Focus with its null
/// at the end (lhclan of Server Express 5.1).
fn literal_length(text: &str) -> Option<u64> {
    if let Some(quoted) = text.strip_prefix(['Z', 'z']) {
        return text_in(quoted).filter(|t| t.is_ascii() && !t.is_empty()).map(|t| t.len() as u64 + 1);
    }
    if let Some(digits) = text.strip_prefix(['X', 'x']) {
        let digits = text_in(digits)?;
        return (digits.len() % 2 == 0).then_some(digits.len() as u64 / 2);
    }
    text_in(text).filter(|t| t.is_ascii()).map(|t| t.len() as u64)
}

struct Layouter<'a> {
    p: &'a mut Program,
    rules: &'a Rules,
    /// Where in their first byte the USAGE BIT items start which do not start
    /// with it.
    bits: HashMap<ItemId, u64>,
    /// For [`Placing::SlackInGroup`]: what the occurrences of the group have to be aligned to.
    table_alignment: u64,
}

impl Layouter<'_> {
    /// Lays out an item at `offset`. The sizes of its parts are worked out
    /// (and problems reported) even if the offset is not known.
    fn place(&mut self, id: ItemId, offset: Option<u64>, moves: bool) -> Option<u64> {
        // A dynamic-length item has a length which varies at run time, from zero to its LIMIT (Enterprise COBOL 6.4
        // Language Reference, pp. 195-196; ISO/IEC 1989:2014, 13.18.19), and so has a group which holds one (p. 177).
        // Its picture is not its length, so it has none here, and the groups above it neither.
        if self.p.items[id].node.has_child("dynamicLengthClause") {
            let node = self.p.items[id].node.clone();
            let name = self.p.items[id].name.clone().unwrap_or_else(|| "FILLER".into());
            let text = format!("the length of {name} is not known: it has DYNAMIC LENGTH, so its length varies at run time");
            self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, text);
            return None;
        }
        let size = if self.p.items[id].is_group() { self.group(id, offset, moves) } else { self.elementary(id) };
        let size = if self.is_even() && self.has_even_problem(id, size) { None } else { size };
        let occurrences = match self.p.items[id].occurs {
            None => Some(1),
            Some(o) => {
                let node = self.p.items[id].node.clone();
                // That of OCCURS UNBOUNDED is only known at run time.
                let is_unbounded = node.child_named("occursClause").is_some_and(|c| name_of(&c).contains("UNBOUNDED"));
                if o.max.is_none() && !is_unbounded {
                    self.p.issue(Certainty::Unsure, ids::LAYOUT_OCCURRENCES, &node, "the number of occurrences is not known".into());
                }
                o.max
            }
        };
        if let (Some(offset), Some(size), Some(occurrences)) = (offset, size, occurrences) {
            self.p.items[id].layout = Some(Layout { offset, size, occurrences, moves, assumed: false });
        }
        size
    }

    fn elementary(&mut self, id: ItemId) -> Option<u64> {
        self.picture_from_value(id);
        let item = &self.p.items[id];
        let node = item.node.clone();
        // A whole page, which is not in the program.
        if item.picture.is_none() && node.has_child("externalFormClause") {
            return None;
        }
        // It is as long as what the caller passes.
        if item.parent.is_none() && item.section == Section::Linkage && node.has_child("anyLengthClause") {
            return None;
        }
        let name = item.name.clone().unwrap_or_else(|| "FILLER".into());
        // Clauses we do not handle, or text the grammar skipped.
        if let (None, Some(c)) = (item.type_of, ["typeNameTypeClause", "sameAsClause"].iter().find_map(|c| node.child_named(c))) {
            let other: Vec<String> = ["typeName", "dataName", "qualifier"].iter().filter_map(|n| c.child_named(n)).map(|n| name_of(&n)).collect();
            let other = other.join(" ");
            let what = if c.is_node_named("sameAsClause") { "one item" } else { "TYPEDEF" };
            let text = if self.rules.micro_focus_types == Some(true) {
                format!("the length of {name} is not known: TYPE {other} is for a type of .NET or JVM in managed COBOL")
            } else {
                format!("the length of {name} is not known: there is no {what} {other} before it")
            };
            self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, text);
            return None;
        }
        let odd = ["anyLengthClause", "groupUsageClause"]
            .into_iter()
            .find(|c| node.has_child(c));
        if let Some(c) = odd {
            self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, format!("the length of {name} is not known: {c} is not supported"));
            return None;
        }
        if node.child_named("unknown").is_some_and(|u| has_text(&u)) {
            let text = format!("the length of {name} is not known: part of this entry was not understood");
            self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, text);
            return None;
        }
        if item.picture.is_none() && !item.usage.is_self_describing(self.rules) && node.has_child("pictureClause") {
            return None; // Reported when parsing the picture.
        }
        let size = size_of(item.picture.as_ref(), &item.usage, item.sign, self.rules).ok();
        if let Some(size) = size.filter(|&size| item.synchronized && has_untold_boundary(&item.usage, size, self.rules)) {
            let place = format!("not supported: {name}, a binary item of {size} bytes with SYNCHRONIZED and IBMCOMP");
            let text = self.untold("UDT051", &place);
            self.p.issue(Certainty::Sure, ids::LAYOUT_ALIGNMENT, &node, text);
            return None;
        }
        if self.boundary(id).is_none() {
            let text = format!("where {name} is aligned depends on compiler settings (SYNCHRONIZED)");
            self.p.issue(Certainty::Unsure, ids::LAYOUT_ALIGNMENT, &node, text);
            return None;
        }
        let item = &self.p.items[id];
        match size_of(item.picture.as_ref(), &item.usage, item.sign, self.rules) {
            Ok(n) if item.utf32 && item.picture.as_ref().is_some_and(|p| p.is_national()) => Some(2 * n),
            Ok(n) => Some(n),
            Err(e) => {
                let (is_wrong, text) = match e {
                    NoSize::Wrong(t) => (true, t),
                    NoSize::Unknown(t) => (false, t),
                };
                let sure = is_wrong && self.p.gaps.is_empty() && !matches!(item.usage, Usage::Other(_));
                let certainty = if sure { Certainty::Sure } else { Certainty::Unsure };
                self.p.issue(certainty, ids::LAYOUT_LENGTH, &node, format!("the length of {name} is not known: {text}"));
                None
            }
        }
    }

    /// `01 A VALUE "abc".` has the picture `X(3)` for some compilers.
    fn picture_from_value(&mut self, id: ItemId) {
        let item = &mut self.p.items[id];
        let has_other = item.picture.is_some() || item.usage != Usage::Display || item.node.has_child("pictureClause");
        if has_other || self.rules.storage.picture_from_value != Some(true) {
            return;
        }
        if let Some(n) = item.value.as_deref().and_then(literal_length).filter(|&n| n > 0) {
            item.picture = Picture::parse(&format!("X({n})"), &PictureSettings::default()).ok();
        }
    }

    /// Whether SYNCHRONIZED is that of RM/COBOL, for which see [`Boundaries::Even`].
    fn is_even(&self) -> bool {
        self.rules.storage.sync.boundaries == Some(Boundaries::Even)
    }

    /// For [`Boundaries::Even`]: whether the item has to be on an even byte. USAGE INDEX is so without the clause (RM/COBOL
    /// Language Reference 12, pp. 140 and 145).
    fn goes_on_even_byte(&self, id: ItemId) -> bool {
        let item = &self.p.items[id];
        !item.is_group() && (item.synchronized_itself || item.usage == Usage::Index)
    }

    fn has_even_item(&self, id: ItemId) -> bool {
        self.goes_on_even_byte(id) || self.p.items[id].children.iter().any(|&c| self.has_even_item(c))
    }

    /// Whether the first elementary item of a group has to be on an even byte.
    fn starts_with_even_item(&self, id: ItemId) -> bool {
        match self.p.items[id].children.first() {
            Some(&c) => self.starts_with_even_item(c),
            None => self.goes_on_even_byte(id),
        }
    }

    /// For [`Boundaries::Even`]: the FILLER byte before the item, which one of an odd length has with RIGHT.
    fn filler_before(&self, id: ItemId) -> u64 {
        let item = &self.p.items[id];
        let is_right = item.node.child_named("synchronizedClause").is_some_and(|s| name_of(&s).ends_with("RIGHT"));
        if !is_right || !self.goes_on_even_byte(id) {
            return 0;
        }
        size_of(item.picture.as_ref(), &item.usage, item.sign, self.rules).unwrap_or(0) % 2
    }

    /// Reports what cannot be laid out with [`Boundaries::Even`] in an item of this size. An item without a layout, and
    /// so its record, does not run. What is wrong or a point is an error; what only Cobaltite does not do is uncertain.
    fn has_even_problem(&mut self, id: ItemId, size: Option<u64>) -> bool {
        let item = &self.p.items[id];
        let name = item.name.clone().unwrap_or_else(|| "FILLER".into());
        let redefined = item.redefines.filter(|&t| item.parent.is_none() && self.filler_before(t) != 0);
        let is_odd_table = item.occurs.is_some() && size.is_some_and(|n| n % 2 != 0);
        let (certainty, text) = if item.is_group() && item.synchronized_itself && item.usage != Usage::Index {
            (Certainty::Sure, format!("{name} is a group and has SYNCHRONIZED, which \"may appear only with an elementary item or with the USAGE IS INDEX clause\" (RM/COBOL Language Reference 12, p. 139)"))
        } else if redefined.is_some() {
            // The bytes redefined begin with the FILLER (p. 139), before the start of the record as it is here.
            (Certainty::Unsure, format!("not supported: {name}, which redefines a record of an odd length with SYNCHRONIZED RIGHT, as Cobaltite cannot begin it at the FILLER byte before that (RM/COBOL Language Reference 12, p. 139)"))
        } else if is_odd_table && self.goes_on_even_byte(id) {
            // Each occurrence has a FILLER of its own (p. 140), so they are further apart than they are long.
            (Certainty::Unsure, format!("not supported: {name} with both OCCURS and SYNCHRONIZED and an odd length, as Cobaltite cannot place the FILLER byte which each occurrence gets (RM/COBOL Language Reference 12, pp. 139-140)"))
        } else if is_odd_table && self.has_even_item(id) {
            (Certainty::Sure, self.untold("UDT050", &format!("not supported: the table {name}, whose occurrences have an odd length and an item with SYNCHRONIZED in them")))
        } else {
            return false;
        };
        let node = self.p.items[id].node.clone();
        self.p.issue(certainty, ids::LAYOUT_ALIGNMENT, &node, text);
        true
    }

    /// The refusal of a point of SYNCHRONIZED which no page tells and no level accepts: UDT050, where a FILLER byte goes, or
    /// UDT051, the boundary of a binary item of more than 8 bytes.
    fn untold(&self, code: &str, place: &str) -> String {
        // Each code is written out, for the test which looks for the places that ask for a point.
        let decision = match code {
            "UDT050" => registry().decide("UDT050", &self.rules.unspecified),
            _ => registry().decide("UDT051", &self.rules.unspecified),
        };
        match decision.noted() {
            Err(refusal) => refusal.with(place),
            Ok(value) => unreachable!("{code} has no value, so the registry accepts none: {value}"),
        }
    }

    fn even_problem(&mut self, id: ItemId, text: String) {
        let node = self.p.items[id].node.clone();
        self.p.issue(Certainty::Sure, ids::LAYOUT_ALIGNMENT, &node, text);
    }

    /// The items of a group with [`Boundaries::Even`]: one with SYNCHRONIZED begins at the next even byte, and if its
    /// length is odd a FILLER byte follows it, or goes before it with RIGHT, so that it ends on an even boundary (RM/COBOL
    /// Language Reference 12, pp. 139-140). A redefinition starts where the item is which it redefines (p. 134), with the
    /// FILLER byte before that, as "unused character positions ... are included in ... the character positions redefined
    /// when this data item is the object of a REDEFINES clause" (p. 139).
    fn group_with_even_items(&mut self, id: ItemId, start: Option<u64>, moves: bool) -> Option<u64> {
        let mut next = start;
        let mut moves = moves;
        // Whether a group ends at `next`: whether a FILLER byte after it belongs to it is not told.
        let mut is_after_group = false;
        for c in self.p.items[id].children.clone() {
            let (mut at, moved) = match self.p.items[c].redefines {
                Some(t) => {
                    let l = self.p.items[t].layout;
                    let before = self.filler_before(t);
                    (l.map(|l| l.offset - before), l.is_some_and(|l| l.moves))
                }
                None if self.p.items[c].after_gap => (None, moves),
                None => (next, moves),
            };
            let goes_on_even_byte = self.goes_on_even_byte(c);
            let is_odd = at.is_some_and(|a| a % 2 != 0);
            if is_odd && self.starts_with_even_item(c) {
                let name = self.p.items[c].name.clone().unwrap_or_else(|| "FILLER".into());
                if self.p.items[c].redefines.is_some() {
                    let text = self.untold("UDT050", &format!("not supported: {name}, which has SYNCHRONIZED at its start and redefines an item at an odd address"));
                    self.even_problem(c, text);
                    at = None;
                } else if goes_on_even_byte && is_after_group {
                    let text = self.untold("UDT050", &format!("not supported: {name}, which has SYNCHRONIZED after a group which does not end on an even byte"));
                    self.even_problem(c, text);
                    at = None;
                } else if goes_on_even_byte {
                    at = at.map(|a| a + 1);
                } else {
                    let text = self.untold("UDT050", &format!("not supported: the group {name}, which starts with an item with SYNCHRONIZED after an odd number of bytes"));
                    self.even_problem(c, text);
                    at = None;
                }
            }
            at = at.map(|a| a + self.filler_before(c));
            self.place(c, at, moved);
            let end = self.p.items[c].layout.map(|l| l.offset + l.total()).map(|e| if goes_on_even_byte { e.next_multiple_of(2) } else { e });
            // A redefinition which is shorter changes nothing.
            is_after_group = match (next, end) {
                (Some(n), Some(e)) if e < n => is_after_group,
                (Some(n), Some(e)) if e == n => is_after_group || self.p.items[c].is_group(),
                _ => self.p.items[c].is_group(),
            };
            next = next.zip(end).map(|(n, e)| n.max(e));
            moves |= self.moves_others(c);
        }
        if self.p.items[id].incomplete {
            return None;
        }
        Some(next? - start?)
    }

    fn group(&mut self, id: ItemId, start: Option<u64>, moves: bool) -> Option<u64> {
        if self.is_even() {
            return self.group_with_even_items(id, start, moves);
        }
        if self.rules.storage.placing == Some(Placing::SlackInGroup) {
            return self.group_with_slack_inside(id, start, moves);
        }
        let children = self.p.items[id].children.clone();
        let mut next = start;
        let mut moves = moves;
        // Bits taken of the byte before `next`.
        let mut bit = 0;
        for &c in &children {
            if let Some(length) = self.packed_bits(c) {
                let target = self.p.items[c].redefines;
                let (at, first) = match target {
                    Some(t) => (self.p.items[t].layout.map(|l| l.offset), self.bits.get(&t).copied().unwrap_or(0)),
                    None if self.p.items[c].after_gap => (None, 0),
                    None => (next.map(|n| if bit > 0 { n - 1 } else { n }), bit),
                };
                let end = first + self.place_bits(c, at, first, length, moves);
                if target.is_none() {
                    bit = end % 8;
                    next = at.map(|a| a + end.div_ceil(8));
                } else {
                    next = next.zip(at).map(|(n, a)| n.max(a + end.div_ceil(8)));
                }
                continue;
            }
            if self.p.items[c].redefines.is_none() {
                bit = 0;
            }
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
            moves |= self.moves_others(c);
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

    /// Slack bytes always go directly before the item which needs them, so
    /// within its group. Items which redefine others are not aligned, and bits
    /// do not share a byte.
    fn group_with_slack_inside(&mut self, id: ItemId, start: Option<u64>, moves: bool) -> Option<u64> {
        let mut next = start;
        let mut moves = moves;
        self.table_alignment = 1;
        for c in self.p.items[id].children.clone() {
            let (at, moved) = match self.p.items[c].redefines {
                Some(t) => {
                    let l = self.p.items[t].layout;
                    (l.map(|l| l.offset), l.is_some_and(|l| l.moves))
                }
                None if self.p.items[c].after_gap => (None, moves),
                None if self.p.items[c].is_group() => (next, moves),
                None => {
                    let alignment = self.alignment(c);
                    self.table_alignment = self.table_alignment.max(alignment);
                    (next.map(|n| n.next_multiple_of(alignment)), moves)
                }
            };
            self.place(c, at, moved);
            let end = self.p.items[c].layout.map(|l| l.offset + l.total());
            next = next.zip(end).map(|(n, e)| n.max(e));
            moves |= self.moves_others(c);
        }
        if self.p.items[id].incomplete {
            return None;
        }
        let size = next? - start?;
        // This only knows what is in the last group within this one and after
        // it, and it moves the last item to the end.
        let slack = size.next_multiple_of(self.table_alignment) - size;
        if slack > 0 && self.p.items[id].occurs.is_some_and(|o| o.max.is_some_and(|m| m > 1)) {
            let mut last = id;
            while let Some(&c) = self.p.items[last].children.last() {
                last = c;
            }
            if let Some(l) = &mut self.p.items[last].layout {
                l.offset += slack;
            }
            return Some(size + slack);
        }
        Some(size)
    }

    /// The bits of an item which follows others without going to the next
    /// byte, i.e. USAGE BIT without SYNCHRONIZED.
    fn packed_bits(&self, id: ItemId) -> Option<u64> {
        let item = &self.p.items[id];
        let with_tables = match self.rules.storage.bit? {
            Bits::Packed => true,
            Bits::PackedExceptTables => false,
            Bits::OwnBytes => return None,
        };
        let packs = item.usage == Usage::Bit
            && !item.synchronized
            && !item.is_group()
            && item.occurs.is_none_or(|o| o.max.is_some() && !o.variable && with_tables)
            && size_of(item.picture.as_ref(), &item.usage, item.sign, self.rules).is_ok();
        if packs { item.picture.as_ref().map(|p| p.positions as u64) } else { None }
    }

    /// Gives the bytes which have bits of the item. Returns the bits taken
    /// by all occurrences.
    fn place_bits(&mut self, id: ItemId, offset: Option<u64>, first: u64, length: u64, moves: bool) -> u64 {
        if first > 0 {
            self.bits.insert(id, first);
        }
        let item = &mut self.p.items[id];
        let occurrences = item.occurs.and_then(|o| o.max).unwrap_or(1);
        if occurrences == 1 || (first == 0 && length % 8 == 0) {
            let size = (first + length).div_ceil(8);
            item.layout = offset.map(|offset| Layout { offset, size, occurrences, moves, assumed: false });
        } else {
            let node = item.node.clone();
            let name = item.name.clone().unwrap_or_else(|| "FILLER".into());
            let text = format!("where {name} is cannot be shown: its occurrences do not start at a byte");
            self.p.issue(Certainty::Unsure, ids::LAYOUT_BITS, &node, text);
        }
        length * occurrences
    }

    /// Whether items after this one may move. If the rules do not tell, they may.
    fn moves_others(&self, id: ItemId) -> bool {
        self.rules.storage.after_variable_table != Some(AfterTable::Stays) && self.has_variable_table(id)
    }

    fn has_variable_table(&self, id: ItemId) -> bool {
        let item = &self.p.items[id];
        item.occurs.is_some_and(|o| o.variable) || item.children.iter().any(|&c| self.has_variable_table(c))
    }

    fn alignment(&self, id: ItemId) -> u64 {
        self.boundary(id).unwrap_or(1)
    }

    /// What the item is aligned to; `None` if the rules do not tell.
    fn boundary(&self, id: ItemId) -> Option<u64> {
        let item = &self.p.items[id];
        match self.rules.storage.sync.boundaries {
            Some(Boundaries::ByUsage) => {}
            Some(Boundaries::Even) if !self.goes_on_even_byte(id) => return Some(1),
            Some(Boundaries::Even) => return sync_alignment(&item.usage, 0, self.rules),
            // Those with the clause, and USAGE INDEX, which can be aligned without it.
            None if item.synchronized || item.usage == Usage::Index => return None,
            None => return Some(1),
        }
        if !item.synchronized {
            return Some(1);
        }
        if !item.synchronized_itself {
            match self.rules.storage.sync.inherited {
                Some(true) => {}
                Some(false) => return Some(1),
                None => return None,
            }
        }
        match size_of(item.picture.as_ref(), &item.usage, item.sign, self.rules) {
            // Without slack bytes it does not matter how they are placed.
            Ok(size) => sync_alignment(&item.usage, size, self.rules).filter(|&a| a == 1 || self.rules.storage.placing.is_some()),
            Err(_) => Some(1), // That is reported by itself.
        }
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
                    Some(Layout { offset: a.offset, size: end - a.offset, occurrences: 1, moves: a.moves, assumed: false });
            }
        }
    }
}
