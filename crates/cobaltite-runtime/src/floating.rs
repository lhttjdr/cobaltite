//! COMP-1 and COMP-2: the binary floating-point numbers of GnuCOBOL, and the
//! hexadecimal ones of the mainframe.

use std::cmp::Ordering;

use num_bigint::{BigInt, Sign};
use num_traits::{Signed, ToPrimitive, Zero};

use crate::decimal::big_power;
use crate::float::{significant, LONG, SHORT};
use crate::{Exact, Fault, Float};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Floating {
    /// COMP-1, with 4 bytes.
    Short,
    /// COMP-2, with 8 bytes.
    Long,
    /// The same for the mainframe, with the first byte first.
    HexadecimalShort,
    HexadecimalLong,
}

/// Two numbers are the same if they differ by less than this part of the
/// first one.
const TOLERANCE: f64 = 1e-7;

/// The binary number which the client of Oracle gives for a NUMBER, often not the nearest one: 1.9 is 190 * 0.01 there, one unit above it.
/// The guides have only that "FLOAT stores binary (not decimal) numbers" (Pro*COBOL Programmer's Guide 10.2, 4-5). This is the arithmetic
/// which gives each measured number of the client of Oracle Database Free 23.26.4, bit for bit
/// (design/probes/procobol-sqlca/oci-9.txt, oci-10.txt, oci-14.txt, oci-16.txt):
///
/// - The NUMBER has digits of base 100. The first 8 are taken in groups of 4 from the last one, and the products of each group and
///   its power of 100 are added, the first group first.
/// - The 9th digit rounds, from 50 on, where the first one is below 10; else it is cut, and those after it always are.
/// - The powers of 100 are the nearest numbers. Where the exponent is beyond 15, the sum is made at 15 and then multiplied with
///   100 to the 64, 32, 16, 8, 4, 2 and 1, as the rest needs them; below -15 with 0.01 to them.
pub fn as_oracle(number: &Exact) -> f64 {
    let (value, scale) = number.parts();
    let mut digits = value.magnitude().to_string();
    if digits == "0" {
        return 0.0;
    }
    // The power of 100 of the last pair of digits.
    let mut last = -i64::from(scale);
    if last % 2 != 0 {
        digits.push('0');
        last -= 1;
    }
    last /= 2;
    if digits.len() % 2 != 0 {
        digits.insert(0, '0');
    }
    let mut pairs: Vec<u32> = digits.as_bytes().chunks(2).map(|c| u32::from(c[0] - b'0') * 10 + u32::from(c[1] - b'0')).collect();
    let exponent = last + pairs.len() as i64 - 1;
    while pairs.last() == Some(&0) {
        pairs.pop();
    }
    let power = |n: i64| format!("1e{}", 2 * n).parse::<f64>().expect("is a number");
    let start = exponent.clamp(-15, 15);
    let first = &pairs[..pairs.len().min(8)];
    let mut at = start + 1;
    let mut sum = 0.0;
    let (head, rest) = first.split_at(first.len() % 4);
    for group in std::iter::once(head).chain(rest.chunks(4)).filter(|g| !g.is_empty()) {
        at -= group.len() as i64;
        sum += f64::from(group.iter().fold(0, |n, d| n * 100 + d)) * power(at);
    }
    if pairs[0] < 10 && pairs.get(8).is_some_and(|d| *d >= 50) {
        sum += power(start - 7);
    }
    let beyond = (exponent - start).abs();
    for bit in (0..7).rev().map(|n| 1 << n).filter(|bit| beyond & bit != 0) {
        sum *= power(if exponent > 0 { bit } else { -bit });
    }
    if value.sign() == Sign::Minus { -sum } else { sum }
}

impl Floating {
    pub fn is_hexadecimal(self) -> bool {
        matches!(self, Floating::HexadecimalShort | Floating::HexadecimalLong)
    }

    /// All of its decimals. Infinity, and what is not a number, are not valid.
    pub fn get(self, bytes: &[u8]) -> Result<Exact, Fault> {
        let value = match self {
            Floating::Short => f32::from_le_bytes(bytes.try_into().expect("4 bytes")).into(),
            Floating::Long => f64::from_le_bytes(bytes.try_into().expect("8 bytes")),
            Floating::HexadecimalShort | Floating::HexadecimalLong => return Ok(Float::exact_of_bytes(bytes)),
        };
        if value.is_finite() { Ok(exact(value)) } else { Err(Fault::NotNumeric) }
    }

    /// What is moved to an item in fixed point, and whether it is rounded
    /// there. For IBM see "Conversions and precision" in the Enterprise COBOL
    /// Programming Guide.
    pub(crate) fn fixed(self, bytes: &[u8]) -> Result<(Exact, bool), Fault> {
        let value = self.get(bytes)?;
        Ok(match self {
            Floating::Short | Floating::Long => (value, false),
            Floating::HexadecimalShort => (significant(&value, 9).into(), true),
            Floating::HexadecimalLong => (significant(&value, 18).into(), true),
        })
    }

    /// Does not store anything if the number is too large.
    pub fn put(self, bytes: &mut [u8], number: &Exact) -> Result<(), Fault> {
        if self.is_hexadecimal() {
            let digits = if self == Floating::HexadecimalShort { SHORT } else { LONG };
            let value = Float::nearest(number, digits)?;
            bytes.copy_from_slice(&value.to_bytes()[..bytes.len()]);
            return Ok(());
        }
        let value = nearest_to_zero(number);
        match self {
            // This one is rounded.
            Floating::Short if (value as f32).is_finite() => bytes.copy_from_slice(&(value as f32).to_le_bytes()),
            Floating::Long if value.is_finite() => bytes.copy_from_slice(&value.to_le_bytes()),
            _ => return Err(Fault::OutOfRange),
        }
        Ok(())
    }

    /// The same, but at the nearest binary number, an even one where two are as near, as for a receiver of an
    /// arithmetic statement of Micro Focus with ARITHMETIC"MF": "the result of a floating-point operation is always
    /// rounded" (HRLHLHDPF60R; point UAR001 of docs/unspecified-behaviour.md). Those of the mainframe are as [`Floating::put`].
    pub fn put_nearest(self, bytes: &mut [u8], number: &Exact) -> Result<(), Fault> {
        if self.is_hexadecimal() {
            return self.put(bytes, number);
        }
        let (value, scale) = number.parts();
        // Parsing a decimal rounds it to the nearest one, an even one where two are as near.
        let text = format!("{value}e{}", -i64::from(scale));
        match self {
            Floating::Short => match text.parse::<f32>() {
                Ok(v) if v.is_finite() => bytes.copy_from_slice(&v.to_le_bytes()),
                _ => return Err(Fault::OutOfRange),
            },
            _ => match text.parse::<f64>() {
                Ok(v) if v.is_finite() => bytes.copy_from_slice(&v.to_le_bytes()),
                _ => return Err(Fault::OutOfRange),
            },
        }
        Ok(())
    }

    /// The same, as the client of Oracle gives a NUMBER to a host variable of COMP-1 or COMP-2 ([`as_oracle`]); a COMP-1 is made from the
    /// number for a COMP-2, at the nearest one.
    pub fn put_as_oracle(self, bytes: &mut [u8], number: &Exact) -> Result<(), Fault> {
        if self.is_hexadecimal() {
            return self.put(bytes, number);
        }
        let value = as_oracle(number);
        match self {
            Floating::Short if (value as f32).is_finite() => bytes.copy_from_slice(&(value as f32).to_le_bytes()),
            Floating::Long if value.is_finite() => bytes.copy_from_slice(&value.to_le_bytes()),
            _ => return Err(Fault::OutOfRange),
        }
        Ok(())
    }

    /// What a MOVE gives it: with `run.moved-floats` = nearest the nearest binary number, which can be above the decimal one, and
    /// else as [`Floating::put`] (`with_nearest_floats` of number.rs).
    pub fn put_moved(self, bytes: &mut [u8], number: &Exact) -> Result<(), Fault> {
        if crate::number::has_nearest_floats() { self.put_nearest(bytes, number) } else { self.put(bytes, number) }
    }

    /// Whether `above / below` gives the same bytes as the nearest number and as the cut one, the next towards zero: no page of
    /// Micro Focus tells which of the two an arithmetic statement stores (point UAR001). False if it is too large.
    pub fn stores_alike(self, above: i128, below: i128) -> bool {
        if below == 0 {
            return false;
        }
        let (above, below) = (BigInt::from(above).abs(), BigInt::from(below).abs());
        // With at least 40 digits, as the register of ARITHMETIC"MF" has them (HRLHLPDF603S005).
        let scale = 40 + below.to_string().len() as u32;
        let number = Exact::new(&above * big_power(scale) / &below, scale as i32);
        let mut bytes = vec![0; if matches!(self, Floating::Short | Floating::HexadecimalShort) { 4 } else { 8 }];
        if self.put_nearest(&mut bytes, &number).is_err() {
            return false;
        }
        // The nearest one is the cut one if it is not further from zero.
        let Ok(stored) = self.get(&bytes) else { return false };
        let (value, scale) = stored.parts();
        let ten = big_power(scale.unsigned_abs());
        if scale < 0 { value.abs() * ten * below <= above } else { value.abs() * below <= above * ten }
    }

    /// As Micro Focus has it: like `PIC -.9(8)E-99` and `PIC -.9(18)E-99`.
    pub(crate) fn display_with_exponent(self, bytes: &[u8]) -> Result<String, Fault> {
        let digits = if matches!(self, Floating::Short | Floating::HexadecimalShort) { 8 } else { 18 };
        Ok(with_exponent(&self.get(bytes)?, digits))
    }

    /// As JSON GENERATE and XML GENERATE of IBM write it: like `PIC -9.9(8)E+99` and
    /// `PIC -9.9(17)E+99`, without the space for a sign.
    pub fn generated(self, bytes: &[u8]) -> Result<String, Fault> {
        let decimals = if matches!(self, Floating::Short | Floating::HexadecimalShort) { 8 } else { 17 };
        let number = significant(&self.get(bytes)?, decimals + 1);
        let text = number.value.unsigned_abs().to_string();
        let exponent = if number.is_zero() { 0 } else { text.len() as i32 - 1 - number.scale };
        let sign = if number.is_negative() { "-" } else { "" };
        Ok(format!("{sign}{}.{:0<decimals$}E{}{:02}", &text[..1], &text[1..], if exponent < 0 { '-' } else { '+' }, exponent.abs()))
    }

    /// With 15 digits, rounded half away from zero, as the client of Oracle sends a host variable of COMP-1 or COMP-2 (measured with that of
    /// Oracle Database Free 23.26.4, design/probes/procobol-sqlca/oci-4.txt and oci-10.txt), and with an exponent as [`Floating::display`].
    pub fn with_15_digits(self, bytes: &[u8]) -> Result<String, Fault> {
        let number = significant(&self.get(bytes)?, 15);
        let text = number.value.unsigned_abs().to_string();
        let exponent = if number.is_zero() { 0 } else { text.len() as i32 - 1 - number.scale };
        let sign = if number.is_negative() { "-" } else { "" };
        let with_point = |before: &str, after: &str| if after.is_empty() { before.to_string() } else { format!("{before}.{after}") };
        Ok(sign.to_string()
            + &match exponent {
                -4..=-1 => format!("0.{}{text}", "0".repeat((-1 - exponent) as usize)),
                0..=15 if text.len() <= exponent as usize => format!("{text}{}", "0".repeat(exponent as usize + 1 - text.len())),
                0..=15 => with_point(&text[..=exponent as usize], &text[exponent as usize + 1..]),
                _ => format!("{}E{}{:02}", with_point(&text[..1], &text[1..]), if exponent < 0 { '-' } else { '+' }, exponent.abs()),
            })
    }

    /// With as many digits as are certain, and an exponent if it needs one.
    /// Those of IBM are like `PIC -.9(8)E-99` and `PIC -.9(17)E-99`.
    pub(crate) fn display(self, bytes: &[u8]) -> Result<String, Fault> {
        let value = self.get(bytes)?;
        let digits = match self {
            Floating::Short => 8,
            Floating::Long => 16,
            Floating::HexadecimalShort => return Ok(with_exponent(&value, 8)),
            Floating::HexadecimalLong => return Ok(with_exponent(&value, 17)),
        };
        let value = nearest_to_zero(&value);
        let text = format!("{value:.*e}", digits - 1);
        let (number, exponent) = text.split_once('e').expect("has an exponent");
        let exponent: i32 = exponent.parse().expect("is a small number");
        let without_zeros = |n: &str| match n.contains('.') {
            true => n.trim_end_matches('0').trim_end_matches('.').to_string(),
            false => n.to_string(),
        };
        if (-4..digits as i32).contains(&exponent) {
            return Ok(without_zeros(&format!("{value:.*}", (digits as i32 - 1 - exponent) as usize)));
        }
        let sign = if exponent < 0 { '-' } else { '+' };
        Ok(format!("{}E{sign}{:02}", without_zeros(number), exponent.abs()))
    }
}

/// With as many digits after the point, where the first one is not zero.
fn with_exponent(value: &Exact, digits: usize) -> String {
    let number = significant(value, digits);
    let text = number.value.unsigned_abs().to_string();
    let exponent = if number.is_zero() { 0 } else { text.len() as i32 - number.scale };
    let sign = |is_negative| if is_negative { '-' } else { ' ' };
    format!("{}.{text:0<digits$}E{}{:02}", sign(number.is_negative()), sign(exponent < 0), exponent.abs())
}

/// Compares two numbers if one is in floating point, and the other one is
/// too, or has decimals.
pub fn compare_floating(a: f64, b: f64) -> Ordering {
    if a == b || (a - b).abs() < TOLERANCE * a.abs() {
        return Ordering::Equal;
    }
    a.total_cmp(&b)
}

fn exact(value: f64) -> Exact {
    if value == 0.0 {
        return Exact::new(BigInt::ZERO, 0);
    }
    let bits = value.to_bits();
    let (field, fraction) = ((bits >> 52 & 0x7FF) as i32, bits & ((1 << 52) - 1));
    let (digits, power) = if field == 0 { (fraction, -1074) } else { (fraction | 1 << 52, field - 1075) };
    of_power(if value < 0.0 { -(digits as i64) } else { digits as i64 }, power)
}

/// `digits * 2^power`
pub(crate) fn of_power(digits: i64, power: i32) -> Exact {
    let zeros = if digits == 0 { 0 } else { digits.trailing_zeros().min(power.min(0).unsigned_abs()) };
    let (digits, power) = (BigInt::from(digits >> zeros), power + zeros as i32);
    match u32::try_from(power) {
        Ok(power) => Exact::new(digits << power, 0),
        // With as many fives it is divided by a power of ten.
        Err(_) => Exact::new(digits * BigInt::from(5).pow(power.unsigned_abs()), -power),
    }
}

/// The next number to it which is not further from zero, or infinity.
pub fn nearest_to_zero(number: &Exact) -> f64 {
    let (value, scale) = number.parts();
    if value.is_zero() {
        return 0.0;
    }
    let ten = big_power(scale.unsigned_abs());
    let (above, below) = if scale < 0 { (value.abs() * ten, BigInt::from(1)) } else { (value.abs(), ten) };
    // So that the quotient has 54 or 55 bits.
    let shift = 54 - (above.bits() as i64 - below.bits() as i64);
    let quotient = if shift >= 0 { (above << shift) / below } else { above / (below << -shift) };
    let extra = quotient.bits() as i64 - 53;
    let digits = (quotient >> extra).to_u64().expect("has 53 bits") as f64;
    let power = (extra - shift).clamp(-2200, 2200) as i32;
    // In two steps, as the power alone can be too small.
    let size = digits * 2f64.powi(power / 2) * 2f64.powi(power - power / 2);
    if value.sign() == Sign::Minus { -size } else { size }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Arithmetic, Decimal};

    fn stored(f: Floating, text: &str) -> Vec<u8> {
        let mut bytes = vec![0; if f == Floating::Short { 4 } else { 8 }];
        f.put(&mut bytes, &Decimal::parse(text).unwrap().into()).unwrap();
        bytes
    }

    /// The bytes and the texts are those of cobc 3.2.
    #[test]
    fn as_gnucobol_has_them() {
        let all: [(&str, u64, u32, &str, &str); 10] = [
            ("0.1", 4591870180066957721, 1036831949, "0.09999999999999999", "0.1"),
            ("0.7", 4604480259023595110, 1060320051, "0.7", "0.69999999"),
            ("-1.1", 13831004815617530265, 3213675725, "-1.1", "-1.1"),
            ("0.00001", 4532020583610935536, 925353388, "9.999999999999999E-06", "9.9999997E-06"),
            ("99999.99999", 4681608360883487653, 1203982336, "99999.99999", "100000"),
            ("16777217", 4715268810125344768, 1266679808, "16777217", "16777216"),
            ("9007199254740993", 4845873199050653696, 1509949440, "9007199254740992", "9.0071993E+15"),
            ("0.000000000000000123", 4368977511684508934, 621662001, "1.23E-16", "1.23E-16"),
            ("976162274012822867488286928", 5010601701338903262, 1816780186, "9.761622740128228E+26", "9.7616229E+26"),
            ("0", 0, 0, "0", "0"),
        ];
        for (text, long, short, shown, shown_short) in all {
            let (a, b) = (stored(Floating::Long, text), stored(Floating::Short, text));
            assert_eq!((a.as_slice(), b.as_slice()), (&long.to_le_bytes()[..], &short.to_le_bytes()[..]), "{text}");
            assert_eq!(Floating::Long.display(&a).unwrap(), shown);
            assert_eq!(Floating::Short.display(&b).unwrap(), shown_short);
        }
    }

    #[test]
    fn exact_values() {
        for value in [1.0, -0.1, 1e300, 1e-300, f64::MAX, f64::MIN_POSITIVE, 123456.789, 5e-324] {
            assert_eq!(nearest_to_zero(&exact(value)), value);
        }
        let huge = Exact::new(big_power(300), 0);
        assert_eq!(Floating::Short.put(&mut [0; 4], &huge), Err(Fault::OutOfRange));
        assert!(Floating::Long.put(&mut [0; 8], &Exact::new(big_power(309), 0)).is_err());
        assert!(Floating::Long.put(&mut [0; 8], &Exact::new(BigInt::from(1), 400)).is_ok());
        assert_eq!(Floating::Long.get(&f64::NAN.to_le_bytes()).unwrap_err(), Fault::NotNumeric);
    }

    #[test]
    fn those_of_ibm() {
        let long = |text: &str| {
            let mut bytes = [0; 8];
            Floating::HexadecimalLong.put(&mut bytes, &Decimal::parse(text).unwrap().into()).unwrap();
            Floating::HexadecimalLong.display(&bytes).unwrap()
        };
        assert_eq!(long("1.5"), " .15000000000000000E 01");
        assert_eq!(long("-0.00123"), "-.12300000000000000E-02");
        assert_eq!(long("0"), " .00000000000000000E 00");
        let mut bytes = [0; 4];
        let short = Floating::HexadecimalShort;
        short.put(&mut bytes, &Decimal::parse("0.1").unwrap().into()).unwrap();
        assert_eq!((bytes, short.display(&bytes).unwrap().as_str()), ([0x40, 0x19, 0x99, 0x9A], " .10000002E 00"));
        assert_eq!(short.fixed(&bytes).unwrap().0.decimal().map(|d| (d.value, d.scale)), Some((100000024, 9)));
        short.put(&mut bytes, &Decimal::parse("99999999.9").unwrap().into()).unwrap();
        assert_eq!(short.display(&bytes).unwrap(), " .10000000E 09");
        assert_eq!(short.put(&mut bytes, &Exact::new(big_power(76), 0)), Err(Fault::OutOfRange));
    }

    /// A receiver of arithmetic of Micro Focus gets the nearest number, an even one at a tie, as "the result of a
    /// floating-point operation is always rounded" (HRLHLHDPF60R, point UAR001); `put` gives the next toward zero.
    #[test]
    fn nearest_for_micro_focus_hrlhlhdpf60r() {
        let long = |n: &Exact, nearest: bool| {
            let mut bytes = [0; 8];
            if nearest { Floating::Long.put_nearest(&mut bytes, n) } else { Floating::Long.put(&mut bytes, n) }.unwrap();
            u64::from_le_bytes(bytes)
        };
        // 0.1 of a COMP-2 times 3, in 40 digits.
        let product = Exact::new("2999999999999999750199819459339778404683".parse().unwrap(), 40);
        assert_eq!((long(&product, true), long(&product, false)), (0x3FD3333333333333, 0x3FD3333333333332));
        let tie = Exact::new(9007199254740995i64.into(), 0);
        assert_eq!((long(&tie, true), long(&tie, false)), (0x4340000000000002, 0x4340000000000001));
        assert_eq!(long(&Exact::new((-15).into(), 1), true), (-1.5f64).to_bits());
        let mut bytes = [0; 4];
        Floating::Short.put_nearest(&mut bytes, &Decimal::parse("0.1").unwrap().into()).unwrap();
        assert_eq!(u32::from_le_bytes(bytes), 0x3DCCCCCD);
        assert_eq!(Floating::Short.put_nearest(&mut bytes, &Exact::new(big_power(39), 0)), Err(Fault::OutOfRange));
        assert_eq!(Floating::Long.put_nearest(&mut [0; 8], &Exact::new(big_power(309), 0)), Err(Fault::OutOfRange));
    }

    /// The numbers which the client of Oracle gave for a NUMBER, all of design/probes/procobol-sqlca/oci-16.txt: by a fetch, and by a block and CALL
    /// (Pro*COBOL Programmer's Guide 10.2, 4-5).
    #[test]
    fn numbers_as_the_client_of_oracle_gives_them_4_5() {
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let mut compared = 0;
        for line in include_str!("../../../design/probes/procobol-sqlca/oci-16.txt").lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (text, double, float) = match words[..] {
                ["fetch", text, .., double, float, "0"] => (text, Some(double), Some(float).filter(|f| *f != "-")),
                ["block" | "call", "8", text, double, "0"] => (text, Some(double), None),
                ["block" | "call", "4", text, float, "0"] => (text, None, Some(float)),
                // The two statements which make and drop the procedure for CALL, and a float beyond its range.
                ["SEND", ..] => continue,
                _ => {
                    assert!(line.contains("ORA-01426"), "{line}");
                    continue;
                }
            };
            let (text, divisor) = text.split_once('/').unwrap_or((text, "1"));
            let (digits, exponent) = text.split_once('E').unwrap_or((text, "0"));
            let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
            let value: BigInt = format!("{whole}{decimals}").parse().unwrap();
            // A quotient with more digits than the client takes.
            let more = if divisor == "1" { 0 } else { 40 };
            let value = value * big_power(more) / divisor.parse::<BigInt>().unwrap();
            let number = Exact::new(value, decimals.len() as i32 - exponent.parse::<i32>().unwrap() + more as i32);
            let mut bytes = [0; 8];
            if let Some(double) = double {
                Floating::Long.put_as_oracle(&mut bytes, &number).unwrap();
                assert_eq!(hex(&bytes), double, "{line}");
                compared += 1;
            }
            if let Some(float) = float {
                Floating::Short.put_as_oracle(&mut bytes[..4], &number).unwrap();
                assert_eq!(hex(&bytes[..4]), float, "{line}");
                compared += 1;
            }
        }
        assert_eq!(compared, 10194);
    }

    /// 8.7, the example of HRCDRHCDIR8R, is 8.69999980926513671875 in a COMP-1 as the nearest and as the cut number; 1.1 is not
    /// the same in both, and 7.7 is in 24 bits but not in 53.
    #[test]
    fn stored_alike_hrcdrhcdir8r() {
        let alike = |f: Floating, tenths: i128| f.stores_alike(tenths, 10);
        assert!(alike(Floating::Short, 87) && alike(Floating::Short, -87) && !alike(Floating::Short, 11));
        assert!(alike(Floating::Short, 77) && !alike(Floating::Long, 77));
        assert!(alike(Floating::Long, 25) && alike(Floating::Long, 0) && Floating::Long.stores_alike(1, 4));
        assert!(Floating::Short.stores_alike(16777216, 1) && Floating::Short.stores_alike(16777217, 1) && !Floating::Short.stores_alike(16777219, 1));
        assert!(!Floating::Short.stores_alike(1, 0));
        assert!(Floating::HexadecimalShort.stores_alike(15, 10) && !Floating::HexadecimalShort.stores_alike(1, 10));
    }

    #[test]
    fn comparison() {
        assert!(compare_floating(1.0, 1.0 + 0.99e-7).is_eq());
        assert!(compare_floating(1.0, 1.0 + 1.01e-7).is_lt());
        assert!(compare_floating(0.0, 1e-30).is_lt());
        assert!(compare_floating(0.0, -0.0).is_eq());
        assert!(compare_floating(-2.0, -2.1).is_gt());
    }
}
