//! Intrinsic functions, and the date and time.

use std::cmp::Ordering;

use crate::{Decimal, Fault, Form, MAX_DIGITS};

/// Local time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub hundredths: u32,
    /// East of Greenwich.
    pub offset_minutes: i32,
}

impl Now {
    /// YYYYMMDD
    pub fn date(&self) -> i128 {
        self.year as i128 * 10000 + (self.month * 100 + self.day) as i128
    }

    /// YYYYDDD
    pub fn day(&self) -> i128 {
        let first = days_before(self.year as i64, 1, 1);
        self.year as i128 * 1000 + (self.days() - first + 1) as i128
    }

    fn days(&self) -> i64 {
        days_before(self.year as i64, self.month as i64, self.day as i64)
    }

    /// 1 for Monday.
    pub fn day_of_week(&self) -> i128 {
        // 1601-01-01 was a Monday.
        (self.days() - days_before(1601, 1, 1)).rem_euclid(7) as i128 + 1
    }

    /// HHMMSScc
    pub fn time(&self) -> i128 {
        ((self.hour * 100 + self.minute) * 10000 + self.second * 100 + self.hundredths) as i128
    }

    /// FUNCTION CURRENT-DATE
    pub fn text(&self) -> String {
        let sign = if self.offset_minutes < 0 { '-' } else { '+' };
        let offset = self.offset_minutes.abs();
        format!("{:08}{:08}{sign}{:02}{:02}", self.date(), self.time(), offset / 60, offset % 60)
    }
}

/// Days from some fixed day to this one, in the Gregorian calendar.
fn days_before(year: i64, month: i64, day: i64) -> i64 {
    // Years from March on, so that a leap day is the last one.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 + day
}

fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The last day which integer dates go to: 9999-12-31.
const LAST_DAY: i128 = 3_067_671;

fn integer_of(year: i64, month: i64, day: i64) -> i128 {
    (days_before(year, month, day) - days_before(1600, 12, 31)) as i128
}

fn year_of(date: i128) -> i64 {
    // It is this one or the one before.
    let guess = 1601 + (date as i64) / 365;
    (1601..=guess).rev().find(|&y| integer_of(y, 1, 1) <= date).unwrap_or(1601)
}

/// INTEGER-OF-DATE, from YYYYMMDD. 1 is the first of January of 1601. `None`
/// if there is no such day.
pub fn integer_of_date(date: i128) -> Option<i128> {
    let (year, month, day) = ((date / 10000) as i64, (date / 100 % 100) as i64, (date % 100) as i64);
    let is_valid = (16010101..=99991231).contains(&date) && (1..=12).contains(&month) && day >= 1;
    let days = [31, 28 + is_leap(year) as i64, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    (is_valid && day <= days[month as usize - 1]).then(|| integer_of(year, month, day))
}

/// DATE-OF-INTEGER
pub fn date_of_integer(n: i128) -> Option<i128> {
    if !(1..=LAST_DAY).contains(&n) {
        return None;
    }
    let year = year_of(n);
    let month = (1..=12).rev().find(|&m| integer_of(year, m, 1) <= n)?;
    Some((year as i128 * 100 + month as i128) * 100 + n - integer_of(year, month, 1) + 1)
}

/// INTEGER-OF-DAY, from YYYYDDD
pub fn integer_of_day(day: i128) -> Option<i128> {
    let (year, n) = ((day / 1000) as i64, day % 1000);
    let last = 365 + is_leap(year) as i128;
    ((1601..=9999).contains(&year) && (1..=last).contains(&n)).then(|| integer_of(year, 1, 1) + n - 1)
}

/// DAY-OF-INTEGER
pub fn day_of_integer(n: i128) -> Option<i128> {
    if !(1..=LAST_DAY).contains(&n) {
        return None;
    }
    let year = year_of(n);
    Some(year as i128 * 1000 + n - integer_of(year, 1, 1) + 1)
}

/// NUMVAL: a number with spaces around it and its sign, which can be after
/// it, also as CR or DB. `with_currency`: NUMVAL-C, which also allows `$` and
/// commas.
pub fn numval(text: &[u8], with_currency: bool) -> Option<Decimal> {
    let text = std::str::from_utf8(text).ok()?.trim_matches(' ').to_uppercase();
    let mut rest = text.as_str();
    let mut negative = None;
    if let Some(r) = rest.strip_prefix(['+', '-']) {
        negative = Some(rest.starts_with('-'));
        rest = r.trim_start_matches(' ');
    }
    for (sign, is_negative) in [("+", false), ("-", true), ("CR", true), ("DB", true)] {
        if let Some(r) = rest.strip_suffix(sign) {
            if negative.is_some() {
                return None;
            }
            negative = Some(is_negative);
            rest = r.trim_end_matches(' ');
            break;
        }
    }
    let mut digits = rest.to_string();
    if with_currency {
        digits = rest.strip_prefix('$').unwrap_or(rest).trim_start_matches(' ').to_string();
        let (whole, decimals) = digits.split_once('.').unwrap_or((&digits, ""));
        if whole.starts_with(',') || whole.ends_with(',') || decimals.contains(',') {
            return None;
        }
        digits = digits.replace(',', "");
    }
    let (whole, decimals) = digits.split_once('.').unwrap_or((&digits, ""));
    let count = whole.len() + decimals.len();
    if count == 0 || count > 18 || !whole.bytes().chain(decimals.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value: i128 = format!("{whole}{decimals}").parse().ok()?;
    Some(Decimal::new(if negative == Some(true) { -value } else { value }, decimals.len() as i32))
}

/// What GnuCOBOL makes of a number which is typed in: spaces and commas do not
/// matter, and nothing at all is zero.
pub fn typed_number(text: &[u8]) -> Option<Decimal> {
    let text: String = text.iter().filter(|b| !matches!(b, b' ' | b',')).map(|b| char::from(*b)).collect();
    let digits = text.trim_start_matches(['+', '-']);
    match digits.is_empty() || text.len() - digits.len() > 1 {
        true => (digits.is_empty() && text.is_empty()).then_some(Decimal::ZERO),
        false => Decimal::parse(&text),
    }
}

/// Cut off, or rounded down.
pub fn integer_part(n: Decimal, down: bool) -> Result<Decimal, Fault> {
    let part = n.divided_by(Decimal::new(1, 0), Form { integer: MAX_DIGITS, decimals: 0 })?;
    if down && n.compare(part) == Ordering::Less {
        return part.plus(Decimal::new(-1, 0), Form { integer: MAX_DIGITS, decimals: 0 });
    }
    Ok(part)
}

/// What is left of a division with an integer quotient: rounded down for MOD,
/// cut off for REM.
pub fn remainder(a: Decimal, b: Decimal, down: bool) -> Result<Decimal, Fault> {
    if b.is_zero() {
        return Err(Fault::DivisionByZero);
    }
    let decimals = a.scale.max(b.scale).max(0);
    let whole = |n: Decimal| (n.value).checked_mul(10i128.checked_pow((decimals - n.scale) as u32)?);
    let (Some(x), Some(y)) = (whole(a), whole(b)) else { return Err(Fault::TooLarge) };
    let rest = x % y;
    let rest = if down && rest != 0 && (rest < 0) != (y < 0) { rest + y } else { rest };
    Ok(Decimal::new(rest, decimals))
}

/// FACTORIAL, as far as there are digits for it.
pub fn factorial(n: i128) -> Option<i128> {
    (0..=28).contains(&n).then(|| (1..=n).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(integer_of_date(16010101), Some(1));
        assert_eq!(integer_of_date(99991231), Some(LAST_DAY));
        assert_eq!(integer_of_date(20230229), None);
        assert_eq!(integer_of_date(20240230), None);
        for n in (1..=LAST_DAY).step_by(97).chain(150_000..152_000) {
            assert_eq!(integer_of_date(date_of_integer(n).unwrap()), Some(n));
            assert_eq!(integer_of_day(day_of_integer(n).unwrap()), Some(n));
        }
        assert_eq!((date_of_integer(154_557), integer_of_day(2023366)), (Some(20240229), None));
        let now = Now {
            year: 2024, month: 2, day: 29, hour: 3, minute: 4, second: 5, hundredths: 6, offset_minutes: -210,
        };
        assert_eq!((now.day(), now.day_of_week(), now.text().as_str()), (2024060, 4, "2024022903040506-0330"));
    }

    #[test]
    fn numbers_in_text() {
        let n = |text: &str| numval(text.as_bytes(), false).map(|n| (n.value, n.scale));
        assert_eq!(n(" - 12.50 "), Some((-1250, 2)));
        assert_eq!((n("12CR"), n(" 7 -"), n(".5"), n("5.")), (Some((-12, 0)), Some((-7, 0)), Some((5, 1)), Some((5, 0))));
        assert_eq!((n(""), n("."), n("1 2"), n("-1-"), n("1,2"), n("A")), (None, None, None, None, None, None));
        assert_eq!(numval(b" -$1,234.5", true).map(|n| (n.value, n.scale)), Some((-12345, 1)));
    }

    #[test]
    fn divisions() {
        let d = Decimal::new;
        let same = |a: Result<Decimal, Fault>, b: Decimal| assert_eq!(a.unwrap().compare(b), Ordering::Equal);
        same(integer_part(d(-15, 1), true), d(-2, 0));
        same(integer_part(d(-15, 1), false), d(-1, 0));
        same(integer_part(d(-20, 1), true), d(-2, 0));
        same(remainder(d(-11, 0), d(5, 0), true), d(4, 0));
        same(remainder(d(-11, 0), d(5, 0), false), d(-1, 0));
        same(remainder(d(75, 1), d(2, 0), false), d(15, 1));
    }
}
