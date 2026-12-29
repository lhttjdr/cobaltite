//! Time zones (SQL Language Reference 23, "Datetime and Interval Data Types", 2-18 to 2-21;
//! "Support for Daylight Saving Times", 2-23; TIMESTAMP Literals, 2-67): the interpreter has the
//! zones which are offsets from UTC, and refuses the region names (Europe/Paris, US/Eastern),
//! whose offsets depend on the date and on the time zone file of the database (measured on
//! Oracle Database Free 23.26.4: timezlrg_46.dat), which the interpreter does not have.
//!
//! The session's time zone and the database's (SESSIONTIMEZONE, DBTIMEZONE) are those of the
//! database which the block runs beside: the block reads them once when it begins, if its text
//! has a word of time zones ([`needs_zones`]), and keeps them here for the conversions, which
//! have no access to the database.

use std::cell::RefCell;

use crate::datetime::{DateTime, NANOS_PER_SECOND};

/// The time zone of a TIMESTAMP value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Zone {
    /// TIMESTAMP: none; the value is the time of a wall clock.
    None,
    /// TIMESTAMP WITH TIME ZONE of an offset of so many minutes from UTC; the value is the time
    /// of the wall clock of that offset.
    Offset(i32),
    /// TIMESTAMP WITH LOCAL TIME ZONE: the value is the instant in UTC, which shows in the
    /// session's time zone.
    Local,
}

/// A time zone of the session or of the database: its text (SESSIONTIMEZONE, DBTIMEZONE) and its
/// offset in minutes, or why the interpreter has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneInfo {
    pub text: String,
    pub offset: Result<i32, String>,
}

/// The time zones of the session and of the database.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zones {
    pub session: ZoneInfo,
    pub database: ZoneInfo,
    /// They are what a block goes by, and need not be read.
    settled: bool,
}

thread_local! {
    static ZONES: RefCell<Zones> = RefCell::new(Zones::unread());
}

impl Zones {
    pub fn of_texts(session: &str, database: &str) -> Zones {
        let zone = |what: &str, t: &str| ZoneInfo {
            text: t.trim().to_string(),
            offset: match offset_of(t) {
                Ok(m) => Ok(m),
                Err(_) => Err(format!("{what} {t}: a time zone region, whose offsets and daylight saving times need the time zone file of the database")),
            },
        };
        Zones { session: zone("the time zone of the session", session), database: zone("the time zone of the database", database), settled: true }
    }

    pub fn unread() -> Zones {
        let why = "the time zones of the session and of the database, which this block did not read".to_string();
        Zones { settled: false, ..Zones::unknown(why) }
    }

    /// Without a database, after a statement changed the time zone of the session, which nothing tells then, as `why` says.
    pub fn unknown_session(why: String) -> Zones {
        Zones { session: Zones::unknown(why).session, ..Zones::of_texts("+00:00", "+00:00") }
    }

    fn unknown(why: String) -> Zones {
        let unread = ZoneInfo { text: String::new(), offset: Err(why) };
        Zones { session: unread.clone(), database: unread, settled: true }
    }
}

/// Whether the time zones of the block which runs were read.
pub fn are_read() -> bool {
    ZONES.with(|c| c.borrow().settled)
}

pub fn set(z: Zones) {
    ZONES.with(|c| *c.borrow_mut() = z);
}

/// The time zone of the session: its text and its offset.
pub fn session() -> ZoneInfo {
    ZONES.with(|c| c.borrow().session.clone())
}

/// The time zone of the database: its text and its offset.
pub fn database() -> ZoneInfo {
    ZONES.with(|c| c.borrow().database.clone())
}

/// Whether a text of PL/SQL may need the time zones: a word of time zones in it.
pub fn needs_zones(text: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    ["ZONE", "TZ", "CURRENT_TIMESTAMP", "LOCALTIMESTAMP", "SYSTIMESTAMP", "EXTRACT_UTC", "AT LOCAL"].iter().any(|w| upper.contains(w))
}

/// An offset as Oracle writes it: a sign, and two digits of hours and of minutes (measured:
/// '+5:3' is +05:03, '-00:00' is +00:00).
pub fn offset_text(minutes: i32) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    let a = minutes.unsigned_abs();
    format!("{sign}{:02}:{:02}", a / 60, a % 60)
}

/// Why a text is no offset which Oracle takes (measured on Oracle Database Free 23.26.4 with
/// TZ_OFFSET, FROM_TZ and AT TIME ZONE, which give the same for each text).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadOffset {
    /// ORA-01874: time zone hour must be between -15 and 15 ('+16:00').
    Hour,
    /// ORA-01875: time zone minute must be between -59 and 59 ('+15:01', '+05:60', '+5:').
    Minute,
    /// ORA-01878: specified field not found in datetime or interval (something after the
    /// minutes: '+05:00 ', '+05:00:00', '+05:30x').
    Field,
    /// ORA-01861: literal does not match format string (hours without minutes: '5', '+5').
    Literal,
    /// ORA-01882: time zone region not found (a text which begins with neither a sign, a digit
    /// nor a letter: '*', ':30').
    NotFound,
    /// A text which begins with a letter: a region name, whose offset needs the time zone file of
    /// the database.
    Region,
    /// A form which was not measured.
    Unmeasured,
}

/// A text as an offset, as TZ_OFFSET, FROM_TZ and AT TIME ZONE take it (measured on Oracle
/// Database Free 23.26.4): blanks before it, a sign or none, blanks, the hours, blanks, a colon
/// and the minutes, each of any number of digits ('05:00', ' +05:00', '+ 05:00', '+05 :00' and
/// '+001:00' are offsets, '5:3' is +05:03, '-0:0' is +00:00). The hours go to 15 and the minutes
/// to 59, with +15:00 the greatest and -15:59 the least ('15:01' and '+15:59' are ORA-01875,
/// '-15:59' is taken, '+16:00' is ORA-01874).
pub fn offset_of(t: &str) -> Result<i32, BadOffset> {
    let t = t.trim_start_matches(' ');
    let first = t.chars().next().ok_or(BadOffset::Unmeasured)?;
    if first.is_alphabetic() {
        return Err(BadOffset::Region);
    }
    if !(first.is_ascii_digit() || first == '+' || first == '-') {
        return Err(BadOffset::NotFound);
    }
    let negative = first == '-';
    let rest = t.strip_prefix(['+', '-']).unwrap_or(t).trim_start_matches(' ');
    let h_end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if h_end == 0 {
        return Err(BadOffset::Unmeasured);
    }
    let (h, rest) = rest.split_at(h_end);
    let rest = rest.trim_start_matches(' ');
    let Some(rest) = rest.strip_prefix(':') else {
        return Err(if rest.is_empty() { BadOffset::Literal } else { BadOffset::Unmeasured });
    };
    let m_end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    let (m, after) = rest.split_at(m_end);
    // Digits as a number which saturates: any number of leading zeros, and too many digits are
    // too great an hour or minute.
    let value = |s: &str| s.bytes().fold(0u64, |v, b| v.saturating_mul(10).saturating_add(u64::from(b - b'0')));
    let h = value(h);
    if h > 15 {
        return Err(BadOffset::Hour);
    }
    if m.is_empty() {
        return Err(BadOffset::Minute);
    }
    let m = value(m);
    if m > 59 || (h == 15 && m > 0 && !negative) {
        return Err(BadOffset::Minute);
    }
    if !after.is_empty() {
        return Err(BadOffset::Field);
    }
    let minutes = (h * 60 + m) as i32;
    Ok(if negative { -minutes } else { minutes })
}

/// The offset of a TIMESTAMP literal: `[+|-]h:m` of one or two digits each, within -15:59 to
/// +15:00; anything else is PLS-00166 (measured: '+05', '05:00', '+05:60', '+001:00' and
/// '+16:00' are PLS-00166, '+5:3' is +05:03; blanks may be between its parts, '+ 05: 00'). `None` for a region name, which is refused.
pub fn literal_offset(t: &str) -> Option<Result<i32, ()>> {
    let first = t.chars().next()?;
    if first.is_alphabetic() {
        return None;
    }
    let ok = (|| {
        let sign = if first == '-' { '-' } else { '+' };
        let mut parts = crate::datetime::Parts(t);
        parts.eat(sign)?;
        let h = parts.number(2)?.0;
        parts.eat(':')?;
        let m = parts.number(2)?.0;
        parts.end()?;
        offset_of(&format!("{sign}{h}:{m}")).ok()
    })();
    Some(ok.ok_or(()))
}

/// A wall-clock time of an offset, as the instant in UTC.
pub fn to_utc(wall: DateTime, offset: i32) -> DateTime {
    DateTime::from_instant(wall.instant() - offset as i128 * 60 * NANOS_PER_SECOND)
}

/// An instant in UTC as the time of the wall clock of an offset.
pub fn from_utc(utc: DateTime, offset: i32) -> DateTime {
    DateTime::from_instant(utc.instant() + offset as i128 * 60 * NANOS_PER_SECOND)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Measured on Oracle Database Free 23.26.4 with TZ_OFFSET, FROM_TZ and AT TIME ZONE, which
    /// give the same for each text (docs/evidence/plsql.md#plsql-time-zones).
    #[test]
    fn offsets_as_oracle_takes_them() {
        assert_eq!(offset_of("+5:3"), Ok(303));
        assert_eq!(offset_of("5:3"), Ok(303));
        assert_eq!(offset_of("05:00"), Ok(300));
        assert_eq!(offset_of(" +05:00"), Ok(300));
        assert_eq!(offset_of("+ 05:00"), Ok(300));
        assert_eq!(offset_of("+05 :00"), Ok(300));
        assert_eq!(offset_of("0:30"), Ok(30));
        assert_eq!(offset_of("12:5"), Ok(725));
        assert_eq!(offset_of("-00:00"), Ok(0));
        assert_eq!(offset_of("-0:0"), Ok(0));
        assert_eq!(offset_of("+15:00"), Ok(900));
        assert_eq!(offset_of("15:00"), Ok(900));
        assert_eq!(offset_of("+15:01"), Err(BadOffset::Minute));
        assert_eq!(offset_of("15:01"), Err(BadOffset::Minute));
        assert_eq!(offset_of("+5:"), Err(BadOffset::Minute));
        assert_eq!(offset_of("-15:59"), Ok(-959));
        assert_eq!(offset_of("-16:00"), Err(BadOffset::Hour));
        assert_eq!(offset_of("+001:00"), Ok(60));
        assert_eq!(offset_of("5"), Err(BadOffset::Literal));
        assert_eq!(offset_of("+5"), Err(BadOffset::Literal));
        assert_eq!(offset_of("+05:00 "), Err(BadOffset::Field));
        assert_eq!(offset_of("+05:00:00"), Err(BadOffset::Field));
        assert_eq!(offset_of("+05:30x"), Err(BadOffset::Field));
        assert_eq!(offset_of("*"), Err(BadOffset::NotFound));
        assert_eq!(offset_of(":30"), Err(BadOffset::NotFound));
        assert_eq!(offset_of("US/Eastern"), Err(BadOffset::Region));
        assert_eq!(offset_of("+x"), Err(BadOffset::Unmeasured));
        assert_eq!(literal_offset("+001:00"), Some(Err(())));
        assert_eq!(literal_offset("+05"), Some(Err(())));
        assert_eq!(literal_offset("05:00"), Some(Err(())));
        assert_eq!(literal_offset("+5:3"), Some(Ok(303)));
        assert_eq!(literal_offset("US/Eastern"), None);
        assert_eq!(offset_text(-210), "-03:30");
    }
}
