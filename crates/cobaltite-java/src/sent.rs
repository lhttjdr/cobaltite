//! What a MOVE sends. It is taken once, before the first item gets it: a subscript, a reference modification or a
//! function of the sender is evaluated only then ("MOVE statement", p. 429 of the Language Reference of Enterprise COBOL
//! 6.4; HRLHLHPDFA02). Java reads the sender again for each item, unless one of them can change it: then it is in a local
//! variable. By the rules of GnuCOBOL that is only for a sender with one of these, as measured with cobc 3.2.
//!
//! [MF] And how characters are moved to an item which starts within them (HRCDRHCDIR8G), which is only known when the
//! program runs if a pointer or a subscript says where the items are.
//!
//! No page tells what a sender which shares its storage with an item is for the items after that one: Java does as the
//! interpreter there. The places which decide that are `can_touch`, `is_taken` and `within` here, and `string` in
//! `strings.rs`.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::shared::{is_certain, Pair};
use cobaltite_ir::{Address, Area, Expression, Operand, Operation, Place};
use cobaltite_runtime::shared::{self, Allows};
use cobaltite_runtime::Kind;

use crate::data::operand;
use crate::encoded::quoted_text;
use crate::numbers::{Num, PRIMARY};
use crate::looks::can_be_nowhere;
use crate::places::literal;
use crate::syntax::Result;
use crate::texts::Text;
use crate::Translator;

/// What the MOVE which is being written sends.
pub(crate) struct Sent<'a> {
    from: &'a Operand,
    /// It is taken before the first item gets it.
    is_taken: bool,
    /// The line where that is done.
    first: usize,
    text: Option<Text>,
    number: Option<Num>,
    /// The variable with the bytes of a packed number, for items which get its unused half byte too (`unused_half.rs`).
    packed: Option<String>,
    /// The variable with a number in floating point, as a place.
    float: Option<Operand>,
    /// [MF] Where it was when the MOVE started, for BYTE-MODE-MOVE to an item which starts within it: that moves what is
    /// there then, which an item before that one can have changed.
    place: Option<Place>,
    /// [MF] The variable with how far after its start the item starts, with BYTE-MODE-MOVE.
    distance: Option<String>,
    /// [MF] The same with the length and the name of what a copy was made of: the items behind that one stop the run.
    over: Option<String>,
}

/// Where something starts in its storage: some bytes, and what is only known when the program runs.
#[derive(Clone)]
struct Start {
    bytes: i128,
    more: Vec<String>,
}

/// Where the sender of a MOVE of Micro Focus is, before the first item gets it.
struct Sender {
    start: Option<Start>,
    /// The code of its `Cobol.Area`.
    area: Option<String>,
    size: String,
    name: String,
}

/// How an item can be within the sender.
#[derive(Clone, Copy, PartialEq)]
enum Within {
    /// It is not, or it is as if it were not.
    No,
    /// They are in one record.
    Record,
    /// A pointer or a parameter says so.
    Area,
}

/// A pair of operands which is asked when the turn of a receiver comes.
pub(crate) struct LateShares<'a> {
    statement: &'a str,
    pair: &'a Pair,
    /// Where the first one is, in local variables, once it was found.
    first: Option<Place>,
    is_asked: bool,
    /// The operation whose receivers `late` numbers.
    of: &'a Operation,
}

impl<'a> Translator<'a> {
    /// Whether two places can be the same storage: by their names, or as a pointer says where one of them is. A parameter BY REFERENCE of a
    /// section is all which a PERFORM can give it.
    pub(crate) fn can_touch(&self, a: &Place, b: &Place) -> bool {
        let y = self.places_given(b);
        self.places_given(a).iter().any(|p| y.iter().any(|q| self.can_overlap(p, q) || self.world.can_overlap_by_pointer(self.id, p, q)))
    }

    /// What a place is by its name, and for a parameter BY REFERENCE of a section each argument of a PERFORM, also through other sections.
    fn places_given(&self, p: &Place) -> Vec<Place> {
        let mut found = vec![p.clone()];
        let mut followed = Vec::new();
        let mut next = 0;
        while next < found.len() {
            let record = found[next].item.map(|i| self.record_of(i)).filter(|&r| self.is_section_parameter(r));
            next += 1;
            let Some(record) = record.filter(|r| !followed.contains(r)) else { continue };
            followed.push(record);
            for (o, _) in self.ir.blocks.iter().flat_map(|b| &b.operations) {
                let Operation::Point { to, at: Address::Of(argument) } = o else { continue };
                let is_its_pointer = |b: &cobaltite_ir::Based| b.records.contains(&record) && to.iter().any(|t| b.pointer.area == t.area && b.pointer.address == t.address);
                if self.ir.based.iter().any(is_its_pointer) {
                    found.push(argument.clone());
                }
            }
        }
        found
    }

    /// The statement for `MOVE from TO to` where what is sent is `text`, and not in the storage of the program: the record of INTO.
    pub(crate) fn moved_from_text(&mut self, from: &'a Operand, to: &Place, text: Text) -> Result<String> {
        self.sent = Some(Sent { from, is_taken: true, first: self.method.lines.len(), text: Some(text), number: None, packed: None, float: None, place: None, distance: None, over: None });
        let moved = self.moved(from, to);
        self.sent = None;
        moved
    }

    /// The statements for `MOVE from TO to`.
    pub(crate) fn move_to_all(&mut self, from: &'a Operand, to: &[Place]) -> Result<()> {
        let result = self.moves(from, to);
        self.sent = None;
        result
    }

    fn moves(&mut self, from: &'a Operand, to: &[Place]) -> Result<()> {
        if self.is_kept(from) {
            return self.move_kept(from, to);
        }
        let is_taken = self.is_taken(from, to)?;
        // The first operation of a MOVE which sends a copy: that shares nothing with an item (`held.rs`).
        let is_copy = self.kept.is_some() && self.sends_copies_of_zoned();
        if is_taken {
            for t in to {
                if let Some(guard) = self.zoned_move_guard(from, t, is_copy)? {
                    self.method.line(guard);
                }
            }
        }
        let within = to.iter().map(|t| self.within(from, t)).collect::<Result<Vec<_>>>()?;
        let place = match from {
            Operand::Item(p) if is_taken && self.moves_forward() && within.iter().any(|w| *w != Within::No) => Some(self.place_now(p)?),
            _ => None,
        };
        let zoned = if is_copy { None } else { self.zoned_area(from, to)? };
        self.sent = Some(Sent { from, is_taken, first: self.method.lines.len(), text: None, number: None, packed: None, float: None, place, distance: None, over: None });
        let sender = self.sender(from, &within)?;
        for (i, t) in to.iter().enumerate() {
            self.shares_late(i)?;
            let distance = self.check_within(sender.as_ref(), within[i], t)?;
            if let Some(sent) = &mut self.sent {
                sent.distance = distance.clone();
            }
            if !is_taken {
                if let Some(guard) = self.zoned_move_guard(from, t, is_copy)? {
                    self.method.line(guard);
                }
            }
            if let Some(area) = zoned.as_ref().filter(|_| self.is_refused_where_zoned_shares(from, t)) {
                let item = self.area_at(t)?;
                self.method.line(format!("if (Cobol.shareBytes({area}, {item})) throw new IllegalStateException({});", quoted_text(cobaltite_runtime::ZONED_OVERLAP)));
            }
            let marks = self.area_for_marks(t)?;
            let not_known = self.area_for_not_known(t)?;
            let code = self.moved(from, t)?;
            self.method.line(code + ";");
            self.give_marks(t, marks);
            self.give_not_known(from, t, not_known);
            if let (Some(distance), Some(sender), true) = (distance, &sender, i + 1 < to.len() && !self.ir.fills_forward) {
                self.method.line(format!("Cobol.notMovedOver({distance}, {}, {});", sender.size, sender.name));
            }
        }
        Ok(())
    }

    /// The same for what was copied before the first receiver got it (`held.rs`): each kind of receiver takes it where the copy was made.
    /// What starts within it is found by the check of shared storage.
    fn move_kept(&mut self, from: &'a Operand, to: &[Place]) -> Result<()> {
        let first = self.kept.as_ref().expect("it is kept").first;
        let mut sent = Sent { from, is_taken: true, first, text: None, number: None, packed: None, float: None, place: None, distance: None, over: None };
        for t in to {
            let before = self.method.lines.len();
            if let Some(guard) = self.zoned_move_guard(from, t, true)? {
                self.method.line(guard);
                self.take_before(&mut sent, before);
            }
        }
        self.sent = Some(sent);
        for (i, t) in to.iter().enumerate() {
            self.shares_late(i)?;
            let marks = self.area_for_marks(t)?;
            let not_known = self.area_for_not_known(t)?;
            let code = self.moved(from, t)?;
            self.method.line(code + ";");
            self.give_marks(t, marks);
            self.give_not_known(from, t, not_known);
            let over = self.sent.as_mut().and_then(|s| s.over.take());
            if let Some(sent) = &mut self.sent {
                sent.distance = None;
            }
            if let (Some(over), true) = (over, i + 1 < to.len()) {
                self.method.line(over);
            }
        }
        if let (Some(kept), Some(sent)) = (&mut self.kept, self.sent.take()) {
            kept.first = sent.first;
        }
        Ok(())
    }

    /// Writes a line where the copy of the sender was made.
    pub(crate) fn line_at_copy(&mut self, line: String) {
        self.method.line(line);
        let Some(line) = self.method.lines.pop() else { return };
        if let Some(kept) = &mut self.kept {
            self.method.lines.insert(kept.first, line);
            kept.first += 1;
        }
    }

    /// [GC] Whether zoned items are moved by their characters: then the copy which was made is what the first operation sends too.
    fn sends_copies_of_zoned(&self) -> bool {
        self.world.run[self.id].zoned_moves == cobaltite_runtime::ZonedMoves::ByCharacters
    }

    /// Whether an item but the last can change what is moved, which then is taken before.
    fn is_taken(&mut self, from: &Operand, to: &[Place]) -> Result<bool> {
        let Some((_, before)) = to.split_last().filter(|(_, before)| !before.is_empty()) else { return Ok(false) };
        let p = match from {
            Operand::Function(_) => return Ok(true),
            Operand::Item(p) => p,
            _ => return Ok(false),
        };
        let mut sources = Vec::new();
        operand(from, &mut sources);
        let is_whole = |q: &Place| q.part.is_none() && q.cut.is_none();
        if from.is_read_again(&self.ir.rules, to) {
            return Ok(false);
        }
        for t in before {
            // An item which gets what it has does not change.
            let is_itself = t.item_entry() == p.item_entry() && is_whole(t) && is_whole(p) && self.path(p)? == self.path(t)?;
            if !is_itself && sources.iter().any(|s| self.can_touch(s, t)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether [GC] `run.zoned-moves = "by-characters"` refuses the MOVE where the item has some of the same storage, which only a
    /// pointer tells: `zoned_move_guard` knows what the names tell.
    fn is_refused_where_zoned_shares(&self, from: &Operand, t: &Place) -> bool {
        let Operand::Item(p) = from else { return false };
        self.world.run[self.id].zoned_moves == cobaltite_runtime::ZonedMoves::ByCharacters
            && p.kind != t.kind
            && crate::texts::moves_by_characters(&p.kind, &t.kind)
            && !self.can_overlap(p, t)
            && self.can_touch(p, t)
            && [p, t].iter().all(|q| q.item.is_some_and(|i| self.is_viewed(i)))
    }

    /// The `Cobol.Area` of the sender where [`Self::is_refused_where_zoned_shares`] needs it, found once.
    fn zoned_area(&mut self, from: &Operand, to: &[Place]) -> Result<Option<String>> {
        let Operand::Item(p) = from else { return Ok(None) };
        if !to.iter().any(|t| self.is_refused_where_zoned_shares(from, t)) {
            return Ok(None);
        }
        let area = self.area_at(p)?;
        if to.len() == 1 {
            return Ok(Some(area));
        }
        let name = self.method.names.add("sender");
        self.method.line(format!("Cobol.Area {name} = {area};"));
        Ok(Some(name))
    }

    /// The place with everything which tells where it is, and how long, in local variables.
    pub(crate) fn place_now(&mut self, p: &Place) -> Result<Place> {
        let mut p = self.held_at(p)?;
        if let Some(cut) = p.cut.clone() {
            let count = self.count_in(&p, &cut)?;
            let name = self.method.names.add("count");
            self.method.line(format!("int {name} = {};", count.code));
            let mut held = self.local_number(name);
            if let Expression::Item(held) = &mut held {
                // A count has no sign.
                held.kind = Rc::new(Kind::Number(cobaltite_runtime::Number { signed: false, ..cobaltite_runtime::Number::counter(9) }));
            }
            p.cut = Some(Box::new(cobaltite_ir::Cut { count: held, ..*cut }));
        }
        Ok(p)
    }

    /// The characters which are moved, if `o` is what the MOVE sends, and it is taken before or moved over itself. `size` is for
    /// figurative constants, as for [`Self::text`].
    pub(crate) fn sent_text(&mut self, o: &Operand, size: usize) -> Result<Option<Text>> {
        if !self.sent.as_ref().is_some_and(|s| std::ptr::eq(s.from, o) && (s.is_taken || s.distance.is_some())) {
            return Ok(None);
        }
        let mut sent = self.sent.take().expect("there is one");
        let text = self.text_of_sent(&mut sent, size);
        self.sent = Some(sent);
        text.map(Some)
    }

    /// The variable with the characters of the copy which is sent.
    fn copied_text(&mut self) -> Result<Option<String>> {
        let Some(mut sent) = self.sent.take_if(|s| s.is_taken) else { return Ok(None) };
        let distance = sent.distance.take();
        let text = self.text_of_sent(&mut sent, 0);
        sent.distance = distance;
        self.sent = Some(sent);
        text.map(|t| Some(t.full))
    }

    fn text_of_sent(&mut self, sent: &mut Sent<'a>, size: usize) -> Result<Text> {
        let text = match (&sent.text, sent.is_taken) {
            (Some(text), _) => text.clone(),
            (None, false) => self.text(sent.from, size)?,
            (None, true) => {
                let before = self.method.lines.len();
                let mut text = self.text(sent.from, size)?;
                if !text.is_constant {
                    let name = self.method.names.add("sent");
                    self.method.line(format!("String {name} = {};", text.full));
                    let code = if text.code == text.full { name.clone() } else { format!("Cobol.strip({name})") };
                    text = Text { code, full: name, ..text };
                }
                self.take_before(sent, before);
                sent.text = Some(text.clone());
                text
            }
        };
        Ok(match (&sent.distance, &sent.place) {
            (Some(distance), Some(place)) => {
                let now = self.text_of(place)?.full;
                with_full(format!("Cobol.movedOver({}, {now}, {distance})", text.full), text)
            }
            (Some(distance), None) => moved_over(text, distance),
            (None, _) => text,
        })
    }

    /// What the MOVE sends as a place in a local variable, if it is taken before and is a number in floating point, for the items which
    /// take it as a number.
    pub(crate) fn sent_float(&mut self, o: &Operand, to: &Place) -> Result<Option<Operand>> {
        let is_number = matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) || matches!(&*to.kind, Kind::Edited(e) if e.is_numeric);
        let Operand::Item(p) = o else { return Ok(None) };
        if !is_number || !p.is_float() || to.part.is_some() || !self.sent.as_ref().is_some_and(|s| s.is_taken && std::ptr::eq(s.from, o)) {
            return Ok(None);
        }
        let mut sent = self.sent.take().expect("there is one");
        if sent.float.is_none() {
            let before = self.method.lines.len();
            let path = match self.path(p) {
                Ok(path) => path,
                Err(e) => {
                    self.sent = Some(sent);
                    return Err(e);
                }
            };
            let name = self.method.names.add("sent");
            self.method.line(format!("var {name} = {path};"));
            let mut held = self.local_number(name);
            if let Expression::Item(held) = &mut held {
                (held.kind, held.size) = (p.kind.clone(), p.size);
                sent.float = Some(Operand::Item(held.clone()));
            }
            self.take_before(&mut sent, before);
        }
        let float = sent.float.clone();
        self.sent = Some(sent);
        Ok(float)
    }

    /// The number which is moved, if `o` is what the MOVE sends and is a number.
    pub(crate) fn sent_number(&mut self, o: &Operand) -> Result<Option<Num>> {
        if !self.sent.as_ref().is_some_and(|s| s.is_taken && std::ptr::eq(s.from, o)) {
            return Ok(None);
        }
        let Operand::Item(p) = o else { return Ok(None) };
        let mut sent = self.sent.take().expect("there is one");
        if sent.number.is_none() {
            let before = self.method.lines.len();
            let n = self.number(&Expression::Item(p.clone()));
            let n = match n {
                Ok(n) => n,
                Err(e) => {
                    self.sent = Some(sent);
                    return Err(e);
                }
            };
            let name = self.method.names.add("sent");
            self.method.line(format!("{} {name} = {};", n.kind.name(), n.code));
            sent.number = Some(Num { code: name, precedence: PRIMARY, ..n });
            self.take_before(&mut sent, before);
        }
        let number = sent.number.clone();
        self.sent = Some(sent);
        Ok(number)
    }

    /// The bytes of the packed number `o`, which `bytes` reads: the variable with them, if `o` is what the MOVE sends and is taken before. `from`:
    /// the first line which `bytes` needs.
    pub(crate) fn sent_packed(&mut self, o: &Operand, bytes: String, from: usize) -> String {
        let Some(mut sent) = self.sent.take_if(|s| s.is_taken && std::ptr::eq(s.from, o)) else { return bytes };
        let name = match &sent.packed {
            Some(name) => name.clone(),
            None => {
                let name = self.method.names.add("sent");
                self.method.line(format!("String {name} = {bytes};"));
                self.take_before(&mut sent, from);
                sent.packed = Some(name.clone());
                name
            }
        };
        self.sent = Some(sent);
        name
    }

    /// Puts the lines from `from` on, which take what is sent, before the first item gets it.
    fn take_before(&mut self, sent: &mut Sent<'a>, from: usize) {
        for (line, _) in self.method.lines.drain(from..) {
            self.method.lines.insert(sent.first, line);
            sent.first += 1;
        }
    }

    // -- BYTE-MODE-MOVE of Micro Focus ---------------------------------------

    /// Whether an item can start within the characters which are moved to it, after their start, so that Micro Focus
    /// does not move them as they were (`forward_overlap` of cobaltite-runtime).
    fn within(&self, from: &Operand, t: &Place) -> Result<Within> {
        let Operand::Item(p) = from else { return Ok(Within::No) };
        // [IBM] A justified item gets them as they were.
        if self.ir.byte_moves.is_none() && !(self.ir.fills_forward && matches!(&*t.kind, Kind::Text)) {
            return Ok(Within::No);
        }
        let is_characters = |k: &Kind| matches!(k, Kind::Text | Kind::RightText);
        if !is_characters(&p.kind) || !is_characters(&t.kind) || !self.can_touch(p, t) {
            return Ok(Within::No);
        }
        let is_record = p.area == t.area;
        if let (true, Some(a), Some(b)) = (is_record, known_start(p), known_start(t)) {
            if b <= a || a + p.size as i128 <= b {
                return Ok(Within::No);
            }
        }
        // Items which share storage by a pointer or as parameters are in areas (`sharing.rs`). A place which an OCCURS DEPENDING ON moves is
        // refused before, for the whole program (`rules.rs`).
        if !is_record && ![p, t].iter().all(|q| q.item.is_some_and(|i| self.is_viewed(i))) {
            return self.no(format!("internal error: MOVE from {} to {}, which can be one storage and are not in areas", p.name, t.name));
        }
        Ok(if is_record { Within::Record } else { Within::Area })
    }

    /// Where the sender is, as far as the items need it.
    fn sender(&mut self, from: &Operand, within: &[Within]) -> Result<Option<Sender>> {
        let Operand::Item(p) = from else { return Ok(None) };
        if within.iter().all(|w| *w == Within::No) {
            return Ok(None);
        }
        let is_one = within.len() == 1;
        let mut start = if within.contains(&Within::Record) { Some(self.start_of(p)?) } else { None };
        if let Some(s) = start.as_mut().filter(|s| !is_one && !s.more.is_empty()) {
            let name = self.method.names.add("start");
            self.method.line(format!("int {name} = {};", s.more.join(" + ")));
            s.more = vec![name];
        }
        let mut area = if within.contains(&Within::Area) { Some(self.area_at(p)?) } else { None };
        if let Some(a) = area.as_mut().filter(|_| !is_one) {
            let name = self.method.names.add("sender");
            self.method.line(format!("Cobol.Area {name} = {a};"));
            *a = name;
        }
        let mut size = self.length_now(p)?;
        if !is_one && size.parse::<usize>().is_err() {
            let name = self.method.names.add("size");
            self.method.line(format!("int {name} = {size};"));
            size = name;
        }
        Ok(Some(Sender { start, area, size, name: quoted_text(&p.name) }))
    }

    /// Whether characters go one by one from left to right to an item which starts within them: with BYTE-MODE-MOVE of Micro Focus, and
    /// for IBM (`fills_forward`).
    fn moves_forward(&self) -> bool {
        self.ir.byte_moves == Some(true) || self.ir.fills_forward
    }

    /// How far the second of two places in one record is behind the first one.
    pub(crate) fn distance_between(&mut self, a: &Place, b: &Place) -> Result<String> {
        let (a, b) = (self.start_of(a)?, self.start_of(b)?);
        Ok(distance(&a, &b))
    }

    // -- operands which share storage (URR061) -------------------------------

    /// Before everything which a statement does: its operands must not share a byte, as `cobaltite_runtime::shared` tells. Those which
    /// are asked when the turn of a receiver comes ([`cobaltite_ir::shared::Late`]) are left for [`Self::shares_late`].
    pub(crate) fn check_shared(&mut self, s: &Rc<Tree>) -> Result<()> {
        let checks = self.statement_parts(s).swap_remove(0);
        if checks.iter().any(|o| matches!(o, Operation::Shares { .. })) {
            self.declare_part(s, 0)?;
        }
        self.check_shared_in(&checks, s)
    }

    /// The same for a part of a statement (`held.rs`).
    pub(crate) fn check_shared_in(&mut self, checks: &[&'a Operation], s: &Rc<Tree>) -> Result<()> {
        let is_changing = |o: &Operation| matches!(o, Operation::Move { .. } | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Point { .. } | Operation::PointBy { .. }) && !crate::held::is_mark(o) && !crate::held::is_number_held(o);
        let is_several = checks.iter().filter(|o| is_changing(o)).count() > 1;
        for (n, &o) in checks.iter().enumerate() {
            let Operation::Shares { statement, pairs } = o else { continue };
            for p in pairs {
                let Some(late) = p.late else {
                    self.check_pair(statement, p)?;
                    continue;
                };
                // It stands before the operation whose receivers it numbers. Those of a MOVE and of a SET are written one by one (`moving`).
                let of = checks[n + 1..].iter().copied().find(|o| is_changing(o)).filter(|_| !is_several || s.is_node_named("moveStatement") || s.is_node_named("setStatement"));
                let Some(of) = of else {
                    return self.no(format!(
                        "{statement} into an item, into one which that item numbers and into another kind of item: whether the second one shares storage with an operand then"
                    ));
                };
                let first = if late.first.is_none() { Some(self.place_if_there(&p.a)?) } else { None };
                self.late_shares.push(LateShares { statement, pair: p, first, is_asked: false, of });
            }
        }
        Ok(())
    }

    /// The first operand of a pair which is asked later, in local variables. If it is not there, the statement ends before the pair is asked: it
    /// uses that operand before it changes a receiver.
    fn place_if_there(&mut self, p: &Place) -> Result<Place> {
        self.prove_fields(p)?;
        let from = self.method.lines.len();
        let place = self.place_now(p)?;
        for (line, _) in self.method.lines.drain(from..) {
            // It has its indentation, which `line` gives it again.
            let line = line.trim_start().to_string();
            let number = line.strip_prefix("int ").and_then(|l| l.strip_suffix(';')).and_then(|l| l.split_once(" = "));
            self.method.line(match number {
                Some((name, code)) => format!("int {name} = Cobol.numberIfThere(() -> {code});"),
                None => line,
            });
        }
        Ok(place)
    }

    /// Asks a pair whose places are there. One of a MOVE from a copy uses both of them in any case, so it is asked as it is: a place which is
    /// not there ends the run here with the words which the MOVE has for it.
    fn check_pair(&mut self, statement: &str, p: &Pair) -> Result<()> {
        let mut areas = self.areas_in_place(&p.a);
        areas.extend(self.areas_in_place(&p.b));
        areas.dedup();
        if p.allows == Allows::Copy {
            self.check_there(&areas);
            return self.check_copy(p);
        }
        let text = quoted_text(&shared::text(statement, &p.a.name, &p.b.name));
        let decided = format!("CobolFile.decided({}, {text});", crate::files::SHARED);
        // A copy is asked in the run too: how the characters go there, where the point is accepted.
        if p.allows == Allows::Fill {
            self.check_there(&areas);
            if let Some(test) = self.shares_now(p)? {
                self.method.line(format!("if ({test}) {decided}"));
            }
            return Ok(());
        }
        self.prove_fields(&p.a)?;
        self.prove_fields(&p.b)?;
        let from = self.method.lines.len();
        let test = if is_certain(p) { Some("true".to_string()) } else { self.shares_now(p)? };
        let Some(test) = test else {
            self.method.lines.truncate(from);
            return Ok(());
        };
        // A parameter which is no area is a field of a number, which has all its bytes: only of an area can a part be missing (SHS-137).
        let mut reached = Vec::new();
        for q in [&p.a, &p.b] {
            if q.item.is_some_and(|i| self.is_viewed(i)) {
                reached.extend(self.reached(q)?);
            }
        }
        let mut all = Vec::new();
        // Two parts of one record share a byte wherever it is, but not if it has no address, which only their areas tell.
        for q in [&p.a, &p.b] {
            if test == "true" && matches!(q.area, Area::Based(_) | Area::OuterBased(..)) && q.item.is_some_and(|i| self.is_viewed(i)) {
                areas.push(self.area_at(&Place { subscripts: Vec::new(), slides: None, part: None, ..q.clone() })?);
            }
        }
        areas.dedup();
        if !areas.is_empty() {
            all.push(Self::have_bytes(&areas));
        }
        all.extend([&p.a, &p.b].into_iter().filter_map(|q| self.arguments_missing(q)).map(|fewer| format!("!({fewer})")));
        let before: Vec<String> = self.method.lines.drain(from..).into_iter().map(|(line, _)| line.trim_start().to_string()).collect();
        let question: Vec<String> = reached.into_iter().chain((test != "true").then_some(test)).collect();
        let is_plain = |q: &Place| areas.is_empty() && !can_be_nowhere(q) && q.cut.is_none() && self.arguments_missing(q).is_none();
        if is_plain(&p.a) && is_plain(&p.b) {
            before.into_iter().for_each(|line| self.method.line(line));
            all.extend(question);
        } else if !question.is_empty() {
            let question = question.join(" && ");
            all.push(match before.is_empty() {
                true => format!("Cobol.ifThere(() -> {question})"),
                false => format!("Cobol.ifThere(() -> {{ {} return {question}; }})", before.join(" ")),
            });
        }
        self.method.line(if all.is_empty() { decided } else { format!("if ({}) {decided}", all.join(" && ")) });
        Ok(())
    }

    /// [MF] A copy goes to an item which starts within what was copied as the characters themselves do, if those are still there; else the
    /// run ends ([`shared::within_copy`]).
    fn check_copy(&mut self, p: &Pair) -> Result<()> {
        if let Some((distance, size, size2)) = self.distance_now(&p.a, &p.b)? {
            let Some(copy) = self.copied_text()? else { return self.no(format!("internal error: a copy of {}, which is not kept", p.a.name)) };
            let (now, name) = (self.text_of(&p.a)?.full, quoted_text(&p.a.name));
            let within = self.method.names.add("distance");
            self.method.line(format!("int {within} = Cobol.withinCopy({distance}, {size}, {size2}, {copy}, {now}, {name});"));
            if !self.moves_forward() {
                self.method.line(format!("Cobol.notWithin({within}, {size}, {name});"));
            } else if !matches!(&*p.b.kind, Kind::Text) {
                self.method.line(format!("Cobol.notJustifiedWithin({within}, {size}, {name});"));
            } else {
                let sent = self.sent.as_mut().expect("it was copied");
                sent.over = Some(format!("Cobol.notMovedOver({within}, {size}, {name});"));
                sent.distance = Some(within);
            }
        }
        Ok(())
    }

    /// How far the second of two places is behind the first one, and how long both are. `None`: they never share a byte.
    fn distance_now(&mut self, a: &Place, b: &Place) -> Result<Option<(String, String, String)>> {
        if !self.can_touch(a, b) {
            return Ok(None);
        }
        let (size, size2) = (self.length_now(a)?, self.length_now(b)?);
        let distance = if a.area == b.area && !matches!(a.area, cobaltite_ir::Area::Based(_)) && a.slides.is_none() && b.slides.is_none() {
            self.distance_between(a, b)?
        } else if [a, b].iter().all(|q| q.item.is_some_and(|i| self.is_viewed(i))) {
            format!("Cobol.distance({}, {})", self.area_at(a)?, self.area_at(b)?)
        } else {
            // Two parameters which can be one storage have areas, and in one area what overlaps is refused before (`check_within_sender`).
            return self.no(format!("internal error: a copy of {} and {}, which can be one storage and are not in areas", a.name, b.name));
        };
        Ok(Some((distance, size, size2)))
    }

    /// Before the receiver `n` of the statement is changed: the pairs which are asked then.
    pub(crate) fn shares_late(&mut self, n: usize) -> Result<()> {
        self.look_late(n)?;
        for i in 0..self.late_shares.len() {
            let LateShares { statement, pair, of, .. } = self.late_shares[i];
            if self.moving.is_some_and(|o| !std::ptr::eq(o, of)) {
                continue;
            }
            let late = pair.late.expect("asked late");
            if late.first == Some(n) {
                self.late_shares[i].first = Some(self.place_if_there(&pair.a)?);
            }
            if late.second != n {
                continue;
            }
            let a = self.late_shares[i].first.clone().expect("found before");
            self.check_pair(statement, &Pair { a, late: None, ..pair.clone() })?;
            self.late_shares[i].is_asked = true;
        }
        Ok(())
    }

    /// After a statement: that each pair was asked where the statement was translated. No program gets the error: each translation with
    /// several receivers ([`Self::move_to_all`], those of `Compute` and of `Divide`) asks for each of them.
    pub(crate) fn all_shares_asked(&mut self) -> Result<()> {
        if let Some(turn) = self.turns.iter().find(|t| t.has_looks()) {
            return self.no(format!("{}, whose place was not looked at where its turn comes, which is an internal error", turn.name()));
        }
        match self.late_shares.iter().find(|l| !l.is_asked) {
            Some(l) => self.no(format!("{} whose receivers were translated without asking whether they share storage, which is an internal error", l.statement)),
            None => Ok(()),
        }
    }

    /// Whether `group` is a whole group and `p` an item in it.
    fn is_whole_group_of(&self, group: &Place, p: &Place) -> bool {
        let (Some(outer), Some(inner)) = (group.item, p.item) else { return false };
        let items = &self.program.items;
        group.part.is_none() && group.subscripts.is_empty() && outer != inner && std::iter::successors(items[inner].parent, |&i| items[i].parent).any(|i| i == outer)
    }

    /// The condition that two operands share a byte where they are now, and that this is the point. `None`: they never do.
    fn shares_now(&mut self, pair: &Pair) -> Result<Option<String>> {
        let (a, b) = (&pair.a, &pair.b);
        let allows = format!("Cobol.Allows.{}", match pair.allows {
            Allows::Nothing => "NOTHING",
            Allows::Itself => "ITSELF",
            Allows::Characters | Allows::Fill => "CHARACTERS",
            Allows::ByteMode => "BYTE_MODE",
            Allows::Copy => unreachable!("`check_copy` asks it"),
        });
        // Only this one asks what the sender has.
        let sent = match pair.allows {
            Allows::Characters => format!(", {}", self.text_of(a)?.full),
            // What was copied, as it was then.
            Allows::Fill => match self.copied_text()? {
                Some(copy) => {
                    if let Some((distance, size, size2)) = self.distance_now(a, b)? {
                        // A justified item gets what is sent as it was, if one character does not fill it.
                        let now = if matches!(&*b.kind, Kind::Text) { self.text_of(a)?.full } else { "null".to_string() };
                        let within = self.method.names.add("distance");
                        self.method.line(format!("int {within} = Cobol.fillsFromCopy({distance}, {size}, {size2}, {copy}, {now});"));
                        self.sent.as_mut().expect("it was copied").distance = Some(within);
                    }
                    format!(", {copy}")
                }
                None => return self.no(format!("internal error: a copy of {}, which is not kept", a.name)),
            },
            _ => String::new(),
        };
        // [MF] One which can go beyond its item is looked for in the storage there first, as the interpreter does.
        let is_beyond = [a, b].iter().any(|q| q.part.as_ref().is_some_and(|part| part.can_leave_item)) && [a, b].iter().all(|q| q.item.is_some_and(|i| self.is_viewed(i)));
        if a.area == b.area && !is_beyond && !matches!(a.area, cobaltite_ir::Area::Based(_)) && a.slides.is_none() && b.slides.is_none() {
            let distance = distance(&self.start_of(a)?, &self.start_of(b)?);
            let (x, y) = (self.length_now(a)?, self.length_now(b)?);
            return Ok(Some(format!("Cobol.isUndefined({allows}, {distance}, {x}, {y}{sent})")));
        }
        if !self.can_touch(a, b) {
            return Ok(None);
        }
        // With OCCURS DEPENDING ON: a group and what is in it share a byte wherever that is.
        if a.area == b.area && self.is_whole_group_of(a, b) || self.is_whole_group_of(b, a) {
            let is_the_point = match pair.allows {
                Allows::Nothing | Allows::Itself => Some(true),
                Allows::Characters | Allows::Fill if a.address == b.address => Some(false),
                Allows::Characters | Allows::Fill if self.is_whole_group_of(b, a) => Some(true),
                Allows::Characters | Allows::Fill => None,
                Allows::ByteMode => Some(a.address >= b.address),
                Allows::Copy => Some(false),
            };
            if let Some(is) = is_the_point {
                return Ok(is.then(|| "true".to_string()));
            }
        }
        if ![a, b].iter().all(|q| q.item.is_some_and(|i| self.is_viewed(i))) {
            return self.no(format!("{} and {}, which can be one storage and are not in areas: whether they share a byte when the statement runs", a.name, b.name));
        }
        let (x, y) = (self.area_at(a)?, self.area_at(b)?);
        Ok(Some(format!("Cobol.isUndefined({allows}, {x}, {y}{sent})")))
    }

    /// Writes what Micro Focus does before a MOVE to an item which can start within the sender. Gives the variable with
    /// how far that is, if the characters are then moved one after the other.
    fn check_within(&mut self, sender: Option<&Sender>, within: Within, t: &Place) -> Result<Option<String>> {
        let Some(sender) = sender.filter(|_| within != Within::No) else { return Ok(None) };
        // [MF] In one record the distance is told by the subscripts alone: a record without an address is named first, as `run` does.
        if within == Within::Record && self.ir.rules.pointers == cobaltite_ir::Pointers::MicroFocus && !self.is_method() {
            self.check_storage_of(t)?;
        }
        let distance = match (&sender.start, &sender.area, within) {
            (Some(start), _, Within::Record) => distance(start, &self.start_of(t)?),
            (_, Some(area), _) => format!("Cobol.distance({area}, {})", self.area_at(t)?),
            _ => unreachable!("the sender has what its items need"),
        };
        let (size, name) = (&sender.size, &sender.name);
        if !self.moves_forward() {
            self.method.line(format!("Cobol.notWithin({distance}, {size}, {name});"));
            return Ok(None);
        }
        if !matches!(&*t.kind, Kind::Text) {
            self.method.line(format!("Cobol.notJustifiedWithin({distance}, {size}, {name});"));
            return Ok(None);
        }
        let variable = self.method.names.add("distance");
        self.method.line(format!("int {variable} = {distance};"));
        Ok(Some(variable))
    }

    /// The characters which a READ or RETURN INTO moves, where the item can start within the record. `length`: how many were read, where only
    /// these are moved, which the file knows and no item has.
    pub(crate) fn read_into(&mut self, from: &Operand, to: &Place, text: Text, length: Option<String>) -> Result<Text> {
        let within = self.within(from, to)?;
        let whole = match from {
            Operand::Item(p) if length.is_some() => Some(Operand::Item(Place { cut: None, ..p.clone() })),
            _ => None,
        };
        let mut sender = self.sender(whole.as_ref().unwrap_or(from), &[within])?;
        if let (Some(s), Some(length)) = (&mut sender, length) {
            s.size = length;
        }
        let distance = self.check_within(sender.as_ref(), within, to)?;
        Ok(match distance {
            Some(distance) => moved_over(text, &distance),
            None => text,
        })
    }

    fn area_at(&mut self, p: &Place) -> Result<String> {
        let item = p.item.expect("an item in an area");
        self.area_of(item, &Place { cut: None, ..p.clone() })
    }

    /// Where a place starts, from the start of what has its record.
    fn start_of(&mut self, p: &Place) -> Result<Start> {
        crate::lines::subscripts(self.method.lines.current, p, &self.ir.files);
        let mut start = Start { bytes: p.address as i128, more: Vec::new() };
        let reached = self.reached_indexes(p)?;
        for (i, s) in p.subscripts.iter().enumerate() {
            if let Some(n) = literal(&s.value) {
                start.bytes += (n - 1) * s.stride as i128;
                continue;
            }
            let index = match &reached {
                Some(indexes) => indexes[i].clone(),
                None => self.checked_occurrence(&s.value, s.max, &p.name)?,
            };
            start.more.push(if s.stride == 1 { index } else { format!("{index} * {}", s.stride) });
        }
        if let Some(part) = &p.part {
            start.bytes -= 1;
            match literal(&part.start) {
                Some(n) => start.bytes += n,
                None => {
                    let code = self.integer_of_part(&part.start)?.code;
                    start.more.push(if code.contains(' ') { format!("({code})") } else { code });
                }
            }
        }
        Ok(start)
    }
}

/// The same, if it is known before the program runs.
fn known_start(p: &Place) -> Option<i128> {
    if p.slides.is_some() {
        return None;
    }
    let offsets = p.subscripts.iter().map(|s| Some((literal(&s.value)? - 1) * s.stride as i128)).sum::<Option<i128>>()?;
    let part = p.part.as_ref().map_or(Some(0), |part| Some(literal(&part.start)? - 1))?;
    Some(p.address as i128 + offsets + part)
}

/// How far after `a` something starts which starts at `b`.
fn distance(a: &Start, b: &Start) -> String {
    let bytes = b.bytes - a.bytes;
    let mut code = b.more.join(" + ");
    if code.is_empty() || bytes != 0 {
        code = match (code.is_empty(), bytes < 0) {
            (true, _) => bytes.to_string(),
            (false, false) => format!("{code} + {bytes}"),
            (false, true) => format!("{code} - {}", -bytes),
        };
    }
    a.more.iter().for_each(|m| code += &format!(" - {m}"));
    code
}

/// Characters moved one after the other to an item which starts so far after their start.
fn moved_over(text: Text, distance: &str) -> Text {
    with_full(format!("Cobol.movedOver({}, {distance})", text.full), text)
}

/// The text with other code.
fn with_full(full: String, text: Text) -> Text {
    Text { code: format!("Cobol.strip({full})"), full, is_constant: false, ..text }
}
