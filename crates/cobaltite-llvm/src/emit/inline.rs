//! Arithmetic of numbers in the code itself, instead of calls of the runtime: only where
//! it is the same as what the runtime does, which is found when compiling. The values are
//! integers of 128 bits with a scale, as the runtime's numbers; each expression has bounds,
//! found from the bytes of its items, and it is only done where these show that no result can
//! be too large for what the runtime computes with, and that nothing is cut off. Then nothing
//! can fail, and there is nothing which the runtime would keep.
//!
//! The items are binary, zoned (`DISPLAY`) or packed (`COMP-3`) ones. These are read and
//! written as `cobaltite_runtime::Number` does it, with their signs and their decimals; bytes
//! which are not a number end the run as `cbl_n_item` ends it.
//!
//! Not done for any program of the run unit if one of them follows undefined bytes (the runtime
//! forgets the marks of what it stores) or has USE FOR DEBUGGING, nor with `COBALTITE_NO_INLINE`,
//! with which the tests compare it. Where the code follows what is not known after a statement of SQL
//! (`cobaltite_ir::unknown`), what the arithmetic reads is checked before the operation, the condition or the place, as for calls of the
//! runtime, and what it stores is known then.

use cobaltite_ir::arithmetic::{self, Evaluated, Numbers, Ordered};
use cobaltite_ir::{Area, End, Expression, Operator, Place, Program, Relation, Store, Subscript, Unchecked};
use cobaltite_runtime::{Kind, Number, Signs, Repr, SignPlace};

use super::{is_always_there, Gen};

/// The functions which this uses.
pub(super) const DECLARATIONS: &str = "\
declare i64 @llvm.bswap.i64(i64)
declare void @cbl_bad_occurrence(ptr, i64, i64, i64, i32, i1 zeroext) noreturn
declare void @cbl_not_a_number(ptr, ptr, i64, i32) noreturn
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

/// The bounds of the values of an expression at a scale: `value / 10^scale`, as the runtime
/// keeps numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scaled {
    bounds: Bounds,
    scale: i32,
}

impl Scaled {
    /// With this scale, which is not less than its own: all digits are kept, if that does not
    /// need more than 38 digits.
    fn at(self, scale: i32) -> Option<Scaled> {
        let factor = 10i128.checked_pow(u32::try_from(scale - self.scale).ok()?)?;
        Some(Scaled { bounds: Bounds::of(self.bounds.least.checked_mul(factor)?, self.bounds.most.checked_mul(factor)?)?, scale })
    }
}

/// What becomes of a value which does not fit its item where the statement has ON SIZE ERROR:
/// the runtime is given the value, which is where the statement ends with a size error.
struct Checked<'a> {
    /// The kind of numbers which the statement computes with, as `cbl_n_literal` takes it.
    ty: u32,
    /// The value as it was computed, and its scale.
    value: &'a str,
    scale: i32,
    rounded: bool,
    /// Whether the picture decides for a NOTRUNC binary item, and the rest of what the runtime is given.
    unchecked: Unchecked,
}

/// Whether the arithmetic of these programs can be in the code: see above. Not with EBCDIC, whose
/// digits the runtime converts, and not where the runtime has to be told what is put into storage.
pub(super) fn inlines(programs: &[Program]) -> bool {
    let debugs = |p: &Program| p.blocks.iter().any(|b| matches!(b.end, End::Debug { .. }));
    std::env::var_os("COBALTITE_NO_INLINE").is_none() && !programs.iter().any(|p| cobaltite_ir::undefined::has_tracked(p) || debugs(p) || p.ebcdic)
}

/// An item which holds a number that the code can read and write: its description, if it is
/// a binary integer of 1 to 8 bytes, or zoned or packed digits, and no part of an item. Its
/// scale is not negative.
fn integer(p: &Place) -> Option<Number> {
    let Kind::Number(n) = &*p.kind else { return None };
    let is_plain = p.part.is_none() && p.cut.is_none() && p.slides.is_none();
    if !is_plain || n.scale < 0 || p.size == 0 {
        return None;
    }
    let fits = match n.repr {
        Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. } => (1..=8).contains(&p.size),
        // Signs other than those of ASCII, with C, D and F for packed numbers, are left to the runtime.
        Repr::Zoned(_) if n.signs != Signs::Ascii => false,
        Repr::Packed if n.signs.changes_packed() => false,
        // As many digits as the picture has, and a character for a separate sign.
        Repr::Zoned(place) => {
            let separate = separate_sign(n, place);
            p.size as u32 == n.digits + separate as u32 && n.digits <= 38
        }
        // The last half byte is the sign.
        Repr::Packed => n.digits == 2 * p.size as u32 - 1 && n.digits <= 37,
        // A digit in each byte, which the runtime reads and writes.
        Repr::Decimal => false,
        // Two digits in each byte, without a sign, which the runtime reads and writes.
        Repr::UnsignedPacked => false,
        // In UTF-16.
        Repr::National(_) => false,
    };
    fits.then_some(*n)
}

fn is_binary(n: &Number) -> bool {
    matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. })
}

/// Whether a zoned item has a character for its sign, as `Number::write` has it.
fn separate_sign(n: &Number, place: SignPlace) -> bool {
    n.signed && matches!(place, SignPlace::Leading | SignPlace::Trailing)
}

fn is_big_endian(n: &Number) -> bool {
    matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { is_little: false } | Repr::Integer { is_little: false } | Repr::Wrapped { is_little: false })
}

/// The values which an item can have, as the runtime reads it: all which fit its bytes, or all
/// which its digits can make.
fn item_bounds(n: &Number, size: usize) -> Bounds {
    if !is_binary(n) {
        let most = 10i128.pow(n.digits) - 1;
        return Bounds { least: if n.signed { -most } else { 0 }, most };
    }
    let bits = 8 * size as u32;
    if n.signed {
        Bounds { least: -(1i128 << (bits - 1)), most: (1i128 << (bits - 1)) - 1 }
    } else {
        Bounds { least: 0, most: (1i128 << bits) - 1 }
    }
}

/// The bounds of an expression, computed with `numbers` as the runtime does, if the code can
/// compute it as the runtime would; `value` is that of [`Expression::Value`].
fn bounds(e: &Expression, numbers: Numbers, value: Option<Scaled>) -> Option<Scaled> {
    match e {
        Expression::Number(d) if d.scale >= 0 => Some(Scaled { bounds: Bounds::of(d.value, d.value)?, scale: d.scale }),
        Expression::Item(p) => integer(p).map(|n| Scaled { bounds: item_bounds(&n, p.size), scale: n.scale }),
        Expression::Value(_) => value,
        Expression::Negate(e) => bounds(e, numbers, value).map(|s| Scaled { bounds: s.bounds.opposite(), scale: s.scale }),
        Expression::Binary { operator, left, right, form } => {
            let (a, b) = (bounds(left, numbers, value)?, bounds(right, numbers, value)?);
            let result = match operator {
                // The operands are brought to the scale of the result.
                Operator::Add | Operator::Subtract => {
                    let scale = a.scale.max(b.scale);
                    let (x, y) = (a.at(scale)?.bounds, b.at(scale)?.bounds);
                    Scaled { bounds: if *operator == Operator::Add { x.sum(y)? } else { x.sum(y.opposite())? }, scale }
                }
                Operator::Multiply => Scaled { bounds: a.bounds.product(b.bounds)?, scale: a.scale.checked_add(b.scale)? },
                Operator::Divide => {
                    // Only by a constant which is not zero, and only where the rules limit the
                    // decimals of a quotient to its form: GnuCOBOL and Micro Focus compute
                    // quotients with 38 and 40 decimals, which 128 bits do not hold.
                    if !matches!(numbers, Numbers::Decimal) {
                        return None;
                    }
                    let Expression::Number(d) = &**right else { return None };
                    if d.value == 0 {
                        return None;
                    }
                    // As Decimal::divided_by does it: the dividend with the decimals of the
                    // form, or the divisor with them.
                    let decimals = form.decimals as i32;
                    let shift = decimals + d.scale - a.scale;
                    let (numerator, divisor) = if shift >= 0 {
                        (a.at(decimals)?.bounds, d.value)
                    } else {
                        (a.bounds, d.value.checked_mul(10i128.checked_pow(shift.unsigned_abs())?)?)
                    };
                    let (x, y) = (numerator.least.checked_div(divisor)?, numerator.most.checked_div(divisor)?);
                    Scaled { bounds: Bounds::of(x.min(y), x.max(y))?, scale: decimals }
                }
                Operator::Power => return None,
            };
            let fits = match numbers {
                // Decimals have at most the digits of the form: nothing may be cut off, and
                // nothing may be too large.
                Numbers::Decimal => {
                    let digits = form.integer as i64 + result.scale as i64;
                    result.scale <= form.decimals as i32 && (digits > 38 || result.bounds.largest() < 10i128.pow(digits.max(0) as u32))
                }
                // These keep all digits, as long as there are not more than 38.
                Numbers::Exact | Numbers::Forty => true,
                Numbers::Float => false,
            };
            fits.then_some(result)
        }
        _ => None,
    }
}

/// The scale of the value of an expression for which [`bounds`] has some.
fn scale(e: &Expression, value: Option<i32>) -> i32 {
    match e {
        Expression::Number(d) => d.scale,
        Expression::Item(p) => integer(p).expect("is a number").scale,
        Expression::Value(_) => value.expect("is only used after something was computed"),
        Expression::Negate(e) => scale(e, value),
        Expression::Binary { operator, left, right, form } => {
            let (a, b) = (scale(left, value), scale(right, value));
            match operator {
                Operator::Multiply => a + b,
                Operator::Divide => form.decimals as i32,
                _ => a.max(b),
            }
        }
        _ => unreachable!("has no bounds"),
    }
}

/// The bounds of an expression where the runtime evaluates it as a decimal, as a subscript.
fn evaluated_bounds(rules: &cobaltite_ir::Rules, e: &Expression) -> Option<Scaled> {
    match arithmetic::evaluated_with(rules, e) {
        Evaluated::Literal | Evaluated::Item => bounds(e, Numbers::Decimal, None),
        Evaluated::With(Numbers::Float) => None,
        Evaluated::With(n) => bounds(e, n, None),
    }
}

impl Gen<'_> {
    /// Whether this can be in the code here: not where the runtime computes and may have had a
    /// fault, after which it skips what follows, also subscripts.
    pub(super) fn may_inline(&self) -> bool {
        self.inlines && !self.in_arithmetic
    }

    /// Whether the code can find this place so that each way on which it is not there is a branch of the code
    /// ([`Gen::not_there`]), and nothing on the way can end the run or change what the statement does: its subscripts are literals
    /// and binary items which are always there, and no number tells its length or its part.
    pub(super) fn found_in_code(&self, p: &Place) -> bool {
        let may_be_left = match p.area {
            Area::Own | Area::Outer(_) | Area::External(_) | Area::Parameter(_) | Area::OuterParameter(..) => true,
            Area::Based(n) => is_always_there(&self.programs[self.program].based[n].pointer),
            Area::OuterBased(up, n) => is_always_there(&self.programs[self.outer(up)].based[n].pointer),
            _ => false,
        };
        let is_plain = |s: &Subscript| {
            let is_read = match &s.value {
                Expression::Number(_) => true,
                Expression::Item(i) => is_always_there(i) && integer(i).is_some_and(|n| is_binary(&n)),
                _ => false,
            };
            is_read && s.within.is_none() && evaluated_bounds(self.rules(), &s.value).is_some_and(|b| b.scale == 0)
        };
        self.may_inline() && may_be_left && p.cut.is_none() && p.slides.is_none() && p.part.is_none() && self.held.is_none() && self.given_numbers != Some(p as *const Place) && p.subscripts.iter().all(is_plain)
    }

    /// The byte at `at` of the storage at `ptr`, as an `i8`.
    fn byte_at(&mut self, ptr: &str, at: usize) -> String {
        let (at_ptr, b) = (self.value(), self.value());
        self.line(format!("{at_ptr} = getelementptr i8, ptr {ptr}, i64 {at}"));
        self.line(format!("{b} = load i8, ptr {at_ptr}, align 1"));
        b
    }

    fn store_byte(&mut self, ptr: &str, at: usize, v: &str) {
        let at_ptr = self.value();
        self.line(format!("{at_ptr} = getelementptr i8, ptr {ptr}, i64 {at}"));
        self.line(format!("store i8 {v}, ptr {at_ptr}, align 1"));
    }

    /// Ends the run as `cbl_n_item` does with an item which is not a number, unless `valid`.
    fn unless_not_a_number(&mut self, valid: &str, p: &Place) {
        let a = self.place(p);
        let name = self.text(&p.name);
        let (bad, good) = (self.label(), self.label());
        self.line(format!("br i1 {valid}, label %{good}, label %{bad}"));
        self.start(&bad);
        self.line(format!("call void @cbl_not_a_number(ptr %ctx, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
        self.line("unreachable");
        self.start(&good);
    }

    /// The opposite of `v` if `negative`, else `v`.
    fn negated(&mut self, v: &str, negative: &str) -> String {
        let (opposite, out) = (self.value(), self.value());
        self.line(format!("{opposite} = sub i128 0, {v}"));
        self.line(format!("{out} = select i1 {negative}, i128 {opposite}, i128 {v}"));
        out
    }

    /// Adds `ok` to `valid`.
    fn and_valid(&mut self, ok: &str, valid: &mut Option<String>) {
        let both = match valid.take() {
            None => ok.to_string(),
            Some(was) => {
                let both = self.value();
                self.line(format!("{both} = and i1 {was}, {ok}"));
                both
            }
        };
        *valid = Some(both);
    }

    /// Adds a digit, the `i8` `d`, to the value `v`, whatever it is, also 10 to 15.
    fn add_digit_unchecked(&mut self, d: &str, v: &mut String) {
        let w = self.value();
        self.line(format!("{w} = zext i8 {d} to i128"));
        let t = self.value();
        self.line(format!("{t} = mul i128 {v}, 10"));
        let sum = self.value();
        self.line(format!("{sum} = add i128 {t}, {w}"));
        *v = sum;
    }

    /// Adds a digit, the `i8` `d`, to the value `v`, and to `valid` that it is a digit.
    fn add_digit(&mut self, d: &str, valid: &mut Option<String>, v: &mut String) {
        let ok = self.value();
        self.line(format!("{ok} = icmp ule i8 {d}, 9"));
        self.and_valid(&ok, valid);
        self.add_digit_unchecked(d, v);
    }

    /// The last digit of `rest`, which is not negative, and what is left without it.
    fn next_digit(&mut self, rest: &mut String) -> String {
        let (d, q) = (self.value(), self.value());
        self.line(format!("{d} = urem i128 {rest}, 10"));
        self.line(format!("{q} = udiv i128 {rest}, 10"));
        *rest = q;
        d
    }

    /// The value of an item which is [`integer`], as an `i128`: as `Number::get` reads it. An
    /// item whose bytes are not a number ends the run as `cbl_n_item` does.
    fn load_integer(&mut self, p: &Place, n: &Number) -> String {
        if is_binary(n) {
            return self.load_binary(p, n);
        }
        let a = self.place(p);
        let (mut valid, mut v) = (None, "0".to_string());
        if let Repr::Zoned(place) = n.repr {
            // By run.invalid-zoned: each digit is the last four bits of its byte, or the byte has to
            // be a digit, and the byte with the sign in it may have the zone of the negative ones.
            let low_bits = self.rules().invalid_zoned == cobaltite_runtime::InvalidZoned::LowFourBits;
            let separate = separate_sign(n, place);
            let first = if separate && place == SignPlace::Leading { 1 } else { 0 };
            let digits = if separate { p.size - 1 } else { p.size };
            let with_sign = match place {
                _ if !n.signed || separate => None,
                SignPlace::First => Some(0),
                _ => Some(digits - 1),
            };
            let mut all_valid: Option<String> = None;
            for i in 0..digits {
                let b = self.byte_at(&a.ptr, first + i);
                let d = self.value();
                self.line(format!("{d} = and i8 {b}, 15"));
                self.add_digit_unchecked(&d, &mut v);
                if low_bits {
                    continue;
                }
                let (zone, small, is_zone, ok) = (self.value(), self.value(), self.value(), self.value());
                self.line(format!("{zone} = and i8 {b}, 240"));
                self.line(format!("{small} = icmp ule i8 {d}, 9"));
                if with_sign == Some(i) {
                    let (positive, negative) = (self.value(), self.value());
                    self.line(format!("{positive} = icmp eq i8 {zone}, 48"));
                    self.line(format!("{negative} = icmp eq i8 {zone}, 112"));
                    self.line(format!("{is_zone} = or i1 {positive}, {negative}"));
                } else {
                    self.line(format!("{is_zone} = icmp eq i8 {zone}, 48"));
                }
                self.line(format!("{ok} = and i1 {is_zone}, {small}"));
                self.and_valid(&ok, &mut all_valid);
            }
            let separate_byte = match place {
                SignPlace::Leading => 0,
                _ => p.size - 1,
            };
            if separate && !low_bits {
                let b = self.byte_at(&a.ptr, separate_byte);
                let (plus, minus, ok) = (self.value(), self.value(), self.value());
                self.line(format!("{plus} = icmp eq i8 {b}, 43"));
                self.line(format!("{minus} = icmp eq i8 {b}, 45"));
                self.line(format!("{ok} = or i1 {plus}, {minus}"));
                self.and_valid(&ok, &mut all_valid);
            }
            if let Some(valid) = all_valid {
                self.unless_not_a_number(&valid, p);
            }
            if !n.signed {
                return v;
            }
            let negative = self.value();
            if separate {
                let b = self.byte_at(&a.ptr, separate_byte);
                self.line(format!("{negative} = icmp eq i8 {b}, 45"));
            } else {
                let b = self.byte_at(&a.ptr, first + with_sign.expect("signed"));
                let zone = self.value();
                self.line(format!("{zone} = and i8 {b}, 240"));
                self.line(format!("{negative} = icmp eq i8 {zone}, 112"));
            }
            return self.negated(&v, &negative);
        }
        for i in 0..p.size {
            let b = self.byte_at(&a.ptr, i);
            let high = self.value();
            self.line(format!("{high} = lshr i8 {b}, 4"));
            self.add_digit(&high, &mut valid, &mut v);
            if i + 1 < p.size {
                let low = self.value();
                self.line(format!("{low} = and i8 {b}, 15"));
                self.add_digit(&low, &mut valid, &mut v);
            }
        }
        // The last half byte is the sign, which is no digit.
        let last = self.byte_at(&a.ptr, p.size - 1);
        let sign = self.value();
        self.line(format!("{sign} = and i8 {last}, 15"));
        let is_sign = self.value();
        self.line(format!("{is_sign} = icmp ugt i8 {sign}, 9"));
        let both = self.value();
        self.line(format!("{both} = and i1 {}, {is_sign}", valid.expect("has digits")));
        self.unless_not_a_number(&both, p);
        if !n.signed {
            return v;
        }
        let (is_b, is_d, negative) = (self.value(), self.value(), self.value());
        self.line(format!("{is_b} = icmp eq i8 {sign}, 11"));
        self.line(format!("{is_d} = icmp eq i8 {sign}, 13"));
        self.line(format!("{negative} = or i1 {is_b}, {is_d}"));
        self.negated(&v, &negative)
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

    /// The value with `by` more digits after the point.
    fn times_power(&mut self, v: &str, by: i32) -> String {
        if by == 0 {
            return v.to_string();
        }
        let t = self.value();
        self.line(format!("{t} = mul i128 {v}, {}", 10i128.pow(by as u32)));
        t
    }

    /// Whether the value, which is at the scale of the item, is within what an item which is
    /// [`integer`] can hold, as `Number::put` tells it with ON SIZE ERROR: of the bytes for
    /// those which hold whatever fits them, else of the digits of the picture. Of the others
    /// the absolute value is what is stored, and so what is checked.
    fn fits(&mut self, v: &str, n: &Number, size: usize, unchecked: Unchecked) -> String {
        // Wrapped goes by its digits, though it holds the bytes, and so does a NOTRUNC binary item of Micro Focus.
        let holds_bytes = matches!(n.repr, Repr::Native { .. } | Repr::Integer { .. }) || n.repr == Repr::WholeBinary && !unchecked.is_by_picture();
        let bits = 8 * size as u32;
        if holds_bytes && n.signed {
            // From -2^(bits-1) to 2^(bits-1) - 1, which is not the same both ways.
            let half = 1i128 << (bits - 1);
            let (low, high, both) = (self.value(), self.value(), self.value());
            self.line(format!("{low} = icmp sge i128 {v}, {}", -half));
            self.line(format!("{high} = icmp slt i128 {v}, {half}"));
            self.line(format!("{both} = and i1 {low}, {high}"));
            return both;
        }
        let limit = if holds_bytes { Some(1i128 << bits) } else { 10i128.checked_pow(n.digits) };
        // More digits than any value which is in the code can have.
        let Some(limit) = limit else { return "true".to_string() };
        let negative = self.value();
        self.line(format!("{negative} = icmp slt i128 {v}, 0"));
        let abs = self.negated(v, &negative);
        let fits = self.value();
        self.line(format!("{fits} = icmp ult i128 {abs}, {limit}"));
        fits
    }

    /// Puts a value with these bounds, which is at the scale `from`, into an item which is
    /// [`integer`], as `cobaltite_runtime::Number::put` does it: with `rounded`, and with
    /// `checked` for a statement which has ON SIZE ERROR.
    fn store_integer(&mut self, v: &str, b: Bounds, to: &Place, n: &Number, from: i32, rounded: bool, checked: Option<&Checked>) {
        // The sign stays where the digits which are left are zero ([MF] HRLHLHDPF60RS005; [HI] 3021-3-602-50, p. 837), so it is that
        // of the whole value.
        let keeps_sign = self.rules().sign_of_zero != cobaltite_rules::SignOfZero::Dropped && n.signed && !is_binary(n);
        let sign_of = keeps_sign.then(|| v.to_string());
        let sign_of = sign_of.as_deref();
        // The digits of the item: more after the point, or fewer, which are cut off or rounded.
        let v = match n.scale - from {
            0 => v.to_string(),
            by if by > 0 => {
                let t = self.value();
                self.line(format!("{t} = mul i128 {v}, {}", 10i128.pow(by as u32)));
                t
            }
            by => {
                let unit = 10i128.pow(by.unsigned_abs());
                let v = if rounded {
                    // Half away from zero.
                    let (negative, below, above, sum) = (self.value(), self.value(), self.value(), self.value());
                    self.line(format!("{negative} = icmp slt i128 {v}, 0"));
                    self.line(format!("{below} = sub i128 {v}, {}", unit / 2));
                    self.line(format!("{above} = add i128 {v}, {}", unit / 2));
                    self.line(format!("{sum} = select i1 {negative}, i128 {below}, i128 {above}"));
                    sum
                } else {
                    v.to_string()
                };
                let t = self.value();
                self.line(format!("{t} = sdiv i128 {v}, {unit}"));
                t
            }
        };
        if let Some(checked) = checked {
            // Nothing is stored where the value does not fit: the runtime is given it.
            let fits = self.fits(&v, n, to.size, checked.unchecked);
            let (store, bad, after) = (self.label(), self.label(), self.label());
            self.line(format!("br i1 {fits}, label %{store}, label %{bad}"));
            self.start(&bad);
            let (lo, shifted, hi) = (self.value(), self.value(), self.value());
            self.line(format!("{lo} = trunc i128 {} to i64", checked.value));
            self.line(format!("{shifted} = ashr i128 {}, 64", checked.value));
            self.line(format!("{hi} = trunc i128 {shifted} to i64"));
            let h = self.call("i32", "cbl_n_literal", &format!("ptr %ctx, i32 {}, i64 {lo}, i64 {hi}, i32 {}", checked.ty, checked.scale));
            let kind = self.t.kind(&to.kind);
            let a = self.place(to);
            self.line(format!("call void @cbl_store(ptr %ctx, i32 {h}, i32 {kind}, ptr {}, i64 {}, i1 {}, i1 true, i32 {})", a.ptr, a.len, checked.rounded, checked.unchecked.bits()));
            self.line(format!("br label %{after}"));
            self.start(&store);
            self.write_integer(&v, sign_of, b, to, n, true);
            self.line(format!("br label %{after}"));
            self.start(&after);
            return;
        }
        self.write_integer(&v, sign_of, b, to, n, false);
    }

    /// Writes a value which is at the scale of the item, as `Number::write` does it. `fits`: it
    /// is within what the item can hold; else what does not fit is cut off. `sign_of`: the value whose sign a zero has too.
    fn write_integer(&mut self, v: &str, sign_of: Option<&str>, b: Bounds, to: &Place, n: &Number, fits: bool) {
        let a = self.place(to);
        // Nothing is written inline in a program with undefined bytes (`inlines`).
        self.knows(&a.ptr, &a.len);
        self.takes_unset(to, &a);
        if is_binary(n) {
            let wraps = matches!(n.repr, Repr::Wrapped { .. });
            // Without a sign it is the absolute value.
            let (v, b) = if !wraps && !n.signed && (fits || b.least < 0) {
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
            let v = match picture.filter(|p| !fits && b.largest() >= *p) {
                Some(picture) => {
                    let cut = self.value();
                    self.line(format!("{cut} = srem i128 {v}, {picture}"));
                    cut
                }
                None => v,
            };
            let bits = 8 * to.size;
            let low = self.value();
            self.line(format!("{low} = trunc i128 {v} to i{bits}"));
            let low = if is_big_endian(n) && to.size > 1 { self.swapped(&low, bits) } else { low };
            self.line(format!("store i{bits} {low}, ptr {}, align 1", a.ptr));
            return;
        }
        // Without a sign it is the absolute value.
        let (v, b) = if !n.signed && (fits || b.least < 0) {
            let negative = self.value();
            self.line(format!("{negative} = icmp slt i128 {v}, 0"));
            let abs = self.negated(&v, &negative);
            (abs, Bounds { least: 0, most: b.largest() })
        } else {
            (v.to_string(), b)
        };
        // Only the digits of the picture.
        let picture = 10i128.pow(n.digits);
        let v = if !fits && b.largest() >= picture {
            let cut = self.value();
            self.line(format!("{cut} = srem i128 {v}, {picture}"));
            cut
        } else {
            v
        };
        let negative = self.value();
        self.line(format!("{negative} = icmp slt i128 {}, 0", sign_of.unwrap_or(&v)));
        let mut rest = self.negated(&v, &negative);
        if let Repr::Zoned(place) = n.repr {
            let separate = separate_sign(n, place);
            let first = if separate && place == SignPlace::Leading { 1 } else { 0 };
            let count = if separate { to.size - 1 } else { to.size };
            if separate {
                let sign = self.value();
                self.line(format!("{sign} = select i1 {negative}, i8 45, i8 43"));
                self.store_byte(&a.ptr, if place == SignPlace::Leading { 0 } else { to.size - 1 }, &sign);
            }
            for i in (0..count).rev() {
                let d = self.next_digit(&mut rest);
                let narrow = self.value();
                self.line(format!("{narrow} = trunc i128 {d} to i8"));
                let c = self.value();
                self.line(format!("{c} = add i8 {narrow}, 48"));
                // The sign is in the first or the last digit.
                let has_sign = n.signed && !separate && (place == SignPlace::First && i == 0 || place == SignPlace::Last && i + 1 == count);
                let c = if has_sign {
                    let minus = self.value();
                    self.line(format!("{minus} = or i8 {c}, 64"));
                    let signed = self.value();
                    self.line(format!("{signed} = select i1 {negative}, i8 {minus}, i8 {c}"));
                    signed
                } else {
                    c
                };
                self.store_byte(&a.ptr, first + i, &c);
            }
            return;
        }
        let sign = if n.signed {
            let s = self.value();
            self.line(format!("{s} = select i1 {negative}, i8 13, i8 12"));
            s
        } else {
            "15".to_string()
        };
        for (i, at) in (0..to.size).rev().enumerate() {
            let low = if i == 0 {
                sign.clone()
            } else {
                let d = self.next_digit(&mut rest);
                let narrow = self.value();
                self.line(format!("{narrow} = trunc i128 {d} to i8"));
                narrow
            };
            let d = self.next_digit(&mut rest);
            let narrow = self.value();
            self.line(format!("{narrow} = trunc i128 {d} to i8"));
            let h = self.value();
            self.line(format!("{h} = shl i8 {narrow}, 4"));
            let byte = self.value();
            self.line(format!("{byte} = or i8 {h}, {low}"));
            self.store_byte(&a.ptr, at, &byte);
        }
    }
    /// The value of an expression for which [`bounds`] has some, as an `i128` at its scale.
    fn inline_value(&mut self, e: &Expression, value: Option<(&str, i32)>) -> String {
        match e {
            Expression::Number(d) => d.value.to_string(),
            Expression::Item(p) => {
                if self.quiet_index == 0 {
                    self.check_unset_read(p);
                }
                let n = integer(p).expect("is a number");
                self.load_integer(p, &n)
            }
            Expression::Value(_) => value.expect("is only used after something was computed").0.to_string(),
            Expression::Negate(e) => {
                let a = self.inline_value(e, value);
                let v = self.value();
                self.line(format!("{v} = sub nsw i128 0, {a}"));
                v
            }
            Expression::Binary { operator, left, right, form } => {
                let a = self.inline_value(left, value);
                if *operator == Operator::Divide {
                    // By a constant which is not zero, as Decimal::divided_by does it.
                    let Expression::Number(d) = &**right else { unreachable!("has no bounds") };
                    let shift = form.decimals as i32 + d.scale - scale(left, value.map(|v| v.1));
                    let (a, divisor) = if shift >= 0 {
                        (self.times_power(&a, shift), d.value)
                    } else {
                        (a, d.value * 10i128.pow(shift.unsigned_abs()))
                    };
                    let v = self.value();
                    self.line(format!("{v} = sdiv i128 {a}, {divisor}"));
                    return v;
                }
                let b = self.inline_value(right, value);
                // The operands of a sum are brought to the scale of its value.
                let (a, b) = if matches!(operator, Operator::Add | Operator::Subtract) {
                    let of = value.map(|v| v.1);
                    let (s, sa, sb) = (scale(e, of), scale(left, of), scale(right, of));
                    (self.times_power(&a, s - sa), self.times_power(&b, s - sb))
                } else {
                    (a, b)
                };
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

    /// [GC] Whether an expression has an item of 4 bytes without a sign: an operand of the rules of one integer.
    fn has_unsigned_4_byte(e: &Expression) -> bool {
        match e {
            Expression::Item(p) => {
                matches!(&*p.kind, Kind::Number(n)
                    if !n.signed && n.scale == 0 && p.size == 4
                        && matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Integer { .. } | Repr::Wrapped { .. }))
            }
            Expression::Negate(e) => Self::has_unsigned_4_byte(e),
            Expression::Binary { left, right, .. } => Self::has_unsigned_4_byte(left) || Self::has_unsigned_4_byte(right),
            _ => false,
        }
    }

    /// COMPUTE and the like, if it can be in the code: then it is, and this gives true.
    /// Not where a size error without ON SIZE ERROR can leave a target undefined (`unchecked`): the runtime ends the
    /// program then, as the interpreter does.
    pub(super) fn inline_compute(&mut self, value: &Expression, stores: &[Store], checked: bool, continues: bool, unchecked: Unchecked) -> bool {
        // Nor where the runtime asks for the sign of a zero ([`Store::asks_sign_of_zero`]).
        if !self.may_inline() || stores.iter().any(|s| s.asks_sign_of_zero) {
            return false;
        }
        // [GC] One integer in the bits (design/move-arithmetic.md): an unsigned receiver, or an operand of 4 bytes without a
        // sign, is left to the runtime, which knows the bits of the receiver and the signed 32-bit amount.
        if unchecked.adds_small()
            && (stores.iter().any(|s| matches!(&*s.to.kind, Kind::Number(n) if !n.signed))
                || Self::has_unsigned_4_byte(value)
                || stores.iter().filter_map(|s| s.with.as_ref()).any(Self::has_unsigned_4_byte))
        {
            return false;
        }
        // [GC] The step of PERFORM VARYING keeps the bits of a cut BINARY receiver (rule 1a).
        if unchecked.steps()
            && stores.iter().any(|s| matches!(&*s.to.kind, Kind::Number(n) if n.scale == 0 && n.repr == Repr::Binary))
        {
            return false;
        }
        let numbers = arithmetic::computed_with(self.rules(), value, stores);
        let Some(computed) = bounds(value, numbers, None) else { return false };
        let mut targets = Vec::new();
        for s in stores {
            let Some(n) = integer(&s.to) else { return false };
            let b = match &s.with {
                None => computed,
                Some(e) => match bounds(e, numbers, Some(computed)) {
                    Some(b) => b,
                    None => return false,
                },
            };
            // As Number::put has it: with the digits of the item, which are cut off where
            // there are more, or rounded half away from zero.
            let at_item = match n.scale - b.scale {
                by if by < 0 => {
                    let unit = 10i128.pow(by.unsigned_abs());
                    let cut = |v: i128| {
                        let v = if s.rounded { v.checked_add(unit / 2 * v.signum())? } else { v };
                        v.checked_div(unit)
                    };
                    let cut = match (cut(b.bounds.least), cut(b.bounds.most)) {
                        (Some(least), Some(most)) => Bounds::of(least, most),
                        _ => None,
                    };
                    match cut {
                        Some(bounds) => bounds,
                        None => return false,
                    }
                }
                _ => match b.at(n.scale) {
                    Some(at) => at.bounds,
                    None => return false,
                },
            };
            // Only where no size error can be: the digits of the item hold all the value can be.
            let limit = 10i128.checked_pow(n.digits);
            let can_fail = limit.is_none_or(|l| at_item.least <= -l || at_item.most >= l);
            // Nor where a size error ends the program, or is found for NOT ON SIZE ERROR alone (`Unchecked::REPORTS`).
            if !checked && can_fail && (unchecked.undefined_for(&s.to.kind).is_some() || unchecked.reports()) {
                return false;
            }
            targets.push((n, at_item, b.scale));
        }
        // What the runtime does with the outcome of the statement, which cannot fail now.
        let failed = self.call("i1", "cbl_compute_start", &format!("ptr %ctx, i1 {continues}"));
        let v = self.inline_value(value, None);
        for (s, (n, b, from)) in stores.iter().zip(targets) {
            let w = match &s.with {
                None => v.clone(),
                Some(e) => self.inline_value(e, Some((&v, computed.scale))),
            };
            let checked = checked.then(|| Checked { ty: super::numbers(numbers), value: &w, scale: from, rounded: s.rounded, unchecked });
            self.store_integer(&w, b, &s.to, &n, from, s.rounded, checked.as_ref());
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
        let both = |f: &dyn Fn(&Expression) -> Option<Scaled>| Some((f(a)?, f(b)?));
        let (x, y) = match arithmetic::ordered_with(rules, a, b) {
            Ordered::Floating | Ordered::With(Numbers::Float) => return None,
            Ordered::With(n) => both(&|e| bounds(e, n, None))?,
            Ordered::Evaluated => both(&|e| evaluated_bounds(rules, e))?,
        };
        // Both with the digits of the one which has more.
        let most = x.scale.max(y.scale);
        (x.at(most)?, y.at(most)?);
        let (x, y) = (self.inline_value(a, None), self.inline_value(b, None));
        let (x, y) = (self.times_power(&x, most - scale(a, None)), self.times_power(&y, most - scale(b, None)));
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
    /// With `outside`, a number which is not from 1 to `max` is noted there, see `Gen::stays_within`, and does not end the run.
    pub(super) fn inline_occurrence(&mut self, s: &cobaltite_ir::Subscript, name: u32, table: &str, outside: Option<&str>) -> Option<String> {
        let (e, max) = (&s.value, s.max);
        if !self.may_inline() {
            return None;
        }
        if evaluated_bounds(self.rules(), e)?.scale != 0 {
            return None;
        }
        let quiet = s.index.is_some();
        if quiet {
            self.quiet_index += 1;
        }
        let v = self.inline_value(e, None);
        if quiet {
            self.quiet_index -= 1;
        }
        if let (Some(index), true) = (&s.index, self.absent.is_none()) {
            let unset = self.flag_is_unset(index);
            let (check, after) = (self.label(), self.label());
            self.line(format!("br i1 {unset}, label %{check}, label %{after}"));
            self.start(&check);
            let (lo, shifted, hi) = (self.value(), self.value(), self.value());
            self.line(format!("{lo} = trunc i128 {v} to i64"));
            self.line(format!("{shifted} = ashr i128 {v}, 64"));
            self.line(format!("{hi} = trunc i128 {shifted} to i64"));
            let text = self.text(&cobaltite_runtime::statements::index_not_set(&index.name, Some(table)));
            self.line(format!("call void @cbl_index_subscript_bits(ptr %ctx, i64 {lo}, i64 {hi}, i64 {max}, i1 zeroext {}, i32 {text})", s.is_asked));
            self.line(format!("br label %{after}"));
            self.start(&after);
        }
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
        if let Some(outside) = outside {
            let slot = self.alloca("i64");
            let after = self.label();
            let n = self.call("i64", "cbl_beside_table", &format!("ptr %ctx, i64 {lo}, i64 {hi}, i64 {max}, ptr {outside}"));
            self.line(format!("store i64 {n}, ptr {slot}"));
            self.line(format!("br label %{after}"));
            self.start(&good);
            let (narrow, n) = (self.value(), self.value());
            self.line(format!("{narrow} = trunc i128 {v} to i64"));
            self.line(format!("{n} = sub i64 {narrow}, 1"));
            self.line(format!("store i64 {n}, ptr {slot}"));
            self.line(format!("br label %{after}"));
            self.start(&after);
            let n = self.value();
            self.line(format!("{n} = load i64, ptr {slot}"));
            return Some(n);
        }
        match self.absent.clone() {
            // A look: the place is passed over, and the statement tells it.
            Some(on) => self.line(format!("br label %{on}")),
            None => {
                self.line(format!("call void @cbl_bad_occurrence(ptr %ctx, i64 {lo}, i64 {hi}, i64 {max}, i32 {name}, i1 zeroext {})", s.is_asked));
                self.line("unreachable");
            }
        }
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
        assert_eq!(item_bounds(&Number { repr: Repr::Binary, digits: 4, scale: 0, signed: true, signs: Signs::Ascii }, 2), b(-32768, 32767));
        assert_eq!(item_bounds(&Number { repr: Repr::Wrapped { is_little: true }, digits: 4, scale: 0, signed: false, signs: Signs::Ascii }, 8), b(0, u64::MAX as i128));
        // Zoned and packed: all that the digits can make.
        assert_eq!(item_bounds(&Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: true, signs: Signs::Ascii }, 3), b(-999, 999));
        assert_eq!(item_bounds(&Number { repr: Repr::Zoned(SignPlace::Leading), digits: 3, scale: 0, signed: false, signs: Signs::Ascii }, 3), b(0, 999));
        assert_eq!(item_bounds(&Number { repr: Repr::Packed, digits: 5, scale: 0, signed: false, signs: Signs::Ascii }, 3), b(0, 99999));
        assert_eq!(item_bounds(&Number { repr: Repr::Packed, digits: 5, scale: 0, signed: true, signs: Signs::Ascii }, 3), b(-99999, 99999));
    }

    #[test]
    fn bounds_of_decimals() {
        use cobaltite_runtime::{Decimal, Form};
        let n = |value: i128, scale: i32| Expression::Number(Decimal::new(value, scale));
        let form = |integer, decimals| Form { integer, decimals };
        let binary = |operator, a: Expression, b: Expression, form| Expression::Binary { operator, left: Box::new(a), right: Box::new(b), form };
        let s = |value, scale| Scaled { bounds: Bounds { least: value, most: value }, scale };
        // 1.5 + 0.25 is 1.75, with the digits of the one which has more.
        let sum = |form| binary(Operator::Add, n(15, 1), n(25, 2), form);
        assert_eq!(bounds(&sum(form(3, 2)), Numbers::Exact, None), Some(s(175, 2)));
        assert_eq!(bounds(&sum(form(3, 2)), Numbers::Decimal, None), Some(s(175, 2)));
        // A decimal has the digits of its form: nothing may be cut off.
        assert_eq!(bounds(&sum(form(3, 1)), Numbers::Decimal, None), None);
        assert_eq!(bounds(&sum(form(0, 2)), Numbers::Decimal, None), None);
        // 1.5 * 0.25 is 0.375.
        let product = |form| binary(Operator::Multiply, n(15, 1), n(25, 2), form);
        assert_eq!(bounds(&product(form(3, 3)), Numbers::Exact, None), Some(s(375, 3)));
        assert_eq!(bounds(&product(form(3, 3)), Numbers::Decimal, None), Some(s(375, 3)));
        assert_eq!(bounds(&product(form(1, 2)), Numbers::Decimal, None), None);
        assert_eq!(bounds(&binary(Operator::Multiply, n(1500, 1), n(25, 2), form(1, 3)), Numbers::Decimal, None), None);
        // What has more than 38 digits is not in the code.
        assert_eq!(bounds(&binary(Operator::Multiply, n(LIMIT - 1, 0), n(10, 0), form(38, 0)), Numbers::Exact, None), None);
        // Division by a constant: with the decimals of the form, and cut off.
        let quotient = |form| binary(Operator::Divide, n(15, 1), n(2, 0), form);
        assert_eq!(bounds(&quotient(form(3, 2)), Numbers::Decimal, None), Some(s(75, 2)));
        assert_eq!(bounds(&binary(Operator::Divide, n(-15, 1), n(-2, 0), form(3, 2)), Numbers::Decimal, None), Some(s(75, 2)));
        assert_eq!(bounds(&binary(Operator::Divide, n(15, 1), n(4, 0), form(3, 2)), Numbers::Decimal, None), Some(s(37, 2)));
        // Only where the rules limit the decimals of a quotient, and not by zero.
        assert_eq!(bounds(&quotient(form(3, 2)), Numbers::Exact, None), None);
        assert_eq!(bounds(&quotient(form(3, 2)), Numbers::Forty, None), None);
        assert_eq!(bounds(&binary(Operator::Divide, n(15, 1), n(0, 0), form(3, 2)), Numbers::Decimal, None), None);
    }
}
