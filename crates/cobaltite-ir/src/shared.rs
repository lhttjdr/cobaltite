//! Operands of a statement which share storage, for which Micro Focus and IBM call the result undefined (the point URR061,
//! `cobaltite_runtime::shared`): which pairs of operands a statement has, and which of them can share a byte.
//!
//! The check of a pair is put before everything which the statement does, also before the READ of READ INTO and before the first
//! MOVE of MOVE CORRESPONDING, so that nothing is changed when it refuses. A pair which cannot share a byte has none.
//!
//! MOVE, arithmetic and SET find each receiver when its turn comes, but for those which SET has held (`held.rs`). A pair whose receiver
//! is somewhere else then, as an earlier one numbers it (`MOVE X TO I T(I)`), is asked right before that receiver is changed, see
//! [`Late`]: its check stands right before its operation.

use std::ops::Range;

use cobaltite_rules::options::Overlapping;
use cobaltite_runtime::shared::Allows;
use cobaltite_runtime::Kind;
use cobaltite_core::trees::Tree;

use crate::lower::Lowerer;
use crate::checks::inside;
use crate::{Address, Area, Expression, File, Operand, Operation, Place, Program, Store};

/// Two operands of a statement, the sender first.
#[derive(Clone, Debug)]
pub struct Pair {
    pub a: Place,
    pub b: Place,
    pub allows: Allows,
    /// Asked when the turn of a receiver comes, and not before the statement.
    pub late: Option<Late>,
}

/// When the operation after the check asks for a pair, by the numbers of its receivers in their order. (NUM-484, 485, 488 to 491, 516 to
/// 519: HRLHLHPDFA02, HRLHLHDPF60RU032; pp. 326, 366 and 429 of the Language Reference of Enterprise COBOL 6.4.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Late {
    /// The receiver which is the first operand of the pair, found when its turn comes. `None`: a sender, found at the start.
    pub first: Option<usize>,
    /// The receiver which is the second operand, before whose change the pair is asked.
    pub second: usize,
}

/// The receivers of an operation which are found one after the other: of those for which [`pairs`] has a [`Late`].
// The match in `pairs` names every operation, and asks here for these alone.
#[allow(clippy::wildcard_enum_match_arm)]
fn receivers(o: &Operation) -> Vec<&Place> {
    match o {
        Operation::Move { to, .. } => to.iter().collect(),
        Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
        Operation::Divide { quotient, remainder, .. } => vec![&quotient.to, remainder],
        Operation::Point { to, .. } => to.iter().collect(),
        Operation::PointBy { pointer, .. } => vec![pointer],
        _ => Vec::new(),
    }
}

/// Whether the operation is one of SET, or of a MOVE which does the same with an address.
fn sets(statement: &str, operation: &Operation) -> bool {
    statement == "setStatement" || statement == "moveStatement" && matches!(operation, Operation::Point { .. })
}

/// The pairs of the operands of an operation of the statement with this name.
///
/// `is_copy`: a MOVE of what is held in a copy of its bytes, see `held.rs`. The place of the sender is that of the item.
fn pairs(family: Overlapping, statement: &str, operation: &Operation, is_copy: bool) -> Vec<Pair> {
    let mut out = Pairs { family, all: Vec::new(), late: None };
    let is_file = matches!(statement, "readStatement" | "returnStatement" | "writeStatement" | "rewriteStatement" | "releaseStatement");
    match operation {
        // INTO and FROM: not "the same storage area" (HRLHLHPDFB02, HRLHLHPDFB04, HRLHLHPDFC0E, HRLHLHPDFB03, HRLHLHPDFB05). The whole
        // record counts, and not only what the last READ got.
        Operation::Move { from: Operand::Item(from), to } if is_file => {
            let from = Place { cut: from.cut.clone().filter(|_| !matches!(statement, "readStatement" | "returnStatement")), ..from.clone() };
            for (n, t) in to.iter().enumerate() {
                out.late = Some(Late { first: None, second: n });
                out.add(&from, t, Allows::Nothing, false);
            }
        }
        // INITIALIZE REPLACING: "even if they are defined by the same data description entry" (HRLHLHPDF90B).
        Operation::Move { from: Operand::Item(from), to } if statement == "initializeStatement" => {
            for (n, t) in to.iter().enumerate() {
                out.late = Some(Late { first: None, second: n });
                out.add(from, t, Allows::Nothing, false);
            }
        }
        Operation::Move { from: Operand::Item(from), to } if statement == "moveStatement" => {
            for (n, t) in to.iter().enumerate() {
                out.late = Some(Late { first: None, second: n });
                let is_text = |p: &Place| matches!(&*p.kind, Kind::Text | Kind::RightText);
                // A copy does not have what is there when characters go one by one.
                if is_copy && is_text(from) && is_text(t) {
                    match family {
                        Overlapping::Ibm => out.add(from, t, Allows::Fill, true),
                        Overlapping::MicroFocus => {
                            out.add(from, t, Allows::ByteMode, true);
                            out.add(from, t, Allows::Copy, false);
                        }
                    }
                    continue;
                }
                let allows = match family {
                    _ if !is_text(from) || !is_text(t) => itself(from, t),
                    // Not to a justified item, whose characters go to its end.
                    Overlapping::Ibm if matches!(&*t.kind, Kind::Text) => Allows::Characters,
                    Overlapping::Ibm => itself(from, t),
                    Overlapping::MicroFocus => Allows::ByteMode,
                };
                out.add(from, t, allows, true);
            }
        }
        Operation::Compute { value, stores, .. } if is_arithmetic(statement) => {
            for (n, s) in stores.iter().enumerate() {
                out.late = Some(Late { first: None, second: n });
                let mut read = Vec::new();
                // `with` has the value and the receiver itself (`ADD 1 TO I T(I)`), and only at its turn is it told which one that is.
                operands(value, &mut read);
                read.iter().for_each(|r| out.add(r, &s.to, itself(r, &s.to), true));
            }
            // "When operands in an arithmetic statement share part of their storage" (IBM, p. 326): also two which get the result. For
            // Micro Focus each of them is a statement of its own (HRLHLHDPF60RU032).
            if family == Overlapping::Ibm {
                for (i, s) in stores.iter().enumerate() {
                    for (n, r) in stores[..i].iter().enumerate() {
                        out.late = Some(Late { first: Some(n), second: i });
                        out.add(&r.to, &s.to, itself(&r.to, &s.to), true);
                    }
                }
            }
        }
        Operation::Divide { dividend, divisor, quotient, remainder, .. } => {
            let mut read = Vec::new();
            operands(dividend, &mut read);
            operands(divisor, &mut read);
            for (n, t) in [&quotient.to, remainder].into_iter().enumerate() {
                out.late = Some(Late { first: None, second: n });
                read.iter().for_each(|r| out.add(r, t, itself(r, t), true));
            }
            if family == Overlapping::Ibm {
                out.late = Some(Late { first: Some(0), second: 1 });
                out.add(&quotient.to, remainder, itself(&quotient.to, remainder), true);
            }
        }
        // SET: "the sending and receiving fields in a SET statement" (Enterprise COBOL 6.4 Language Reference, PDF p. 468; HRLHLHDPF60RU031
        // has the rule for all statements). Two receivers are no pair.
        Operation::Compute { value, stores, .. } if statement == "setStatement" => {
            let mut read = Vec::new();
            operands(value, &mut read);
            for (n, s) in stores.iter().enumerate() {
                out.late = Some(Late { first: None, second: n });
                read.iter().for_each(|&r| out.other_place(r, &s.to, itself(r, &s.to)));
            }
        }
        // An address which the source tells, or that of a program with this name, is in no storage of the program (HRLHLHCLANU045F012).
        // [MF] MOVE of a pointer does what SET does (HRLHLHPDFA02 of Enterprise Developer 2.1).
        Operation::Point { to, at } if sets(statement, operation) => {
            for (n, t) in to.iter().enumerate() {
                out.late = Some(Late { first: None, second: n });
                match at {
                    Address::In(from) => out.other_place(from, t, itself(from, t)),
                    Address::Program(Operand::Item(name)) => out.other_place(name, t, Allows::Nothing),
                    Address::Program(_) | Address::Outermost(_) | Address::Of(_) | Address::Null => {}
                }
            }
        }
        Operation::PointBy { pointer, by } if statement == "setStatement" => {
            out.late = Some(Late { first: None, second: 0 });
            let mut read = Vec::new();
            operands(by, &mut read);
            read.iter().for_each(|&r| out.other_place(r, pointer, Allows::Nothing));
        }
        // Each is found before the first one is changed.
        Operation::SetObject { to, from: Some(from), returned: false, .. } if statement == "setStatement" => out.other_place(from, to, itself(from, to)),
        Operation::String { items, into, pointer } => {
            for o in items.iter().flat_map(|(item, delimiter)| std::iter::once(item).chain(delimiter)) {
                out.operand(o, into, true);
                pointer.iter().for_each(|p| out.operand(o, p, true));
            }
            pointer.iter().for_each(|p| out.add(p, into, Allows::Nothing, true));
        }
        // "Even if they are defined by the same data description entry": the sender and the delimiters with all which get something, and
        // the items of INTO, DELIMITER IN and COUNT IN with POINTER and TALLYING, and these two with one another. Not the items of
        // INTO, DELIMITER IN and COUNT IN among themselves, which only get something (HRLHLHPDFC0B).
        Operation::Unstring { from, delimiters, into, pointer, tally } => {
            let got: Vec<&Place> = into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count)).collect();
            let counters: Vec<&Place> = pointer.iter().chain(tally).collect();
            for t in got.iter().chain(&counters) {
                out.operand(from, t, false);
                delimiters.iter().for_each(|(d, _)| out.operand(d, t, false));
            }
            for c in &counters {
                got.iter().for_each(|t| out.add(c, t, Allows::Nothing, false));
            }
            if let (Some(p), Some(t)) = (pointer, tally) {
                out.add(p, t, Allows::Nothing, false);
            }
        }
        // "Even if they are defined by the same data description entry" (HRLHLHPDF90C; IBM pp. 326 and 327 for a pattern or a text
        // after BEFORE or AFTER with a counter of another phrase, and p. 387 for the item with a text after BEFORE or AFTER).
        Operation::Tally { item, phrases } => {
            for (phrase, counter) in phrases {
                out.operand(item, counter, false);
                let region = phrase.region.before.iter().chain(&phrase.region.after);
                phrase.pattern.iter().chain(region).for_each(|o| out.operand(o, counter, false));
            }
            // The pattern, BEFORE text and AFTER text of every other phrase with each counter.
            for (i, (_, counter)) in phrases.iter().enumerate() {
                for (_, (other, _)) in phrases.iter().enumerate().filter(|(j, _)| *j != i) {
                    other.pattern.iter().chain(other.region.before.iter()).chain(other.region.after.iter()).for_each(|o| out.operand(o, counter, false));
                }
            }
            // IBM only: the item with each text after BEFORE or AFTER of its phrase.
            if out.family == Overlapping::Ibm {
                if let Operand::Item(item_place) = item {
                    for (phrase, _) in phrases {
                        phrase.region.before.iter().chain(&phrase.region.after).for_each(|o| out.operand(o, item_place, false));
                    }
                }
            }
            // Asked once: two phrases which share the item, a counter or a pattern name one pair.
            let mut seen = std::collections::HashSet::new();
            out.all.retain(|p| seen.insert(format!("{p:?}")));
        }
        Operation::Replace { item, phrases } => {
            for (phrase, by) in phrases {
                let region = phrase.region.before.iter().chain(&phrase.region.after);
                phrase.pattern.iter().chain(region).chain([by]).for_each(|o| out.operand(o, item, false));
            }
        }
        Operation::Convert { item, from, to, region } => {
            [from, to].into_iter().chain(&region.before).chain(&region.after).for_each(|o| out.operand(o, item, false));
        }
        // Nothing is asked for these, nor for a MOVE or a computation which belongs to another statement.
        Operation::Count { .. }
        | Operation::Move { .. }
        | Operation::Compute { .. }
        | Operation::Accept { .. }
        | Operation::Display { .. }
        | Operation::Pause { .. }
        | Operation::Unlock { .. }
        | Operation::FreeRecordLocks { .. }
        | Operation::ForgetException { .. }
        | Operation::CheckOccurrences { .. }
        | Operation::Switch { .. }
        | Operation::SetObject { .. }
        | Operation::SetClass { .. }
        | Operation::Point { .. }
        | Operation::PointBy { .. }
        | Operation::Allocate { .. }
        | Operation::Free { .. }
        | Operation::Fill { .. }
        | Operation::Alter { .. }
        | Operation::Open { .. }
        | Operation::Close { .. }
        | Operation::DeleteFile { .. }
        | Operation::Read { .. }
        | Operation::Write { .. }
        | Operation::Print { .. }
        | Operation::PrintPage { .. }
        | Operation::Shares { .. }
        | Operation::Fail { .. }
        | Operation::SaveFrame { .. }
        | Operation::RestoreFrame { .. }
        | Operation::Rewrite { .. }
        | Operation::Delete { .. }
        | Operation::Start { .. }
        | Operation::SortBegin { .. }
        | Operation::SortUsing { .. }
        | Operation::SortRecords { .. }
        | Operation::SortGiving { .. }
        | Operation::SortDeclared { .. }
        | Operation::SortEnd { .. }
        | Operation::SortTable { .. }
        | Operation::Release { .. }
        | Operation::Return { .. }
        | Operation::Cancel { .. }
        | Operation::Receive { .. }
        | Operation::Send { .. }
        | Operation::Purge { .. }
        | Operation::SwitchPaths { .. }
        | Operation::MessageCount { .. }
        | Operation::DisplayOnScreen { .. }
        | Operation::AcceptOnScreen { .. }
        | Operation::CallForScreen { .. }
        | Operation::Outside { .. }
        | Operation::Markup { .. }
        | Operation::Sql { .. } => {}
    }
    out.all
}

struct Pairs {
    family: Overlapping,
    all: Vec<Pair>,
    /// Which receivers the next pair is of. `None` in a statement which finds all its operands at its start.
    late: Option<Late>,
}

impl Pairs {
    /// `excepts`: [MF] two operands of one data description entry are no pair.
    fn add(&mut self, a: &Place, b: &Place, allows: Allows, excepts: bool) {
        let is_one_entry = excepts && self.family == Overlapping::MicroFocus && a.is_same_item(b);
        if !is_one_entry && can_share(a, b) && !(allows == Allows::ByteMode && starts_behind(a, b)) {
            self.all.push(Pair { a: a.clone(), b: b.clone(), allows, late: self.late });
        }
    }

    /// A pair of SET, but for one place on both sides: `SET IX UP BY 1` reads the index-name IX too, which has no entry of its own.
    fn other_place(&mut self, a: &Place, b: &Place, allows: Allows) {
        if !is_one_place(a, b) {
            self.add(a, b, allows, true);
        }
    }

    /// The value of a function is no storage of the program.
    fn operand(&mut self, a: &Operand, b: &Place, excepts: bool) {
        if let Operand::Item(a) = a {
            self.add(a, b, Allows::Nothing, excepts);
        }
    }
}

/// [MF] Whether an item of STRING is defined by the data description entry of the target, so that the result is defined, and its
/// characters go one at a time (HRLHLHDPF60RU031, HRLHLHPDFC07).
pub fn goes_one_by_one(program: &Program, item: &Operand, into: &Place) -> bool {
    let is_micro_focus = program.byte_moves.is_some();
    matches!(item, Operand::Item(p) if is_micro_focus && p.is_same_item(into) && can_share(p, into))
}

/// An item of the same description is an operand twice, or no overlap: where it is another occurrence.
fn itself(a: &Place, b: &Place) -> Allows {
    match a.is_same_item(b) && a.kind == b.kind {
        true => Allows::Itself,
        false => Allows::Nothing,
    }
}

/// Whether two operands are one item with the same subscripts and the same part. The name and the kind are those of its use.
fn is_one_place(a: &Place, b: &Place) -> bool {
    let of = |p: &Place| format!("{:?}", (&p.subscripts, &p.cut, &p.slides, &p.part));
    let is_one_entry = a.item.is_none() && b.item.is_none() || a.is_same_item(b);
    is_one_entry && (a.area, a.address, a.size) == (b.area, b.address, b.size) && of(a) == of(b)
}

fn is_arithmetic(statement: &str) -> bool {
    matches!(statement, "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" | "computeStatement")
}

/// The items with which something is computed, without those in the arguments of functions and in subscripts.
fn operands<'a>(e: &'a Expression, out: &mut Vec<&'a Place>) {
    match e {
        Expression::Item(p) => out.push(p),
        Expression::Negate(e) => operands(e, out),
        Expression::Binary { left, right, .. } => {
            operands(left, out);
            operands(right, out);
        }
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) | Expression::Function(_) => {}
    }
}

fn literal(e: &Expression) -> Option<i128> {
    match e {
        Expression::Number(n) if n.scale == 0 => Some(n.value),
        _ => None,
    }
}

/// The end of bytes of which only the run knows how many they are, as [`crate::Within::to`] of a parameter.
pub(crate) const OPEN: usize = i64::MAX as usize;

/// More than any storage has, and few enough to compute with.
const FURTHEST: usize = 1 << 40;

/// The bytes which a place has, or can have, and whether it has exactly these.
pub fn bytes(p: &Place) -> (Range<usize>, bool) {
    let mut is_exact = p.cut.is_none() && p.slides.is_none();
    let (mut start, mut more) = (p.address, 0);
    for s in &p.subscripts {
        match literal(&s.value).and_then(|n| usize::try_from(n - 1).ok()).filter(|_| p.slides.is_none()) {
            Some(n) => start += n * s.stride,
            None => {
                is_exact = false;
                more += s.stride * (s.max.max(1) as usize - 1);
            }
        }
    }
    // [MF] A part which can go beyond its item starts and ends where its numbers say (`Part::can_leave_item`), and that is the
    // whole range where it is not known here.
    if let Some(part) = p.part.as_ref().filter(|part| part.can_leave_item) {
        let number = |e: &Expression| literal(e).and_then(|n| usize::try_from(n).ok()).filter(|n| (1..=FURTHEST).contains(n));
        return match (number(&part.start), part.length.as_ref().and_then(number)) {
            (Some(first), Some(n)) => {
                let start = start + (first - 1) * part.width;
                (start..start + n * part.width + more, is_exact)
            }
            (first, _) => (start + (first.unwrap_or(1) - 1) * part.width..OPEN, false),
        };
    }
    let mut size = p.size;
    // With OCCURS DEPENDING ON everything can only be nearer.
    if let Some(part) = p.part.as_ref().filter(|_| p.slides.is_none()) {
        // The characters of a national item have two bytes: then all of it.
        let first = literal(&part.start).and_then(|n| usize::try_from(n - 1).ok()).filter(|_| !p.kind.is_wide());
        let length = part.length.as_ref().map(|l| literal(l).and_then(|n| usize::try_from(n).ok()));
        match (first, length) {
            (Some(first), length) if first < size => {
                start += first;
                size -= first;
                match length {
                    Some(Some(n)) => size = size.min(n),
                    Some(None) => is_exact = false,
                    None => {}
                }
            }
            _ => is_exact = false,
        }
    }
    (start..start + size + more, is_exact)
}

fn meet(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

/// Whether two places can have a byte in common, as far as that is known here. See also [`keep_possible`].
fn can_share(a: &Place, b: &Place) -> bool {
    let can_meet = match a.area == b.area {
        true => meet(&bytes(a).0, &bytes(b).0),
        false => is_elsewhere(a.area) || is_elsewhere(b.area),
    };
    can_meet && can_share_bits(a, b)
}

/// [MF] Two bit items can be in one byte without a common bit (HRLHLHPDF40V): then they share no storage. Whether they can have one, at any
/// number of bytes between them, or at the one there is where both places are known.
fn can_share_bits(a: &Place, b: &Place) -> bool {
    let (Kind::Bits(x), Kind::Bits(y)) = (&*a.kind, &*b.kind) else { return true };
    let bits = |b: &cobaltite_runtime::Bits| (i64::from(b.first), i64::from(b.first) + i64::from(b.length));
    let ((x, x_end), (y, y_end)) = (bits(x), bits(y));
    let meets = |bytes: i64| x < y_end + 8 * bytes && y + 8 * bytes < x_end;
    match (bytes(a), bytes(b)) {
        ((at, true), (other, true)) if a.area == b.area => meets(other.start as i64 - at.start as i64),
        _ => (1 - b.size as i64..a.size as i64).any(meets),
    }
}

/// [MF] Whether the second starts within the first in any case, which BYTE-MODE-MOVE settles.
fn starts_behind(a: &Place, b: &Place) -> bool {
    let ((x, one), (y, other)) = (bytes(a), bytes(b));
    a.area == b.area && one && other && x.start < y.start
}

/// Whether the storage of an area can be that of another one: that of parameters and at pointers.
fn is_elsewhere(a: Area) -> bool {
    matches!(a, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_))
}

/// Whether two operands of a pair share a byte whenever the statement runs, by their descriptions alone, and that is the point.
pub fn is_certain(p: &Pair) -> bool {
    let ((a, x), (b, y)) = (bytes(&p.a), bytes(&p.b));
    // Whether the first characters are all the same is only known when it runs.
    p.late.is_none() && x && y && p.a.area == p.b.area && !(p.allows == Allows::Characters && a.start < b.start && b.len() <= a.len()) && cobaltite_runtime::shared::is_undefined(p.allows, &a, &b, |_| Vec::new())
}

/// Leaves only the pairs which can share a byte in the whole program: storage of its own which no pointer or other program can reach, and
/// which no statement gives away, is not that of a parameter.
pub fn keep_possible(program: &mut Program) {
    let reached: Vec<_> = program.global_storage.iter().chain(&program.given_storage).cloned().collect();
    let is_reached = |p: &Place| p.area != Area::Own || reached.iter().any(|g| meet(g, &bytes(p).0));
    for b in &mut program.blocks {
        for (o, _) in &mut b.operations {
            if let Operation::Shares { pairs, .. } = o {
                pairs.retain(|p| p.a.area == p.b.area || is_reached(&p.a) && is_reached(&p.b));
            }
        }
        b.operations.retain(|(o, _)| !matches!(o, Operation::Shares { pairs, .. } if pairs.is_empty()));
    }
}

/// The items which a READ of a file sets beside its record.
fn gets(f: &File) -> Vec<&Place> {
    let number = f.keyed.as_ref().and_then(|k| k.number.as_ref());
    f.status.iter().chain(&f.length).chain(&f.length_read).chain(number).collect()
}

/// The name of a statement in the source.
pub fn word(statement: &str) -> String {
    statement.trim_end_matches("Statement").to_uppercase()
}

impl Lowerer<'_> {
    /// The operation with the COMP-5 items in the place of the packed numbers through which they get theirs (`cut_numbers`); `None` without one.
    fn with_items_behind(&self, operation: &Operation) -> Option<Operation> {
        let item = |p: &Place| self.cut_receivers.get(&p.address).filter(|_| p.item.is_none() && p.area == Area::Own);
        let behind = |p: &Place| item(p).unwrap_or(p).clone();
        receivers(operation).into_iter().find_map(item)?;
        if let Operation::Move { from, to } = operation {
            return Some(Operation::Move { from: from.clone(), to: to.iter().map(behind).collect() });
        }
        let Operation::Compute { value, stores, checked, continues, unchecked } = operation else { return None };
        let stores = stores.iter().map(|s| Store { to: behind(&s.to), rounded: s.rounded, with: s.with.clone(), asks_sign_of_zero: s.asks_sign_of_zero }).collect();
        Some(Operation::Compute { value: value.clone(), stores, checked: *checked, continues: *continues, unchecked: *unchecked })
    }

    /// The special register which has the address of the record that a place is in, if that is a record of the LINKAGE SECTION which is
    /// where a pointer says.
    fn register_with(&self, p: &Place) -> Option<Place> {
        match p.area {
            Area::Based(n) => Some(self.based[n].pointer.clone()),
            Area::OuterBased(up, n) => Some(self.seen(self.owner(p).based[n].pointer.clone(), up)),
            Area::Own | Area::Parameter(_) | Area::External(_) | Area::Outer(_) | Area::OuterParameter(..) | Area::Address(_) => None,
        }
    }

    /// The registers of the records which a place and its subscripts are in: `SET ADDRESS OF` changes with them where the place is.
    fn registers_with(&self, p: &Place) -> Vec<Place> {
        let mut all = vec![p];
        inside(p, &mut all);
        all.into_iter().filter_map(|p| self.register_with(p)).collect()
    }

    /// [IBM] Whether an earlier receiver of the same SET is `ADDRESS OF` the record of this one, or of an item in its subscripts: it is found
    /// at its turn then, and no pair is asked. Not yet by Enterprise COBOL 6.4 Language Reference, PDF p. 95, which wants the subscripts of the first
    /// step; for the address itself no page tells it (design/shared-storage.md, 8 and 13).
    pub(crate) fn is_moved<'p>(&self, p: &Place, earlier: impl Iterator<Item = &'p Place>) -> bool {
        let registers = self.registers_with(p);
        !registers.is_empty() && earlier.into_iter().any(|e| registers.iter().any(|r| (r.area, r.address) == (e.area, e.address)))
    }

    /// An operation of SET with the item in the place of each number which was held for it: that item is what the statement is sent.
    fn with_items_sent(&self, operation: &Operation) -> Option<Operation> {
        fn give(l: &Lowerer, e: &mut Expression) {
            match e {
                Expression::Item(p) => {
                    if let Some(item) = l.item_of_sender(p) {
                        *p = item.clone();
                    }
                }
                Expression::Negate(e) => give(l, e),
                Expression::Binary { left, right, .. } => {
                    give(l, left);
                    give(l, right);
                }
                Expression::Number(_) | Expression::Float(_) | Expression::Value(_) | Expression::Function(_) => {}
            }
        }
        let given = |e: &Expression| {
            let mut e = e.clone();
            give(self, &mut e);
            e
        };
        match operation {
            Operation::Compute { value, stores, checked, continues, unchecked } => {
                Some(Operation::Compute { value: given(value), stores: stores.clone(), checked: *checked, continues: *continues, unchecked: *unchecked })
            }
            Operation::PointBy { pointer, by } => Some(Operation::PointBy { pointer: pointer.clone(), by: given(by) }),
            _ => None,
        }
    }

    /// Puts the checks of the operands of an operation before the statement `node` whose operation it is; those of [`Late`] right
    /// before the operation, which is added next.
    pub(crate) fn check_shared(&mut self, operation: &Operation, node: &Tree) {
        let (Some(family), Some((block, at))) = (self.program.settings.overlapping_operands(), self.shared_at) else { return };
        let Some(statement) = node.name().filter(|n| n.ends_with("Statement")) else { return };
        // [MF] TRUNC"ACU": the sender is held against the item which gets the number, not against the packed one before it.
        let behind = self.with_items_behind(operation);
        let operation = behind.as_ref().unwrap_or(operation);
        // What a MOVE sends from a copy of its bytes is looked at where it is in the program.
        let sent = match operation {
            Operation::Move { from: Operand::Item(from), to } => {
                self.item_of_sender(from).map(|item| Operation::Move { from: Operand::Item(Place { kind: from.kind.clone(), ..item.clone() }), to: to.clone() })
            }
            _ => None,
        };
        let is_copy = sent.is_some();
        let is_set = sets(statement, operation);
        let sent = sent.or_else(|| if is_set { self.with_items_sent(operation) } else { None });
        // INTO: "the record areas associated with file-name-1 and identifier-1 must not be the same storage area" (Enterprise COBOL 6.5 Language
        // Reference, p. 438), also behind the record description which is sent. With its item, by which Java finds where a pointer can lead.
        let sent = sent.or_else(|| match operation {
            Operation::Move { from: Operand::Item(from), to } if matches!(statement, "readStatement" | "returnStatement") => {
                let name = node.child_named("fileName")?;
                let file = if statement == "returnStatement" { self.sort_file(&name) } else { self.file(&name) }.ok()?;
                let area = &self.files[file].as_ref()?.record;
                from.item.is_some().then(|| Operation::Move { from: Operand::Item(Place { item: from.item, ..area.clone() }), to: to.clone() })
            }
            _ => None,
        });
        let operation = sent.as_ref().unwrap_or(operation);
        // The receivers of its operations before this one, as those of one operation.
        let before: Vec<Place> = self.turn.as_ref().map(|t| t.changed_before()).unwrap_or_default();
        let mut pairs = pairs(family, statement, operation, is_copy);
        // STRING, UNSTRING and INSPECT find all their operands before they change anything (HRLHLHPDFC0B, HRLHLHPDF90C; pp. 387, 487 and
        // 498 of the Language Reference of Enterprise COBOL 6.4), MOVE, arithmetic and SET each receiver when its turn comes.
        let receivers = receivers(operation);
        let is_read = matches!(statement, "readStatement" | "returnStatement");
        pairs.retain_mut(|p| {
            let late = p.late.take();
            let registers = if is_set { self.registers_with(&p.b) } else { Vec::new() };
            let mut on: Vec<&Place> = Vec::new();
            inside(&p.b, &mut on);
            // The item of INTO is found after the record was read (HRLHLHPDFB02, HRLHLHPDFB04; pp. 453 and 459).
            if is_read && !on.is_empty() {
                let first = Place { subscripts: Vec::new(), slides: None, cut: None, part: None, ..p.b.clone() };
                let ((all, is_all), (record, is_exact)) = (bytes(&p.b), bytes(&p.a));
                // Each occurrence is within the record: it does not matter which one it is.
                if p.a.area == p.b.area && p.b.part.is_none() && is_exact && !is_all && record.start <= all.start && all.end <= record.end {
                    p.b = first;
                    return true;
                }
                return !on.iter().any(|d| can_share(d, &p.a) || self.files.iter().flatten().any(|f| gets(f).iter().any(|g| can_share(d, g))));
            }
            // Who moves the copy has to know whether it fills this receiver, or goes there byte by byte.
            if matches!(p.allows, Allows::Fill | Allows::Copy) {
                p.late = late;
            } else if let Some(late) = late {
                let earlier = || before.iter().chain(receivers[..late.second].iter().copied());
                if family == Overlapping::Ibm && self.is_moved(&p.b, earlier()) {
                    return false;
                }
                on.extend(registers.iter());
                // What an earlier receiver, as a first operand, is numbered by.
                if late.first.is_some() || !before.is_empty() {
                    inside(&p.a, &mut on);
                }
                if earlier().any(|c| on.iter().any(|d| can_share(d, c))) {
                    p.late = Some(late);
                }
            }
            true
        });
        if pairs.is_empty() {
            return;
        }
        // INTO has two moves of one record, of which one is carried out.
        let is_asked = |o: &Operation| matches!(o, Operation::Shares { pairs: asked, .. } if is_read && format!("{asked:?}") == format!("{pairs:?}"));
        if self.blocks[block].operations[..at].last().is_some_and(|(o, _)| is_asked(o)) {
            return;
        }
        let position = self.source_place(node);
        let (late, pairs): (Vec<_>, Vec<_>) = pairs.into_iter().partition(|p| p.late.is_some());
        if !pairs.is_empty() {
            self.blocks[block].operations.insert(at, (Operation::Shares { statement: word(statement), pairs }, position.clone()));
            self.shared_at = Some((block, at + 1));
        }
        if !late.is_empty() {
            self.blocks[self.current].operations.push((Operation::Shares { statement: word(statement), pairs: late }, position));
        }
    }
}

#[cfg(test)]
mod tests {
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
    use cobaltite_semantics::{analyze, Dialect, Options as Semantics, Rules};

    use crate::{Operation, Options};

    /// How many pairs of its own item W and the parameter P a program asks for `MOVE P TO W` after this statement, for Micro Focus and IBM.
    fn pairs(statement: &str) -> [usize; 2] {
        [Dialect::MicroFocus, Dialect::Ibm].map(|dialect| {
            let source = format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(8).\n01 PT USAGE POINTER.\nLINKAGE SECTION.\n01 P PIC X(8).\n\
                 PROCEDURE DIVISION USING P.\n{statement}\nMOVE P(3:6) TO W(1:6).\nGOBACK.\n"
            );
            let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
            assert!(results.valid, "{:?}\n{source}", results.errors);
            let model = analyze(&results.tree.unwrap(), Semantics { rules: Rules::of(dialect), ..Default::default() });
            let programs = crate::lower::lower(&model, Options { utf8: true, coverage: false }).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
            let asked = programs[0].blocks.iter().flat_map(|b| &b.operations).filter_map(|(o, _)| if let Operation::Shares { pairs, .. } = o { Some(pairs.len()) } else { None });
            asked.sum()
        })
    }

    /// What gives nothing away asks nothing: a parameter cannot be the program's own item (HRLHLHDPF60RU031; Enterprise COBOL 6.4 Language
    /// Reference, PDF p. 327).
    #[test]
    fn only_storage_given_away_is_asked_for_hrlhlhdpf60ru031() {
        for statement in ["CONTINUE.", "CALL 'X'.", "CALL 'X' USING BY CONTENT W.", "CALL 'X' USING P."] {
            assert_eq!(pairs(statement), [0, 0], "{statement}");
        }
        for statement in ["CALL 'X' USING W.", "CALL 'X' USING P W.", "SET PT TO ADDRESS OF W."] {
            assert_eq!(pairs(statement), [1, 1], "{statement}");
        }
    }

    /// How many pairs a SET asks for, and how many numbers it holds, for Micro Focus and IBM.
    fn of_set(statement: &str) -> [(usize, usize); 2] {
        [Dialect::MicroFocus, Dialect::Ibm].map(|dialect| {
            let programs = with_set(dialect, statement);
            let all = || programs[0].blocks.iter().flat_map(|b| &b.operations).map(|(o, _)| o);
            let asked = all().map(|o| if let Operation::Shares { pairs, .. } = o { pairs.len() } else { 0 }).sum();
            let held = all().filter(|o| matches!(o, Operation::Compute { stores, .. } if stores.iter().any(|s| crate::held::is_held_item(&s.to)))).count();
            (asked, held)
        })
    }

    fn with_set(dialect: Dialect, statement: &str) -> Vec<crate::Program> {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T1.\n 05 E PIC 9 OCCURS 9 INDEXED BY IX JX.\n01 C PIC 9.\n 88 CC VALUE 5.\n\
             01 W PIC X(8).\n01 P USAGE POINTER.\n01 P2 REDEFINES P USAGE POINTER.\n01 PT USAGE POINTER.\n01 QT.\n 05 Q USAGE POINTER OCCURS 3.\n\
             LINKAGE SECTION.\n01 L PIC X(8).\nPROCEDURE DIVISION.\n{statement}.\nGOBACK.\n"
        );
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let model = analyze(&results.tree.unwrap(), Semantics { rules: Rules::of(dialect), ..Default::default() });
        crate::lower::lower(&model, Options { utf8: true, coverage: false }).unwrap_or_else(|e| panic!("{e:?}\n{source}"))
    }

    /// The common SET asks for no pair and holds nothing (SHS-083, 196, 202, 203; HRLHLHPDFC03; Enterprise COBOL 6.4 Language Reference, PDF pp. 468
    /// and 470).
    #[test]
    fn a_common_set_asks_and_holds_nothing_hrlhlhpdfc03() {
        for statement in [
            "SET IX TO 1", "SET IX UP BY 1", "SET IX TO IX", "SET P TO ADDRESS OF W", "SET P TO NULL", "SET P TO P", "SET ADDRESS OF L TO PT", "SET IX TO E(IX)", "SET P PT TO NULL",
            "SET IX JX TO 1", "SET P P2 TO PT",
        ] {
            assert_eq!(of_set(statement), [(0, 0); 2], "{statement}");
        }
        assert_eq!(of_set("SET P2 TO P"), [(1, 0); 2]);
        // E(IX) is found, and its number taken: two hidden items. The last receiver changes nothing which is used later.
        assert_eq!(of_set("SET IX JX TO E(IX)"), [(0, 2); 2]);
        assert_eq!(of_set("SET JX IX TO E(IX)"), [(0, 0); 2]);
        // [IBM] The subscript of a later pointer is that of the first step (PDF p. 95).
        assert_eq!(of_set("SET P Q(IX) TO PT"), [(0, 0); 2]);
        // Behind a condition-name in the same statement the pair is still asked before anything is changed.
        for dialect in [Dialect::MicroFocus, Dialect::Ibm] {
            let programs = with_set(dialect, "SET CC TO TRUE P2 TO P");
            let first = &programs[0].blocks[0].operations;
            assert!(matches!(first[..], [(Operation::Shares { .. }, _), (Operation::Move { .. }, _), (Operation::Point { .. }, _), ..]), "{dialect:?}: {first:?}");
        }
    }

    /// [IBM] LINK gives its COMMAREA, "the data area is passed" (CICS TS 5.3 Application Programming Reference, SC34-7402, p. 391), and START a copy.
    #[test]
    fn the_commarea_of_link_is_asked_for() {
        assert_eq!(pairs("EXEC CICS LINK PROGRAM('X') COMMAREA(W) END-EXEC.")[1], 1);
        assert_eq!(pairs("EXEC CICS START TRANSID('X') FROM(W) END-EXEC.")[1], 0);
    }
}
