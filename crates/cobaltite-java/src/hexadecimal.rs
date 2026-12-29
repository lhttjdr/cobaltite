//! COMP-1 and COMP-2 of IBM, and what it computes in floating point: numbers of
//! the class `HexFloat`.
//!
//! All of an expression is computed in that way if something in it is in
//! floating point, or if one of the items which get the result is.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Expression, Given, NumberCall, NumberFunction, Operator, Place, Store};
use cobaltite_runtime::{Arithmetic, Decimal, Float, Floating, Form};

use crate::areas::assigned;
use crate::data::description_of;
use crate::functions::{elementary, signs_of_numval_f};
use crate::numbers::{is_native, largest_stored, of_floating, plain, power, Num, Type, PRIMARY};
use crate::places::{floating_of, number_of};
use crate::rules::has_hexadecimal_floats;
use crate::statements::{contains_division, is_not_zero, Reach};
use crate::syntax::Result;
use crate::texts::quoted;
use crate::Translator;

/// The digits of COMP-1 and of COMP-2 which MOVE takes, and those which
/// DISPLAY shows.
pub(crate) fn digits(f: Floating) -> (u32, u32) {
    if f == Floating::HexadecimalShort { (9, 8) } else { (18, 17) }
}

/// Integers up to this are the same in COMP-1.
const MAX_INTEGER: u128 = 1 << 24;

pub(crate) const ZERO: &str = "HexFloat.ZERO";

/// The constant for an item with these bytes.
pub(crate) fn constant(f: Floating, bytes: &[u8]) -> Option<String> {
    if bytes.iter().all(|b| *b == 0) {
        return Some(ZERO.into());
    }
    let is_it = |n: &Decimal| {
        let mut other = vec![0; bytes.len()];
        f.put(&mut other, &(*n).into()).is_ok() && other == bytes
    };
    let all = Float::of_exact(f.get(bytes).ok()?)?.decimal()?;
    let size = all.value.unsigned_abs().to_string().len() as i32;
    // As few digits as tell it from others.
    let fewer = (1..=size).map(|n| {
        let scale = all.scale - size + n;
        Decimal::new(i128::try_from(all.rescaled(scale, true)).expect("has 18 digits"), scale)
    });
    let method = if f == Floating::HexadecimalShort { "shortOf" } else { "of" };
    Some(match fewer.into_iter().find(is_it) {
        Some(n) => literal(n, method),
        // Its first digits are zero, so that it is no result of anything.
        None if f == Floating::HexadecimalShort => format!("HexFloat.fromComp1({})", quoted(bytes)),
        None => format!("HexFloat.fromComp2({})", quoted(bytes)),
    })
}

fn integer(n: Decimal) -> Option<i64> {
    let n = if n.scale < 0 { n.value.checked_mul(10i128.checked_pow(n.scale.unsigned_abs())?)? } else { n.to_integer()? };
    i64::try_from(n).ok()
}

/// `HexFloat.of("1.5")`
fn literal(n: Decimal, method: &str) -> String {
    match integer(n) {
        Some(0) => ZERO.into(),
        Some(n) => format!("HexFloat.{method}({n}{})", if i32::try_from(n).is_ok() { "" } else { "L" }),
        None if n.scale < 0 => format!("HexFloat.{method}(\"{}E{}\")", n.value, -n.scale),
        None => format!("HexFloat.{method}(\"{}\")", plain(n)),
    }
}

/// A number in fixed point as a `HexFloat`.
fn of_fixed(n: &Num, method: &str) -> String {
    n.literal.map_or_else(|| format!("HexFloat.{method}({})", n.code), |n| literal(n, method))
}

/// Whether a function in it is computed in floating point.
fn has_functions(e: &Expression) -> bool {
    match e {
        Expression::Function(f) => {
            f.computes_float() || f.numbers.iter().any(|n| matches!(n, Given::One(e) if has_functions(e)))
        }
        Expression::Negate(e) => has_functions(e),
        Expression::Binary { left, right, .. } => has_functions(left) || has_functions(right),
        _ => false,
    }
}

/// Whether something in it divides in fixed point, where `HexFloat` does not
/// tell that it was by zero. `is_float`: for what is itself in floating point.
pub(crate) fn divides_in_fixed_point(e: &Expression, is_float: bool) -> bool {
    match e {
        Expression::Function(f) if f.computes_float() => {
            f.numbers.iter().any(|n| matches!(n, Given::One(e) if divides_in_fixed_point(e, true)))
        }
        Expression::Function(_) => contains_division(e),
        Expression::Negate(e) => divides_in_fixed_point(e, is_float),
        Expression::Binary { operator, left, right, .. } => {
            (!is_float && *operator == Operator::Divide && !is_not_zero(right))
                || divides_in_fixed_point(left, is_float)
                || divides_in_fixed_point(right, is_float)
        }
        _ => false,
    }
}

impl<'a> Translator<'a> {
    /// Whether a value for these items is computed in floating point.
    pub fn is_hexadecimal(&self, value: &Expression, stores: &[Store]) -> bool {
        has_hexadecimal_floats(&self.ir.rules) && (value.is_float() || stores.iter().any(|s| s.to.is_float()))
    }

    /// Whether a part of it is, and the rest is not.
    pub fn has_hexadecimal_parts(&self, e: &Expression) -> bool {
        has_hexadecimal_floats(&self.ir.rules) && has_functions(e)
    }

    /// A number which is computed in floating point. The code binds like a
    /// call.
    pub fn hexadecimal(&mut self, e: &Expression) -> Result<String> {
        Ok(match e {
            Expression::Number(n) | Expression::Float(n) => literal(*n, "of"),
            Expression::Item(p) if p.is_float() => self.path(p)?,
            Expression::Item(_) => of_fixed(&self.number(e)?, "of"),
            Expression::Value(_) => self.hexadecimal_value.clone().expect("a value in a target only"),
            Expression::Function(f) if f.computes_float() => self.hexadecimal_function(f)?,
            Expression::Function(f) => of_fixed(&self.number_function(f)?, "of"),
            Expression::Negate(e) => match &**e {
                Expression::Number(n) | Expression::Float(n) => literal(n.negated(), "of"),
                e => format!("{}.negate()", self.hexadecimal(e)?),
            },
            Expression::Binary { operator, left, right, .. } => {
                let method = match operator {
                    Operator::Add => "plus",
                    Operator::Subtract => "minus",
                    Operator::Multiply => "times",
                    Operator::Divide => "dividedBy",
                    Operator::Power if self.is_checked => "checkedPower",
                    Operator::Power => "power",
                };
                let (a, b) = (self.hexadecimal(left)?, self.hexadecimal(right)?);
                format!("{a}.{method}({b})")
            }
        })
    }

    /// The same as a number in fixed point.
    pub fn hexadecimal_number(&mut self, e: &Expression) -> Result<Num> {
        Ok(match e {
            // These have integers as their results.
            Expression::Function(f) if !f.is_float() => match f.function {
                NumberFunction::PlaceOfMaximum | NumberFunction::PlaceOfMinimum => {
                    let (code, count) = self.place_function(f)?;
                    Num::new(code, PRIMARY, Type::Int, count, 0, false)
                }
                NumberFunction::Sign => Num::new(self.place_function(f)?.0, PRIMARY, Type::Int, 1, 0, true),
                _ => {
                    let code = format!("{}.decimal()", self.hexadecimal_function(f)?);
                    Num::new(code, PRIMARY, Type::Big, u128::MAX, 0, true)
                }
            },
            _ => of_floating(format!("{}.decimal()", self.hexadecimal(e)?)),
        })
    }

    fn arguments(&mut self, call: &NumberCall) -> Result<Vec<String>> {
        let one = |n: &Given<Expression>| match n {
            Given::One(e) => self.hexadecimal(e),
            Given::Every(_) => self.no("the subscript ALL"),
        };
        call.numbers.iter().map(one).collect()
    }

    /// The arguments of a function which takes any number of them: separated by commas, or as one
    /// `HexFloat[]` if one has the subscript ALL, in the order in which the interpreter goes through
    /// them. With how many there can be.
    fn all_arguments(&mut self, call: &NumberCall) -> Result<(String, u128)> {
        if !call.numbers.iter().any(|n| matches!(n, Given::Every(_))) {
            return Ok((self.arguments(call)?.join(", "), call.numbers.len() as u128));
        }
        let (mut parts, mut count) = (Vec::new(), 0u128);
        for n in &call.numbers {
            let (code, n) = match n {
                Given::One(e) => (format!("java.util.stream.Stream.of({})", self.hexadecimal(e)?), 1),
                Given::Every(every) => self.every_hexadecimal(every)?,
            };
            parts.push(code);
            count = count.saturating_add(n);
        }
        let joined = parts.into_iter().reduce(|a, b| format!("java.util.stream.Stream.concat({a}, {b})")).expect("at least one");
        Ok((format!("{joined}.toArray(HexFloat[]::new)"), count))
    }

    /// One which gives an `int`. With the largest it can be.
    fn place_function(&mut self, call: &NumberCall) -> Result<(String, u128)> {
        if call.function == NumberFunction::Sign {
            return Ok((format!("{}.signum()", self.arguments(call)?[0]), 1));
        }
        let (all, count) = self.all_arguments(call)?;
        Ok(match call.function {
            NumberFunction::PlaceOfMaximum => (format!("HexFloat.placeOfMaximum({all})"), count),
            _ => (format!("HexFloat.placeOfMinimum({all})"), count),
        })
    }

    fn hexadecimal_function(&mut self, call: &NumberCall) -> Result<String> {
        let of_one = match call.function {
            NumberFunction::Absolute => "abs",
            NumberFunction::Integer => "integer",
            NumberFunction::IntegerPart => "integerPart",
            NumberFunction::FractionPart => "fractionPart",
            NumberFunction::Elementary(e) => elementary(e),
            _ => "",
        };
        if !of_one.is_empty() {
            return Ok(format!("{}.{of_one}()", self.arguments(call)?[0]));
        }
        if let NumberFunction::Position(rule) = call.function {
            let text = self.position_text(rule);
            return Ok(format!("{}.position({text})", self.arguments(call)?[0]));
        }
        let of_all = match call.function {
            NumberFunction::Maximum => "max",
            NumberFunction::Minimum => "min",
            NumberFunction::Sum => "sum",
            NumberFunction::Range => "range",
            NumberFunction::Pi => "pi",
            NumberFunction::Mean => "mean",
            NumberFunction::Median => "median",
            NumberFunction::Midrange => "midrange",
            NumberFunction::Variance => "variance",
            NumberFunction::StandardDeviation => "standardDeviation",
            // These have no subscript ALL for IBM.
            NumberFunction::Annuity | NumberFunction::PresentValue => {
                let method = if call.function == NumberFunction::Annuity { "annuity" } else { "presentValue" };
                return Ok(format!("HexFloat.{method}({})", self.arguments(call)?.join(", ")));
            }
            NumberFunction::Remainder => {
                let all = self.arguments(call)?;
                return Ok(format!("{}.remainder({})", all[0], all[1]));
            }
            NumberFunction::PlaceOfMaximum | NumberFunction::PlaceOfMinimum | NumberFunction::Sign => {
                return Ok(format!("HexFloat.of({})", self.place_function(call)?.0));
            }
            NumberFunction::Random => {
                let seed = match call.numbers.first() {
                    None => String::new(),
                    Some(Given::One(e)) => self.seed(e)?,
                    Some(Given::Every(_)) => return self.no("the subscript ALL"),
                };
                return Ok(format!("HexFloat.of(Functions.random({seed}))"));
            }
            NumberFunction::NumvalFloat { comma } => {
                let comma = self.numval_suffix(comma);
                let text = self.characters(call.text.as_ref().expect("has a text"), 1)?;
                return Ok(format!("HexFloat.numvalF{comma}({}, {})", text.code, signs_of_numval_f(&self.ir.rules)));
            }
            // The number which the text has, made a long floating-point number, as the
            // interpreter does.
            NumberFunction::Numval { comma } => {
                let comma = self.numval_suffix(comma);
                let text = self.characters(call.text.as_ref().expect("has a text"), 1)?;
                let code = match &call.texts[..] {
                    [Given::One(sign)] => {
                        // By the rules of IBM spaces around it are an error, so it is not trimmed.
                        let sign = self.characters(sign, 1)?;
                        format!("Cobol.numvalC{comma}({}, {})", text.code, sign.full)
                    }
                    [] => format!("Cobol.numval{comma}({})", text.code),
                    _ => return self.no("the subscript ALL"),
                };
                return Ok(format!("HexFloat.of({code})"));
            }
            _ => return self.no("this function of a number in floating point"),
        };
        Ok(format!("HexFloat.{of_all}({})", self.all_arguments(call)?.0))
    }

    /// The argument of RANDOM. Like the others it is in floating point, which can be
    /// another number if it has many digits.
    fn seed(&mut self, e: &Expression) -> Result<String> {
        // Anything else is computed in floating point.
        if !e.is_float() && matches!(e, Expression::Number(_) | Expression::Item(_)) {
            let n = self.number(e)?;
            if n.scale == 0 && n.max < 1 << 52 {
                return Ok(n.argument());
            }
        }
        Ok(format!("{}.decimal()", self.hexadecimal(e)?))
    }

    /// What MOVE puts into a COMP-1 or COMP-2 item.
    pub fn moved_hexadecimal(&mut self, e: &Expression, to: &Place) -> Result<String> {
        let is_short = floating_of(to) == Some(Floating::HexadecimalShort);
        if let Expression::Item(p) = e {
            if p.is_float() {
                return Ok(format!("{}.{}()", self.path(p)?, if is_short { "toShort" } else { "toLong" }));
            }
        }
        // Other than a result it is only rounded once.
        let method = if is_short && !self.is_short(e)? { "shortOf" } else { "of" };
        Ok(match e {
            Expression::Number(n) | Expression::Float(n) => literal(*n, method),
            _ => of_fixed(&self.number(e)?, method),
        })
    }

    /// Whether it is certainly the same number in COMP-1.
    fn is_short(&mut self, e: &Expression) -> Result<bool> {
        Ok(match e {
            Expression::Number(n) | Expression::Float(n) => integer(*n).is_some_and(|n| n.unsigned_abs() as u128 <= MAX_INTEGER),
            Expression::Item(p) if !p.is_float() => {
                let n = self.number(e)?;
                n.scale == 0 && n.max <= MAX_INTEGER
            }
            _ => false,
        })
    }

    /// What a number in fixed point gets of a COMP-1 or COMP-2 item by MOVE.
    pub fn moved_from_hexadecimal(&mut self, from: &Place) -> Result<Num> {
        let (digits, _) = digits(floating_of(from).expect("is in floating point"));
        Ok(of_floating(format!("{}.decimal({digits})", self.path(from)?)))
    }

    /// The value as it is stored. It is always rounded.
    fn hexadecimal_result(&mut self, e: &Expression, to: &Place) -> Result<String> {
        let is_short = floating_of(to) == Some(Floating::HexadecimalShort);
        if matches!(e, Expression::Item(p) if p.is_float()) {
            // Its bytes can be others for the same number.
            return self.moved_hexadecimal(e, to);
        }
        let code = self.hexadecimal(e)?;
        Ok(if is_short && !self.is_short(e)? { format!("{code}.toShort()") } else { code })
    }

    /// The statement which stores a result.
    pub fn store_hexadecimal(&mut self, e: &Expression, to: &Place) -> Result<String> {
        if to.is_float() {
            let code = self.hexadecimal_result(e, to)?;
            return Ok(assigned(&self.path(to)?, &code));
        }
        let value = self.hexadecimal_number(e)?;
        self.store_rounded(value, to)
    }

    /// The statement which stores a number in fixed point, also in an edited
    /// item.
    pub fn store_rounded(&mut self, value: Num, to: &Place) -> Result<String> {
        let target = self.path(to)?;
        if number_of(to).is_some() {
            return Ok(assigned(&target, &self.stored(value, to, true)?));
        }
        let value = self.rounded_for_edited(value, to);
        Ok(assigned(&target, &self.edited(value, to)))
    }

    fn rounded_for_edited(&self, value: Num, to: &Place) -> Num {
        let scale = self.program.items[description_of(self.program, to.item.expect("an edited item"))].picture.as_ref().map_or(0, |p| p.scale);
        match u32::try_from(scale) {
            Ok(scale) => value.with_scale(scale, true),
            // With P in its picture.
            Err(_) => Num::new(
                format!("{}.setScale({scale}, RoundingMode.HALF_UP).setScale(0)", value.big()),
                PRIMARY,
                Type::Big,
                u128::MAX,
                0,
                true,
            ),
        }
    }

    /// Evaluates the value, and sets the targets in turn.
    pub fn compute_hexadecimal(&mut self, value: &'a Expression, stores: &'a [Store]) -> Result<()> {
        let value = self.shared_hexadecimal(value, stores)?;
        for (n, s) in stores.iter().enumerate() {
            self.shares_late(n)?;
            let code = self.store_hexadecimal(s.with.as_ref().unwrap_or(&value), &s.to)?;
            self.method.line(code + ";");
        }
        Ok(())
    }

    /// What the stores get: a variable if there are several.
    fn shared_hexadecimal(&mut self, value: &Expression, stores: &[Store]) -> Result<Expression> {
        if let [Store { with: None, .. }] = stores {
            return Ok(value.clone());
        }
        let mut code = self.hexadecimal(value)?;
        if stores.len() > 1 {
            // The bytes of an item can be others for the same number.
            let more = if matches!(value, Expression::Item(p) if p.is_float()) { ".toLong()" } else { "" };
            let name = self.method.names.add("value");
            self.method.line(format!("HexFloat {name} = {code}{more};"));
            code = name;
        }
        self.hexadecimal_value = Some(code);
        Ok(Expression::Value(Form { integer: 0, decimals: 0 }))
    }

    /// With ON SIZE ERROR: what cannot be computed, or has no room, is not
    /// stored.
    pub fn compute_hexadecimal_checked(
        &mut self,
        value: &'a Expression,
        stores: &'a [Store],
        failed: Option<&Rc<Tree>>,
        succeeded: Option<&Rc<Tree>>,
    ) -> Result<Reach> {
        if std::iter::once(value).chain(stores.iter().filter_map(|s| s.with.as_ref())).any(|e| divides_in_fixed_point(e, true)) {
            return self.no("a division in fixed point in a FUNCTION, with ON SIZE ERROR for floating point");
        }
        let flag = self.method.names.add("sizeError");
        self.method.line(format!("boolean {flag} = false;"));
        self.is_checked = true;
        let done = self.attempt(&flag, |t| {
            let value = t.shared_hexadecimal(value, stores)?;
            for (n, s) in stores.iter().enumerate() {
                t.shares_late(n)?;
                let e = s.with.as_ref().unwrap_or(&value);
                if stores.len() > 1 {
                    // The others are stored in any case.
                    t.attempt(&flag, |t| t.store_hexadecimal_checked(e, &s.to, &flag))?;
                } else {
                    t.store_hexadecimal_checked(e, &s.to, &flag)?;
                }
            }
            Ok(())
        });
        self.is_checked = false;
        done?;
        self.branch(&flag, &format!("!{flag}"), failed, succeeded)
    }

    /// Writes a block which sets the flag if there is a size error in it.
    pub fn attempt(&mut self, flag: &str, f: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        self.method.open("try");
        let result = f(self);
        let name = self.method.names.clone().add("e");
        let class = if self.keeps_digits() { "Functions.DivisionByZero" } else { "HexFloat.SizeError" };
        self.method.close(&format!(" catch ({class} {name}) {{"));
        self.method.indent += 1;
        self.method.line(format!("{flag} = true;"));
        self.method.close("");
        result
    }

    fn store_hexadecimal_checked(&mut self, e: &Expression, to: &Place, flag: &str) -> Result<()> {
        if to.is_float() {
            let code = self.store_hexadecimal(e, to)?;
            self.method.line(code + ";");
            return Ok(());
        }
        let value = self.hexadecimal_number(e)?;
        let (value, digits) = match number_of(to) {
            Some(n) => {
                self.type_of(to)?;
                (value.with_scale(n.scale as u32, true), n.digits as i32 - n.scale)
            }
            None => {
                let picture = self.program.items[description_of(self.program, to.item.expect("an edited item"))].picture.as_ref();
                let digits = picture.map_or(0, |p| p.digits as i32 - p.scale);
                (self.rounded_for_edited(value, to), digits)
            }
        };
        let name = self.method.names.add("result");
        self.method.line(format!("{} {name} = {};", value.kind.name(), value.code));
        let mut result = Num::new(name, PRIMARY, value.kind, value.max, value.scale, value.can_be_negative);
        let test = match number_of(to).filter(is_native) {
            Some(n) => format!("Cobol.fitsBytes({}, {}, {}, {})", result.big(), n.scale, to.size, n.signed),
            None => format!("Cobol.fits({}, {digits})", result.code),
        };
        if let Some(n) = number_of(to) {
            let fitting = largest_stored(&n, self.type_of(to)?.2) / power(n.scale as u32 - value.scale);
            result = Num::new(result.code, PRIMARY, value.kind, value.max.min(fitting), value.scale, value.can_be_negative);
        }
        let code = match number_of(to) {
            Some(_) => assigned(&self.path(to)?, &self.stored(result, to, false)?),
            None => assigned(&self.path(to)?, &self.edited(result, to)),
        };
        self.method.open(&format!("if ({test})"));
        self.method.line(code + ";");
        self.method.close(" else {");
        self.method.indent += 1;
        self.method.line(format!("{flag} = true;"));
        self.method.close("");
        Ok(())
    }
}
