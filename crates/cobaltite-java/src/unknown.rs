//! Bytes whose value is not known, by the rules of `cobaltite_ir::unknown` and
//! `cobaltite_interp::unknown`: the parts of the parameters of the first program which the
//! description of the input does not tell. They are characters of `Cobol.unknownChar` in the
//! strings of Java, so they move with the characters, and the operations which use them check
//! where the interpreter checks, in the order in which it does.
//!
//! Like `undefined.rs`, Java follows statements and the interpreter operations. What an
//! operation of a statement uses is checked before the statement, except for what it moves as
//! characters (MOVE, STRING, UNSTRING into text, INSPECT TALLYING, REPLACING and CONVERTING)
//! and what the functions of that move. The checks inside STRING, UNSTRING, INSPECT and TRIM
//! are in `Cobol` and the generated code of `strings.rs` and `functions.rs`.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::unknown::{self, moved_by_function};
use cobaltite_ir::{Condition, End, Operand, Operation, Place};
use cobaltite_runtime::Kind;

use crate::encoded::quoted_text;
use crate::syntax::Result;
use crate::Translator;

/// Whether all bytes of `p` are in `w`, both without subscripts, reference modification and
/// OCCURS DEPENDING ON, so that where they are is known before the statement.
fn covers(w: &Place, p: &Place) -> bool {
    let plain = |p: &Place| p.subscripts.is_empty() && p.cut.is_none() && p.slides.is_none() && p.part.is_none();
    plain(w) && plain(p) && w.area == p.area && w.address <= p.address && p.address + p.size <= w.address + w.size
}

/// Whether `p` is the record area of the file `f`, which no item of the program is.
fn is_record_area(f: &cobaltite_ir::File, p: &Place) -> bool {
    p.item.is_none() && f.outer.is_none() && f.record.area == p.area && f.record.address == p.address && f.record.size == p.size
}

/// Whether `p` is where a file keeps the length of the record which was read, which is always known.
fn is_length_read(ir: &cobaltite_ir::Program, p: &Place) -> bool {
    p.item.is_none() && ir.files.iter().filter_map(|f| f.length_read.as_ref()).any(|l| l.area == p.area && l.address == p.address)
}

/// Whether a place is characters.
fn is_text(p: &Place) -> bool {
    matches!(*p.kind, Kind::Text)
}

impl Translator<'_> {
    /// Whether bytes of parameters can be not known: the first program has parameters, which the
    /// description of the input can leave without a value or only tell in part.
    pub fn tracks_unknown(&self) -> bool {
        self.id == 0 && !self.ir.parameters.is_empty()
    }

    /// The text of a place, with all of its characters, for a check that it is known.
    fn known_text(&mut self, p: &Place) -> Result<String> {
        if matches!(&*p.kind, Kind::Object) && p.part.is_none() {
            // The number of an object, a `long`; in an area it can have been made unknown with its group.
            let path = self.path(p)?;
            return Ok(crate::areas::text_of_number(&path).unwrap_or_else(|| format!("Cobol.pointerBytes({path}, {}, false, {})", p.size, quoted_text(&p.name))));
        }
        // The bytes of a number in an area, which its value would not tell.
        if let Some(item) = p.item.filter(|&i| matches!(&*p.kind, Kind::Number(_)) && self.is_viewed(i) && self.can_carry(p) && self.program.items[i].layout.is_some()) {
            return Ok(format!("{}.text()", self.area_of(item, p)?));
        }
        Ok(self.text_of(p)?.full)
    }

    /// The statements which check that these places are known.
    pub fn check_known_places(&mut self, places: &[&Place]) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for p in places {
            let text = self.known_text(p)?;
            let line = format!("Cobol.known({}, {});", self.text_if_there(text, p), quoted_text(&p.name));
            if !out.contains(&line) {
                out.push(line);
            }
        }
        Ok(out)
    }

    /// The condition which is true when these places are known.
    fn known_places_condition(&mut self, places: &[&Place]) -> Result<Option<String>> {
        let mut parts = Vec::new();
        for p in places {
            let text = self.known_text(p)?;
            let part = format!("Cobol.knownBool({text}, {})", quoted_text(&p.name));
            if !parts.contains(&part) {
                parts.push(part);
            }
        }
        Ok((!parts.is_empty()).then(|| parts.join(" && ")))
    }

    /// The check for a condition, as `condition` of the interpreter checks what it uses.
    pub fn unknown_condition_checks(&mut self, c: &Condition) -> Result<Option<String>> {
        if !self.tracks_unknown() {
            return Ok(None);
        }
        let places = cobaltite_ir::undefined::condition_uses(c);
        self.known_places_condition(&places)
    }

    /// The check for the place of a condition which SWITCH compares, which is used before it.
    pub fn unknown_condition_places(&mut self, places: &[&Place]) -> Result<Vec<String>> {
        if !self.tracks_unknown() {
            return Ok(Vec::new());
        }
        self.check_known_places(places)
    }

    /// Before a statement: checks what its operations use, except what they move as characters,
    /// as `check_known_in` of the interpreter does.
    pub fn unknown_before(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !self.tracks_unknown() {
            return Ok(());
        }
        let operations = self.operations(s);
        let mut lines: Vec<String> = Vec::new();
        let ir = self.ir;
        // The targets of the MOVEs before, with what each moved as characters, and the numbers which the statement keeps for itself, as how
        // often a PERFORM still goes: they are computed from what is checked.
        let mut written: Vec<(&Place, Option<&Place>)> = Vec::new();
        for o in operations {
            // The statements for files check what they read of the storage of their file, and
            // `CobolMarkup` the items which XML and JSON read. The screen and messages are not
            // translated.
            let places = unknown::places(o, Some(ir)).expect("the files of a statement are in its program");
            let mut moved: Vec<&Place> = unknown::addressed(o).into_iter().collect();
            match o {
                Operation::Move { from: Operand::Item(from), to } if to.iter().all(|t| unknown::moves_characters(from, t)) => moved.push(from),
                Operation::Move { from: Operand::Item(from), to } if unknown::moved(o, ir).is_some() && self.carries_not_known(from, to) => moved.push(from),
                Operation::Move { from: Operand::Function(f), to } if to.iter().all(|t| is_text(t)) => moved.extend(moved_by_function(f)),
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
            for p in places {
                if moved.iter().any(|m| std::ptr::eq(*m, p)) || is_length_read(ir, p) {
                    continue;
                }
                // What an earlier MOVE of the statement put into all of it, as WRITE, REWRITE
                // and RELEASE ... FROM put into the record, is known when the interpreter gets
                // there, or as known as what that MOVE moved as characters.
                let put = written.iter().rev().find(|(w, _)| covers(w, p));
                let checked = match put {
                    Some((_, None)) => continue,
                    Some((_, Some(from))) => *from,
                    None => p,
                };
                // The record area of a file is that of its records; a file none of whose records
                // the program names has none in Java, which nothing can make not known.
                let text = match ir.files.iter().position(|f| is_record_area(f, checked)) {
                    Some(file) if self.fields.file_records[file].is_none() => continue,
                    Some(file) => self.area_text(file)?.full,
                    None if self.is_checked_before(o) => self.known_text(checked)?,
                    None => {
                        let text = self.known_text(checked)?;
                        self.text_if_there(text, checked)
                    }
                };
                let line = format!("Cobol.known({text}, {});", quoted_text(&p.name));
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
            if let Operation::Move { to, .. } = o {
                written.extend(to.iter().map(|t| (t, moved.first().copied())));
            }
            if let Operation::Compute { stores, .. } = o {
                written.extend(stores.iter().filter(|s| s.to.item.is_none() && s.to.area == cobaltite_ir::Area::Own).map(|s| (&s.to, None)));
            }
        }
        for line in lines {
            self.method.line(line);
        }
        // The end of the statement: the number of GO TO ... DEPENDING ON and the name of what is called. An INVOKE is looked at by
        // `check_known_for_invoke`, and GIVING where the program which called gets it.
        for e in self.ends.get(&crate::key(&crate::syntax::position(s))).cloned().unwrap_or_default() {
            if matches!(e, End::Switch { .. } | End::Call { .. } | End::Debug { .. }) {
                for line in self.check_known_places(&unknown::end_places(e, ir))? {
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
                    for line in self.check_known_places(&[p])? {
                        self.method.line(line);
                    }
                }
                // EXEC SQL marks only items of a `Cobol.Area`. The number of an object is checked where it is read.
                if has_sql && self.is_viewed(item) && self.can_carry(p) && self.program.items[item].layout.is_some() && !matches!(&*p.kind, Kind::Object) {
                    let area = self.area_of(item, p)?;
                    self.method.line(format!("Cobol.checkUnknown({area});"));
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

    /// After that MOVE: gives the marks to its receiving items, and back to its sending item.
    pub fn give_not_known(&mut self, taken: &str, from: &Operand, to: &[Place]) -> Result<()> {
        for t in to {
            let area = self.area_of(t.item.expect("an item in an area"), t)?;
            // Another form of a number of the SQLCA: nothing of it is known.
            let is_count = matches!(from, Operand::Item(from) if unknown::moves_number(self.ir, from, t));
            self.method.line(match is_count {
                true => format!("{taken}.toAll({area}, {});", quoted_text(&t.name)),
                false => format!("{taken}.to({area});"),
            });
        }
        self.method.line(format!("{taken}.back();"));
        Ok(())
    }

    /// Whether the characters of a place are a `Cobol.Area` of a size which is known here.
    pub fn can_carry(&self, p: &Place) -> bool {
        let is_renames = p.item.is_some_and(|i| self.program.items[i].renames.is_some());
        !is_renames && p.cut.is_none() && p.slides.is_none() && p.part.as_ref().is_none_or(|part| !part.may_be_empty)
    }
}

impl Translator<'_> {
    /// Whether the program can be called with fewer bytes of a parameter than it has: the first program, whose
    /// parameters the description of the input gives (`parm`, a record which a REDEFINES passes).
    pub fn checks_reach(&self) -> bool {
        self.id == 0 && !self.ir.parameters.is_empty()
    }

    /// Before a statement: each place of a parameter which its operations and what ends it use, in their order, has
    /// to be in what the program was called with (`Cobol.reach`), as `range_at` of the interpreter finds when it
    /// evaluates the place, read or written.
    pub fn reach_before(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !self.checks_reach() {
            return Ok(());
        }
        let mut places: Vec<&Place> = Vec::new();
        let mut addressed: Vec<&Place> = Vec::new();
        for o in self.operations(s) {
            crate::data::operation_places(o, &mut places);
            addressed.extend(unknown::addressed(o));
        }
        let ends = self.ends.get(&crate::key(&crate::syntax::position(s))).cloned().unwrap_or_default();
        for e in ends {
            crate::data::end_places(e, &mut places);
            if let End::Branch { condition, .. } = e {
                crate::data::addressed(condition, &mut addressed);
            }
        }
        // ADDRESS OF an item looks at none of its bytes.
        places.retain(|p| !addressed.iter().any(|a| std::ptr::eq(*a, *p)));
        let mut lines: Vec<String> = Vec::new();
        for p in places.into_iter().filter(|p| matches!(p.area, cobaltite_ir::Area::Parameter(_))) {
            // A place without an item of the program is not in its LINKAGE SECTION.
            let Some(item) = p.item else { continue };
            if p.slides.is_some() || (p.cut.is_some() && p.part.is_some()) {
                return self.no(format!("{}, which the description of the input can leave out, with an OCCURS DEPENDING ON", p.name));
            }
            let area = self.area_now(item, p)?;
            // Where it is can depend on another parameter, which is not there.
            let mut places = Vec::new();
            crate::data::place(p, &mut places);
            let needed = self.areas_which_can_miss(&places[1..]);
            let area = if needed.is_empty() { area } else { format!("{} ? {area} : null", Self::have_bytes(&needed)) };
            let line = format!("Cobol.reach({area}, {});", quoted_text(&p.name));
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        for line in lines {
            self.method.line(line);
        }
        Ok(())
    }

    /// The checks that the places in records with OCCURS UNBOUNDED are in the storage of the argument or of the pointer
    /// (`Cobol.reachUnbounded`), each as something which is true.
    fn unbounded_places(&mut self, places: &[&Place]) -> Result<Vec<String>> {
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
            let (from, length, area) = match (&p.cut, &p.part) {
                (Some(cut), part) => {
                    let (from, length) = match part {
                        Some(part) => {
                            let (from, length, _) = self.part_with_cut(p, part, cut)?;
                            (from, length)
                        }
                        None => ("1".to_string(), self.length_after(0, p, cut)?),
                    };
                    (from, length, self.area_of(item, &Place { cut: None, part: None, ..(*p).clone() })?)
                }
                (None, _) => (String::new(), String::new(), self.area_of(item, p)?),
            };
            let record = self.area_name(record)?;
            let name = quoted_text(&p.name);
            let check = match from.is_empty() {
                true => format!("Cobol.reachUnbounded({area}, {record}, {name})"),
                false => format!("Cobol.reachUnbounded({area}, {from}, {length}, {record}, {name})"),
            };
            if !out.contains(&check) {
                out.push(check);
            }
        }
        Ok(out)
    }

    /// Before a statement: what it always uses of records with OCCURS UNBOUNDED. A place to which control need not get is found by
    /// `Cobol.Area` where it is used, without its name.
    pub(crate) fn unbounded_before(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !(0..self.program.items.len()).any(|i| self.program.items[i].parent.is_none() && self.program.is_unbounded_group(i)) {
            return Ok(());
        }
        let mut places: Vec<&Place> = Vec::new();
        for o in self.operations(s).into_iter().filter(|o| crate::missing::is_always_used(o)) {
            crate::data::operation_places(o, &mut places);
        }
        for e in self.ends.get(&crate::key(&crate::syntax::position(s))).cloned().unwrap_or_default() {
            if !matches!(e, cobaltite_ir::End::Branch { .. }) {
                crate::data::end_places(e, &mut places);
            }
        }
        for check in self.unbounded_places(&places)? {
            self.method.line(format!("{check};"));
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
