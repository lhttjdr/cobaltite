//! Where data are in Java.

use std::rc::Rc;

use cobaltite_ir::{Area, Every, Expression, Operator, Place};
use cobaltite_runtime::{Floating, Kind, Number, Repr};

use crate::data::number_of_item;
use crate::functions::is_random;
use crate::nest::Program;
use crate::numbers::{Num, Type, ADDITIVE, UNARY};
use crate::rules::by_rule;
use crate::syntax::Result;
use crate::{Error, Translator};

impl Translator<'_> {
    /// An error in the statement which we are at.
    pub fn no<T>(&self, text: impl std::fmt::Display) -> Result<T> {
        Err(Error { position: self.position.clone(), text: format!("not supported in Java: {text}") })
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
                // [MF] TRUNC"ACU": the packed number through which such a MOVE goes (`cut_comp_5` of cobaltite-ir) has no field.
                None if self.ir.rules.cuts_comp_5_moves && matches!(&*p.kind, Kind::Number(n) if n.repr == Repr::Packed) => {
                    let source = if self.ir.rules.shown.follows_micro_focus() { ", which TRUNC\"ACU\" sets" } else { "" };
                    self.no(by_rule(&format!("MOVE to {}, which is COMP-5,", p.name), "comp-5-moves", "picture") + source)
                }
                None => self.no(&p.name),
            };
        };
        // There is no Java type for its characters of two bytes, so its record has no methods for it.
        let i = &self.program.items[item];
        if i.usage == cobaltite_semantics::Usage::National && !i.is_group() && !crate::data::is_national(i) {
            return self.no(format!("{}, a number with USAGE NATIONAL", p.name));
        }
        if self.relative {
            let end = if self.is_accessor(item) { "()" } else { "" };
            return Ok(format!("{}{end}", self.fields.names[&item]));
        }
        let mut indexes = Vec::new();
        for s in &p.subscripts {
            // [MF] RDW: a table is an array here, which has nothing before it. Where a subscript which is not a literal leads there,
            // Java stops.
            if let Some(n) = literal(&s.value).filter(|&n| s.within.is_some() && (n < 1 || n > s.max as i128)) {
                return self.no(format!("occurrence {n} of {}, outside its table, with RDW", p.name));
            }
            indexes.push(self.index(&s.value)?);
        }
        Ok(self.path_with(item, indexes))
    }

    /// LINAGE-COUNTER of one of this program's own files, which only it sets.
    fn linage_counter(&mut self, p: &Place) -> Result<String> {
        let ir = self.ir;
        let is_it = |c: &Place| c.area == p.area && c.address == p.address;
        let own = ir.files.iter().position(|f| f.outer.is_none() && f.linage.as_ref().is_some_and(|l| is_it(&l.counter)));
        let Some(file) = own else { return self.no("LINAGE-COUNTER of a file of another program") };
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
                false => indexes.push(self.index(&given.next().expect("one for each other table").value)?),
            }
        }
        Ok(self.path_with(item, indexes))
    }

    /// The code of an item with these indexes from 0, from the outermost table.
    fn path_with(&mut self, item: cobaltite_semantics::ItemId, indexes: Vec<String>) -> String {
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
        self.index_by(e, false)
    }

    /// The same for one which is computed only once, where it can have RANDOM in it.
    pub fn index_once(&mut self, e: &Expression) -> Result<String> {
        self.index_by(e, true)
    }

    fn index_by(&mut self, e: &Expression, is_once: bool) -> Result<String> {
        let (base, offset) = match e {
            Expression::Binary { operator: Operator::Add, left, right, .. } => (&**left, literal(right)),
            Expression::Binary { operator: Operator::Subtract, left, right, .. } => (&**left, literal(right).map(|n| -n)),
            _ => (e, None),
        };
        let (base, offset) = offset.map_or((e, -1), |n| (base, n - 1));
        if let Some(n) = literal(base) {
            return Ok((n + offset).to_string());
        }
        let n = self.integer_by(base, is_once)?;
        let code = match offset {
            0 => n.code,
            1.. => format!("{} + {offset}", n.at(ADDITIVE)),
            _ => format!("{} - {}", n.at(ADDITIVE), -offset),
        };
        // In the lambda of EXEC SQL the subscript can be read only if it is effectively final: it is
        // kept in a local of its own, declared before the lambda (`sql_indices`).
        if let Some(all) = &mut self.sql_indices {
            if let Some((name, _)) = all.iter().find(|(_, e)| *e == code) {
                return Ok(name.clone());
            }
            let name = self.method.names.add("sqlIndex");
            all.push((name.clone(), code));
            return Ok(name);
        }
        Ok(code)
    }

    /// For a subscript or a position, which is an `int`.
    pub fn integer(&mut self, e: &Expression) -> Result<Num> {
        self.integer_by(e, false)
    }

    /// RANDOM is refused where the interpreter could compute it another number of times.
    fn integer_by(&mut self, e: &Expression, is_once: bool) -> Result<Num> {
        if is_random(e) && !is_once {
            return self.no("FUNCTION RANDOM in a subscript, a position or a length");
        }
        let mut n = self.number(e)?;
        if n.kind != Type::Int {
            n.code = match n.kind {
                // One which is no `int` is no occurrence and no position either: its last bits could be one.
                Type::Long if self.has_filled(e) => format!("Math.toIntExact({})", n.code),
                Type::Big if self.has_filled(e) => format!("{}.intValueExact()", n.primary()),
                Type::Long => format!("(int) {}", n.at(UNARY)),
                // Others than integers end the program.
                _ if n.scale > 0 => format!("{}.intValueExact()", n.primary()),
                _ => format!("{}.intValue()", n.primary()),
            };
            n.precedence = UNARY;
            n.kind = Type::Int;
        }
        Ok(n)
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
