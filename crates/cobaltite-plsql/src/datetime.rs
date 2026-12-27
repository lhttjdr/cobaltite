//! DATE, TIMESTAMP and the two INTERVALs (SQL Language Reference 23, "Datetime and Interval Data
//! Types", 2-18 to 2-21; "Datetime/Interval Arithmetic", Table 2-5; "Datetime Literals" and
//! "Interval Literals", 2-66 to 2-72). Time zones are not done yet.
//!
//! A datetime is a day and the nanoseconds of that day. The days before 1582-10-15 are of the
//! Julian calendar, those from it of the Gregorian (measured on Oracle Database Free 23.26.4: the
//! Julian day of DATE '1582-10-04' is 2299160 and of DATE '1582-10-15' 2299161, 1500-02-29 is a
//! date, and the dates 1582-10-05 to 1582-10-14, which are in neither, are 1582-10-15). The years
//! before Christ are not done yet: Oracle is not the same with itself about them (docs/evidence/plsql.md,
//! "PL/SQL: datetimes and intervals"), so they are refused.

use crate::number::Number;

pub const NANOS_PER_SECOND: i128 = 1_000_000_000;
pub const NANOS_PER_DAY: i128 = 86_400 * NANOS_PER_SECOND;

/// A date and a time of day, without a time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    /// Days from 1970-01-01 (Gregorian), counted through the change of calendar.
    pub days: i64,
    /// Nanoseconds from midnight.
    pub nanos: i64,
}

/// Why months cannot be added to a date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Months {
    /// The day is not in the month: ORA-01839, "date not valid for month specified".
    NotInMonth,
    /// The day is one of 1582-10-05 to 1582-10-14, which Oracle keeps as it is, with the Julian
    /// day of another (measured: 1582-09-10 + 1 month is 1582-10-10 with the Julian day 2299166,
    /// that of 1582-10-20), which a count of days cannot be; refused.
    Gap,
}

/// Why a datetime is not one which this does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outside {
    /// After 9999-12-31: ORA-01841, "(full) year must be between -4713 and +9999, and not be 0".
    Year,
    /// Before 0001-01-01, before Christ.
    BeforeChrist,
}

/// The Julian day number of 1970-01-01, so that `days` + this is the Julian day number.
const JDN_1970: i64 = 2_440_588;
/// The Julian day number of 1582-10-15 (Gregorian), the first day of the Gregorian calendar, and of
/// 0001-01-01 (Julian), the first day after Christ (Oracle's TO_CHAR(d, 'J') gives these).
const JDN_GREGORIAN: i64 = 2_299_161;
const JDN_YEAR_1: i64 = 1_721_424;

/// The Julian day number of a date of the Gregorian calendar, and of one of the Julian calendar
/// (Richards, "Mapping Time", the algorithms of Fliegel and Van Flandern and their Julian form).
fn gregorian_jdn(y: i64, m: u32, d: u32) -> i64 {
    let (m, d) = (m as i64, d as i64);
    let a = (14 - m) / 12;
    let (y, m) = (y + 4800 - a, m + 12 * a - 3);
    d + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
}

fn julian_jdn(y: i64, m: u32, d: u32) -> i64 {
    let (m, d) = (m as i64, d as i64);
    let a = (14 - m) / 12;
    let (y, m) = (y + 4800 - a, m + 12 * a - 3);
    d + (153 * m + 2) / 5 + 365 * y + y / 4 - 32083
}

/// Days from 1970-01-01 of a date: Julian before 1582-10-15, the days 1582-10-05 to 1582-10-14
/// being 1582-10-15, as Oracle takes them (measured: DATE '1582-10-10' and TO_DATE('1582-10-10',
/// 'YYYY-MM-DD') are 1582-10-15).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let jdn = if (y, m, d) >= (1582, 10, 15) {
        gregorian_jdn(y, m, d)
    } else if (y, m, d) > (1582, 10, 4) {
        JDN_GREGORIAN
    } else {
        julian_jdn(y, m, d)
    };
    jdn - JDN_1970
}

/// The year, month and day of days from 1970-01-01, in the calendar of that day.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let jdn = z + JDN_1970;
    let c = if jdn >= JDN_GREGORIAN {
        let a = jdn + 32044;
        let b = (4 * a + 3) / 146097;
        (b, a - 146097 * b / 4)
    } else {
        (0, jdn + 32082)
    };
    let (b, c) = c;
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    let day = (e - (153 * m + 2) / 5 + 1) as u32;
    let month = (m + 3 - 12 * (m / 10)) as u32;
    let year = 100 * b + d - 4800 + m / 10;
    (year, month, day)
}

/// Whether a year is a leap year: every fourth before 1582 (Julian), and from then the Gregorian
/// rule (1582 itself is none in either).
pub fn is_leap(y: i64) -> bool {
    if y < 1582 {
        y % 4 == 0
    } else {
        y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
    }
}

pub fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(y) => 29,
        _ => 28,
    }
}

impl DateTime {
    pub fn new(y: i64, m: u32, d: u32, nanos: i64) -> DateTime {
        DateTime { days: days_from_civil(y, m, d), nanos }
    }

    /// The Julian day number of Oracle's TO_CHAR(d, 'J') (measured: 1582-10-04 is 2299160, the
    /// year 1 is 1721424, -4712-01-01 is 1).
    pub fn julian_day(&self) -> i64 {
        self.days + JDN_1970
    }

    /// From a Julian day number (TO_DATE with 'J').
    pub fn from_julian_day(jdn: i64) -> DateTime {
        DateTime { days: jdn - JDN_1970, nanos: 0 }
    }

    /// The year, month and day in the calendar of that day.
    pub fn ymd(&self) -> (i64, u32, u32) {
        civil_from_days(self.days)
    }

    /// Day of the week, 0 for Sunday.
    pub fn weekday(&self) -> u32 {
        // 1970-01-01 was a Thursday.
        (self.days + 4).rem_euclid(7) as u32
    }

    /// Day of the year, from 1.
    pub fn day_of_year(&self) -> u32 {
        let (y, _, _) = self.ymd();
        (self.days - days_from_civil(y, 1, 1) + 1) as u32
    }

    /// Hour, minute, second and nanoseconds of the day.
    pub fn hmsn(&self) -> (u32, u32, u32, i64) {
        let secs = (self.nanos / NANOS_PER_SECOND as i64) as u32;
        (secs / 3600, secs / 60 % 60, secs % 60, self.nanos % NANOS_PER_SECOND as i64)
    }

    /// Nanoseconds from 1970-01-01 00:00:00.
    pub fn instant(&self) -> i128 {
        self.days as i128 * NANOS_PER_DAY + self.nanos as i128
    }

    pub fn from_instant(n: i128) -> DateTime {
        DateTime { days: n.div_euclid(NANOS_PER_DAY) as i64, nanos: n.rem_euclid(NANOS_PER_DAY) as i64 }
    }

    /// Whether it is one which Oracle has and this does: 0001-01-01 to 9999-12-31.
    pub fn checked(self) -> Result<DateTime, Outside> {
        let (y, _, _) = civil_from_days(self.days);
        if y > 9999 {
            Err(Outside::Year)
        } else if self.days + JDN_1970 < JDN_YEAR_1 {
            Err(Outside::BeforeChrist)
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

    /// Plus months, the day of the month staying (SQL Language Reference 23, 2-23).
    pub fn plus_months(self, months: i64) -> Result<DateTime, Months> {
        let (y, m, d) = civil_from_days(self.days);
        let total = y * 12 + (m as i64 - 1) + months;
        let (y, m) = (total.div_euclid(12), (total.rem_euclid(12) + 1) as u32);
        if d > days_in_month(y, m) {
            return Err(Months::NotInMonth);
        }
        if (y, m) == (1582, 10) && (5..=14).contains(&d) {
            return Err(Months::Gap);
        }
        Ok(DateTime { days: days_from_civil(y, m, d), nanos: self.nanos })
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

/// The parts of a literal, with any blanks before and after each of them, but not within the digits of a number (measured: DATE
/// '2020 - 01 - 02' and TIMESTAMP '2020-01-02 03 :04: 05 .5' are values; a tab or an end of line is PLS-00166).
pub(crate) struct Parts<'a>(pub &'a str);

impl<'a> Parts<'a> {
    fn next(&mut self) -> &'a str {
        self.0 = self.0.trim_start_matches(' ');
        self.0
    }

    /// A character, if it is the next.
    pub fn eat(&mut self, c: char) -> Option<()> {
        self.0 = self.next().strip_prefix(c)?;
        Some(())
    }

    /// Digits, at most `most` of them, with leading zeros: the value and how many they are.
    pub fn number(&mut self, most: usize) -> Option<(i64, usize)> {
        let rest = self.next();
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        if end == 0 || end > most {
            return None;
        }
        self.0 = &rest[end..];
        Some((rest[..end].parse().ok()?, end))
    }

    /// Whether nothing is left.
    pub fn end(&mut self) -> Option<()> {
        self.next().is_empty().then_some(())
    }

    /// Year, month and day of `Y-M-D`: a year from 1 to 9999, a month and a day of up to 2 digits, which are a date (measured: DATE
    /// '2024-1-3' is a date, DATE '20-01-02' of the year 20, DATE '02020-01-02' and '+2020-01-02' of 2020; DATE '2024-02-30' and DATE
    /// '2024-13-01' are PLS-00166).
    fn ymd(&mut self) -> Option<(i64, u32, u32)> {
        let _ = self.eat('+');
        let (y, _) = self.number(5)?;
        self.eat('-')?;
        let m = self.number(2)?.0 as u32;
        self.eat('-')?;
        let d = self.number(2)?.0 as u32;
        ((1..=9999).contains(&y) && (1..=12).contains(&m) && d > 0 && d <= days_in_month(y, m)).then_some((y, m, d))
    }

    /// The fraction of a second, from 1 to 9 digits, as nanoseconds, if a point is next.
    fn fraction(&mut self) -> Option<i64> {
        if self.eat('.').is_none() {
            return Some(0);
        }
        let (n, digits) = self.number(9)?;
        Some(n * 10i64.pow(9 - digits as u32))
    }

    /// `H:M:S[.f]`, each of one or two digits, the hour from 0 to 23, the minute and the second from 0
    /// to 59 (measured: TIMESTAMP '2024-01-31 1:2:3' is a timestamp, '... 24:00:00' is PLS-00166).
    fn hms(&mut self) -> Option<i64> {
        let h = self.number(2)?.0;
        self.eat(':')?;
        let m = self.number(2)?.0;
        self.eat(':')?;
        let s = self.number(2)?.0;
        let nanos = self.fraction()?;
        (h <= 23 && m <= 59 && s <= 59).then(|| (h * 3600 + m * 60 + s) * NANOS_PER_SECOND as i64 + nanos)
    }
}

/// The text of a DATE literal: `YYYY-MM-DD` without a time (SQL Language Reference 23, Date
/// Literals, 2-66; measured: a time after it is PLS-00166). None is PLS-00166.
pub fn date_literal(s: &str) -> Option<DateTime> {
    let mut parts = Parts(s);
    let (y, m, d) = parts.ymd()?;
    parts.end()?;
    Some(DateTime::new(y, m, d, 0))
}

/// The text of a TIMESTAMP literal: a date and a time, the time not left out (TIMESTAMP Literals,
/// 2-67; measured: TIMESTAMP '2024-01-31' and '2024-01-31 10:20' are PLS-00166).
pub fn timestamp_literal(s: &str) -> Option<DateTime> {
    match timestamp_zone_literal(s)? {
        (dt, "") => Some(dt),
        _ => None,
    }
}

/// The text of a TIMESTAMP literal which may have a time zone after its time, with or without
/// blanks between (TIMESTAMP Literals, 2-67; measured: '2024-01-01 00:00:00+05:00' and
/// '... 00:00:00  +05:00' are +05:00): the date and time, and the text of the zone, empty if none.
pub fn timestamp_zone_literal(s: &str) -> Option<(DateTime, &str)> {
    let mut parts = Parts(s);
    let (y, m, d) = parts.ymd()?;
    let time = parts.hms()?;
    Some((DateTime::new(y, m, d, time), parts.0.trim_matches(' ')))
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
    let mut parts = Parts(s);
    let negative = parts.eat('-').is_some();
    if !negative {
        let _ = parts.eat('+');
    }
    let sign = if negative { -1 } else { 1 };
    let days = |n: i64, nanos: i128| Interval::DaySecond(sign as i128 * (n as i128 * nanos));
    let first = parts.number(9)?.0;
    let value = match (leading, trailing) {
        (Field::Year, Some(Field::Month)) => {
            parts.eat('-')?;
            let m = parts.number(2)?.0;
            (m <= 11).then(|| Interval::YearMonth(sign * (first * 12 + m)))?
        }
        (Field::Year, None) => Interval::YearMonth(sign * first * 12),
        (Field::Month, None) => Interval::YearMonth(sign * first),
        (Field::Day, None) => days(first, NANOS_PER_DAY),
        (Field::Hour, None) => days(first, 3600 * NANOS_PER_SECOND),
        (Field::Minute, None) => days(first, 60 * NANOS_PER_SECOND),
        (Field::Second, None) => Interval::DaySecond(sign as i128 * (first as i128 * NANOS_PER_SECOND + parts.fraction()? as i128)),
        (Field::Day, Some(Field::Second)) => Interval::DaySecond(sign as i128 * (first as i128 * NANOS_PER_DAY + parts.hms()? as i128)),
        _ => return None,
    };
    parts.end()?;
    Some(value)
}

/// The text which is converted to an interval, by an assignment or a CAST: as the literal, with blanks at its ends and one between the days
/// and the time only. Others were not measured.
pub fn interval_text(s: &str, leading: Field, trailing: Option<Field>) -> Option<Interval> {
    let t = s.trim();
    let blanks = t.chars().filter(|c| c.is_whitespace()).count();
    (blanks <= usize::from(leading == Field::Day)).then(|| interval_literal(t, leading, trailing)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_days_both_ways() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2024, 3, 1) - days_from_civil(2024, 2, 1), 29);
        // Measured on Oracle Free 23.26: DATE '2024-01-01' - DATE '1583-01-01' is 161072, and the
        // Julian days (TO_CHAR(d, 'J')) of 1582-10-04, 1582-10-15, 1500-02-29 and 0001-01-01.
        assert_eq!(days_from_civil(2024, 1, 1) - days_from_civil(1583, 1, 1), 161072);
        assert_eq!(days_from_civil(1582, 10, 4) + JDN_1970, 2_299_160);
        assert_eq!(days_from_civil(1582, 10, 15) + JDN_1970, 2_299_161);
        assert_eq!(days_from_civil(1582, 10, 10) + JDN_1970, 2_299_161);
        assert_eq!(days_from_civil(1500, 2, 29) + JDN_1970, 2_268_992);
        assert_eq!(days_from_civil(1, 1, 1) + JDN_1970, JDN_YEAR_1);
        assert_eq!(days_from_civil(9999, 12, 31) + JDN_1970, 5_373_484);
        assert_eq!(civil_from_days(2_299_160 - JDN_1970), (1582, 10, 4));
        assert_eq!(civil_from_days(2_268_992 - JDN_1970), (1500, 2, 29));
        for z in [-200_000, -1, 0, 1, 19_000, 2_932_896] {
            let (y, m, d) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, d), z);
        }
    }

    #[test]
    fn months_and_rounding() {
        let d = DateTime::new(2024, 1, 31, 0);
        assert_eq!(d.plus_months(1), Err(Months::NotInMonth));
        assert_eq!(DateTime::new(2024, 2, 29, 0).plus_months(48), Ok(DateTime::new(2028, 2, 29, 0)));
        assert_eq!(DateTime::new(1582, 9, 10, 0).plus_months(1), Err(Months::Gap));
        assert_eq!(round_nanos(1_500_000_000, 0), 2_000_000_000);
        assert_eq!(round_nanos(2_500_000_000, 0), 3_000_000_000);
        assert_eq!(round_nanos(-1_500_000_000, 0), -2_000_000_000);
        assert_eq!(round_nanos(500, 6), 1000);
    }
}
