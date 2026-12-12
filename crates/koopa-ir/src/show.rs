//! The program as text, to see what was made of it.

use std::fmt::{Display, Formatter, Result};

use koopa_runtime::{Decimal, Figurative, Kind};

use crate::*;

impl Display for Program {
    fn fmt(&self, f: &mut Formatter) -> Result {
        writeln!(f, "PROGRAM {}  ({} bytes of data)", self.name, self.memory.len())?;
        for (i, b) in self.blocks.iter().enumerate() {
            writeln!(f, "{i}:")?;
            for (o, _) in &b.operations {
                writeln!(f, "    {o}")?;
            }
            match &b.end {
                End::Perform { first, last, then } => {
                    writeln!(f, "    perform {first} to the end of {}, then {then}", self.procedures[*last])?
                }
                End::Return { procedure, next } => {
                    writeln!(f, "    return from {}, or go to {next}", self.procedures[*procedure])?
                }
                end => writeln!(f, "    {end}")?,
            }
        }
        Ok(())
    }
}

fn list<T: Display>(f: &mut Formatter, items: &[T]) -> Result {
    for (i, x) in items.iter().enumerate() {
        write!(f, "{}{x}", if i == 0 { "" } else { ", " })?;
    }
    Ok(())
}

impl Display for Operation {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Operation::Move { from, to } => {
                list(f, to)?;
                write!(f, " := {from}")
            }
            Operation::Compute { value, stores, checked } => {
                let check = if *checked { " checked" } else { "" };
                match stores.as_slice() {
                    [one] if one.with.is_none() => write!(f, "{one} ={check} {value}"),
                    all => {
                        write!(f, "value ={check} {value}; ")?;
                        list(f, all)
                    }
                }
            }
            Operation::Divide { dividend, divisor, quotient, remainder, checked } => {
                let check = if *checked { " checked" } else { "" };
                write!(f, "{quotient}, {remainder} ={check} {dividend} divmod {divisor}")
            }
            Operation::Display { items, newline, to_errors } => {
                write!(f, "display{}{} ", if *to_errors { " error" } else { "" }, if *newline { "" } else { " part" })?;
                list(f, items)
            }
        }
    }
}

impl Display for Store {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}{}", self.to, if self.rounded { " rounded" } else { "" })?;
        match &self.with {
            Some(e) => write!(f, " = {e}"),
            None => Ok(()),
        }
    }
}

impl Display for End {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            End::Jump(b) => write!(f, "go to {b}"),
            End::Branch { condition, yes, no } => write!(f, "if {condition} go to {yes}, else {no}"),
            End::Switch { on, targets, otherwise } => {
                write!(f, "switch {on} to ")?;
                list(f, targets)?;
                write!(f, "; else {otherwise}")
            }
            End::Perform { first, last, then } => write!(f, "perform {first} to the end of #{last}, then {then}"),
            End::Return { procedure, next } => write!(f, "return from #{procedure}, or go to {next}"),
            End::Stop => write!(f, "stop"),
        }
    }
}

impl Display for Operand {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Operand::Item(p) => write!(f, "{p}"),
            Operand::Text(t) => write!(f, "{:?}", String::from_utf8_lossy(t)),
            Operand::Number(n, _) => write!(f, "{}", number(*n)),
            Operand::Figurative(Figurative::All(t)) => write!(f, "all {:?}", String::from_utf8_lossy(t)),
            Operand::Figurative(x) => write!(f, "{}", format!("{x:?}").to_lowercase()),
        }
    }
}

fn number(n: Decimal) -> String {
    match n.scale {
        0 => n.value.to_string(),
        s => format!("{}e{}", n.value, -s),
    }
}

/// With the address and the length, and `#` if it is a number.
impl Display for Place {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}", self.name)?;
        if !self.subscripts.is_empty() {
            write!(f, "(")?;
            for (i, s) in self.subscripts.iter().enumerate() {
                write!(f, "{}{}", if i == 0 { "" } else { ", " }, s.value)?;
            }
            write!(f, ")")?;
        }
        if let Some(p) = &self.part {
            write!(f, "({}:", p.start)?;
            if let Some(l) = &p.length {
                write!(f, "{l}")?;
            }
            write!(f, ")")?;
        }
        write!(f, "{}{}+{}", if matches!(&*self.kind, Kind::Number(_)) { "#" } else { "@" }, self.address, self.size)
    }
}

impl Display for Expression {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Expression::Number(n) => write!(f, "{}", number(*n)),
            Expression::Item(p) => write!(f, "{p}"),
            Expression::Value(_) => write!(f, "value"),
            Expression::Negate(e) => write!(f, "-{e}"),
            Expression::Binary { operator, left, right, form } => {
                let o = match operator {
                    Operator::Add => '+',
                    Operator::Subtract => '-',
                    Operator::Multiply => '*',
                    Operator::Divide => '/',
                };
                write!(f, "({left} {o}[{}.{}] {right})", form.integer, form.decimals)
            }
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Condition::Always(b) => write!(f, "{b}"),
            Condition::Not(c) => write!(f, "not {c}"),
            Condition::And(a, b) => write!(f, "({a} and {b})"),
            Condition::Or(a, b) => write!(f, "({a} or {b})"),
            Condition::Numbers(a, r, b) => write!(f, "{a} {r} {b}"),
            Condition::Texts(a, r, b) => write!(f, "text {a} {r} {b}"),
            Condition::Class(p, c) => write!(f, "{p} is {c:?}"),
            Condition::SizeError => write!(f, "size error"),
        }
    }
}

impl Display for Relation {
    fn fmt(&self, f: &mut Formatter) -> Result {
        f.write_str(match self {
            Relation::Less => "<",
            Relation::LessOrEqual => "<=",
            Relation::Equal => "=",
            Relation::NotEqual => "<>",
            Relation::GreaterOrEqual => ">=",
            Relation::Greater => ">",
        })
    }
}
