//! Executes the intermediate representation of `koopa-ir` directly.
//!
//! This is the reference for what programs do: compiled code has to give the
//! same results. Subscripts and reference modification are always checked,
//! and so are numbers when they are used.

mod files;
mod strings;

use std::fmt;
use std::io::{self, Write};
use std::ops::Range;

use koopa_ir::{
    Area, Argument, BlockId, Condition, End, Expression, Operand, Operation, Operator, Place, Position, ProcedureId,
    Program, Store,
};
use koopa_runtime::files::SequentialFile;
use koopa_runtime::{class_test, compare, display, figurative_bytes, move_to, Decimal, Fault, Figurative, Form, Kind, Source};

/// Why a program did not come to its end.
#[derive(Debug)]
pub enum Failure {
    /// Something which a program did wrong; `program` is its index.
    Program { program: usize, position: Position, text: String },
    /// What it displays could not be written.
    Output(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Failure::Program { position, text, .. } => write!(f, "{}:{}: {text}", position.line, position.column),
            Failure::Output(e) => write!(f, "{e}"),
        }
    }
}

/// Executes the first program, which can call the others. Gives the
/// RETURN-CODE.
pub fn run(programs: &[Program], out: &mut dyn Write, errors: &mut dyn Write) -> Result<i32, Failure> {
    let loaded = programs.iter().map(|_| None).collect();
    let current = Frame { program: 0, base: 0, parameters: Vec::new(), performs: Vec::new(), then: 0 };
    let outcome = Outcome::Succeeded;
    let mut m = Machine { programs, memory: Vec::new(), loaded, current, callers: Vec::new(), outcome, out, errors };
    m.load(0);
    let result = m.run();
    // Also after a failure, so that they have what was written before it.
    let closed = m.close_all();
    let code = result?;
    closed.map_err(Failure::Output)?;
    Ok(code)
}

/// A PERFORM which has not come back yet.
struct Performed {
    /// The block it is at the end of.
    by: BlockId,
    last: ProcedureId,
    then: BlockId,
}

/// A program which was called at least once.
struct Loaded {
    /// Where its data starts in the memory.
    base: usize,
    files: Vec<SequentialFile>,
    /// The next call starts it anew.
    is_cancelled: bool,
}

/// A program which is executed, and has not come back yet.
struct Frame {
    program: usize,
    base: usize,
    /// Where they are in the memory, up to the end of the record.
    parameters: Vec<Range<usize>>,
    performs: Vec<Performed>,
    /// Where the program which called it goes on.
    then: BlockId,
}

/// Of the last operation which can fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Succeeded,
    /// With a size error, an overflow, or the end of a file.
    Failed,
    /// Something else was wrong with a file.
    Error,
}

struct Machine<'a> {
    programs: &'a [Program],
    /// The data of all programs.
    memory: Vec<u8>,
    loaded: Vec<Option<Loaded>>,
    current: Frame,
    callers: Vec<Frame>,
    outcome: Outcome,
    out: &'a mut dyn Write,
    errors: &'a mut dyn Write,
}

/// Without the position, which [`Machine::run`] knows.
enum Problem {
    Text(String),
    /// Of arithmetic, and can be a size error.
    Fault(Fault),
    Output(io::Error),
}

impl From<Fault> for Problem {
    fn from(f: Fault) -> Problem {
        Problem::Fault(f)
    }
}

impl From<io::Error> for Problem {
    fn from(e: io::Error) -> Problem {
        Problem::Output(e)
    }
}

type Result1<T> = Result<T, Problem>;

impl Problem {
    fn at(self, program: usize, position: &Position) -> Failure {
        let text = match self {
            Problem::Output(e) => return Failure::Output(e),
            Problem::Text(text) => text,
            Problem::Fault(f) => f.to_string(),
        };
        Failure::Program { program, position: position.clone(), text }
    }
}

impl Machine<'_> {
    fn run(&mut self) -> Result<i32, Failure> {
        let mut at = self.programs[0].entry;
        loop {
            let id = self.current.program;
            let block = &self.programs[id].blocks[at];
            for (operation, position) in &block.operations {
                self.operation(operation).map_err(|p| p.at(id, position))?;
            }
            match self.next(at, &block.end).map_err(|p| p.at(id, &block.end_position))? {
                Some(next) => at = next,
                None => break,
            }
        }
        self.out.flush().and_then(|_| self.errors.flush()).map_err(Failure::Output)?;
        let id = self.current.program;
        let code = self.number(&self.programs[id].return_code).map_err(|p| p.at(id, &Position::default()))?;
        Ok(code.value as i32)
    }

    // -- programs ------------------------------------------------------------

    /// Makes the data of a program what it is at the start of a call. Gives
    /// where it is.
    fn load(&mut self, id: usize) -> usize {
        let p = &self.programs[id];
        let files = || p.files.iter().map(|f| SequentialFile::new(f.organization)).collect();
        match &mut self.loaded[id] {
            Some(l) => {
                let base = l.base;
                if std::mem::take(&mut l.is_cancelled) {
                    l.files = files();
                    self.memory[base..base + p.memory.len()].copy_from_slice(&p.memory);
                }
                for part in &p.local {
                    self.memory[base + part.start..base + part.end].copy_from_slice(&p.memory[part.clone()]);
                }
                base
            }
            none => {
                let base = self.memory.len();
                self.memory.extend(&p.memory);
                *none = Some(Loaded { base, files: files(), is_cancelled: false });
                base
            }
        }
    }

    /// Which program a name stands for: one in this program, a COMMON one in
    /// those around it, or one which is not in another.
    fn find(&self, name: &str) -> Result1<Option<usize>> {
        let programs = self.programs;
        let one = |is_it: &dyn Fn(&Program) -> bool| {
            let mut found = programs.iter().enumerate().filter(|(_, p)| p.name == name && is_it(p)).map(|(i, _)| i);
            match (found.next(), found.next()) {
                (_, Some(_)) => Err(Problem::Text(format!("there are several programs {name}"))),
                (first, None) => Ok(first),
            }
        };
        let mut around = Some(self.current.program);
        while let Some(i) = around {
            let inside = one(&|p| p.parent == Some(i) && (i == self.current.program || p.is_common))?;
            if inside.is_some() {
                return Ok(inside);
            }
            around = programs[i].parent;
        }
        one(&|p| p.parent.is_none())
    }

    fn name_of_program(&self, name: &Operand) -> Result1<String> {
        let bytes = self.characters(name, 1)?;
        Ok(String::from_utf8_lossy(&bytes).trim_matches([' ', '\0']).to_uppercase())
    }

    fn is_active(&self, id: usize) -> bool {
        self.current.program == id || self.callers.iter().any(|f| f.program == id)
    }

    /// Where to go on. `then` and `otherwise` are in the program which calls.
    fn call(
        &mut self,
        program: &Operand,
        arguments: &[Argument],
        then: BlockId,
        otherwise: Option<BlockId>,
    ) -> Result1<BlockId> {
        let name = self.name_of_program(program)?;
        let Some(id) = self.find(&name)? else {
            return otherwise.ok_or_else(|| Problem::Text(format!("there is no program {name:?}")));
        };
        if self.is_active(id) {
            return Err(Problem::Text(format!("{name} is called again before it came back, but it is not RECURSIVE")));
        }
        let mut parameters = Vec::new();
        for a in arguments {
            let range = self.range(&a.place)?;
            let end = match (a.end, a.place.area) {
                (Some(end), _) => self.current.base + end,
                (None, Area::Parameter(n)) => self.current.parameters[n].end,
                (None, Area::Own) => range.end,
            };
            parameters.push(range.start..end);
        }
        let base = self.load(id);
        let frame = Frame { program: id, base, parameters, performs: Vec::new(), then };
        self.callers.push(std::mem::replace(&mut self.current, frame));
        Ok(self.programs[id].entry)
    }

    /// Back to the program which called this one.
    fn leave(&mut self) -> Result1<Option<BlockId>> {
        let Some(caller) = self.callers.pop() else { return Ok(None) };
        let code = self.range(&self.programs[self.current.program].return_code)?;
        let left = std::mem::replace(&mut self.current, caller);
        let to = self.range(&self.programs[self.current.program].return_code)?;
        self.memory.copy_within(code, to.start);
        if self.programs[left.program].is_initial {
            self.unload(left.program)?;
        }
        Ok(Some(left.then))
    }

    /// The next call of a program starts it anew, and those in it.
    fn unload(&mut self, id: usize) -> Result1<()> {
        if self.is_active(id) {
            return Err(Problem::Text(format!("{} is cancelled before it came back", self.programs[id].name)));
        }
        if let Some(l) = &mut self.loaded[id] {
            l.is_cancelled = true;
            self.close_files(id)?;
        }
        for i in 0..self.programs.len() {
            if self.programs[i].parent == Some(id) {
                self.unload(i)?;
            }
        }
        Ok(())
    }

    fn next(&mut self, at: BlockId, end: &End) -> Result1<Option<BlockId>> {
        Ok(Some(match *end {
            End::Jump(b) => b,
            End::Branch { ref condition, yes, no } => {
                if self.condition(condition)? { yes } else { no }
            }
            End::Switch { ref on, ref targets, otherwise } => {
                let n = self.evaluate(on, Decimal::ZERO)?.to_integer();
                n.and_then(|n| usize::try_from(n - 1).ok()).and_then(|n| targets.get(n)).copied().unwrap_or(otherwise)
            }
            End::Perform { first, last, then } => {
                // If this one is still active it was left by a GO TO, as a
                // PERFORM must not be executed within itself. So all since
                // then were left as well.
                if let Some(i) = self.current.performs.iter().position(|p| p.by == at) {
                    self.current.performs.truncate(i);
                }
                self.current.performs.push(Performed { by: at, last, then });
                first
            }
            End::Return { procedure, next } => match self.current.performs.pop_if(|p| p.last == procedure) {
                Some(p) => p.then,
                None => next,
            },
            End::Call { ref program, ref arguments, then, otherwise } => {
                self.call(program, arguments, then, otherwise)?
            }
            End::Leave { or: Some(or) } if self.callers.is_empty() => or,
            End::Leave { .. } => return self.leave(),
            End::Stop => return Ok(None),
        }))
    }

    // -- operations ----------------------------------------------------------

    fn operation(&mut self, operation: &Operation) -> Result1<()> {
        match operation {
            Operation::Move { from, to } => {
                // A copy, as a target can overlap it.
                let copy = match from {
                    Operand::Item(p) => self.memory[self.range(p)?].to_vec(),
                    _ => Vec::new(),
                };
                let source = match from {
                    Operand::Item(p) => Source::Item(&p.kind, &copy),
                    other => constant(other),
                };
                for t in to {
                    let range = self.range(t)?;
                    move_to(&t.kind, &mut self.memory[range], source).map_err(|f| not_valid(f, from, &copy))?;
                }
            }
            Operation::Compute { value, stores, checked } => {
                self.outcome = Outcome::Succeeded;
                let Some(value) = self.arithmetic(*checked, |m| m.evaluate(value, Decimal::ZERO))? else {
                    return Ok(());
                };
                for s in stores {
                    let number = match &s.with {
                        None => Some(value),
                        Some(e) => self.arithmetic(*checked, |m| m.evaluate(e, value))?,
                    };
                    if let Some(number) = number {
                        self.store(s, number, *checked)?;
                    }
                }
            }
            Operation::Divide { dividend, divisor, quotient, remainder, checked } => {
                self.outcome = Outcome::Succeeded;
                let values = self.arithmetic(*checked, |m| {
                    Ok((m.evaluate(dividend, Decimal::ZERO)?, m.evaluate(divisor, Decimal::ZERO)?))
                })?;
                let Some((a, b)) = values else { return Ok(()) };
                let decimals = match &*quotient.to.kind {
                    Kind::Number(n) => n.form().decimals,
                    Kind::Edited(e) => e.decimals(),
                    _ => 0,
                };
                let form = |decimals: u32| Form { integer: koopa_runtime::MAX_DIGITS - decimals, decimals };
                let result = self.arithmetic(*checked, |_| {
                    let rounding = a.divided_by(b, form(decimals + quotient.rounded as u32))?;
                    // That for the remainder is not rounded.
                    let exact = a.divided_by(b, form(decimals))?;
                    let wide = |x: i32, y: i32| form(x.max(y).clamp(0, koopa_runtime::MAX_DIGITS as i32) as u32);
                    let product = exact.times(b, wide(exact.scale + b.scale, 0))?;
                    Ok((rounding, a.plus(product.negated(), wide(a.scale, product.scale))?))
                })?;
                let Some((rounding, rest)) = result else { return Ok(()) };
                self.store(quotient, rounding, *checked)?;
                if self.outcome == Outcome::Succeeded {
                    self.put(remainder, rest, false, *checked)?;
                }
            }
            Operation::Display { items, newline, to_errors } => {
                let mut text = Vec::new();
                for i in items {
                    match i {
                        Operand::Item(p) => {
                            let bytes = &self.memory[self.range(p)?];
                            text.extend(display(&p.kind, bytes).map_err(|f| not_valid(f, i, bytes))?);
                        }
                        Operand::Figurative(Figurative::All(t)) | Operand::Text(t) => text.extend(t),
                        Operand::Figurative(f) => text.extend(figurative_bytes(f, 1)),
                        Operand::Number(..) => unreachable!("is displayed as it is written"),
                    }
                }
                if *newline {
                    text.push(b'\n');
                }
                let out = if *to_errors { &mut self.errors } else { &mut self.out };
                out.write_all(&text)?;
            }
            Operation::Fill { to, pieces } => {
                let start = self.range(to)?.start;
                for (offset, bytes) in pieces {
                    self.memory[start + offset..start + offset + bytes.len()].copy_from_slice(bytes);
                }
            }
            Operation::String { items, into, pointer } => self.string(items, into, pointer.as_ref())?,
            Operation::Unstring { from, delimiters, into, pointer, tally } => {
                self.unstring(from, delimiters, into, pointer.as_ref(), tally.as_ref())?;
            }
            Operation::Tally { item, phrases } => self.tally(item, phrases)?,
            Operation::Replace { item, phrases } => self.replace(item, phrases)?,
            Operation::Convert { item, from, to, region } => self.convert(item, from, to, region)?,
            Operation::Open { file, mode } => self.open(*file, *mode)?,
            Operation::Close { file } => self.close(*file)?,
            Operation::Read { file, handled } => self.read(*file, *handled)?,
            Operation::Write { file, record, advance, before } => self.write(*file, record, advance.as_ref(), *before)?,
            Operation::Rewrite { file, record } => self.rewrite(*file, record)?,
            Operation::Cancel { programs } => {
                for p in programs {
                    let name = self.name_of_program(p)?;
                    if let Some(id) = self.find(&name)? {
                        self.unload(id)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// With `checked`, a problem with the result is a size error.
    fn arithmetic<T>(&mut self, checked: bool, f: impl FnOnce(&Self) -> Result1<T>) -> Result1<Option<T>> {
        match f(self) {
            Ok(x) => Ok(Some(x)),
            Err(Problem::Fault(Fault::DivisionByZero | Fault::TooLarge)) if checked => {
                self.outcome = Outcome::Failed;
                Ok(None)
            }
            Err(p) => Err(p),
        }
    }

    fn store(&mut self, store: &Store, number: Decimal, checked: bool) -> Result1<()> {
        self.put(&store.to, number, store.rounded, checked)
    }

    fn put(&mut self, to: &Place, number: Decimal, rounded: bool, checked: bool) -> Result1<()> {
        let range = self.range(to)?;
        let bytes = &mut self.memory[range];
        let fits = match &*to.kind {
            Kind::Number(n) => n.put(bytes, number, rounded, checked),
            Kind::Edited(e) => e.put(bytes, number, rounded, checked),
            _ => unreachable!("the target is a number"),
        };
        if !fits {
            self.outcome = Outcome::Failed;
        }
        Ok(())
    }

    // -- values --------------------------------------------------------------

    /// The bytes of a place.
    fn range(&self, place: &Place) -> Result1<Range<usize>> {
        let (start, end) = match place.area {
            Area::Own => (self.current.base, None),
            Area::Parameter(n) => match self.current.parameters.get(n) {
                Some(p) => (p.start, Some(p.end)),
                None => {
                    let name = &self.programs[self.current.program].parameters[n];
                    return Err(Problem::Text(format!("{name} is used, but the program was called without it")));
                }
            },
        };
        let mut address = start + place.address;
        for s in &place.subscripts {
            let n = self.evaluate(&s.value, Decimal::ZERO)?.to_integer();
            let Some(n) = n.filter(|&n| n >= 1 && n <= s.max as i128) else {
                let n = n.map_or("not an integer".to_string(), |n| n.to_string());
                return Err(Problem::Text(format!("a subscript of {} is {n}, and has to be from 1 to {}", place.name, s.max)));
            };
            address += (n as usize - 1) * s.stride;
        }
        let mut size = place.size;
        if let Some(part) = &place.part {
            let all = size as i128;
            let integer = |e: &Expression| Ok::<_, Problem>(self.evaluate(e, Decimal::ZERO)?.to_integer().unwrap_or(0));
            let start = integer(&part.start)?;
            let length = match &part.length {
                Some(l) => integer(l)?,
                None => all - start + 1,
            };
            if start < 1 || length < 1 || start > all || length > all - start + 1 {
                let text = format!("{}({start}:{length}) is not within its {all} characters", place.name);
                return Err(Problem::Text(text));
            }
            address += start as usize - 1;
            size = length as usize;
        }
        if let Some(end) = end.filter(|&end| address + size > end) {
            let text = format!(
                "{} goes up to byte {}, but the program was called with something of {} bytes",
                place.name,
                address + size - start,
                end - start
            );
            return Err(Problem::Text(text));
        }
        Ok(address..address + size)
    }

    /// The bytes of an operand as they are. `length` is for figurative
    /// constants.
    fn characters(&self, operand: &Operand, length: usize) -> Result1<Vec<u8>> {
        Ok(match operand {
            Operand::Item(p) => self.memory[self.range(p)?].to_vec(),
            Operand::Text(t) => t.clone(),
            Operand::Figurative(f) => figurative_bytes(f, length),
            Operand::Number(..) => unreachable!("only those in quotes have characters"),
        })
    }

    fn number(&self, place: &Place) -> Result1<Decimal> {
        let bytes = &self.memory[self.range(place)?];
        match &*place.kind {
            Kind::Number(n) => n.get(bytes).map_err(|_| not_a_number(&place.name, bytes)),
            _ => unreachable!("expressions are made of numbers"),
        }
    }

    /// `value`: for [`Expression::Value`].
    fn evaluate(&self, e: &Expression, value: Decimal) -> Result1<Decimal> {
        Ok(match e {
            Expression::Number(n) => *n,
            Expression::Item(p) => self.number(p)?,
            Expression::Value(_) => value,
            Expression::Negate(e) => self.evaluate(e, value)?.negated(),
            Expression::Binary { operator, left, right, form } => {
                let (a, b) = (self.evaluate(left, value)?, self.evaluate(right, value)?);
                match operator {
                    Operator::Add => a.plus(b, *form)?,
                    Operator::Subtract => a.plus(b.negated(), *form)?,
                    Operator::Multiply => a.times(b, *form)?,
                    Operator::Divide => a.divided_by(b, *form)?,
                }
            }
        })
    }

    fn condition(&self, c: &Condition) -> Result1<bool> {
        Ok(match c {
            Condition::Always(b) => *b,
            Condition::Not(c) => !self.condition(c)?,
            Condition::And(a, b) => self.condition(a)? && self.condition(b)?,
            Condition::Or(a, b) => self.condition(a)? || self.condition(b)?,
            Condition::Numbers(a, relation, b) => {
                let (a, b) = (self.evaluate(a, Decimal::ZERO)?, self.evaluate(b, Decimal::ZERO)?);
                relation.holds(a.compare(b))
            }
            Condition::Texts(a, relation, b) => relation.holds(compare(self.source(a)?, self.source(b)?)?),
            Condition::Class(p, class) => class_test(&p.kind, &self.memory[self.range(p)?], *class),
            Condition::Failed => self.outcome == Outcome::Failed,
            Condition::Succeeded => self.outcome == Outcome::Succeeded,
        })
    }

    fn source<'a>(&'a self, operand: &'a Operand) -> Result1<Source<'a>> {
        Ok(match operand {
            Operand::Item(p) => Source::Item(&p.kind, &self.memory[self.range(p)?]),
            other => constant(other),
        })
    }
}

fn constant(operand: &Operand) -> Source<'_> {
    match operand {
        Operand::Item(_) => unreachable!("not a constant"),
        Operand::Text(t) => Source::Text(t),
        Operand::Number(n, digits) => Source::Literal(*n, *digits),
        Operand::Figurative(f) => Source::Figurative(f),
    }
}

fn not_valid(fault: Fault, operand: &Operand, bytes: &[u8]) -> Problem {
    match operand {
        Operand::Item(p) if fault == Fault::NotNumeric => not_a_number(&p.name, bytes),
        _ => Problem::Fault(fault),
    }
}

fn not_a_number(name: &str, bytes: &[u8]) -> Problem {
    let hex: String = bytes.iter().take(40).map(|b| format!("{b:02X}")).collect();
    Problem::Text(format!("{name} does not have a valid number in it, but X\"{hex}\""))
}
