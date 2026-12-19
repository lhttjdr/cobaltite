//! DATE, TIMESTAMP and the two INTERVALs (SQL Language Reference 23, "Datetime and Interval Data
//! Types", 2-18 to 2-21; "Datetime/Interval Arithmetic", Table 2-5; "Datetime Literals" and
//! "Interval Literals", 2-66 to 2-72). Time zones are not done yet.
//!
//! A datetime is a day and the nanoseconds of that day. The days are counted in the Gregorian
//! calendar; Oracle counts the days before 1582-10-15 in the Julian calendar (measured on Oracle
//! Database Free 23.26: DATE '1582-10-15' - 1 is 1582-10-04), which is not done yet, so a date
//! before 1582-10-15 is refused.

use crate::number::Number;

pub const NANOS_PER_SECOND: i128 = 1_000_000_000;
pub const NANOS_PER_DAY: i128 = 86_400 * NANOS_PER_SECOND;

/// A date and a time of day, without a time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    /// Days from 1970-01-01, in the Gregorian calendar.
    pub days: i64,
    /// Nanoseconds from midnight.
    pub nanos: i64,
}

/// Why a datetime is not one which this does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outside {
    /// After 9999-12-31: ORA-01841, "(full) year must be between -4713 and +9999, and not be 0".
    Year,
    /// Before 1582-10-15, of the Julian calendar.
    Julian,
}

/// Days from 1970-01-01 of a date of the Gregorian calendar (the algorithm `days_from_civil` of
/// Howard Hinnant, chrono-Compatible Low-Level Date Algorithms).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// The year, month and day of days from 1970-01-01.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        _ => 28,
    }
}

impl DateTime {
    pub fn new(y: i64, m: u32, d: u32, nanos: i64) -> DateTime {
        DateTime { days: days_from_civil(y, m, d), nanos }
    }

    /// Nanoseconds from 1970-01-01 00:00:00.
    pub fn instant(&self) -> i128 {
        self.days as i128 * NANOS_PER_DAY + self.nanos as i128
    }

    pub fn from_instant(n: i128) -> DateTime {
        DateTime { days: n.div_euclid(NANOS_PER_DAY) as i64, nanos: n.rem_euclid(NANOS_PER_DAY) as i64 }
    }

    /// Whether it is one which Oracle has and this does: 1582-10-15 to 9999-12-31.
    pub fn checked(self) -> Result<DateTime, Outside> {
        let (y, _, _) = civil_from_days(self.days);
        if y > 9999 {
            Err(Outside::Year)
        } else if self.days < days_from_civil(1582, 10, 15) {
            Err(Outside::Julian)
        } else {
            Ok(self)
        }
    }

    /// Without the fraction of its second, as a DATE has none. A TIMESTAMP becomes a DATE so.
    pub fn whole_seconds(self) -> DateTime {
        DateTime { days: self.days, nanos: self.nanos - self.nanos % NANOS_PER_SECOND as i64 }
    }

    /// Rounded to `digits` of the fraction of a second, half away from zero (measured:
    /// TIMESTAMP(0) := TIMESTAMP '2024-12-31 23:59:59.5' is 2025-01-01 00:00:00).
    pub fn rounded(self, digits: u32) -> DateTime {
        DateTime::from_instant(round_nanos(self.instant(), digits))
    }

    /// Plus months, the day of the month staying: None if that day is not in the month (ORA-01839,
    /// "date not valid for month specified"; SQL Language Reference 23, 2-23).
    pub fn plus_months(self, months: i64) -> Option<DateTime> {
        let (y, m, d) = civil_from_days(self.days);
        let total = y * 12 + (m as i64 - 1) + months;
        let (y, m) = (total.div_euclid(12), (total.rem_euclid(12) + 1) as u32);
        (d <= days_in_month(y, m)).then(|| DateTime { days: days_from_civil(y, m, d), nanos: self.nanos })
    }
}

/// Nanoseconds rounded to `digits` of the fraction of a second, half away from zero.
pub fn round_nanos(n: i128, digits: u32) -> i128 {
    let unit = 10i128.pow(9 - digits.min(9));
    let r = n.rem_euclid(unit);
    let down = n - r;
    // Half away from zero: for a negative value the half goes down.
    if r * 2 > unit || r * 2 == unit && n >= 0 {
        down + unit
    } else {
        down
    }
}

/// A number of days, as Oracle adds it to a DATE: to the nearest second, half away from zero
/// (measured: DATE + 0.5/86400 is a second later, DATE - 0.5/86400 a second earlier, + 0.4/86400
/// the same).
pub fn days_as_seconds(days: &Number) -> Option<i128> {
    let seconds = days.mul(&Number::from_i32(86_400)).ok()?.round_scale(0);
    seconds.as_integer().map(|s| s as i128)
}

/// Nanoseconds as days, a NUMBER: DATE - DATE (measured: a second is
/// 0.00001157407407407407407407407407407407407407, which is 1/86400 as a NUMBER).
pub fn nanos_as_days(n: i128) -> Number {
    let seconds = Number::parse(&(n / NANOS_PER_SECOND).to_string()).expect("an integer");
    let fraction = Number::parse(&format!("{}e-9", n % NANOS_PER_SECOND)).expect("an integer");
    let total = seconds.add(&fraction).expect("in range");
    total.div(&Number::from_i32(86_400)).expect("not zero")
}

/// Digits only, at most `most` of them: the value. Leading zeros count as digits.
fn digits(s: &str, most: usize) -> Option<i64> {
    (!s.is_empty() && s.len() <= most && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
}

/// The fraction of a second, from 1 to 9 digits, as nanoseconds.
fn fraction(s: &str) -> Option<i64> {
    let n = digits(s, 9)?;
    Some(n * 10i64.pow(9 - s.len() as u32))
}

/// Year, month and day of `Y-M-D`: a year of up to 4 digits, a month and a day of up to 2, which
/// are a date (measured: DATE '2024-1-3' is a date, DATE '2024-02-30' and DATE '2024-13-01' are
/// PLS-00166).
fn ymd(s: &str) -> Option<(i64, u32, u32)> {
    let mut parts = s.split('-');
    let (y, m, d) = (digits(parts.next()?, 4)?, digits(parts.next()?, 2)? as u32, digits(parts.next()?, 2)? as u32);
    if parts.next().is_some() || y == 0 || !(1..=12).contains(&m) || d == 0 || d > days_in_month(y, m) {
        return None;
    }
    Some((y, m, d))
}

/// `H:M:S[.f]`, each of one or two digits, the hour from 0 to 23, the minute and the second from 0
/// to 59 (measured: TIMESTAMP '2024-01-31 1:2:3' is a timestamp, '... 24:00:00' is PLS-00166).
fn hms(s: &str) -> Option<i64> {
    let mut parts = s.split(':');
    let (h, m, rest) = (digits(parts.next()?, 2)?, digits(parts.next()?, 2)?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    let (sec, nanos) = match rest.split_once('.') {
        Some((s, f)) => (digits(s, 2)?, fraction(f)?),
        None => (digits(rest, 2)?, 0),
    };
    (h <= 23 && m <= 59 && sec <= 59).then(|| (h * 3600 + m * 60 + sec) * NANOS_PER_SECOND as i64 + nanos)
}

/// The text of a DATE literal: `YYYY-MM-DD` without a time (SQL Language Reference 23, Date
/// Literals, 2-66; measured: a time after it is PLS-00166). None is PLS-00166.
pub fn date_literal(s: &str) -> Option<DateTime> {
    let (y, m, d) = ymd(s)?;
    Some(DateTime::new(y, m, d, 0))
}

/// The text of a TIMESTAMP literal: a date and a time, the time not left out (TIMESTAMP Literals,
/// 2-67; measured: TIMESTAMP '2024-01-31' and '2024-01-31 10:20' are PLS-00166).
pub fn timestamp_literal(s: &str) -> Option<DateTime> {
    let (date, time) = s.split_once(' ')?;
    let (y, m, d) = ymd(date)?;
    Some(DateTime::new(y, m, d, hms(time.trim_start())?))
}

/// An interval of a literal: months, or nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interval {
    YearMonth(i64),
    DaySecond(i128),
}

/// The leading field of an interval literal, and the trailing one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Second,
}

/// The text of an interval literal of PL/SQL, by its fields (Interval Literals, 2-69 to 2-72, as
/// Oracle Database Free 23.26 takes them in PL/SQL, which is fewer forms than SQL): one field of
/// up to 9 digits, which may be greater than its trailing field would allow (INTERVAL '25' HOUR is
/// a day and an hour; SECOND with a fraction), YEAR TO MONTH as `Y-M` with M from 0 to 11, and DAY
/// TO SECOND as `D H:M:S[.f]`; a sign before any. None is PLS-00166.
pub fn interval_literal(s: &str, leading: Field, trailing: Option<Field>) -> Option<Interval> {
    let (negative, body) = match s.trim().strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.trim().strip_prefix('+').unwrap_or(s.trim())),
    };
    let sign = if negative { -1 } else { 1 };
    let nanos = |n: i128| Some(Interval::DaySecond(sign as i128 * n));
    match (leading, trailing) {
        (Field::Year, Some(Field::Month)) => {
            let (y, m) = body.split_once('-')?;
            let (y, m) = (digits(y, 9)?, digits(m, 2)?);
            (m <= 11).then(|| Interval::YearMonth(sign * (y * 12 + m)))
        }
        (Field::Year, None) => Some(Interval::YearMonth(sign * digits(body, 9)? * 12)),
        (Field::Month, None) => Some(Interval::YearMonth(sign * digits(body, 9)?)),
        (Field::Day, None) => nanos(digits(body, 9)? as i128 * NANOS_PER_DAY),
        (Field::Hour, None) => nanos(digits(body, 9)? as i128 * 3600 * NANOS_PER_SECOND),
        (Field::Minute, None) => nanos(digits(body, 9)? as i128 * 60 * NANOS_PER_SECOND),
        (Field::Second, None) => {
            let (s, f) = match body.split_once('.') {
                Some((s, f)) => (digits(s, 9)?, fraction(f)?),
                None => (digits(body, 9)?, 0),
            };
            nanos(s as i128 * NANOS_PER_SECOND + f as i128)
        }
        (Field::Day, Some(Field::Second)) => {
            let (d, time) = body.split_once(' ')?;
            nanos(digits(d, 9)? as i128 * NANOS_PER_DAY + hms(time)? as i128)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_days_both_ways() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2024, 3, 1) - days_from_civil(2024, 2, 1), 29);
        // Measured on Oracle Free 23.26: DATE '2024-01-01' - DATE '1583-01-01' is 161072.
        assert_eq!(days_from_civil(2024, 1, 1) - days_from_civil(1583, 1, 1), 161072);
        for z in [-200_000, -1, 0, 1, 19_000, 2_932_896] {
            let (y, m, d) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, d), z);
        }
    }

    #[test]
    fn months_and_rounding() {
        let d = DateTime::new(2024, 1, 31, 0);
        assert_eq!(d.plus_months(1), None);
        assert_eq!(DateTime::new(2024, 2, 29, 0).plus_months(48), Some(DateTime::new(2028, 2, 29, 0)));
        assert_eq!(round_nanos(1_500_000_000, 0), 2_000_000_000);
        assert_eq!(round_nanos(2_500_000_000, 0), 3_000_000_000);
        assert_eq!(round_nanos(-1_500_000_000, 0), -2_000_000_000);
        assert_eq!(round_nanos(500, 6), 1000);
    }
}
