//! Arithmetic of binary integers in the code itself, instead of calls of the runtime: only where
//! it is the same as what the runtime does, which is found when compiling. The values are
//! integers of 128 bits; each expression has bounds, found from the bytes of its items, and it
//! is only done where these show that no result can be too large for what the runtime computes
//! with. Then nothing can fail, and there is nothing which the runtime would keep.
//!
//! Not done for any program of the run unit if one of them follows undefined bytes (the runtime
//! forgets the marks of what it stores) or has USE FOR DEBUGGING, nor with `COBALTITE_NO_INLINE`,
//! with which the tests compare it.

use cobaltite_ir::arithmetic::{self, Evaluated, Numbers, Ordered};
use cobaltite_ir::{End, Expression, Operator, Place, Program, Relation, Store};
use cobaltite_runtime::{Kind, Number, Repr};

use super::Gen;

/// The functions which this uses.
pub(super) const DECLARATIONS: &str = "\
declare i64 @llvm.bswap.i64(i64)
declare void @cbl_bad_occurrence(ptr, i64, i64, i64, i32) noreturn
";

/// No value of 128 bits gets as far as this: as the runtime's decimals, which have 38 digits.
const LIMIT: i128 = 10i128.pow(38);

/// The least and the greatest value of an expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bounds {
    least: i128,
    most: i128,
}

impl Bounds {
    fn of(a: i128, b: i128) -> Option<Bounds> {
        let (least, most) = (a.min(b), a.max(b));
        (least > -LIMIT && most < LIMIT).then_some(Bounds { least, most })
    }

    /// The greatest value without its sign.
    fn largest(self) -> i128 {
        self.least.abs().max(self.most.abs())
    }

    fn sum(self, other: Bounds) -> Option<Bounds> {
        Bounds::of(self.least.checked_add(other.least)?, self.most.checked_add(other.most)?)
    }

    fn opposite(self) -> Bounds {
        Bounds { least: -self.most, most: -self.least }
    }

    fn product(self, other: Bounds) -> Option<Bounds> {
        let all = [self.least.checked_mul(other.least)?, self.least.checked_mul(other.most)?, self.most.checked_mul(other.least)?, self.most.checked_mul(other.most)?];
        Bounds::of(*all.iter().min()?, *all.iter().max()?)
    }
}

/// Whether the arithmetic of these programs can be in the code: see above.
pub(super) fn inlines(programs: &[Program]) -> bool {
    let debugs = |p: &Program| p.blocks.iter().any(|b| matches!(b.end, End::Debug { .. }));
    std::env::var_os("COBALTITE_NO_INLINE").is_none() && !programs.iter().any(|p| cobaltite_ir::undefined::has_tracked(p) || debugs(p))
}

/// An item which is a binary integer: its description, if the code can read and write it.
fn binary(p: &Place) -> Option<Number> {
    let Kind::Number(n) = &*p.kind else { return None };
    let is_binary = matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. });
    let is_plain = p.part.is_none() && p.cut.is_none() && p.slides.is_none();
    (is_binary && is_plain && n.scale == 0 && (1..=8).contains(&p.size)).then_some(*n)
}

fn is_big_endian(n: &Number) -> bool {
    matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { is_little: false } | Repr::Integer { is_little: false } | Repr::Wrapped { is_little: false })
}

/// The values which an item can have, as the runtime reads it: all which fit its bytes.
fn item_bounds(n: &Number, size: usize) -> Bounds {
    let bits = 8 * size as u32;
    if n.signed {
        Bounds { least: -(1i128 << (bits - 1)), most: (1i128 << (bits - 1)) - 1 }
    } else {
        Bounds { least: 0, most: (1i128 << bits) - 1 }
    }
}

/// The bounds of an expression, computed with `numbers` as the runtime does, if the code can
/// compute it as the runtime would; `value` is that of [`Expression::Value`].
fn bounds(e: &Expression, numbers: Numbers, value: Option<Bounds>) -> Option<Bounds> {
    match e {
        Expression::Number(d) if d.scale == 0 => Bounds::of(d.value, d.value),
        Expression::Item(p) => binary(p).map(|n| item_bounds(&n, p.size)),
        Expression::Value(_) => value,
        Expression::Negate(e) => bounds(e, numbers, value).map(Bounds::opposite),
        Expression::Binary { operator, left, right, form } => {
            let (a, b) = (bounds(left, numbers, value)?, bounds(right, numbers, value)?);
            let result = match operator {
                Operator::Add => a.sum(b)?,
                Operator::Subtract => a.sum(b.opposite())?,
                Operator::Multiply => a.product(b)?,
                Operator::Divide | Operator::Power => return None,
            };
            // Decimals have at most the digits of the form, or else they are too large.
            let fits = match numbers {
                Numbers::Decimal => result.largest() < 10i128.pow(form.integer.min(38)),
                Numbers::Exact | Numbers::Forty => true,
                Numbers::Float => false,
            };
            fits.then_some(result)
        }
        _ => None,
    }
}

/// The bounds of an expression where the runtime evaluates it as a decimal, as a subscript.
fn evaluated_bounds(rules: &cobaltite_ir::Rules, e: &Expression) -> Option<Bounds> {
    match arithmetic::evaluated_with(rules, e) {
        Evaluated::Literal | Evaluated::Item => bounds(e, Numbers::Decimal, None),
        Evaluated::With(Numbers::Float) => None,
        Evaluated::With(n) => bounds(e, n, None),
    }
}

impl Gen<'_> {
    /// Whether this can be in the code here: not where the runtime computes and may have had a
    /// fault, after which it skips what follows, also subscripts.
    fn may_inline(&self) -> bool {
        self.inlines && !self.in_arithmetic
    }

    /// The value of an item which is [`binary`], as an `i128`.
    fn load_binary(&mut self, p: &Place, n: &Number) -> String {
        let a = self.place(p);
        let bits = 8 * p.size;
        let raw = self.value();
        self.line(format!("{raw} = load i{bits}, ptr {}, align 1", a.ptr));
        let raw = if is_big_endian(n) && p.size > 1 { self.swapped(&raw, bits) } else { raw };
        let v = self.value();
        let extend = if n.signed { "sext" } else { "zext" };
        self.line(format!("{v} = {extend} i{bits} {raw} to i128"));
        v
    }

    /// The bytes of an integer of `bits` in the other order.
    fn swapped(&mut self, v: &str, bits: usize) -> String {
        if bits == 64 {
            let swapped = self.value();
            self.line(format!("{swapped} = call i64 @llvm.bswap.i64(i64 {v})"));
            return swapped;
        }
        let (wide, shifted, swapped, back) = (self.value(), self.value(), self.value(), self.value());
        self.line(format!("{wide} = zext i{bits} {v} to i64"));
        self.line(format!("{shifted} = shl i64 {wide}, {}", 64 - bits));
        self.line(format!("{swapped} = call i64 @llvm.bswap.i64(i64 {shifted})"));
        self.line(format!("{back} = trunc i64 {swapped} to i{bits}"));
        back
    }

    /// Puts a value with these bounds into an item which is [`binary`], as
    /// `cobaltite_runtime::Number::put` does without ROUNDED and ON SIZE ERROR.
    fn store_binary(&mut self, v: &str, b: Bounds, to: &Place, n: &Number) {
        let wraps = matches!(n.repr, Repr::Wrapped { .. });
        // Without a sign it is the absolute value.
        let (v, b) = if !wraps && !n.signed && b.least < 0 {
            let (negative, opposite, abs) = (self.value(), self.value(), self.value());
            self.line(format!("{negative} = icmp slt i128 {v}, 0"));
            self.line(format!("{opposite} = sub i128 0, {v}"));
            self.line(format!("{abs} = select i1 {negative}, i128 {opposite}, i128 {v}"));
            (abs, Bounds { least: 0, most: b.largest() })
        } else {
            (v.to_string(), b)
        };
        // Only the digits of the picture; others keep what fits their bytes.
        let picture = 10i128.checked_pow(n.digits).filter(|_| n.repr == Repr::Binary);
        let v = if let Some(picture) = picture.filter(|p| b.largest() >= *p) {
            let cut = self.value();
            self.line(format!("{cut} = srem i128 {v}, {picture}"));
            cut
        } else {
            v
        };
        let bits = 8 * to.size;
        let low = self.value();
        self.line(format!("{low} = trunc i128 {v} to i{bits}"));
        let low = if is_big_endian(n) && to.size > 1 { self.swapped(&low, bits) } else { low };
        let a = self.place(to);
        self.line(format!("store i{bits} {low}, ptr {}, align 1", a.ptr));
    }

    /// The value of an expression for which [`bounds`] has some, as an `i128`.
    fn inline_value(&mut self, e: &Expression, value: Option<&str>) -> String {
        match e {
            Expression::Number(d) => d.value.to_string(),
            Expression::Item(p) => {
                let n = binary(p).expect("is binary");
                self.load_binary(p, &n)
            }
            Expression::Value(_) => value.expect("is only used after something was computed").to_string(),
            Expression::Negate(e) => {
                let a = self.inline_value(e, value);
                let v = self.value();
                self.line(format!("{v} = sub nsw i128 0, {a}"));
                v
            }
            Expression::Binary { operator, left, right, .. } => {
                let (a, b) = (self.inline_value(left, value), self.inline_value(right, value));
                let op = match operator {
                    Operator::Add => "add",
                    Operator::Subtract => "sub",
                    Operator::Multiply => "mul",
                    _ => unreachable!("has no bounds"),
                };
                let v = self.value();
                self.line(format!("{v} = {op} nsw i128 {a}, {b}"));
                v
            }
            _ => unreachable!("has no bounds"),
        }
    }

    /// COMPUTE and the like, if it can be in the code: then it is, and this gives true.
    pub(super) fn inline_compute(&mut self, value: &Expression, stores: &[Store], checked: bool, continues: bool) -> bool {
        if !self.may_inline() || checked {
            return false;
        }
        let numbers = arithmetic::computed_with(self.rules(), value, stores);
        let Some(computed) = bounds(value, numbers, None) else { return false };
        let mut targets = Vec::new();
        for s in stores {
            let Some(n) = binary(&s.to).filter(|_| !s.rounded) else { return false };
            let b = match &s.with {
                None => computed,
                Some(e) => match bounds(e, numbers, Some(computed)) {
                    Some(b) => b,
                    None => return false,
                },
            };
            targets.push((n, b));
        }
        // What the runtime does with the outcome of the statement, which cannot fail now.
        let failed = self.call("i1", "cbl_compute_start", &format!("ptr %ctx, i1 {continues}"));
        let v = self.inline_value(value, None);
        for (s, (n, b)) in stores.iter().zip(targets) {
            let w = match &s.with {
                None => v.clone(),
                Some(e) => self.inline_value(e, Some(&v)),
            };
            self.store_binary(&w, b, &s.to, &n);
        }
        self.line(format!("call void @cbl_compute_end(ptr %ctx, i1 {failed})"));
        true
    }

    /// Whether a comparison of numbers holds, as an `i1`, if it can be in the code.
    pub(super) fn inline_comparison(&mut self, a: &Expression, relation: Relation, b: &Expression) -> Option<String> {
        if !self.may_inline() {
            return None;
        }
        let rules = self.rules();
        let both = |f: &dyn Fn(&Expression) -> Option<Bounds>| Some((f(a)?, f(b)?));
        match arithmetic::ordered_with(rules, a, b) {
            Ordered::Floating | Ordered::With(Numbers::Float) => return None,
            Ordered::With(n) => both(&|e| bounds(e, n, None))?,
            Ordered::Evaluated => both(&|e| evaluated_bounds(rules, e))?,
        };
        let (x, y) = (self.inline_value(a, None), self.inline_value(b, None));
        let op = match relation {
            Relation::Less => "slt",
            Relation::LessOrEqual => "sle",
            Relation::Equal => "eq",
            Relation::NotEqual => "ne",
            Relation::GreaterOrEqual => "sge",
            Relation::Greater => "sgt",
        };
        let v = self.value();
        self.line(format!("{v} = icmp {op} i128 {x}, {y}"));
        Some(v)
    }

    /// The occurrence which a subscript stands for, from 0, as an `i64`, if it can be in the
    /// code: as `cbl_occurrence` finds it, with its message if it is not within the table.
    pub(super) fn inline_occurrence(&mut self, e: &Expression, max: u64, name: u32) -> Option<String> {
        if !self.may_inline() {
            return None;
        }
        evaluated_bounds(self.rules(), e)?;
        let v = self.inline_value(e, None);
        let (low, high, within) = (self.value(), self.value(), self.value());
        self.line(format!("{low} = icmp sge i128 {v}, 1"));
        self.line(format!("{high} = icmp sle i128 {v}, {max}"));
        self.line(format!("{within} = and i1 {low}, {high}"));
        let (bad, good) = (self.label(), self.label());
        self.line(format!("br i1 {within}, label %{good}, label %{bad}"));
        self.start(&bad);
        let (lo, shifted, hi) = (self.value(), self.value(), self.value());
        self.line(format!("{lo} = trunc i128 {v} to i64"));
        self.line(format!("{shifted} = ashr i128 {v}, 64"));
        self.line(format!("{hi} = trunc i128 {shifted} to i64"));
        self.line(format!("call void @cbl_bad_occurrence(ptr %ctx, i64 {lo}, i64 {hi}, i64 {max}, i32 {name})"));
        self.line("unreachable");
        self.start(&good);
        let (narrow, n) = (self.value(), self.value());
        self.line(format!("{narrow} = trunc i128 {v} to i64"));
        self.line(format!("{n} = sub i64 {narrow}, 1"));
        Some(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_are_those_of_all_values() {
        let b = |least, most| Bounds { least, most };
        assert_eq!(b(-3, 2).product(b(-5, 4)), Some(b(-12, 15)));
        assert_eq!(b(0, 65535).sum(b(1, 1)), Some(b(1, 65536)));
        assert_eq!(b(0, 9).sum(b(-9, 0).opposite()), Some(b(0, 18)));
        // As far as decimals of 38 digits.
        assert_eq!(b(0, LIMIT - 1).sum(b(0, 1)), None);
        assert_eq!(b(-(1 << 64), 1 << 64).product(b(0, 1 << 64)), None);
        assert_eq!(item_bounds(&Number { repr: Repr::Binary, digits: 4, scale: 0, signed: true }, 2), b(-32768, 32767));
        assert_eq!(item_bounds(&Number { repr: Repr::Wrapped { is_little: true }, digits: 4, scale: 0, signed: false }, 8), b(0, u64::MAX as i128));
    }
}
