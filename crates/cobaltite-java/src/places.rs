//! Where data are in Java.

use std::rc::Rc;

use cobaltite_ir::{Area, Every, Expression, Operator, Place};
use cobaltite_runtime::statements::Reach;
use cobaltite_runtime::{Floating, Kind, Number, Repr};

use crate::data::number_of_item;
use crate::functions::is_random;
use crate::nest::Program;
use crate::numbers::{Num, Type, ADDITIVE, PRIMARY, UNARY};
use crate::syntax::Result;
use crate::{Error, Translator};

/// [MF] Whether the subscripts of a place can lead to anything in its record: with NOBOUND and NOBOUNDOPT, unless all are literals
/// (HRCDRHCDIR1I).
pub(crate) fn reaches_record(p: &Place) -> bool {
    p.subscripts.iter().any(|s| s.within.is_some_and(|w| w.reach == Reach::Record)) && p.subscripts.iter().any(|s| literal(&s.value).is_none())
}

/// [MF] Whether the subscripts of a place can lead out of the range of one of them: also with BOUND, in a table of tables, where "only
/// the composite subscript is checked" (HRCDRHCDIR1H).
pub(crate) fn leaves_range(p: &Place) -> bool {
    p.subscripts.iter().any(|s| s.within.is_some()) && p.subscripts.iter().any(|s| literal(&s.value).is_none())
}

impl Translator<'_> {
    /// An error in the statement which we are at.
    pub fn no<T>(&self, text: impl std::fmt::Display) -> Result<T> {
        Err(Error { position: self.position.clone(), text: format!("not supported in Java: {text}") })
    }

    /// Whether `p` is an index-name, which is a field of int in Java and no item of the program.
    pub(crate) fn is_index_name(&self, p: &Place) -> bool {
        let owner = self.world.owner(self.id, p.area);
        self.fields.indexes.contains_key(&(owner, p.name.clone()))
    }

    /// The field `xIsSet` and the COBOL name of an index of each call which the program looks at, if `p` is one (T1350).
    pub(crate) fn unset_index_set(&self, p: &Place) -> Option<(String, String)> {
        if p.item.is_some() {
            return None;
        }
        let owner = self.world.owner(self.id, p.area);
        self.world.all[owner].1.unset_index_at(p.address)?;
        let set = self.fields.index_set.get(&(owner, p.name.clone()))?.clone();
        Some((set, p.name.clone()))
    }

    /// The field `xIsSet` of an index of each call which a subscript names, in this program or one around it.
    fn setter_of(&self, index: &cobaltite_ir::UnsetIndexRef) -> Option<String> {
        let owner = (0..index.owner).fold(self.id, |i, _| self.world.parents[i].expect("there are as many"));
        self.fields.flag_set.get(&(owner, index.flag)).cloned()
    }

    /// Whether an operation is the Move of the byte which says that an index of each call was SET: Java says it in its own
    /// field `xIsSet`, so it is left out, as `is_mark` leaves others out (T1350).
    pub(crate) fn is_index_flag_move(&self, o: &cobaltite_ir::Operation) -> bool {
        let cobaltite_ir::Operation::Move { to, .. } = o else { return false };
        let [t] = to.as_slice() else { return false };
        if t.item.is_some() {
            return false;
        }
        let owner = self.world.owner(self.id, t.area);
        self.world.all[owner].1.is_unset_flag(t.address)
    }

    /// The code for a subscript whose value is an index of each call which this call has not SET: `Cobol.index` checks it
    /// (outside the table stops the run with the words for the table; inside it tells them), and the occurrence from 0.
    fn index_subscript(&mut self, s: &cobaltite_ir::Subscript, table: &str) -> Result<Option<String>> {
        let Some(index) = &s.index else { return Ok(None) };
        let Some(set) = self.setter_of(index) else { return Ok(None) };
        let (name, flag) = (index.name.clone(), index.flag);
        let max = s.max;
        let asked = s.is_asked;
        self.quiet_index += 1;
        let n = self.number(&s.value);
        self.quiet_index -= 1;
        let n = self.as_int(n?, &s.value);
        let _ = flag;
        let code = format!(
            "Cobol.index({}, {set}, {}, {}, {max}, {asked})",
            n.code,
            crate::encoded::quoted_text(&name),
            crate::encoded::quoted_text(table)
        );
        Ok(Some(self.kept_index(format!("({code} - 1)"))))
    }

    /// The field, without reference modification.
    pub fn path(&mut self, p: &Place) -> Result<String> {
        if p.cut.is_some() {
            return self.no(format!("{}, whose length depends on an item", p.name));
        }
        if let Some((_, path)) = self.occurrence.as_ref().filter(|(item, _)| p.item == Some(*item)) {
            return Ok(path.clone());
        }
        let Some(item) = p.item else {
            if let Some(code) = self.object_register(p) {
                return Ok(code);
            }
            if p.name == "RETURN-CODE" {
                self.uses_return_code = true;
                return Ok("returnCode".into());
            }
            if let Some(field) = crate::markup::register(p) {
                self.markup_registers.insert(field);
                // It can have a value which no page tells, whose use ends the program.
                if cobaltite_ir::undefined::is_json_status(p) && cobaltite_ir::undefined::untold(self.ir).any(cobaltite_ir::undefined::is_json_status) {
                    return Ok(format!("CobolMarkup.told({field})"));
                }
                return Ok(field.into());
            }
            if p.name == "LINAGE-COUNTER" {
                return self.linage_counter(p);
            }
            if let Some(code) = self.report_place(p).filter(|_| p.area == Area::Own) {
                // A control is compared and kept as text, and the field of a sum counter is a number.
                if matches!(&*p.kind, Kind::Text) && self.is_number_of_report(p) {
                    return self.no(format!("{}, an item with SUM, as a control: move it to an item of WORKING-STORAGE, and name that in CONTROL", p.name));
                }
                return Ok(code);
            }
            if let Some(name) = self.temporaries.get(&p.address).filter(|_| p.area == Area::Own) {
                return Ok(name.clone());
            }
            // An index here is a field of the class of its program, which programs do not share.
            if matches!(p.area, Area::External(_)) {
                return self.no(format!("the EXTERNAL index {}, with EXTINDEX", p.name));
            }
            let owner = self.world.owner(self.id, p.area);
            return match self.fields.indexes.get(&(owner, p.name.clone())) {
                Some(n) => Ok(n.clone()),
                None => self.no(&p.name),
            };
        };
        // There is no Java type for its characters of two bytes, so its record has no methods for it.
        let i = &self.program.items[item];
        if i.usage == cobaltite_semantics::Usage::National && !i.is_group() && !crate::data::is_national(i) {
            return self.no(format!("{}, a number with USAGE NATIONAL", p.name));
        }
        // One of a record is made with the record (HRLHLHPDF40L).
        if i.renames.is_some() && !self.fields.names.contains_key(&item) {
            return self.no(format!("{}, which RENAMES an item of level 01 or 77", p.name));
        }
        if self.relative {
            let end = if self.is_accessor(item) { "()" } else { "" };
            return Ok(format!("{}{end}", self.fields.names[&item]));
        }
        crate::lines::subscripts(self.method.lines.current, p, &self.ir.files);
        if let Some(indexes) = self.reached_indexes(p)? {
            return Ok(self.path_with(item, indexes));
        }
        let mut indexes = Vec::new();
        for s in &p.subscripts {
            // [MF] RDW: a table is an array here, which has nothing before it. Where a subscript which is not a literal leads there,
            // Java stops.
            if let Some(n) = literal(&s.value).filter(|&n| s.within.is_some() && (n < 1 || n > s.max as i128)) {
                return self.no(format!("occurrence {n} of {}, outside its table, with RDW", p.name));
            }
            if let Some(code) = self.index_subscript(s, &p.name)? {
                indexes.push(code);
                continue;
            }
            indexes.push(match self.is_reached(item) && literal(&s.value).is_none() {
                true => self.checked_occurrence(&s.value, s.max, &p.name)?,
                false => self.occurrence(&s.value, s.max, &p.name)?.0,
            });
        }
        Ok(self.path_with(item, indexes))
    }

    /// Whether an item is in a record whose methods do not look at an index (`Areas::reaching`): who calls them does.
    pub(crate) fn is_reached(&self, item: cobaltite_semantics::ItemId) -> bool {
        self.fields.areas.reaching.contains(&self.fields.chain(self.program, item)[0])
    }

    /// LINAGE-COUNTER of a file which this program uses: its own, or one of a program around it or of the class.
    fn linage_counter(&mut self, p: &Place) -> Result<String> {
        let ir = self.ir;
        let is_it = |c: &Place| c.area == p.area && c.address == p.address;
        let used = ir.files.iter().position(|f| f.linage.as_ref().is_some_and(|l| is_it(&l.counter)));
        let Some(file) = used else { return self.no("LINAGE-COUNTER of a file of another program, which no other statement here uses") };
        let (n, kind, _) = self.type_of(p)?;
        let code = format!("{}.linageCounter()", self.fields.files[file]);
        Ok(match kind {
            _ if n.scale != 0 => return self.no(format!("LINAGE-COUNTER of {}, whose lines are not an integer", ir.files[file].name)),
            Type::Int => format!("(int) {code}"),
            Type::Long => code,
            Type::Big => format!("BigDecimal.valueOf({code})"),
        })
    }

    /// One occurrence of what has the subscript ALL: `at` has the index from 0 of each table which has it.
    pub fn every_path(&mut self, every: &Every, at: &[String]) -> Result<String> {
        let p = &every.place;
        if p.cut.is_some() || self.relative {
            return self.no(format!("the subscript ALL for {}", p.name));
        }
        let Some(item) = p.item else { return self.no(&p.name) };
        let (mut given, mut at) = (p.subscripts.iter(), at.iter());
        let mut indexes = Vec::new();
        for is_all in &every.all {
            match is_all {
                true => indexes.push(at.next().expect("one for each table with ALL").clone()),
                false => {
                    let s = given.next().expect("one for each other table");
                    if let Some(code) = self.index_subscript(s, &p.name)? {
                        indexes.push(code);
                        continue;
                    }
                    indexes.push(match self.is_reached(item) && literal(&s.value).is_none() {
                        true => self.checked_occurrence(&s.value, s.max, &p.name)?,
                        false => self.occurrence(&s.value, s.max, &p.name)?.0,
                    });
                }
            }
        }
        Ok(self.path_with(item, indexes))
    }

    /// [MF] The indexes from 0 of a place whose subscripts can lead to anything in its record or in the outermost table
    /// (`leaves_range`), from that table: the last one is looked at together with the others, as `statements::reached` does. `None`
    /// for other places, and in a record which is no area of bytes.
    pub(crate) fn reached_indexes(&mut self, p: &Place) -> Result<Option<Vec<String>>> {
        let (Some(item), true) = (p.item, leaves_range(p)) else { return Ok(None) };
        if !self.is_reached(item) {
            return Ok(None);
        }
        let record = self.fields.chain(self.program, item)[0];
        let (Some(own), Some(within)) = (self.program.items[item].layout, p.subscripts.iter().find_map(|s| s.within)) else { return Ok(None) };
        let name = crate::encoded::quoted_text(&p.name);
        let mut numbers = Vec::new();
        for s in &p.subscripts {
            if is_random(&s.value) {
                return self.no("FUNCTION RANDOM in a subscript, a position or a length");
            }
            if let Some(index) = &s.index {
                if let Some(set) = self.setter_of(index) {
                    let (index_name, max, asked) = (index.name.clone(), s.max, s.is_asked);
                    self.quiet_index += 1;
                    let n = self.number(&s.value);
                    self.quiet_index -= 1;
                    let n = self.as_int(n?, &s.value);
                    numbers.push(format!(
                        "Cobol.index({}, {set}, {}, {}, {max}, {asked})",
                        n.code,
                        crate::encoded::quoted_text(&index_name),
                        crate::encoded::quoted_text(&p.name)
                    ));
                    continue;
                }
            }
            let n = self.number(&s.value)?;
            numbers.push(match n.kind {
                Type::Big => format!("Cobol.whole({}, {}, {name})", n.code, s.max),
                _ => n.code,
            });
        }
        // Where the record starts, and where it or its table ends, from there; -1 for storage of which only the run knows that.
        let start = p.address - own.offset as usize;
        let end = if within.to >= i64::MAX as usize { -1 } else { (within.to - start) as i64 };
        let (method, limits) = match within.reach {
            Reach::Record => ("reach", end.to_string()),
            Reach::Table | Reach::Assumed => ("reachInTable", format!("{}, {end}", within.from.saturating_sub(start))),
        };
        let of = |f: fn(&cobaltite_ir::Subscript) -> String| p.subscripts.iter().map(f).collect::<Vec<_>>().join(", ");
        let (strides, counts) = (of(|s| s.stride.to_string()), of(|s| s.max.to_string()));
        let (strides, counts) = match p.subscripts.len() {
            1 if within.reach == Reach::Record => (strides, counts),
            _ => (format!("new int[] {{{strides}}}"), format!("new int[] {{{counts}}}")),
        };
        // A record which is a table itself has no class for all of it.
        let path = match self.program.items[record].occurs {
            Some(_) => match self.fields.areas.with(record) {
                Some(area) => area.name.clone(),
                None => return self.no(format!("a subscript of {} outside its table", p.name)),
            },
            None => self.path_with(record, Vec::new()),
        };
        let last = format!("{path}.{method}({name}, {}, {}, {limits}, {strides}, {counts}, {})", own.offset + 1, p.size, numbers.join(", "));
        let mut indexes = Vec::new();
        for (s, n) in p.subscripts.iter().zip(&numbers).take(numbers.len() - 1) {
            indexes.push(match literal(&s.value) {
                Some(n) => (n - 1).to_string(),
                None => self.kept_index(format!("Cobol.anyIndex({n})")),
            });
        }
        indexes.push(self.kept_index(last));
        Ok(Some(indexes))
    }

    /// The code of an item with these indexes from 0, from the outermost table.
    pub(crate) fn path_with(&mut self, item: cobaltite_semantics::ItemId, indexes: Vec<String>) -> String {
        let mut indexes = indexes.into_iter();
        let mut out = String::new();
        for i in self.fields.chain(self.program, item) {
            if !out.is_empty() {
                out.push('.');
            }
            out.push_str(&self.fields.names[&i]);
            let mut index = None;
            if self.program.items[i].occurs.is_some() {
                index = indexes.next();
            }
            if self.is_accessor(i) {
                out.push_str(&format!("({})", index.unwrap_or_default()));
            } else if let Some(index) = index {
                out.push_str(&format!("[{index}]"));
            }
        }
        out
    }

    /// From 1 in COBOL, and from 0 in Java.
    pub fn index(&mut self, e: &Expression) -> Result<String> {
        Ok(self.index_by(e, None, false)?.0)
    }

    /// The same for one which is computed only once, where it can have RANDOM in it.
    pub fn index_once(&mut self, e: &Expression) -> Result<String> {
        Ok(self.index_by(e, None, true)?.0)
    }

    /// The same for a subscript of the item `name` in a table with `max` occurrences, and whether the code ends the run for one
    /// outside the table by itself: a number which can be more than an `int` holds is looked at before it is one.
    pub(crate) fn occurrence(&mut self, e: &Expression, max: u64, name: &str) -> Result<(String, bool)> {
        self.index_by(e, Some((max, name)), false)
    }

    /// The same with code which always ends the run for a subscript outside the table.
    pub(crate) fn checked_occurrence(&mut self, e: &Expression, max: u64, name: &str) -> Result<String> {
        Ok(match self.occurrence(e, max, name)? {
            (code, true) => code,
            (code, false) => format!("Objects.checkIndex({code}, {max})"),
        })
    }

    /// [MF] The same for one which may leave its table, as long as the place is within what the caller looks at: `size` is that of an
    /// occurrence. A number with which the place cannot be computed in an `int` ends the run.
    pub(crate) fn reaching_occurrence(&mut self, e: &Expression, max: u64, size: usize, name: &str) -> Result<String> {
        if is_random(e) {
            return self.no("FUNCTION RANDOM in a subscript, a position or a length");
        }
        let n = self.number(e)?;
        let code = format!("Cobol.reachingOccurrence({}, {size}, {max}, {})", n.code, crate::encoded::quoted_text(name));
        Ok(self.kept_index(code))
    }

    fn index_by(&mut self, e: &Expression, table: Option<(u64, &str)>, is_once: bool) -> Result<(String, bool)> {
        if is_random(e) && !is_once {
            return self.no("FUNCTION RANDOM in a subscript, a position or a length");
        }
        // An offset which is no `int` stays in the expression.
        let small = |n: i128| Some(n).filter(|n| n.abs() <= 1_000_000_000);
        let (base, offset) = match e {
            Expression::Binary { operator: Operator::Add, left, right, .. } => (&**left, literal(right).and_then(small)),
            Expression::Binary { operator: Operator::Subtract, left, right, .. } => (&**left, literal(right).and_then(small).map(|n| -n)),
            _ => (e, None),
        };
        let (base, offset) = offset.map_or((e, -1), |n| (base, n - 1));
        if let Some(n) = literal(base) {
            return Ok(((n + offset).to_string(), false));
        }
        let n = self.number(base)?;
        if let Some((max, name)) = table.filter(|_| !self.is_int(&n, base)) {
            let whole = self.number(e)?;
            let code = format!("Cobol.occurrence({}, {max}, {})", whole.code, crate::encoded::quoted_text(name));
            return Ok((self.kept_index(code), true));
        }
        let n = self.as_int(n, base);
        let code = match offset {
            0 => n.code,
            1.. => format!("{} + {offset}", n.at(ADDITIVE)),
            _ => format!("{} - {}", n.at(ADDITIVE), -offset),
        };
        Ok((self.kept_index(code), false))
    }

    /// In the lambda of EXEC SQL the subscript can be read only if it is effectively final: it is
    /// kept in a local of its own, declared before the lambda (`sql_indices`).
    fn kept_index(&mut self, code: String) -> String {
        let Some(all) = &mut self.sql_indices else { return code };
        if let Some((name, _)) = all.iter().find(|(_, e)| *e == code) {
            return name.clone();
        }
        let name = self.method.names.add("sqlIndex");
        all.push((name.clone(), code));
        name
    }

    /// The same as a `long`, for a position which can be behind an item: one which is no `int` is told as it is.
    pub fn position(&mut self, e: &Expression) -> Result<String> {
        if is_random(e) {
            return self.no("FUNCTION RANDOM in a subscript, a position or a length");
        }
        let n = self.number(e)?;
        Ok(match n.kind {
            Type::Int | Type::Long => n.code,
            // Others than integers end the program.
            _ => format!("{}.longValueExact()", n.primary()),
        })
    }

    /// For a position, a length or a number of lines, which is an `int`. RANDOM is refused where the interpreter could compute it
    /// another number of times.
    pub fn integer(&mut self, e: &Expression) -> Result<Num> {
        if is_random(e) {
            return self.no("FUNCTION RANDOM in a subscript, a position or a length");
        }
        let n = self.number(e)?;
        Ok(self.as_int(n, e))
    }

    /// The same for a position or a length of reference modification: one which is no `int` is a run-time error, as any which is not within its item.
    pub fn integer_of_part(&mut self, e: &Expression) -> Result<Num> {
        let mut n = self.integer(e)?;
        if let Some(rest) = n.code.strip_prefix("Cobol.position(") {
            n.code = format!("Cobol.positionOfPart({rest}");
        }
        Ok(n)
    }

    /// Whether the number of `e` is always one which an `int` holds.
    fn is_int(&self, n: &Num, e: &Expression) -> bool {
        n.kind == Type::Int || n.kind == Type::Long && n.max <= i32::MAX as u128 && !self.has_filled(e)
    }

    /// The number of `e` as an `int`. One which is none ends the run: its last bits could be a position.
    fn as_int(&self, mut n: Num, e: &Expression) -> Num {
        if n.kind != Type::Int {
            (n.code, n.precedence) = match self.is_int(&n, e) {
                true => (format!("(int) {}", n.at(UNARY)), UNARY),
                false => (format!("Cobol.position({})", n.code), PRIMARY),
            };
            n.kind = Type::Int;
        }
        n
    }
}

pub(crate) fn literal(e: &Expression) -> Option<i128> {
    match e {
        Expression::Number(n) => n.to_integer(),
        _ => None,
    }
}

pub(crate) fn floating_of(p: &Place) -> Option<Floating> {
    match &*p.kind {
        Kind::Floating(f) => Some(*f),
        _ => None,
    }
}

/// In fixed point.
pub(crate) fn number_of(p: &Place) -> Option<Number> {
    match &*p.kind {
        Kind::Number(n) => Some(*n),
        _ => None,
    }
}

/// [MF] The item of a subscript of which only the last digits count, by NOBOUND with BOUNDOPT (HRCDRHCDIR1I): `last_digits` of
/// cobaltite-ir makes a shorter place of it, which has no field here.
pub(crate) fn whole_of_last_digits(program: &Program, p: &Place) -> Option<Place> {
    let item = p.item.filter(|_| p.part.is_none())?;
    let (short, long) = (number_of(p)?, number_of_item(program, item)?);
    let size = program.items[item].layout?.size as usize;
    let is_cut = short.digits < long.digits && short.repr == long.repr && matches!(short.repr, Repr::Zoned(_)) && size > p.size;
    is_cut.then(|| Place { address: p.address - (size - p.size), size, kind: Rc::new(Kind::Number(long)), ..p.clone() })
}
