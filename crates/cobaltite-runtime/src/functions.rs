//! Intrinsic functions, and the date and time.

use std::cmp::Ordering;

use cobaltite_rules::NumvalFSign;

use crate::{Arithmetic, Decimal, Elementary, Fault, Form, MAX_DIGITS};

/// The date and the time which programs get: those of this computer, or what the run-time configuration of
/// Micro Focus sets in their place ([`crate::configuration::Warp`]).
pub fn now() -> Now {
    let now = computer_now();
    crate::configuration::warp().map_or(now, |w| w.apply(now))
}

/// The time of this computer.
pub fn computer_now() -> Now {
    use chrono::{Datelike, Timelike};
    let t = chrono::Local::now();
    Now {
        year: t.year(),
        month: t.month(),
        day: t.day(),
        hour: t.hour(),
        minute: t.minute(),
        second: t.second(),
        hundredths: t.timestamp_subsec_millis().min(999) / 10,
        offset_minutes: t.offset().local_minus_utc() / 60,
    }
}

/// What ACCEPT FROM gets of the date and time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    /// YYMMDD
    Date,
    /// YYYYMMDD
    LongDate,
    /// YYDDD
    Day,
    /// YYYYDDD
    LongDay,
    DayOfWeek,
    /// HHMMSScc
    Time,
}

impl Clock {
    /// The number, and how many digits it has.
    pub fn of(self, now: &Now) -> (i128, u32) {
        match self {
            Clock::Date => (now.date() % 1_000_000, 6),
            Clock::LongDate => (now.date(), 8),
            Clock::Day => (now.day() % 100_000, 5),
            Clock::LongDay => (now.day(), 7),
            Clock::DayOfWeek => (now.day_of_week(), 1),
            Clock::Time => (now.time(), 8),
        }
    }
}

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

    /// Since midnight.
    pub fn seconds(&self) -> Decimal {
        let whole = (self.hour * 60 + self.minute) * 60 + self.second;
        Decimal::new((whole * 100 + self.hundredths) as i128, 2)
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

/// YEAR-TO-YYYY: the year with these last two digits in the 100 years which end
/// `later` years after this one.
pub fn full_year(year: i128, later: i128, now: i128) -> Option<i128> {
    let last = now.checked_add(later)?;
    let is_valid = (0..=99).contains(&year) && (1601..=9999).contains(&now) && (1700..=9999).contains(&last);
    is_valid.then(|| last - (last - year).rem_euclid(100))
}

/// Which argument of YEAR-TO-YYYY and the like is wrong where [`full_year`] gives nothing: the number, the years after this one,
/// or this year. Only an argument which was `given`.
pub fn wrong_of_full_year(year: i128, now: i128, given: usize) -> usize {
    let wrong = if !(0..=99).contains(&year) { 0 } else if (1601..=9999).contains(&now) { 1 } else { 2 };
    wrong.min(given - 1)
}

/// TEST-DATE-YYYYMMDD: 1 if the year is wrong, 2 for the month, 3 for the day.
pub fn date_error(date: i128) -> i128 {
    let (year, month) = (date.div_euclid(10000), date.rem_euclid(10000) / 100);
    match integer_of_date(date) {
        Some(_) => 0,
        None if !(1601..=9999).contains(&year) => 1,
        None if !(1..=12).contains(&month) => 2,
        None => 3,
    }
}

/// TEST-DAY-YYYYDDD: 1 if the year is wrong, 2 for the day.
pub fn day_error(day: i128) -> i128 {
    match integer_of_day(day) {
        Some(_) => 0,
        None if !(1601..=9999).contains(&day.div_euclid(1000)) => 1,
        None => 2,
    }
}

/// NUMVAL: a number with spaces around it and its sign, which can be after
/// it, also as CR or DB. `currency`: NUMVAL-C, which also allows this sign and
/// commas.
pub fn numval(text: &[u8], currency: Option<&[u8]>) -> Option<Decimal> {
    numval_with(text, currency, 18)
}

fn numval_with(text: &[u8], currency: Option<&[u8]>, most: usize) -> Option<Decimal> {
    // Each byte as a character: a currency string has the bytes of the encoding of the source.
    let characters = |bytes: &[u8]| bytes.iter().map(|b| char::from(*b)).collect::<String>();
    let text = characters(text);
    let mut rest = text.trim_matches(' ');
    let mut negative = None;
    if let Some(r) = rest.strip_prefix(['+', '-']) {
        negative = Some(rest.starts_with('-'));
        rest = r.trim_start_matches(' ');
    }
    for (sign, is_negative) in [("+", false), ("-", true), ("CR", true), ("DB", true)] {
        let before = rest.len().checked_sub(sign.len()).and_then(|at| rest.split_at_checked(at));
        if let Some((r, _)) = before.filter(|(_, end)| end.eq_ignore_ascii_case(sign)) {
            if negative.is_some() {
                return None;
            }
            negative = Some(is_negative);
            rest = r.trim_end_matches(' ');
            break;
        }
    }
    let mut digits = rest.to_string();
    if let Some(currency) = currency {
        digits = rest.strip_prefix(characters(currency).as_str()).unwrap_or(rest).trim_start_matches(' ').to_string();
        let (whole, decimals) = digits.split_once('.').unwrap_or((&digits, ""));
        // Each comma between digits (HRLHLHPDF738IMG, HRLHLHPDF739IMG), none after the point.
        if (!whole.is_empty() && whole.split(',').any(str::is_empty)) || decimals.contains(',') {
            return None;
        }
        digits = digits.replace(',', "");
    }
    let (whole, decimals) = digits.split_once('.').unwrap_or((&digits, ""));
    let count = whole.len() + decimals.len();
    if count == 0 || count > most || !whole.bytes().chain(decimals.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value: i128 = format!("{whole}{decimals}").parse().ok()?;
    Some(Decimal::new(if negative == Some(true) { -value } else { value }, decimals.len() as i32))
}

/// TEST-NUMVAL: 0 if [`numval`] gets a number from it, or else the position of
/// the first character which is wrong. It is the one after the last if
/// something is missing. `only_capitals`: CR and DB cannot have small letters, which
/// GnuCOBOL only wants here and not in NUMVAL.
pub fn numval_error(text: &[u8], currency: Option<&[u8]>, only_capitals: bool) -> usize {
    numval_error_with(text, currency, 18, if only_capitals { Credit::Capitals } else { Credit::AnyCase }, true)
}

/// How CR and DB can be written.
#[derive(Clone, Copy, PartialEq)]
enum Credit {
    AnyCase,
    Capitals,
    Not,
}

/// `signs_after`: the sign can come after the number, also as CR or DB.
fn numval_error_with(text: &[u8], currency: Option<&[u8]>, most: usize, credit: Credit, signs_after: bool) -> usize {
    let at = |i: usize| text.get(i).map(|b| if credit == Credit::AnyCase { b.to_ascii_uppercase() } else { *b });
    let after_spaces = |mut i: usize| {
        while at(i) == Some(b' ') {
            i += 1;
        }
        i
    };
    let mut i = after_spaces(0);
    let has_sign = matches!(at(i), Some(b'+' | b'-'));
    if has_sign {
        i = after_spaces(i + 1);
    }
    if let Some(currency) = currency.filter(|c| text[i.min(text.len())..].starts_with(c)) {
        i = after_spaces(i + currency.len());
    }
    let (mut digits, mut has_point) = (0, false);
    loop {
        match at(i) {
            Some(b'0'..=b'9') if digits < most => digits += 1,
            Some(b'.') if !has_point && (i == 0 || at(i - 1) != Some(b',')) => has_point = true,
            Some(b',') if currency.is_some() && digits > 0 && !has_point && at(i - 1).is_some_and(|b| b.is_ascii_digit()) => {}
            _ => break,
        }
        i += 1;
    }
    if digits == 0 || at(i - 1) == Some(b',') {
        return i + 1;
    }
    i = after_spaces(i);
    if !has_sign && signs_after {
        i = match (at(i), at(i + 1)) {
            (Some(b'+' | b'-'), _) => i + 1,
            _ if credit == Credit::Not => i,
            (Some(b'C'), Some(b'R')) | (Some(b'D'), Some(b'B')) => i + 2,
            // The second letter is wrong.
            (Some(b'C' | b'D'), _) => return i + 2,
            _ => i,
        };
        i = after_spaces(i);
    }
    if i == text.len() { 0 } else { i + 1 }
}

/// The text which DECIMAL-POINT IS COMMA has with a comma for the point, and the other way round, as the functions above read
/// it (the pages of NUMVAL, NUMVAL-C and NUMVAL-F of Micro Focus: GUID-D0D75DAD, GUID-5166B535).
pub fn with_points(text: &[u8]) -> Vec<u8> {
    let other = |b: &u8| match b {
        b',' => b'.',
        b'.' => b',',
        b => *b,
    };
    text.iter().map(other).collect()
}

/// The text without its commas, and without each point after the first: so GnuCOBOL reads what [`with_points`] gives (measured with
/// cobc 3.2: with DECIMAL-POINT IS COMMA NUMVAL("1.5") is 15, and NUMVAL("1,234,5") is 1,2345).
pub fn with_one_point(text: &[u8]) -> Vec<u8> {
    let mut has_point = false;
    let stays = |b: &u8| match b {
        b',' => false,
        b'.' => !std::mem::replace(&mut has_point, true),
        _ => true,
    };
    text.iter().copied().filter(stays).collect()
}

/// NUMVAL-F: as [`numval`], but an exponent can come after it. `most`: how many digits
/// there can be. `sign`: the rule run.numval-f-sign.
pub fn numval_float(text: &[u8], most: usize, sign: NumvalFSign) -> Option<Decimal> {
    let text = std::str::from_utf8(text).ok()?.to_ascii_uppercase();
    let (mantissa, exponent) = text.split_once('E').map_or((text.as_str(), None), |(m, e)| (m, Some(e)));
    let most = if exponent.is_some() { digits_before_exponent(most, sign) } else { most };
    let number = numval_with(mantissa.as_bytes(), None, most)?;
    if (exponent.is_some() || sign != NumvalFSign::BeforeOrAfter) && mantissa.trim_end_matches(' ').ends_with(|c: char| !c.is_ascii_digit() && c != '.') {
        return None; // The sign has to come first.
    }
    let Some(exponent) = exponent else { return Some(number) };
    let exponent = exponent.trim_matches(' ');
    if sign == NumvalFSign::BeforeAndInExponent && !exponent.starts_with(['+', '-']) {
        return None;
    }
    let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent).trim_start_matches(' ');
    if !(1..=4).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: i32 = digits.parse().ok()?;
    let n = if exponent.starts_with('-') { -n } else { n };
    Some(Decimal::new(number.value, number.scale - n))
}

/// How many digits there can be before an exponent: 16 for Micro Focus, whose exponent has a sign (GUID-5166B535).
fn digits_before_exponent(most: usize, sign: NumvalFSign) -> usize {
    if sign == NumvalFSign::BeforeAndInExponent { most.min(16) } else { most }
}

/// TEST-NUMVAL-F, as [`numval_error`]. GnuCOBOL wants a sign in the exponent here (`for_gnucobol`),
/// and no CR or DB, though NUMVAL-F takes both. `sign`: as in [`numval_float`].
pub fn numval_float_error(text: &[u8], most: usize, for_gnucobol: bool, sign: NumvalFSign) -> usize {
    let (credit, signs_after) = (Credit::Not, sign == NumvalFSign::BeforeOrAfter);
    let at = |i: usize| text.get(i).map(u8::to_ascii_uppercase);
    let after_spaces = |i: usize| i + text[i.min(text.len())..].iter().take_while(|b| **b == b' ').count();
    let start = after_spaces(0);
    let first = after_spaces(start + usize::from(matches!(at(start), Some(b'+' | b'-'))));
    let is_part = |b: Option<u8>| matches!(b, Some(b'0'..=b'9' | b'.'));
    let end = first + (first..).take_while(|&i| is_part(at(i))).count();
    let e = after_spaces(end);
    if at(e) != Some(b'E') {
        return numval_error_with(text, None, most, credit, signs_after);
    }
    // All before it has to be right, and have no sign at its end.
    match numval_error_with(&text[..e], None, digits_before_exponent(most, sign), credit, signs_after) {
        0 => {}
        wrong => return wrong,
    }
    let mut i = after_spaces(e + 1);
    if matches!(at(i), Some(b'+' | b'-')) {
        i = after_spaces(i + 1);
    } else if for_gnucobol || sign == NumvalFSign::BeforeAndInExponent {
        return i + 1;
    }
    let digits = (i..i + 4).take_while(|&i| matches!(at(i), Some(b'0'..=b'9'))).count();
    let end = after_spaces(i + digits);
    match digits {
        0 => end + 1,
        _ if end >= text.len() => 0,
        _ => end + 1,
    }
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
    // It has all digits before the point which the argument has.
    let all = Form { integer: 38, decimals: 0 };
    let part = n.divided_by(Decimal::new(1, 0), all)?;
    if down && n.compare(part) == Ordering::Less {
        return part.plus(Decimal::new(-1, 0), all);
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

/// What follows is for numbers without a limit to their digits, or in floating
/// point, for which the form does not matter.
const ANY: Form = Form { integer: 15, decimals: 15 };

fn whole<N: Arithmetic>(n: usize) -> N {
    Decimal::new(n as i128, 0).into()
}

pub fn mean<N: Arithmetic>(numbers: &[N]) -> Result<N, Fault> {
    let sum = numbers.iter().try_fold(whole::<N>(0), |a, b| a.sum(b, ANY))?;
    sum.quotient(&whole(numbers.len()), ANY)
}

/// The one in the middle, or the mean of the two there.
pub fn median<N: Arithmetic>(numbers: &[N]) -> Result<N, Fault> {
    let mut sorted = numbers.to_vec();
    sorted.sort_by(N::order);
    let n = sorted.len();
    if n % 2 == 1 { Ok(sorted.swap_remove(n / 2)) } else { mean(&sorted[n / 2 - 1..=n / 2]) }
}

/// The mean of the least and the greatest.
pub fn midrange<N: Arithmetic>(numbers: &[N]) -> Result<N, Fault> {
    let mut sorted = numbers.to_vec();
    sorted.sort_by(N::order);
    mean(&[sorted[0].clone(), sorted[sorted.len() - 1].clone()])
}

pub fn variance<N: Arithmetic>(numbers: &[N]) -> Result<N, Fault> {
    let middle = mean(numbers)?.opposite();
    let squares = numbers.iter().map(|n| {
        let distance = n.sum(&middle, ANY)?;
        distance.product(&distance, ANY)
    });
    mean(&squares.collect::<Result<Vec<_>, _>>()?)
}

pub fn standard_deviation<N: Arithmetic>(numbers: &[N]) -> Result<N, Fault> {
    Ok(variance(numbers)?.apply(Elementary::SquareRoot)?.expect("squares are not negative"))
}

/// The most periods for which something is computed.
const MOST_PERIODS: i128 = 10_000;

/// ANNUITY: what to pay after each period for a loan of 1. `None` for invalid
/// arguments.
pub fn annuity<N: Arithmetic>(rate: &N, periods: i128) -> Result<Option<N>, Fault> {
    let (zero, one) = (whole::<N>(0), whole::<N>(1));
    if rate.order(&zero).is_lt() || !(1..=MOST_PERIODS).contains(&periods) {
        return Ok(None);
    }
    if rate.order(&zero).is_eq() {
        return one.quotient(&whole(periods as usize), ANY).map(Some);
    }
    let step = one.sum(rate, ANY)?;
    let mut factor = one.clone();
    for _ in 0..periods {
        factor = factor.product(&step, ANY)?;
    }
    let rest = one.sum(&one.quotient(&factor, ANY)?.opposite(), ANY)?;
    rate.quotient(&rest, ANY).map(Some)
}

/// PRESENT-VALUE: of amounts which are paid after one period each.
pub fn present_value<N: Arithmetic>(rate: &N, amounts: &[N]) -> Result<Option<N>, Fault> {
    let step = whole::<N>(1).sum(rate, ANY)?;
    if !step.order(&whole(0)).is_gt() {
        return Ok(None);
    }
    let (mut sum, mut factor) = (whole::<N>(0), whole::<N>(1));
    for a in amounts {
        factor = factor.product(&step, ANY)?;
        sum = sum.sum(&a.quotient(&factor, ANY)?, ANY)?;
    }
    Ok(Some(sum))
}

/// RANDOM: goes on from the state, which at first is the seed. Between zero
/// and one, and neither of them. Each compiler has numbers of its own.
pub fn random(state: &mut u64) -> Decimal {
    // SplitMix64, which is in the public domain.
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut x = *state;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    const DIGITS: u32 = 15;
    Decimal::new(1 + (x % (10u64.pow(DIGITS) - 1)) as i128, DIGITS as i32)
}

/// SUBSTITUTE: at each position the first pair is taken which fits. Or
/// SUBSTITUTE-CASE, where small and capital letters are the same.
pub fn substitute(text: &[u8], pairs: &[(Vec<u8>, Vec<u8>)], any_case: bool) -> Vec<u8> {
    let fits = |at: usize, old: &[u8]| {
        let part = text[at..].get(..old.len());
        part.is_some_and(|p| if any_case { p.eq_ignore_ascii_case(old) } else { p == old })
    };
    let (mut out, mut at) = (Vec::new(), 0);
    while at < text.len() {
        match pairs.iter().find(|(old, _)| !old.is_empty() && fits(at, old)) {
            Some((old, new)) => {
                out.extend(new);
                at += old.len();
            }
            None => {
                out.push(text[at]);
                at += 1;
            }
        }
    }
    out
}

/// HEX-OF
pub fn hexadecimal(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().flat_map(|b| format!("{b:02X}").into_bytes()).collect()
}

/// BIT-OF
pub fn bits(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().flat_map(|b| format!("{b:08b}").into_bytes()).collect()
}

/// HEX-TO-CHAR and BIT-TO-CHAR: so many characters are one byte. `None` if there are
/// not enough, or wrong ones.
pub fn bytes_of_digits(text: &[u8], digits: usize) -> Option<Vec<u8>> {
    let radix = if digits == 2 { 16 } else { 2 };
    let value = |byte: &[u8]| byte.iter().try_fold(0, |n, b| Some(n * radix + char::from(*b).to_digit(radix)?));
    let is_whole = text.len().is_multiple_of(digits);
    text.chunks(digits).map(|byte| value(byte).map(|n| n as u8)).collect::<Option<_>>().filter(|_| is_whole)
}

/// FACTORIAL, as far as there are digits for it: `most`.
pub fn factorial(n: i128, most: u32) -> Option<i128> {
    let largest = if most > MAX_DIGITS { 29 } else { 28 };
    (0..=largest).contains(&n).then(|| (1..=n).product())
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
        let n = |text: &str| numval(text.as_bytes(), None).map(|n| (n.value, n.scale));
        assert_eq!(n(" - 12.50 "), Some((-1250, 2)));
        assert_eq!((n("12CR"), n(" 7 -"), n(".5"), n("5.")), (Some((-12, 0)), Some((-7, 0)), Some((5, 1)), Some((5, 0))));
        assert_eq!((n(""), n("."), n("1 2"), n("-1-"), n("1,2"), n("A")), (None, None, None, None, None, None));
        let n = |text: &str, sign: &str| numval(text.as_bytes(), Some(sign.as_bytes())).map(|n| (n.value, n.scale));
        assert_eq!((n(" -$1,234.5", "$"), n("CHF 12cr", "CHF"), n("C 5CR", "C")), (Some((-12345, 1)), Some((-12, 0)), Some((-5, 0))));
        assert_eq!((n("$5", "F"), n("chf 5", "CHF"), n("5 F", "F"), n("FF5", "F"), n("7", "")), (None, None, None, None, Some((7, 0))));
    }

    /// What NUMVAL takes is what TEST-NUMVAL has nothing against.
    #[test]
    fn wrong_characters() {
        let alphabet = b"1 .+-CRD$,";
        for currency in [None, Some(&b"$"[..]), Some(b"C"), Some(b"$D"), Some(b"")] {
            for n in 0..alphabet.len().pow(5) * 2 {
                let (mut text, mut rest) = (Vec::new(), n);
                while rest > 0 {
                    text.push(alphabet[rest % alphabet.len()]);
                    rest /= alphabet.len();
                }
                let is_number = numval(&text, currency).is_some();
                assert_eq!(is_number, numval_error(&text, currency, false) == 0, "{:?}", String::from_utf8_lossy(&text));
            }
        }
        // As cobc 3.2 has them.
        for (text, at) in [("1 2", 3), (" ", 2), ("+", 2), ("-1-", 3), ("1.2.3", 4), ("12C", 4), ("12A", 3), (" 12 CR ", 0)] {
            assert_eq!(numval_error(text.as_bytes(), None, true), at, "{text:?}");
        }
        let small = [("12cr", 3), ("12Cr", 4), ("12cR", 3), ("12db", 3), ("12Db", 4), ("12DB", 0), ("12 cr ", 4), ("+12cr", 4), ("cr", 1)];
        for (text, at) in small {
            assert_eq!(numval_error(text.as_bytes(), None, true), at, "{text:?}");
        }
        assert_eq!(["12cr", "12Db"].map(|text| numval_error(text.as_bytes(), None, false)), [0, 0]);
        for (text, at) in [("12CR", 3), ("12Cr", 3), ("12 db x", 4), ("12-", 0)] {
            assert_eq!(numval_float_error(text.as_bytes(), 38, true, NumvalFSign::BeforeOrAfter), at, "{text:?}");
        }
        // IBM and Micro Focus: the sign only before the number (p. 609 of SC27-8713-03, GUID-65449310).
        for (text, at) in [("12-", 3), ("12CR", 3), (" 1.5 - ", 6), ("-12", 0), ("12-E2", 3)] {
            assert_eq!(numval_float_error(text.as_bytes(), 18, false, NumvalFSign::Before), at, "{text:?}");
        }
        assert_eq!(["12-", "12CR", "-12", "12E-2", "12E2"].map(|t| numval_float(t.as_bytes(), 18, NumvalFSign::Before).is_some()), [false, false, true, true, true]);
        // 16 digits before an exponent, more without one (GUID-5166B535).
        for (text, at) in [("1234567890123456E+0", 0), ("12345678901234567E+0", 17), ("-1.2345678901234567E+0", 19), ("12345678901234567", 0)] {
            assert_eq!(numval_float_error(text.as_bytes(), 38, false, NumvalFSign::BeforeAndInExponent), at, "{text:?}");
            assert_eq!(numval_float(text.as_bytes(), 38, NumvalFSign::BeforeAndInExponent).is_some(), at == 0, "{text:?}");
        }
        assert!(numval_float(b"12345678901234567E+0", 18, NumvalFSign::Before).is_some());
        // Which argument of YEAR-TO-YYYY is named (HRLHLHPDF71K): the year, the years after this one, this year; one which was given.
        assert_eq!([(100, 2026, 2), (4, 2026, 2), (4, 1600, 3), (4, 1600, 2), (4, 9999, 1)].map(|(y, now, n)| wrong_of_full_year(y, now, n)), [0, 1, 2, 1, 0]);
        // Micro Focus: the exponent has a sign (GUID-5166B535, GUID-65449310).
        for (text, at) in [("12E2", 4), ("12 E 2", 6), ("12E+2", 0), (" 12 e - 2 ", 0), ("12E", 4), ("12-", 3)] {
            assert_eq!(numval_float_error(text.as_bytes(), 38, false, NumvalFSign::BeforeAndInExponent), at, "{text:?}");
            assert_eq!(numval_float(text.as_bytes(), 38, NumvalFSign::BeforeAndInExponent).is_some(), at == 0, "{text:?}");
        }
        assert_eq!((numval_error(&[b'1'; 18], None, true), numval_error(&[b'1'; 20], None, true)), (0, 19));
    }

    #[test]
    fn years() {
        // The examples in the Language Reference of IBM.
        for (now, year, later, full) in [(2002, 85, 120, 2085), (2002, 85, -20, 1885), (2002, 85, 10, 1985), (1994, 98, -10, 1898)] {
            assert_eq!(full_year(year, later, now), Some(full));
        }
        assert_eq!((full_year(50, 50, 2000), full_year(51, 50, 2000), full_year(100, 50, 2000)), (Some(2050), Some(1951), None));
        assert_eq!([20230229, 20231301, 15000101, 20230101].map(date_error), [3, 2, 1, 0]);
        assert_eq!([2023366, 1500001, 2023365, -1].map(day_error), [2, 1, 0, 1]);
    }

    #[test]
    fn random_numbers() {
        let mut state = 1;
        let numbers: Vec<f64> = (0..1000).map(|_| random(&mut state).value as f64 / 1e15).collect();
        assert!(numbers.iter().all(|n| *n > 0.0 && *n < 1.0));
        assert!((numbers.iter().sum::<f64>() / 1000.0 - 0.5).abs() < 0.05);
        assert_eq!(random(&mut 1).value as f64 / 1e15, numbers[0]);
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
