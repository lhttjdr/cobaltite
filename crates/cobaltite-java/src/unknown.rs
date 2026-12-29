//! Bytes whose value is not known, by the rules of `cobaltite_ir::unknown` and
//! `cobaltite_interp::unknown`: the parts of the parameters of the first program which the
//! description of the input does not tell, and memory of CBL_ALLOC_MEM which nothing was put into. They are characters of `Cobol.unknownChar` in the
//! strings of Java, so they move with the characters, and the operations which use them check
//! where the interpreter checks, in the order in which it does.
//!
//! Like `undefined.rs`, Java follows statements and the interpreter operations. What an
//! operation of a statement uses is checked before the statement, except for what it moves as
//! characters (MOVE, STRING, UNSTRING into text, INSPECT TALLYING, REPLACING and CONVERTING)
//! and what the functions of that move. The checks inside STRING, UNSTRING, INSPECT and TRIM
//! are in `Cobol` and the generated code of `strings.rs` and `functions.rs`.
//!
//! A look before a statement asks only about the bytes which are there. The statement need not come to a place whose subscript is
//! outside the table, whose part is not within the item, or whose record has no address: such a place is left to the operation, which
//! ends the run where it evaluates it, after what comes first. `looks.rs` writes the looks.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::unknown::{self, moved_by_function};
use cobaltite_ir::{Condition, End, Operand, Operation, Place};
use cobaltite_runtime::Kind;

use crate::encoded::quoted_text;
use crate::held::Looks;
use crate::looks::{Bytes, Form};
use crate::syntax::Result;
use crate::Translator;

/// Whether all bytes of `p` are in `w`, both without subscripts, reference modification and
/// OCCURS DEPENDING ON, so that where they are is known before the statement.
fn covers(w: &Place, p: &Place) -> bool {
    let plain = |p: &Place| p.subscripts.is_empty() && p.cut.is_none() && p.slides.is_none() && p.part.is_none();
    plain(w) && plain(p) && w.area == p.area && w.address <= p.address && p.address + p.size <= w.address + w.size
}

/// A place whose bytes are looked at before a statement.
pub(crate) struct Looked<'p> {
    pub place: &'p Place,
    /// What the statement uses, which an earlier MOVE of it can have made from the place.
    name: &'p str,
    /// The file whose record area the place is.
    file: Option<usize>,
}

/// Whether `p` is the record area of the file `f`, which no item of the program is.
fn is_record_area(f: &cobaltite_ir::File, p: &Place) -> bool {
    p.item.is_none() && f.outer.is_none() && f.record.area == p.area && f.record.address == p.address && f.record.size == p.size
}

/// Whether `p` is where a file keeps the length of the record which was read, which is always known.
fn is_length_read(ir: &cobaltite_ir::Program, p: &Place) -> bool {
    p.item.is_none() && ir.files.iter().filter_map(|f| f.length_read.as_ref()).any(|l| l.area == p.area && l.address == p.address)
}

/// Whether a place is a number which the program keeps for itself, as how often a PERFORM still goes: it is computed from what is looked at.
pub(crate) fn is_own_number(p: &Place) -> bool {
    p.item.is_none() && p.area == cobaltite_ir::Area::Own && p.name.starts_with('(')
}

/// Whether a place is characters.
fn is_text(p: &Place) -> bool {
    matches!(*p.kind, Kind::Text)
}

impl<'a> Translator<'a> {
    /// Whether bytes can be not known: the first program has parameters, which the
    /// description of the input can leave without a value or only tell in part; or a program of the run calls
    /// CBL_ALLOC_MEM (`cobaltite_ir::library::can_allocate`).
    pub fn tracks_unknown(&self) -> bool {
        self.id == 0 && !self.ir.parameters.is_empty() || self.world.allocates
    }

    /// The text of a place, with all of its characters, for a check that it is known. `None` for a number in floating point or a
    /// pointer which is not in an area, for the ADDRESS OF a record, and for a counter which the program does not name, such as that of
    /// PERFORM ... TIMES: its value is always known.
    fn known_text(&mut self, p: &Place) -> Result<Option<String>> {
        if p.item.is_none() && p.name.starts_with('(') {
            return Ok(None);
        }
        let is_apart = p.item.map_or_else(|| self.based_at(p).is_some(), |i| !self.is_viewed(i));
        if is_apart && matches!(&*p.kind, Kind::Floating(_) | Kind::Pointer(_)) {
            return Ok(None);
        }
        self.text_which_is_known(p).map(Some)
    }

    fn text_which_is_known(&mut self, p: &Place) -> Result<String> {
        if matches!(&*p.kind, Kind::Object) && p.part.is_none() {
            // The number of an object, a `long`; in an area it can have been made unknown with its group.
            let path = self.path(p)?;
            return Ok(crate::areas::text_of_number(&path).unwrap_or_else(|| format!("Cobol.pointerBytes({path}, {}, false, {})", p.size, quoted_text(&p.name))));
        }
        // The bytes of a number in an area, which its value would not tell.
        if let Some(item) = p.item.filter(|&i| matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_)) && self.is_viewed(i) && self.can_carry(p) && self.program.items[i].layout.is_some()) {
            return Ok(format!("{}.text()", self.area_of(item, p)?));
        }
        Ok(self.text_of(p)?.full)
    }

    /// The look whether a place is known.
    fn known_place(&mut self, l: &Looked, form: Form) -> Result<Option<String>> {
        let name = quoted_text(l.name);
        self.look_at_bytes(Bytes::Known, form, l.place, &name, |t| match l.file {
            Some(file) => t.area_text(file).map(|text| Some(text.full)),
            None => t.known_text(l.place),
        })
    }

    /// The looks whether these places are known, each once.
    pub(crate) fn known_places(&mut self, places: &[&Place], form: Form) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for p in places.iter().filter(|p| !is_own_number(p)) {
            let look = self.known_place(&Looked { place: p, name: &p.name, file: None }, form)?;
            out.extend(look.filter(|l| !out.contains(l)));
        }
        Ok(out)
    }

    /// The looks for a condition, as `condition` of the interpreter checks what it uses.
    pub(crate) fn unknown_condition_checks(&mut self, c: &Condition) -> Result<Vec<String>> {
        if !self.tracks_unknown() {
            return Ok(Vec::new());
        }
        self.known_places(&cobaltite_ir::undefined::condition_uses(c), Form::Condition)
    }

    /// What an operation moves on as characters, or checks itself, and an item of which it takes only the address.
    pub(crate) fn moved_on<'p>(&self, o: &'p Operation) -> Vec<&'p Place> {
        let mut moved: Vec<&Place> = unknown::addressed(o).into_iter().collect();
        match o {
            Operation::Move { from: Operand::Item(from), to } if to.iter().all(|t| unknown::moves_characters(from, t)) => moved.push(from),
            Operation::Move { from: Operand::Item(from), to } if unknown::moved(o, self.ir).is_some() && self.carries_not_known(from, to) => moved.push(from),
            Operation::Move { from: Operand::Function(f), to } if to.iter().all(is_text) => moved.extend(moved_by_function(f)),
            Operation::String { items, into, .. } if is_text(into) => {
                moved.push(into);
                for (item, _) in items {
                    match item {
                        Operand::Item(i) if unknown::moves_characters(i, into) => moved.push(i),
                        Operand::Function(f) => moved.extend(moved_by_function(f)),
                        _ => {}
                    }
                }
            }
            Operation::Unstring { from: Operand::Item(from), into, .. } if is_text(from) => {
                moved.push(from);
                for x in into {
                    moved.push(&x.to);
                    moved.extend(x.delimiter.iter());
                    moved.extend(x.count.iter());
                }
            }
            Operation::Tally { item: Operand::Item(item), .. } | Operation::Replace { item, .. } | Operation::Convert { item, .. } if is_text(item) => moved.push(item),
            _ => {}
        }
        moved
    }

    /// The places which are looked at before a statement with these operations: what they use, except what they move as characters, as
    /// `check_known_in` of the interpreter does, and without those for which `waits` holds.
    /// `earlier`: the operations of the statement which are written.
    pub(crate) fn unknown_places(&self, operations: &[&'a Operation], earlier: &[&'a Operation], waits: &dyn Fn(&Operation, &Place) -> bool) -> Vec<Looked<'a>> {
        let ir = self.ir;
        let mut out: Vec<Looked> = Vec::new();
        // The targets of the MOVEs before, with what each moved as characters, and the numbers which the statement keeps for itself, as how
        // often a PERFORM still goes: they are computed from what is checked.
        let mut written: Vec<(&Place, Option<&'a Place>)> = Vec::new();
        for o in earlier {
            // What they changed of the program is asked again, as it is by then.
            let hidden = |t: &&Place| t.item.is_none() && t.area == cobaltite_ir::Area::Own;
            match o {
                Operation::Move { to, .. } => written.extend(to.iter().filter(hidden).map(|t| (t, self.moved_on(o).first().copied()))),
                Operation::Compute { stores, .. } => written.extend(stores.iter().map(|s| &s.to).filter(hidden).map(|t| (t, None))),
                _ => {}
            }
        }
        for &o in operations {
            // The statements for files check what they read of the storage of their file, and
            // `CobolMarkup` the items which XML and JSON read. The screen and messages are not
            // translated.
            let places = unknown::places(o, Some(ir)).expect("the files of a statement are in its program");
            let moved = self.moved_on(o);
            for p in places {
                if moved.iter().any(|m| std::ptr::eq(*m, p)) || is_length_read(ir, p) || waits(o, p) {
                    continue;
                }
                // What an earlier MOVE of the statement put into all of it, as WRITE, REWRITE
                // and RELEASE ... FROM put into the record, is known when the interpreter gets
                // there, or as known as what that MOVE moved as characters.
                let place = match written.iter().rev().find(|(w, _)| covers(w, p)) {
                    Some((_, None)) => continue,
                    Some((_, Some(from))) => *from,
                    None if is_own_number(p) => continue,
                    None => p,
                };
                // The record area of a file is that of its records; a file none of whose records
                // the program names has none in Java, which nothing can make not known.
                let file = ir.files.iter().position(|f| is_record_area(f, place));
                if file.is_some_and(|f| self.fields.file_records.get(f).is_some_and(Option::is_none)) {
                    continue;
                }
                out.push(Looked { place, name: &p.name, file });
            }
            if let Operation::Move { to, .. } = o {
                written.extend(to.iter().map(|t| (t, moved.first().copied())));
            }
            if let Operation::Compute { stores, .. } = o {
                written.extend(stores.iter().filter(|s| s.to.item.is_none() && s.to.area == cobaltite_ir::Area::Own).map(|s| (&s.to, None)));
            }
        }
        out
    }

    /// Before a statement: the looks at what its operations use, but for the bytes which are looked at when a receiver has its turn.
    pub fn unknown_before(&mut self, looks: &Looks<'a>) -> Result<()> {
        if !self.tracks_unknown() {
            return Ok(());
        }
        let ir = self.ir;
        let all = self.unknown_places(&looks.operations, &self.looked, &|o, p| self.waits(o, p));
        let mut lines: Vec<String> = Vec::new();
        for l in &all {
            let line = self.known_place(l, Form::Before)?;
            lines.extend(line.filter(|l| !lines.contains(l)));
        }
        for line in lines {
            self.method.line(line);
        }
        // The end of the statement: the number of GO TO ... DEPENDING ON and the name of what is called. An INVOKE is looked at by
        // `check_known_for_invoke`, and GIVING where the program which called gets it.
        for e in looks.ends.iter().copied() {
            if matches!(e, End::Switch { .. } | End::Call { .. } | End::Debug { .. }) {
                for line in self.known_places(&unknown::end_places(e, ir), Form::Before)? {
                    self.method.line(line);
                }
            }
        }
        Ok(())
    }
}

impl Translator<'_> {
    /// Before an INVOKE, whose copies for BY CONTENT are `call`: ends the run if its object, the name of the method or an
    /// argument is not known, as the interpreter does (`unknown::end_places`).
    pub(crate) fn check_known_for_invoke(&mut self, s: &Rc<Tree>, call: &crate::calls::Call) -> Result<()> {
        let has_sql = self.has_sql();
        if !has_sql && !self.tracks_unknown() {
            return Ok(());
        }
        let ends = self.ends.get(&crate::key(&crate::syntax::position(s))).cloned().unwrap_or_default();
        let ir = self.ir;
        for e in ends.iter().filter(|e| matches!(e, cobaltite_ir::End::Invoke(_))) {
            for p in unknown::end_places(e, ir) {
                // A copy has the bytes of what it copies; one of a literal is known.
                let p = match call.copy_of(p) {
                    Some(Operand::Item(from)) => from,
                    Some(_) => continue,
                    None => p,
                };
                let Some(item) = p.item else { continue };
                if self.tracks_unknown() {
                    for line in self.known_places(&[p], Form::Before)? {
                        self.method.line(line);
                    }
                }
                // EXEC SQL marks only items of a `Cobol.Area`. The number of an object is checked where it is read.
                if has_sql && self.is_viewed(item) && self.can_carry(p) && self.program.items[item].layout.is_some() && !matches!(&*p.kind, Kind::Object) {
                    self.look_at_marks(item, p)?;
                }
            }
        }
        Ok(())
    }

    /// Whether any program of the run has EXEC SQL.
    pub fn has_sql(&self) -> bool {
        self.world.all.iter().any(|(_, l)| l.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| matches!(o, Operation::Sql(_))))
    }

    /// Before a MOVE or a CALL reads the characters of `from`, if they can be those of an SQLCA which EXEC SQL left not
    /// known in part (`Sharing::sqlca`): takes the marks away, so that reading them does not end the program. The
    /// variable with the marks, whose `to` gives them to what gets the characters, and whose `back` puts them back.
    pub fn take_not_known(&mut self, from: &Place) -> Result<Option<String>> {
        let Some(item) = from.item.filter(|&i| self.is_viewed(i) && self.can_carry(from) && self.world.has_sqlca(self.id, from) && self.program.items[i].layout.is_some()) else {
            return Ok(None);
        };
        let area = self.area_of(item, from)?;
        let name = self.method.names.add("notKnown");
        self.method.line(format!("Cobol.NotKnown {name} = Cobol.takeNotKnown({area});"));
        Ok(Some(name))
    }

    /// The same for the sending item of a MOVE, if all of its receiving items are areas which can get the marks. Of
    /// another MOVE reading the characters ends the program, if some of them are not known.
    pub fn take_not_known_for(&mut self, from: &Operand, to: &[Place]) -> Result<Option<String>> {
        let Operand::Item(from) = from else { return Ok(None) };
        match self.carries_not_known(from, to) {
            true => self.take_not_known(from),
            false => Ok(None),
        }
    }

    /// Whether a MOVE between these items moves what is not known on: each target is in an area which can have the marks.
    fn carries_not_known(&self, from: &Place, to: &[Place]) -> bool {
        let gets = |t: &Place| (unknown::moves_characters(from, t) || unknown::moves_number(self.ir, from, t)) && self.can_carry(t) && t.item.is_some_and(|i| self.is_viewed(i) && self.program.items[i].layout.is_some());
        to.iter().all(gets)
    }

    /// Before the MOVE stores into `t`: its area, if it gets what is not known.
    pub(crate) fn area_for_not_known(&mut self, t: &Place) -> Result<Option<String>> {
        if self.not_known.is_none() {
            return Ok(None);
        }
        let area = self.area_of(t.item.expect("an item in an area"), t)?;
        Ok(Some(self.found_before(t, area)))
    }

    /// After it: this area gets the marks. The sending item has them again after all receivers.
    pub(crate) fn give_not_known(&mut self, from: &Operand, t: &Place, area: Option<String>) {
        let (Some(taken), Some(area)) = (self.not_known.clone(), area) else { return };
        // Another form of a number of the SQLCA: nothing of it is known.
        let is_count = matches!(from, Operand::Item(from) if unknown::moves_number(self.ir, from, t));
        self.method.line(match is_count {
            true => format!("{taken}.toAll({area}, {});", quoted_text(&t.name)),
            false => format!("{taken}.to({area});"),
        });
    }

    /// Whether the characters of a place are a `Cobol.Area` of a size which is known here.
    pub fn can_carry(&self, p: &Place) -> bool {
        let is_renames = p.item.is_some_and(|i| self.program.items[i].renames.is_some());
        !is_renames && p.cut.is_none() && p.slides.is_none() && p.part.as_ref().is_none_or(|part| !part.may_be_empty)
    }
}

impl Translator<'_> {
    /// The checks that the places in records with OCCURS UNBOUNDED are in the storage of the argument or of the pointer
    /// (`Cobol.reachUnbounded`), each as something which is true.
    pub(crate) fn unbounded_places(&mut self, places: &[&Place]) -> Result<Vec<String>> {
        let mut out: Vec<String> = Vec::new();
        for p in places {
            let Some(item) = p.item else { continue };
            let record = self.record_of(item);
            // The whole group without a count is only what is passed on, or its address: all the storage there is.
            if !self.program.is_unbounded_group(record) || p.cut.is_none() && p.part.is_none() && self.program.is_unbounded_group(item) {
                continue;
            }
            if p.slides.is_some() {
                return self.no(format!("{}, which is after a table with OCCURS UNBOUNDED or has two of them", p.name));
            }
            let (part, area) = match (&p.cut, &p.part) {
                (Some(cut), part) => {
                    let (from, length) = match part {
                        Some(part) => {
                            let (from, length, _) = self.part_with_cut(p, part, cut)?;
                            (from, length)
                        }
                        None => ("1".to_string(), self.length_after(0, p, cut)?),
                    };
                    let mut area = self.area_of(item, &Place { cut: None, part: None, ..(*p).clone() })?;
                    // `run` finds how many occurrences there are before the part, which tells its length itself.
                    if part.as_ref().is_some_and(|part| part.length.is_some()) {
                        area = format!("Cobol.inUse({area}, {})", self.length_after(0, p, cut)?);
                    }
                    (Some((from, length)), area)
                }
                (None, _) => (None, self.area_of(item, p)?),
            };
            let record = self.area_name(record)?;
            let check = crate::looks::reach_unbounded(&area, part, &record, &p.name);
            if !out.contains(&check) {
                out.push(check);
            }
        }
        Ok(out)
    }

    /// Whether the program has a record with OCCURS UNBOUNDED.
    pub(crate) fn has_unbounded(&self) -> bool {
        (0..self.program.items.len()).any(|i| self.program.items[i].parent.is_none() && self.program.is_unbounded_group(i))
    }

    /// Whether a place is in one.
    pub(crate) fn is_in_unbounded(&self, p: &Place) -> bool {
        p.item.is_some_and(|i| self.program.is_unbounded_group(self.record_of(i)))
    }

    /// Before a statement: what it always uses of records with OCCURS UNBOUNDED. A place to which control need not get is found by
    /// `Cobol.Area` where it is used, without its name.
    pub(crate) fn unbounded_before(&mut self, looks: &Looks<'_>) -> Result<()> {
        if !self.has_unbounded() {
            return Ok(());
        }
        let mut places: Vec<&Place> = Vec::new();
        for o in looks.operations.iter().copied().filter(|o| crate::missing::is_always_used(o)) {
            let from = places.len();
            crate::data::operation_places(o, &mut places);
            // Those of a receiver with a turn are looked at then.
            let late = self.late_places(o);
            let mut n = 0;
            places.retain(|p| {
                n += 1;
                n <= from || !late.iter().any(|l| std::ptr::eq(*l, *p))
            });
        }
        for e in looks.ends.iter().copied() {
            match e {
                End::Branch { .. } => {}
                // The arguments of a CALL are not looked for if there is no such program.
                End::Call { program: called @ Operand::Text(_), .. } if self.world.programs_called(self.id, called).is_empty() => {}
                _ => crate::data::end_places(e, &mut places),
            }
        }
        for check in self.unbounded_places(&places)? {
            self.method.line(format!("{check};"));
        }
        Ok(())
    }

    /// Both questions for one place which a routine of the run-time system gets: is it within the bytes which are there?
    pub(crate) fn check_within_given(&mut self, p: &Place) -> Result<()> {
        self.reach_of_places([p])?;
        for check in self.unbounded_places(&[p])? {
            self.method.line(format!("{check};"));
        }
        Ok(())
    }

    /// What tells where a place is, its subscripts and numbers of occurrences, has to be known.
    pub(crate) fn check_known_inside(&mut self, p: &Place) -> Result<()> {
        if !self.tracks_unknown() {
            return Ok(());
        }
        let mut inside = Vec::new();
        crate::data::place(p, &mut inside);
        // The first is the place itself.
        for line in self.known_places(&inside[1..], Form::Before)? {
            self.method.line(line);
        }
        Ok(())
    }

    /// The same for one comparison or test of a condition, where it is evaluated.
    pub(crate) fn unbounded_condition(&mut self, c: &cobaltite_ir::Condition) -> Result<Vec<String>> {
        use cobaltite_ir::Condition;
        // The method of a condition name (`relative`) is in the class of its group.
        if self.relative || matches!(c, Condition::And(..) | Condition::Or(..) | Condition::Not(_) | Condition::Observed { .. }) {
            return Ok(Vec::new());
        }
        let mut places = Vec::new();
        crate::data::condition(c, &mut places);
        self.unbounded_places(&places)
    }
}
