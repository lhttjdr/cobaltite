//! Executes the intermediate representation of `koopa-ir` directly.
//!
//! This is the reference for what programs do: compiled code has to give the
//! same results. Subscripts and reference modification are always checked,
//! and so are numbers when they are used.

use std::fmt;
use std::io::{self, Write};

use koopa_ir::{
    BlockId, Condition, End, Expression, Operand, Operation, Operator, Place, Position, ProcedureId, Program, Store,
};
use koopa_runtime::{class_test, compare, display, figurative_bytes, move_to, Decimal, Fault, Figurative, Form, Kind, Source};

/// Why a program did not come to its end.
#[derive(Debug)]
pub enum Failure {
    /// Something which the program did wrong.
    Program { position: Position, text: String },
    /// What it displays could not be written.
    Output(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Failure::Program { position, text } => write!(f, "{}:{}: {text}", position.line, position.column),
            Failure::Output(e) => write!(f, "{e}"),
        }
    }
}

/// Executes a program. Gives its RETURN-CODE.
pub fn run(program: &Program, out: &mut dyn Write, errors: &mut dyn Write) -> Result<i32, Failure> {
    Machine { program, memory: program.memory.clone(), performs: Vec::new(), size_error: false, out, errors }.run()
}

/// A PERFORM which has not come back yet.
struct Performed {
    /// The block it is at the end of.
    by: BlockId,
    last: ProcedureId,
    then: BlockId,
}

struct Machine<'a> {
    program: &'a Program,
    memory: Vec<u8>,
    performs: Vec<Performed>,
    size_error: bool,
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
    fn at(self, position: &Position) -> Failure {
        let text = match self {
            Problem::Output(e) => return Failure::Output(e),
            Problem::Text(text) => text,
            Problem::Fault(f) => f.to_string(),
        };
        Failure::Program { position: position.clone(), text }
    }
}

impl Machine<'_> {
    fn run(mut self) -> Result<i32, Failure> {
        let mut at = self.program.entry;
        loop {
            let block = &self.program.blocks[at];
            for (operation, position) in &block.operations {
                self.operation(operation).map_err(|p| p.at(position))?;
            }
            match self.next(at, &block.end).map_err(|p| p.at(&block.end_position))? {
                Some(next) => at = next,
                None => break,
            }
        }
        self.out.flush().and_then(|_| self.errors.flush()).map_err(Failure::Output)?;
        let code = self.number(&self.program.return_code).map_err(|p| p.at(&Position::default()))?;
        Ok(code.value as i32)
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
                if let Some(i) = self.performs.iter().position(|p| p.by == at) {
                    self.performs.truncate(i);
                }
                self.performs.push(Performed { by: at, last, then });
                first
            }
            End::Return { procedure, next } => match self.performs.pop_if(|p| p.last == procedure) {
                Some(p) => p.then,
                None => next,
            },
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
                self.size_error = false;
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
                self.size_error = false;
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
                if !self.size_error {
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
        }
        Ok(())
    }

    /// With `checked`, a problem with the result is a size error.
    fn arithmetic<T>(&mut self, checked: bool, f: impl FnOnce(&Self) -> Result1<T>) -> Result1<Option<T>> {
        match f(self) {
            Ok(x) => Ok(Some(x)),
            Err(Problem::Fault(Fault::DivisionByZero | Fault::TooLarge)) if checked => {
                self.size_error = true;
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
        self.size_error |= !fits;
        Ok(())
    }

    // -- values --------------------------------------------------------------

    /// The bytes of a place.
    fn range(&self, place: &Place) -> Result1<std::ops::Range<usize>> {
        let mut address = place.address;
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
        Ok(address..address + size)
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
            Condition::SizeError => self.size_error,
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
