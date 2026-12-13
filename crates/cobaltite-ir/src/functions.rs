//! Intrinsic functions, and ACCEPT.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::Repr;

use crate::lower::Lowerer;
use crate::operands::{as_number, has_floating, shape, Value};
use crate::statements::{check_move, part};
use crate::syntax::{error, nodes, only, parts, text_of, unsupported, upper, Result};
use crate::*;

type Word = crate::syntax::Part;

/// The function which an identifier is, if it is one.
fn function_in(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut node = node.clone();
    while matches!(node.name(), Some("identifier" | "conditionName")) {
        node = only(&node).ok()?;
    }
    Some(node).filter(|n| n.is_node_named("identifier_format1"))
}

impl Lowerer<'_> {
    pub fn function_value(&self, node: &Rc<Tree>) -> Option<Result<Value>> {
        function_in(node).map(|f| self.function(&f))
    }

    fn function(&self, node: &Rc<Tree>) -> Result<Value> {
        let (mut name, mut arguments, mut side) = (String::new(), Vec::new(), None);
        for p in parts(&*part(node, "function")?) {
            match p {
                Word::Node(n) if n.is_node_named("functionName") => name = upper(&n),
                Word::Node(n) if n.is_node_named("argument") => arguments.push(only(&n)?),
                Word::Word(w) if matches!(w.as_str(), "FUNCTION" | "(" | ")") => {}
                Word::Word(w) if matches!(w.as_str(), "LEADING" | "TRAILING") => side = Some(w),
                _ => return unsupported(node),
            }
        }
        let count = |n: usize| {
            if arguments.len() == n { Ok(()) } else { error(node, format!("{name} needs {n} arguments")) }
        };
        let text = |function: TextFunction| -> Result<Value> {
            count((function != TextFunction::CurrentDate) as usize)?;
            let argument = arguments.first().map(|a| self.characters(a)).transpose()?;
            let part = node.child_named("referenceModifier").map(|m| self.modifier(&m)).transpose()?;
            Ok(Value::Operand(Operand::Function(Box::new(TextCall { function, argument, part }))))
        };
        match (name.as_str(), side.as_deref()) {
            ("CURRENT-DATE", None) => return text(TextFunction::CurrentDate),
            ("UPPER-CASE", None) => return text(TextFunction::UpperCase),
            ("LOWER-CASE", None) => return text(TextFunction::LowerCase),
            ("REVERSE", None) => return text(TextFunction::Reverse),
            ("TRIM", side) => return text(TextFunction::Trim { start: side != Some("TRAILING"), end: side != Some("LEADING") }),
            _ => {}
        }
        if side.is_some() || node.has_child("referenceModifier") {
            return unsupported(node);
        }
        // Those with characters.
        if matches!(name.as_str(), "LENGTH" | "BYTE-LENGTH" | "ORD" | "NUMVAL" | "NUMVAL-C") {
            count(1)?;
            let operand = match name.as_str() {
                "LENGTH" | "BYTE-LENGTH" => self.operand(&arguments[0])?,
                _ => self.characters(&arguments[0])?,
            };
            let form = |integer, decimals| Form { integer, decimals };
            let (function, form) = match name.as_str() {
                "LENGTH" | "BYTE-LENGTH" => {
                    return Ok(match self.length(operand, node)? {
                        Expression::Number(n) if self.rules.length_digits.is_none() => self.known_length(n),
                        e => Value::Expression(e),
                    });
                }
                "ORD" => (NumberFunction::Ord, form(3, 0)),
                // What it can have at most.
                _ => {
                    if self.program.pictures.decimal_point_is_comma {
                        return unsupported(node);
                    }
                    (NumberFunction::Numval { with_currency: name == "NUMVAL-C" }, form(18, 12))
                }
            };
            let call = NumberCall { function, text: Some(operand), numbers: Vec::new(), form };
            return Ok(Value::Expression(Expression::Function(Box::new(call))));
        }
        let mut numbers = Vec::new();
        let mut forms = Vec::new();
        for a in &arguments {
            let mut e = as_number(self.value(a)?, a)?;
            if has_floating(&e) {
                return error(a, format!("not supported: a function of {}, which is in floating point", upper(a)));
            }
            let wanted = crate::operands::decimals(&e);
            forms.push(shape(&mut e, wanted));
            numbers.push(e);
        }
        let is_integer = forms.iter().all(|f| f.decimals == 0);
        let integers = |n: usize| {
            count(n)?;
            if is_integer { Ok(()) } else { error(node, format!("{name} needs integers")) }
        };
        let widest = Form {
            integer: forms.iter().map(|f| f.integer).max().unwrap_or(0),
            decimals: forms.iter().map(|f| f.decimals).max().unwrap_or(0),
        };
        let sum = forms.iter().copied().reduce(|a, b| Form::of_sum(a, b, widest.decimals)).unwrap_or(widest);
        let digits = |integer| Form { integer, decimals: 0 };
        let some = || if numbers.is_empty() { count(1) } else { Ok(()) };
        let (function, form) = match name.as_str() {
            "ABS" => (NumberFunction::Absolute, count(1).map(|_| widest)?),
            "INTEGER" => (NumberFunction::Integer, count(1).map(|_| digits(widest.integer + 1))?),
            "INTEGER-PART" => (NumberFunction::IntegerPart, count(1).map(|_| digits(widest.integer))?),
            "MOD" => (NumberFunction::Modulo, integers(2).map(|_| widest)?),
            "REM" => (NumberFunction::Remainder, count(2).map(|_| widest)?),
            "MAX" => (NumberFunction::Maximum, some().map(|_| widest)?),
            "MIN" => (NumberFunction::Minimum, some().map(|_| widest)?),
            "SUM" => (NumberFunction::Sum, some().map(|_| sum)?),
            "RANGE" => (NumberFunction::Range, some().map(|_| Form { integer: widest.integer + 1, ..widest })?),
            "ORD-MAX" => (NumberFunction::PlaceOfMaximum, some().map(|_| digits(9))?),
            "ORD-MIN" => (NumberFunction::PlaceOfMinimum, some().map(|_| digits(9))?),
            "FACTORIAL" => (NumberFunction::Factorial, integers(1).map(|_| digits(30))?),
            "INTEGER-OF-DATE" => (NumberFunction::IntegerOfDate, integers(1).map(|_| digits(7))?),
            "DATE-OF-INTEGER" => (NumberFunction::DateOfInteger, integers(1).map(|_| digits(8))?),
            "INTEGER-OF-DAY" => (NumberFunction::IntegerOfDay, integers(1).map(|_| digits(7))?),
            "DAY-OF-INTEGER" => (NumberFunction::DayOfInteger, integers(1).map(|_| digits(7))?),
            _ => return unsupported(node),
        };
        Ok(Value::Expression(Expression::Function(Box::new(NumberCall { function, text: None, numbers, form }))))
    }

    /// The bytes of something, known now if it always has as many.
    fn length(&self, of: Operand, node: &Tree) -> Result<Expression> {
        let known = match &of {
            Operand::Item(p) if p.part.is_none() && p.cut.is_none() => p.size,
            Operand::Text(t) => t.len(),
            Operand::Item(_) | Operand::Function(_) => {
                let form = Form { integer: 9, decimals: 0 };
                let call = NumberCall { function: NumberFunction::Length, text: Some(of), numbers: Vec::new(), form };
                return Ok(Expression::Function(Box::new(call)));
            }
            Operand::Number(..) | Operand::Figurative(_) => return unsupported(node),
        };
        Ok(Expression::Number(Decimal::new(known as i128, 0)))
    }

    fn known_length(&self, n: Decimal) -> Value {
        let digits = self.rules.length_digits.unwrap_or(n.value.to_string().len() as u32);
        Value::Operand(Operand::Number(n, digits))
    }

    /// `LENGTH OF X`, which the grammar takes for a literal or an integer.
    pub fn length_of(&self, literal: &Rc<Tree>) -> Option<Result<Value>> {
        let itself = || Some(literal.clone()).filter(|n| n.is_node_named("lengthOf"));
        let of = itself().or_else(|| literal.descendant(&["literalValue", "numericLiteral"])).or_else(|| literal.child_named("numericLiteral"))?;
        let item = of.child_named("identifier")?;
        if !upper(&of).starts_with("LENGTH OF ") {
            return Some(unsupported(literal));
        }
        let length = self.operand(&item).and_then(|o| self.length(o, literal));
        Some(length.map(|e| match e {
            Expression::Number(n) => self.known_length(n),
            e => Value::Expression(e),
        }))
    }

    // -- ACCEPT --------------------------------------------------------------

    pub fn accept(&mut self, s: &Rc<Tree>) -> Result<()> {
        let phrase = match nodes(s).as_slice() {
            [p] => p.clone(),
            [p, end] if end.is_node_named("end") => p.clone(),
            _ => return unsupported(s),
        };
        let inner = nodes(&phrase);
        let Some(target) = inner.first() else { return unsupported(s) };
        let from = match (phrase.name().unwrap_or_default(), inner.get(1)) {
            ("acceptScreenFormat", None) if upper(&phrase) == upper(target) => Input::Line,
            ("acceptFromMnemonic", Some(name)) if inner.len() == 2 => match upper(name).as_str() {
                "SYSIN" | "SYSIPT" | "CONSOLE" => Input::Line,
                _ => return unsupported(s),
            },
            ("acceptFromDate", None) => {
                let words = parts(&phrase).into_iter().filter_map(|p| if let Word::Word(w) = p { Some(w) } else { None });
                match words.collect::<Vec<_>>().join(" ").as_str() {
                    "FROM DATE" => Input::Date,
                    "FROM DATE YYYYMMDD" => Input::LongDate,
                    "FROM DAY" => Input::Day,
                    "FROM DAY YYYYDDD" => Input::LongDay,
                    "FROM DAY-OF-WEEK" => Input::DayOfWeek,
                    "FROM TIME" => Input::Time,
                    _ => return unsupported(s),
                }
            }
            _ => return unsupported(s),
        };
        let to = self.changed(target)?;
        match &*to.kind {
            // A line is put into it as it is.
            Kind::Number(_) if from == Input::Line && self.rules.accepts_numbers => {}
            Kind::Number(n) if from == Input::Line && !matches!(n.repr, Repr::Zoned(_)) => {
                return error(s, format!("{} has to have USAGE DISPLAY here", to.name));
            }
            Kind::Floating(_) if from == Input::Line => {
                return error(s, format!("not supported: ACCEPT for {}, which is in floating point", to.name));
            }
            kind => check_move(&Operand::Number(Decimal::ZERO, 1), &to.name, kind, target)?,
        }
        self.add(Operation::Accept { to, from }, s);
        Ok(())
    }

    /// What DISPLAY shows of a literal.
    pub fn shown_literal(&self, node: &Rc<Tree>) -> Result<Operand> {
        Ok(match self.value(node)? {
            Value::Operand(Operand::Number(n, digits)) if self.length_of(node).is_some() => {
                Operand::Text(format!("{:0width$}", n.value, width = digits as usize).into_bytes())
            }
            // As it is written.
            Value::Operand(Operand::Number(..)) => Operand::Text(text_of(node).into_bytes()),
            Value::Operand(o) => o,
            Value::Expression(_) => return unsupported(node),
        })
    }
}
