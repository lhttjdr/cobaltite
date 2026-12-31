//! Second pass: where each item is, and how long it is.

use std::collections::HashMap;

use cobaltite_rules::unspecified::registry;
use cobaltite_rules::{AfterTable, Bits, Boundaries, Placing, Rules};

use crate::calls::text_in;
use crate::picture::PictureSettings;
use crate::picture::Category;
use crate::storage::{bytes_from_text, has_untold_boundary, is_binary, null_byte_before, size_of_item, size_of_item_named, sync_alignment, NoSize, MOST_BITS};
use crate::syntax::{control_literal, has_text, name_of, EMPTY_LITERAL};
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
    assume_wide_currency(p);
}

/// [MF] Where a currency string has a character of several bytes, it is counted by its bytes, which no page says (UDT066): the item, its
/// groups and what comes behind it in the record are only assumed.
fn assume_wide_currency(p: &mut Program) {
    let is_wide = |i: &DataItem| i.picture.as_ref().is_some_and(|x| x.category == crate::Category::NumericEdited && p.pictures.currency_string(&x.text).is_some_and(crate::CurrencyString::is_wide));
    let from: Vec<(ItemId, u64)> = (0..p.items.len()).filter(|&i| is_wide(&p.items[i])).filter_map(|i| Some((p.record_of(i), p.items[i].layout?.offset))).collect();
    for id in 0..p.items.len() {
        let record = p.record_of(id);
        if let Some(l) = &mut p.items[id].layout {
            l.assumed = from.iter().any(|&(of, offset)| of == record && l.offset + l.size > offset);
        }
    }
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
    if let Some(quoted) = text.strip_prefix(['C', 'c']) {
        return control_literal(quoted).ok().filter(|t| t.is_ascii()).map(|t| t.len() as u64);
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

/// [MF] An item directly in a bit group. The bits are counted from the start of the group.
struct BitPlace {
    item: ItemId,
    /// The next bit when the item comes, or where what it redefines starts.
    before: u64,
    /// Where it starts: at `before`, or with ALIGNED at the next byte.
    start: u64,
    /// The bits of one occurrence.
    length: u64,
}

impl Layouter<'_> {
    /// Lays out an item at `offset`. The sizes of its parts are worked out
    /// (and problems reported) even if the offset is not known.
    fn place(&mut self, id: ItemId, offset: Option<u64>, moves: bool) -> Option<u64> {
        // The COPY in its entry, which was not done, can bring PICTURE, USAGE, OCCURS and others. That is told of the COPY.
        if self.p.items[id].lacks_clauses {
            if self.p.items[id].is_group() {
                self.group(id, offset, moves);
            }
            return None;
        }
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
        if let Some((id_of_issue, text)) = self.bit_problem(id) {
            let node = self.p.items[id].node.clone();
            let certainty = if id_of_issue == ids::LAYOUT_LENGTH && self.p.gaps.is_empty() { Certainty::Sure } else { Certainty::Unsure };
            self.p.issue(certainty, id_of_issue, &node, text);
            return None;
        }
        if let Some(text) = self.null_byte_problem(id) {
            let node = self.p.items[id].node.clone();
            self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, text);
            return None;
        }
        if let Some(length) = self.packed_bits(id, 0).filter(|_| self.is_table_of_bits(id) && self.p.items[id].parent.is_none()) {
            // It starts at a byte, as all of level 1 and 77 (HHPFCHPERF1K).
            if !self.is_bit_place_told(id, 0) {
                return None;
            }
            if length % 8 != 0 {
                self.place_bits(id, offset, 0, length, moves);
                if self.p.items[id].layout.is_some() {
                    self.place_in_bit_group(id, offset, 0, moves);
                }
                return None;
            }
        }
        let size = if self.p.items[id].is_group() { self.group(id, offset, moves) } else { self.elementary(id) };
        let size = if self.is_even() && self.has_even_problem(id, size) { None } else { size };
        let occurrences = match self.p.items[id].occurs {
            None => Some(1),
            Some(o) => {
                let node = self.p.items[id].node.clone();
                if o.unbounded {
                    self.most_unbounded(id, size)
                } else {
                    if o.max.is_none() {
                        self.p.issue(Certainty::Unsure, ids::LAYOUT_OCCURRENCES, &node, "the number of occurrences is not known".into());
                    }
                    o.max
                }
            }
        };
        if let (Some(offset), Some(size), Some(occurrences)) = (offset, size, occurrences) {
            // It starts at a byte: others follow in `place_bits`.
            let bits = self.packed_bits(id, 0).and_then(|length| BitSpan::new(0, length));
            self.p.items[id].layout = Some(Layout { offset, size, occurrences, moves, assumed: false, bits });
        }
        size
    }

    /// The occurrences with which a table with OCCURS UNBOUNDED is laid out, see [`crate::Occurs::unbounded`]: those of all such
    /// tables of the record fit into [`crate::MOST_UNBOUNDED`] bytes. `None`, with the reason as an issue, where it cannot be.
    fn most_unbounded(&mut self, id: ItemId, size: Option<u64>) -> Option<u64> {
        let node = self.p.items[id].node.clone();
        let name = self.p.items[id].name.clone().unwrap_or_else(|| "FILLER".into());
        let record = self.p.record_of(id);
        // "It can be specified only in the Linkage Section" (HRLHLHPDF40F; Enterprise COBOL 6.5 Language Reference, p. 209).
        if self.p.items[record].section != Section::Linkage {
            let text = format!("{name} has OCCURS UNBOUNDED, which only an item of the LINKAGE SECTION can have (HRLHLHPDF40F; Enterprise COBOL 6.5 Language Reference, p. 209)");
            self.p.issue(Certainty::Sure, ids::LAYOUT_OCCURRENCES, &node, text);
            return None;
        }
        if self.rules.has_occurs_unbounded != Some(true) {
            let text = format!("{name} has OCCURS UNBOUNDED, which this dialect or release does not have (Micro Focus from Visual COBOL 3.0 on, HRLHLHPDF40F; IBM from Enterprise COBOL 5.1 on)");
            self.p.issue(Certainty::Sure, ids::LAYOUT_OCCURRENCES, &node, text);
            return None;
        }
        // All occurrences of the table around it would be as long as its greatest number of occurrences.
        let is_in_table = std::iter::successors(self.p.items[id].parent, |&i| self.p.items[i].parent).any(|i| self.p.items[i].occurs.is_some());
        if is_in_table {
            let text = format!("not supported: {name}, a table with OCCURS UNBOUNDED which is in another table");
            self.p.issue(Certainty::Unsure, ids::LAYOUT_OCCURRENCES, &node, text);
            return None;
        }
        let tables = (0..self.p.items.len()).filter(|&i| self.p.items[i].occurs.is_some_and(|o| o.unbounded) && self.p.record_of(i) == record).count() as u64;
        size.filter(|&n| n > 0).map(|n| crate::MOST_UNBOUNDED / tables / n)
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
        // [MF] A group without subordinate items has length zero: COBCH0217 or COBCH0256 is a warning with DIALECT"RM"
        // (sjz1742952238557), and a severe error without it, which the missing picture gives below. RM/COBOL has no page
        // for such a group (Language Reference 12, p. 105 speaks only of records), so it stays an error there.
        if self.rules.storage.empty_groups == Some(true) && is_empty_group(item, self.rules) {
            let text = format!("the group {name} has no subordinate items, so it has length zero (COBCH0217, COBCH0256; sjz1742952238557)");
            self.p.issue(Certainty::Remark, crate::remarks::EMPTY_GROUP, &node, text);
            return Some(0);
        }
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
            let c = if c == "anyLengthClause" { "ANY LENGTH" } else { "GROUP-USAGE" };
            self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, format!("the length of {name} is not known: {c} is not supported here"));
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
        if self.lacks_bytes_of_group(id) {
            let text = format!(
                "the length of {name} is not known: the rules of {} do not tell whether the number of bytes of its group is for an item with a USAGE \
                 clause too (storage.binary.group-bytes)",
                self.rules.name
            );
            self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, text);
            return None;
        }
        let size = size_of_item(item, self.rules).ok();
        if let Some(size) = size.filter(|&size| item.synchronized && has_untold_boundary(&item.usage, item.usage_bytes, size, self.rules)) {
            let place = format!("not supported: {name}, a binary item of {size} bytes with SYNCHRONIZED and IBMCOMP");
            let text = self.untold("UDT051", &place);
            self.p.issue(Certainty::Sure, ids::LAYOUT_ALIGNMENT, &node, text);
            return None;
        }
        if let Some(boundary) = self.boundary_by_acusync(id).filter(|_| !self.is_even()) {
            if let Err(why) = boundary {
                let text = self.untold("UDI081", &format!("not supported: {name}, with SYNCHRONIZED and ACUSYNC, {why}"));
                self.p.issue(Certainty::Sure, ids::LAYOUT_ALIGNMENT, &node, text);
                return None;
            }
        }
        if self.boundary(id).is_none() {
            let text = self.untold_boundary(id, &name);
            self.p.issue(Certainty::Unsure, ids::LAYOUT_ALIGNMENT, &node, text);
            return None;
        }
        let item = &self.p.items[id];
        // [MF] The page has the null byte before one item in a group.
        let is_record = item.parent.is_none() && item.file.is_some();
        if (item.occurs.is_some() || is_record) && null_byte_before(item, self.rules) {
            let what = if is_record { "as the record of a file" } else { "with OCCURS" };
            let text = format!("not supported: {name}, a COMP-6 item of 11 digits or more with COMP-6\"1\" {what}, as no page tells whether its null byte counts there (compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0)");
            self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, text);
            return None;
        }
        // The message names the USAGE as the program writes it (design/usage-bytes.md, "The text of a message").
        let written = self.p.usage_text(id);
        match size_of_item_named(item, self.rules, Some(&written)) {
            Ok(n) if item.utf32 && item.picture.as_ref().is_some_and(|p| p.is_national()) => Some(2 * n),
            Ok(n) => Some(n),
            Err(e) => {
                // [MF] COMP-6"1" with more digits than its page has.
                let is_as_comp = matches!(&item.usage, Usage::Other(u) if self.rules.storage.usage(u) == Some(&cobaltite_rules::UsageSize::AsComp));
                if let (NoSize::Unknown(text), true) = (&e, is_as_comp) {
                    let text = format!("not supported: {name}, {text}");
                    self.p.issue(Certainty::Unsure, ids::LAYOUT_LENGTH, &node, text);
                    return None;
                }
                let (is_wrong, text) = match e {
                    NoSize::Wrong(t) => (true, t),
                    NoSize::Unknown(t) => (false, t),
                };
                // A number of bytes such as 17 is wrong by its page; of the other usages without rules here nothing is sure.
                let is_unknown = matches!(&item.usage, Usage::Other(u) if bytes_from_text(u).is_none());
                let sure = is_wrong && self.p.gaps.is_empty() && !is_unknown;
                let certainty = if sure { Certainty::Sure } else { Certainty::Unsure };
                self.p.issue(certainty, ids::LAYOUT_LENGTH, &node, format!("the length of {name} is not known: {text}"));
                None
            }
        }
    }

    /// Whether its bytes depend on `storage.binary.group-bytes`, which the rules do not have: it, or the nearest group with a USAGE clause,
    /// is COMP, COMP-4, BINARY or COMP-5 without a number, and a group around that has one.
    fn lacks_bytes_of_group(&self, id: ItemId) -> bool {
        if self.rules.storage.group_binary_bytes.is_some() {
            return false;
        }
        let up = std::iter::successors(Some(id), |&i| self.p.items[i].parent).map(|i| &self.p.items[i]);
        let mut written = up.filter(|i| i.node.has_child("usageClause")).peekable();
        let is_plain = |i: &&DataItem| matches!(i.usage, Usage::Binary | Usage::NativeBinary) && i.usage_bytes.is_none();
        if !written.peek().is_some_and(is_plain) {
            return false;
        }
        written.find(|i| !is_plain(i)).is_some_and(|i| i.usage_bytes.is_some())
    }

    /// `01 A VALUE "abc".` has the picture `X(3)` for some compilers.
    fn picture_from_value(&mut self, id: ItemId) {
        let item = &mut self.p.items[id];
        let has_other = item.picture.is_some() || item.usage != Usage::Display || item.node.has_child("pictureClause");
        if has_other || self.rules.storage.picture_from_value != Some(true) {
            return;
        }
        let length = item.value.as_deref().and_then(literal_length);
        let empty_is_space = self.rules.empty_literal_is_space == Some(true);
        if let Some(n) = length.map(|n| if n == 0 && empty_is_space { EMPTY_LITERAL.len() as u64 } else { n }).filter(|&n| n > 0) {
            item.picture = Picture::parse(&format!("X({n})"), &PictureSettings::default()).ok();
            return;
        }
        // [MF] "If the literal is national, PICTURE N(length)" (HRLHLHPDF402), with the usage which PIC N has by NSYMBOL.
        let national = item.value.as_deref().filter(|_| self.rules.micro_focus_types == Some(true)).and_then(|v| v.strip_prefix(['N', 'n'])).and_then(text_in);
        if let Some(n) = national.map(|t| t.chars().count()).filter(|&n| n > 0) {
            item.picture = Picture::parse(&format!("N({n})"), &PictureSettings::default()).ok();
            item.usage = if self.p.settings.n_is_dbcs == Some(true) { Usage::Display1 } else { Usage::National };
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
        size_of_item(item, self.rules).unwrap_or(0) % 2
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
    /// UDT051, the boundary of a binary item of more than 8 bytes, or UDI081, one with ACUSYNC.
    fn untold(&self, code: &str, place: &str) -> String {
        // Each code is written out, for the test which looks for the places that ask for a point.
        let decision = match code {
            "UDT050" => registry().decide("UDT050", &self.rules.unspecified),
            "UDI081" => registry().decide("UDI081", &self.rules.unspecified),
            _ => registry().decide("UDT051", &self.rules.unspecified),
        };
        match decision.noted() {
            Err(refusal) => refusal.with(place),
            Ok(value) => unreachable!("{code} has no value, so the registry accepts none: {value}"),
        }
    }

    /// [MF] ACUSYNC puts an item with SYNCHRONIZED on its boundary "always" (GUID-363C40C7), and a redefinition starts where the item
    /// does which it redefines (HRLHLHPDF40K): where that is no such boundary, no page tells which of the two counts.
    fn redefines_beside_boundary(&mut self, id: ItemId, redefined: ItemId) {
        let name = |i: ItemId| self.p.items[i].name.clone().unwrap_or_else(|| "FILLER".into());
        let place = format!("not supported: {}, with SYNCHRONIZED and ACUSYNC, which redefines {}, as that does not start on its boundary", name(id), name(redefined));
        let node = self.p.items[id].node.clone();
        let text = self.untold("UDI081", &place);
        self.p.issue(Certainty::Sure, ids::LAYOUT_ALIGNMENT, &node, text);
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
            at = at.map(|a| a + self.filler_before(c) + self.null_bytes_before(c));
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

    /// [MF] The null byte which COMP-6"1" puts before an item of a group. A redefinition of such an item starts where the item
    /// does, without that byte, and has none of its own (compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0).
    fn null_bytes_before(&self, id: ItemId) -> u64 {
        let item = &self.p.items[id];
        u64::from(item.redefines.is_none() && null_byte_before(item, self.rules))
    }

    /// [MF] Why it is not told where the bytes of a redefinition are which starts with an item with a null byte of COMP-6"1". The
    /// page has a redefinition of such an item alone, without the byte, and one of its group, with it. An item with the byte which
    /// redefines something else, or a group with the byte inside which redefines such an item alone, would read shifted bytes.
    fn null_byte_problem(&self, id: ItemId) -> Option<String> {
        let target = self.p.items[id].redefines?;
        let mut first = id;
        while let Some(&c) = self.p.items[first].children.first() {
            first = c;
        }
        let is_of_item_alone = null_byte_before(&self.p.items[target], self.rules);
        if !null_byte_before(&self.p.items[first], self.rules) || is_of_item_alone != self.p.items[id].is_group() {
            return None;
        }
        let name = |i: ItemId| self.p.items[i].name.clone().unwrap_or_else(|| "FILLER".into());
        let (item, target) = (name(id), name(target));
        let what = if first == id {
            format!("{item}, a COMP-6 item of 11 digits or more with COMP-6\"1\", redefines {target}, which is not such an item")
        } else {
            format!("{item}, which starts with {}, a COMP-6 item of 11 digits or more with COMP-6\"1\", redefines {target}, such an item alone", name(first))
        };
        Some(format!("not supported: {what}, as no page tells where its null byte is then (compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0)"))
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
            if self.packed_bits(c, 0).is_some() {
                let target = self.p.items[c].redefines;
                if target.is_none() && self.is_aligned(c) && !self.rules.has_micro_focus_bits() {
                    bit = 0;
                }
                let (mut at, mut first) = match target {
                    Some(t) => (self.p.items[t].layout.map(|l| l.offset), self.bits.get(&t).copied().unwrap_or(0)),
                    None if self.p.items[c].after_gap => (None, 0),
                    None => (next.map(|n| if bit > 0 { n - 1 } else { n }), bit),
                };
                if !self.is_bit_place_told(c, if at.is_some() { first } else { 0 }) {
                    // Nor is it told where the items after it are.
                    (next, bit) = (None, 0);
                    continue;
                }
                if first > 0 && target.is_none() && self.rules.has_micro_focus_bits() && self.starts_at_byte(c) {
                    // The first bit of the first available byte, the value of the point UDT054.
                    (at, first) = (next, 0);
                }
                let Some(length) = self.packed_bits(c, first) else {
                    // It redefines an item whose place is not known, which is reported there.
                    (next, bit) = (None, 0);
                    continue;
                };
                let end = first + self.place_bits(c, at, first, length, moves);
                self.place_in_bit_group(c, at, first, moves);
                moves |= self.moves_others(c);
                if target.is_none() {
                    bit = end % 8;
                    next = at.map(|a| a + end.div_ceil(8));
                } else if let (Some(n), Some(a)) = (next, at) {
                    // A redefinition can be longer than what it redefines.
                    let taken = if bit > 0 { 8 * (n - 1) + bit } else { 8 * n };
                    let taken = taken.max(8 * a + end);
                    (next, bit) = (Some(taken.div_ceil(8)), taken % 8);
                } else {
                    next = None;
                }
                continue;
            }
            if self.p.items[c].redefines.is_none() {
                bit = 0;
            }
            let (at, moved) = match self.p.items[c].redefines {
                // Bytes cannot begin within one.
                Some(t) if self.bits.contains_key(&t) && self.rules.has_micro_focus_bits() => {
                    let name = |i: ItemId| self.p.items[i].name.clone().unwrap_or_else(|| "FILLER".into());
                    let text = format!("where {} is cannot be shown: it redefines {}, which does not start at a byte", name(c), name(t));
                    let node = self.p.items[c].node.clone();
                    self.p.issue(Certainty::Unsure, ids::LAYOUT_BITS, &node, text);
                    (None, false)
                }
                Some(t) => {
                    let l = self.p.items[t].layout;
                    let at = l.map(|l| l.offset);
                    match self.is_by_acusync() && at.is_some_and(|a| a % self.leading_alignment(c) != 0) {
                        true => {
                            self.redefines_beside_boundary(c, t);
                            (None, false)
                        }
                        false => (at, l.is_some_and(|l| l.moves)),
                    }
                }
                None if self.p.items[c].after_gap => (None, moves),
                None => (next.map(|n| n.next_multiple_of(self.leading_alignment(c))), moves),
            };
            let at = at.map(|a| a + self.null_bytes_before(c));
            self.place(c, at, moved);
            let end = self.p.items[c].layout.map(|l| l.offset + l.total());
            if next.zip(end).is_some_and(|(n, e)| e >= n) {
                // Also one which redefines bits and ends with their last byte has taken all of it.
                bit = 0;
            }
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
        // The occurrences of a table have to be aligned as well. [MF] With ACUSYNC each group is a multiple of its boundary long
        // (GUID-363C40C7).
        if self.p.items[id].occurs.is_some() || self.is_by_acusync() {
            let boundary = self.largest_alignment(id);
            if self.is_by_acusync() && boundary > 1 && self.has_variable_table(id) {
                let (node, name) = (self.p.items[id].node.clone(), self.p.items[id].name.clone().unwrap_or_else(|| "FILLER".into()));
                let place = format!("not supported: {name}, a group with an OCCURS DEPENDING ON and an item with SYNCHRONIZED and ACUSYNC, whose filler at the end would go by the largest number of occurrences or by the present one");
                let text = self.untold("UDI081", &place);
                self.p.issue(Certainty::Sure, ids::LAYOUT_ALIGNMENT, &node, text);
                return None;
            }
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
        if slack > 0 && self.p.items[id].occurs.is_some_and(|o| o.unbounded || o.max.is_some_and(|m| m > 1)) {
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

    fn is_aligned(&self, id: ItemId) -> bool {
        self.p.items[id].node.has_child("alignedClause")
    }

    /// [MF] Whether a bit data item or bit group has ALIGNED, or starts with an item which has it: a group and its first item
    /// start at the same bit (8.5.1.5.3 of the draft of ISO/IEC 1989 of 2009).
    fn starts_at_byte(&self, id: ItemId) -> bool {
        self.is_aligned(id) || self.p.items[id].is_group() && self.p.items[id].children.first().is_some_and(|&c| self.starts_at_byte(c))
    }

    /// [MF] Whether ALIGNED is in the group, so that where its items are depends on where it starts.
    fn has_aligned_inside(&self, id: ItemId) -> bool {
        self.p.items[id].children.iter().any(|&c| self.is_aligned(c) || self.has_aligned_inside(c))
    }

    /// [MF] The bits from the start of one occurrence to that of the next: with ALIGNED each starts at a byte (the value of
    /// the point UDT054), without it at the next bit (that of UDT052).
    fn bits_between_occurrences(&self, id: ItemId, length: u64) -> u64 {
        if self.rules.has_micro_focus_bits() && self.starts_at_byte(id) { length.next_multiple_of(8) } else { length }
    }

    /// The bits of an item, one occurrence of it, which follows others without going to the next
    /// byte, i.e. USAGE BIT without SYNCHRONIZED; for Micro Focus also with it, as it does not
    /// change where bit data items are (HHPFCHPERF1K), and those of a bit group. The item starts at the bit `first` of its
    /// byte, on which the bits of a group with ALIGNED in it depend.
    fn packed_bits(&self, id: ItemId, first: u64) -> Option<u64> {
        let item = &self.p.items[id];
        if item.lacks_clauses {
            return None;
        }
        if self.rules.has_micro_focus_bits() {
            self.rules.storage.bit.filter(|b| *b == Bits::Packed)?;
            // Where the items after a table are does not depend on DEPENDING ON here, see `moves_others`.
            let is_known = item.occurs.is_none_or(|o| o.max.is_some());
            return match item.is_group() {
                _ if !is_known => None,
                true if item.bit_group && self.bit_problem(id).is_none() => self.bit_places(id, first).map(|(_, bits)| bits),
                false if item.usage == Usage::Bit && !self.is_even() && size_of_item(item, self.rules).is_ok() => {
                    item.picture.as_ref().map(|p| p.positions as u64)
                }
                _ => None,
            };
        }
        let with_tables = match self.rules.storage.bit? {
            Bits::Packed => true,
            Bits::PackedExceptTables => false,
            Bits::OwnBytes => return None,
        };
        let packs = item.usage == Usage::Bit
            && !item.synchronized
            && !item.is_group()
            && item.occurs.is_none_or(|o| o.max.is_some() && !o.variable && with_tables)
            && size_of_item(item, self.rules).is_ok();
        if packs { item.picture.as_ref().map(|p| p.positions as u64) } else { None }
    }

    /// [MF] Whether the item is of bits and has OCCURS with more than one occurrence.
    fn is_table_of_bits(&self, id: ItemId) -> bool {
        self.rules.has_micro_focus_bits() && self.packed_bits(id, 0).is_some() && self.p.items[id].occurs.and_then(|o| o.max).is_some_and(|n| n > 1)
    }

    /// [MF] Whether it is told where the bit data item or bit group `id` is, and what is in it, if the next bit is `first` of
    /// its byte; if not, that is reported. Of two things no page tells it, unless all of it is of whole bytes from a byte on:
    /// - where the occurrences of a table start, the point UDT052, for which `next-bit` is what [`Self::place_bits`] does;
    /// - what ALIGNED does, which HHPFCHPERF1K only names, the point UDT054, for which `first-byte` is what
    ///   [`Self::starts_at_byte`] and [`Self::bits_between_occurrences`] tell.
    fn is_bit_place_told(&mut self, id: ItemId, first: u64) -> bool {
        let Some(length) = self.packed_bits(id, 0).filter(|_| self.rules.has_micro_focus_bits()) else { return true };
        let is_table = self.is_table_of_bits(id);
        let is_of_bytes = first % 8 == 0 && (!is_table || length % 8 == 0);
        let node = self.p.items[id].node.clone();
        let name = self.p.items[id].name.clone().unwrap_or_else(|| "FILLER".into());
        let mut first = first % 8;
        if self.starts_at_byte(id) && !is_of_bytes {
            if let Err(refusal) = registry().decide("UDT054", &self.rules.unspecified).noted() {
                let text = refusal.with(&format!("not supported: {name}, which has ALIGNED, or starts with an item which has it, and is not of whole bytes from a byte on without it"));
                self.p.issue(Certainty::Sure, ids::LAYOUT_BITS, &node, text);
                return false;
            }
            if first > 0 && self.p.items[id].redefines.is_some() {
                let text = format!("where {name} is is not known: it has ALIGNED and redefines an item which does not start at a byte");
                self.p.issue(Certainty::Unsure, ids::LAYOUT_BITS, &node, text);
                return false;
            }
            first = 0;
        } else if is_table && !is_of_bytes {
            if let Err(refusal) = registry().decide("UDT052", &self.rules.unspecified).noted() {
                let text = refusal.with(&format!("not supported: the table {name} of bit data items, whose occurrences are not of whole bytes from a byte on"));
                self.p.issue(Certainty::Sure, ids::LAYOUT_BITS, &node, text);
                return false;
            }
        }
        if !self.p.items[id].is_group() {
            return true;
        }
        let Some((places, _)) = self.bit_places(id, first) else {
            let text = format!("where {name} is is not known: ALIGNED is in a table whose occurrences do not start at a byte");
            self.p.issue(Certainty::Unsure, ids::LAYOUT_BITS, &node, text);
            return false;
        };
        places.into_iter().all(|p| self.is_bit_place_told(p.item, (first + p.before) % 8))
    }

    /// [MF] The items directly in a bit group, which starts at the bit `first` of its byte, and the bits of the group: "data items contained within a bit group are allocated in storage in accordance with"
    /// Aligning Bit Data Items (HRLHLHPDF40V), so one after the other. `None` if that is not known of one of them.
    fn bit_places(&self, id: ItemId, first: u64) -> Option<(Vec<BitPlace>, u64)> {
        let item = &self.p.items[id];
        let mut places: Vec<BitPlace> = Vec::new();
        let mut next = 0;
        for &c in &item.children {
            let before = match self.p.items[c].redefines {
                Some(t) => places.iter().find(|p| p.item == t)?.start,
                None if self.p.items[c].after_gap => return None,
                None => next,
            };
            let is_moved = self.p.items[c].redefines.is_none() && self.starts_at_byte(c);
            let start = if is_moved { (first + before).next_multiple_of(8) - first } else { before };
            let length = self.packed_bits(c, (first + start) % 8)?;
            places.push(BitPlace { item: c, before, start, length });
            let others = self.p.items[c].occurs.and_then(|o| o.max).unwrap_or(1).saturating_sub(1);
            next = next.max(start + others * self.bits_between_occurrences(c, length) + length);
        }
        // With ALIGNED in it, the occurrences of a table are alike only if each starts at a byte.
        let is_table = item.occurs.and_then(|o| o.max).is_some_and(|n| n > 1);
        if is_table && self.has_aligned_inside(id) && !self.starts_at_byte(id) && (first > 0 || next % 8 != 0) {
            return None;
        }
        (!item.incomplete).then_some((places, next))
    }

    /// [MF] Places what is in the bit group `id`, which starts at the bit `first` of the byte `offset`.
    fn place_in_bit_group(&mut self, id: ItemId, offset: Option<u64>, first: u64, moves: bool) {
        if !self.p.items[id].is_group() {
            return;
        }
        // If the occurrences of the group cannot be shown, nor can what is in them.
        let offset = offset.filter(|_| self.p.items[id].layout.is_some());
        for p in self.bit_places(id, first).map(|(places, _)| places).unwrap_or_default() {
            let at = first + p.start;
            let offset = offset.map(|o| o + at / 8);
            self.place_bits(p.item, offset, at % 8, p.length, moves);
            self.place_in_bit_group(p.item, offset, at % 8, moves);
        }
    }

    /// [MF] What is wrong with a bit group, or not known of it or of a bit data item, with the id of the issue.
    fn bit_problem(&self, id: ItemId) -> Option<(&'static str, String)> {
        let item = &self.p.items[id];
        if !self.rules.has_micro_focus_bits() || self.rules.storage.bit != Some(Bits::Packed) {
            return None;
        }
        let name = |i: ItemId| self.p.items[i].name.clone().unwrap_or_else(|| "FILLER".into());
        let is_bit = item.usage == Usage::Bit && !item.is_group() || item.bit_group && item.is_group();
        if is_bit && self.is_even() {
            return Some((ids::LAYOUT_ALIGNMENT, format!("where {} is aligned is not known: RM/COBOL, whose SYNCHRONIZED counts here, has no USAGE BIT", name(id))));
        }
        let is_first = item.is_group() && item.bit_group && item.parent.is_none_or(|p| !self.p.items[p].bit_group);
        if !is_first {
            return None;
        }
        let wrong = |text: String| Some((ids::LAYOUT_LENGTH, format!("the length of {} is not known: {text} (HRLHLHPDF40V)", name(id))));
        let mut todo = vec![id];
        while let Some(i) = todo.pop() {
            let item = &self.p.items[i];
            if item.is_group() {
                if !item.bit_group {
                    return wrong(format!("{} in it is no bit group, which the groups in one with GROUP-USAGE BIT have to be", name(i)));
                }
                if item.node.has_child("groupUsageClause") && item.node.has_child("usageClause") {
                    return wrong(format!("{} has both GROUP-USAGE BIT and a USAGE clause", name(i)));
                }
                todo.extend(item.children.iter().rev());
            } else if item.usage != Usage::Bit || item.picture.as_ref().is_some_and(|p| p.category != Category::Boolean) {
                return wrong(format!("{} in it is not of USAGE BIT with a picture of 1, which the items in one with GROUP-USAGE BIT have to be", name(i)));
            } else if item.picture.is_some() || !item.node.has_child("pictureClause") {
                // A picture which is wrong by itself is reported where it is read.
                if let Err(NoSize::Wrong(why)) = size_of_item(item, self.rules) {
                    return Some((ids::LAYOUT_LENGTH, format!("the length of {} is not known, as that of {} in it is not: {why}", name(id), name(i))));
                }
            }
        }
        // ALIGNED in it can add filler bits, as many as where it starts makes necessary; no page tells whether they count.
        let least = (0..8).filter_map(|first| self.bit_places(id, first)).map(|(_, bits)| bits).min();
        match self.bit_places(id, 0).and(least) {
            Some(bits) if bits > MOST_BITS => wrong(format!("a bit group has at most {MOST_BITS} bits, not {bits}")),
            Some(_) => None,
            None => Some((ids::LAYOUT_BITS, format!("the length of {} is not known: how many bits an item in it has, or where it is, is not known", name(id)))),
        }
    }

    /// Gives the bytes which have bits of the item. Returns the bits taken
    /// by all occurrences.
    fn place_bits(&mut self, id: ItemId, offset: Option<u64>, first: u64, length: u64, moves: bool) -> u64 {
        if first > 0 {
            self.bits.insert(id, first);
        }
        let between = self.bits_between_occurrences(id, length);
        let item = &mut self.p.items[id];
        let occurrences = item.occurs.and_then(|o| o.max).unwrap_or(1);
        if occurrences == 1 || (first == 0 && between % 8 == 0) {
            let size = (first + length).div_ceil(8);
            item.layout = offset.map(|offset| Layout { offset, size, occurrences, moves, assumed: false, bits: BitSpan::new(first, length) });
        } else {
            let node = item.node.clone();
            let name = item.name.clone().unwrap_or_else(|| "FILLER".into());
            let text = format!("where {name} is cannot be shown: its occurrences do not start at a byte");
            self.p.issue(Certainty::Unsure, ids::LAYOUT_BITS, &node, text);
        }
        occurrences.saturating_sub(1) * between + length * occurrences.min(1)
    }

    /// Whether items after this one may move.
    fn moves_others(&self, id: ItemId) -> bool {
        moves_what_follows(self.rules) && self.has_variable_table(id)
    }

    fn has_variable_table(&self, id: ItemId) -> bool {
        let item = &self.p.items[id];
        item.occurs.is_some_and(|o| o.variable) || item.children.iter().any(|&c| self.has_variable_table(c))
    }

    fn alignment(&self, id: ItemId) -> u64 {
        self.boundary(id).unwrap_or(1)
    }

    /// Why the boundary of this item with SYNCHRONIZED is not known: the directive which leaves it open.
    fn untold_boundary(&self, id: ItemId, name: &str) -> String {
        let item = &self.p.items[id];
        if self.rules.micro_focus_types == Some(true) {
            let most = self.p.settings.synchronizes_up_to;
            if self.p.settings.synchronizes_groups {
                return format!("not supported: {name}, with SYNCHRONIZED and ACUSYNC, as no page tells what that does with the SYNCHRONIZED of RM/COBOL (GUID-363C40C7)");
            }
            if most != 0 && self.goes_by_mfsync(&item.usage) {
                let size = size_of_item(item, self.rules).unwrap_or(0);
                let why = match size {
                    2 | 4 | 8 => "as no page tells which boundary it has with IBMCOMP or a dialect which aligns by other rules".to_string(),
                    _ => format!("as its page has only the boundaries of items of 2, 4 and 8 bytes, and this one has {size}"),
                };
                return format!("not supported: {name}, with SYNCHRONIZED and MFSYNC\"{most}\", {why} (HRCDRHCDIR83)");
            }
        }
        format!("where {name} is aligned depends on compiler settings (SYNCHRONIZED)")
    }

    /// [MF] Whether MFSYNC tells the boundary of an item of this usage: "comp/comp-x/comp-5 sync" (HRCDRHCDIR83).
    fn goes_by_mfsync(&self, usage: &Usage) -> bool {
        matches!(usage, Usage::Binary | Usage::NativeBinary | Usage::CompX)
    }

    /// [MF] The boundary of an item with SYNCHRONIZED by MFSYNC, which puts one of 2, 4 or 8 bytes on a boundary of its size, up to
    /// `most` (HRCDRHCDIR83). With IBMCOMP it is that of its size too, so that both agree for 8 only. `None` if no page tells it.
    fn boundary_by_mfsync(&self, id: ItemId, most: u64) -> Option<u64> {
        let (item, sync) = (&self.p.items[id], &self.rules.storage.sync);
        sync.groups_unchanged?;
        let is_by_ibmcomp = sync.binary == Some(cobaltite_rules::Alignment::Size) && item.usage != Usage::CompX;
        if sync.boundaries != Some(Boundaries::ByUsage) || is_by_ibmcomp && most != 8 {
            return None;
        }
        match size_of_item(item, self.rules) {
            Ok(1) => Some(1),
            Ok(size @ (2 | 4 | 8)) => Some(size.min(most)),
            Ok(_) => None,
            Err(_) => Some(1), // That is reported by itself.
        }
    }

    /// [MF] Whether ACUSYNC tells where items with SYNCHRONIZED and their groups go (GUID-363C40C7). RM/COBOL has boundaries of its own.
    fn is_by_acusync(&self) -> bool {
        self.p.settings.synchronizes_groups && !self.is_even()
    }

    /// [MF] The boundary of an elementary item with SYNCHRONIZED by ACUSYNC, that of ACUCOBOL-GT: binary items of 1 to 2 bytes stand on a multiple of 2, of 3 to 4 on
    /// 4 and of 5 to 8 on 8, and others are not moved (BKRFRFDATAS046 of extend 10.2). NOIBMCOMP, with which SYNCHRONIZED does nothing
    /// else, does not count: ACU sets ACUSYNC and leaves it (GUID-338E190E). `None`: ACUSYNC does not count for it; an error: why no
    /// page tells it.
    fn boundary_by_acusync(&self, id: ItemId) -> Option<Result<u64, String>> {
        let item = &self.p.items[id];
        if !self.is_by_acusync() || !item.synchronized || item.is_group() {
            return None;
        }
        if !is_binary(&item.usage) {
            return Some(Ok(1));
        }
        let size = match size_of_item(item, self.rules) {
            Ok(size) => size,
            Err(_) => return Some(Ok(1)), // That is reported by itself.
        };
        if size > 8 {
            return Some(Err(format!("whose boundaries are those of items of up to 8 bytes, and this one has {size}")));
        }
        let (boundary, most) = (size.next_power_of_two().max(2), self.p.settings.synchronizes_up_to);
        Some(match most != 0 && most < boundary {
            true => Err(format!("which puts it on a multiple of {boundary}, and MFSYNC\"{most}\", whose value is the largest boundary")),
            false => Ok(boundary),
        })
    }

    /// What the item is aligned to; `None` if the rules do not tell.
    fn boundary(&self, id: ItemId) -> Option<u64> {
        let item = &self.p.items[id];
        if self.p.settings.synchronizes_groups && self.is_even() && (item.synchronized || item.usage == Usage::Index) {
            return None;
        }
        if let Some(boundary) = self.boundary_by_acusync(id) {
            return boundary.ok();
        }
        let most = self.p.settings.synchronizes_up_to;
        if most != 0 && item.synchronized && !item.is_group() && self.goes_by_mfsync(&item.usage) {
            return self.boundary_by_mfsync(id, most);
        }
        match self.rules.storage.sync.boundaries {
            Some(Boundaries::ByUsage) => {}
            Some(Boundaries::Even) if !self.goes_on_even_byte(id) => return Some(1),
            Some(Boundaries::Even) => return sync_alignment(&item.usage, item.usage_bytes, 0, self.rules),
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
        match size_of_item(item, self.rules) {
            // Without slack bytes it does not matter how they are placed.
            Ok(size) => sync_alignment(&item.usage, item.usage_bytes, size, self.rules).filter(|&a| a == 1 || self.rules.storage.placing.is_some()),
            Err(_) => Some(1), // That is reported by itself.
        }
    }

    /// Slack bytes needed by the first item of a group go before the group. [MF] With ACUSYNC the group is on the boundary of its most
    /// restrictive item, wherever that is in it (GUID-363C40C7).
    fn leading_alignment(&self, id: ItemId) -> u64 {
        if self.is_by_acusync() {
            return self.largest_alignment(id);
        }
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
                    Some(Layout { offset: a.offset, size: end - a.offset, occurrences: 1, moves: a.moves, assumed: false, bits: None });
            }
        }
    }
}

/// Whether what follows a table with DEPENDING ON may move with its number of occurrences. If the rules do not tell, it may.
pub(crate) fn moves_what_follows(rules: &Rules) -> bool {
    rules.storage.after_variable_table != Some(AfterTable::Stays)
}

/// Whether the entry of `item` is a group without subordinate items, which has no clause: a level number and its name.
/// The grammar ends such an entry with an `unknown` which has no text. Not one of level 77, which is no group, nor one
/// whose usage, that of the group it is in, needs no PICTURE, such as INDEX: "If the USAGE clause is written at a group
/// level, it applies to each elementary item in the group" (RM/COBOL Language Reference 12, p. 141; INDEX and POINTER, p. 145).
fn is_empty_group(item: &DataItem, rules: &Rules) -> bool {
    item.children.is_empty()
        && item.level != 77
        && !item.usage.is_self_describing(rules)
        && item.picture.is_none()
        && item.type_of.is_none()
        && item.value.is_none()
        && item.node.children().iter().filter(|c| c.is_node()).all(|c| matches!(c.name(), Some("levelNumber" | "entryName" | "omittedDataName")) || c.is_node_named("unknown") && !has_text(c))
}
