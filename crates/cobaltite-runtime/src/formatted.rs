//! Dates and times in the formats of ISO 8601, such as `YYYY-MM-DDThh:mm:ss`.

use num_traits::ToPrimitive;

use crate::functions::{date_of_integer, day_of_integer, integer_of_date, integer_of_day};
use crate::Decimal;

/// One of the formats which FORMATTED-DATE and the like know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DateTimeFormat {
    pub date: Option<DateForm>,
    pub time: Option<TimeForm>,
    /// With hyphens and colons.
    is_extended: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DateForm {
    /// YYYYMMDD
    Calendar,
    /// YYYYDDD
    Ordinal,
    /// YYYYWwwD
    Week,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TimeForm {
    /// Up to 9.
    decimals: u32,
    pub zone: Zone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Zone {
    Local,
    /// Z
    Utc,
    /// +hhmm
    Offset,
}

/// What a text in such a format says.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moment {
    /// As of INTEGER-OF-DATE.
    pub day: Option<i128>,
    /// Since midnight.
    pub seconds: Option<Decimal>,
}

const SECONDS_OF_A_DAY: i128 = 86400;

impl DateTimeFormat {
    pub fn new(text: &str) -> Option<DateTimeFormat> {
        let (date, time) = match text.split_once('T') {
            Some((date, time)) => (Some(date), Some(time)),
            None if text.starts_with('h') => (None, Some(text)),
            None => (Some(text), None),
        };
        let (date, extended_date) = match date {
            None => (None, None),
            Some(d) => {
                let (form, is_extended) = match d {
                    "YYYYMMDD" => (DateForm::Calendar, false),
                    "YYYY-MM-DD" => (DateForm::Calendar, true),
                    "YYYYDDD" => (DateForm::Ordinal, false),
                    "YYYY-DDD" => (DateForm::Ordinal, true),
                    "YYYYWwwD" => (DateForm::Week, false),
                    "YYYY-Www-D" => (DateForm::Week, true),
                    _ => return None,
                };
                (Some(form), Some(is_extended))
            }
        };
        let (time, extended_time) = match time {
            None => (None, None),
            Some(t) => {
                let is_extended = t.contains(':');
                let rest = t.strip_prefix(if is_extended { "hh:mm:ss" } else { "hhmmss" })?;
                let end = rest.find(['Z', '+']).unwrap_or(rest.len());
                let decimals = match rest[..end].strip_prefix('.') {
                    None if end == 0 => 0,
                    Some(s) if (1..=9).contains(&s.len()) && s.bytes().all(|b| b == b's') => s.len() as u32,
                    _ => return None,
                };
                let zone = match &rest[end..] {
                    "" => Zone::Local,
                    "Z" => Zone::Utc,
                    offset if offset == if is_extended { "+hh:mm" } else { "+hhmm" } => Zone::Offset,
                    _ => return None,
                };
                (Some(TimeForm { decimals, zone }), Some(is_extended))
            }
        };
        let is_extended = extended_date.or(extended_time)?;
        extended_time.is_none_or(|e| e == is_extended).then_some(DateTimeFormat { date, time, is_extended })
    }

    /// The date and the time in this format; those which it does not have are not
    /// looked at. `offset`: how many minutes local time is before UTC. `None` if
    /// there is no such date or time.
    pub fn write(&self, mut day: i128, seconds: Decimal, offset: i128) -> Option<String> {
        let mut out = String::new();
        let mut time = String::new();
        if let Some(form) = self.time {
            let unit = 10i128.pow(form.decimals);
            let mut all = seconds.rescaled(form.decimals as i32, false).to_i128()?;
            if seconds.is_negative() || all >= SECONDS_OF_A_DAY * unit || offset.abs() >= 1440 {
                return None;
            }
            if form.zone == Zone::Utc {
                all -= offset * 60 * unit;
                day += all.div_euclid(SECONDS_OF_A_DAY * unit);
                all = all.rem_euclid(SECONDS_OF_A_DAY * unit);
            }
            let colon = if self.is_extended { ":" } else { "" };
            let (whole, fraction) = (all / unit, all % unit);
            time = format!("{:02}{colon}{:02}{colon}{:02}", whole / 3600, whole / 60 % 60, whole % 60);
            if form.decimals > 0 {
                time.push_str(&format!(".{fraction:0width$}", width = form.decimals as usize));
            }
            match form.zone {
                Zone::Local => {}
                Zone::Utc => time.push('Z'),
                Zone::Offset => {
                    let (sign, offset) = (if offset < 0 { '-' } else { '+' }, offset.abs());
                    time.push_str(&format!("{sign}{:02}{colon}{:02}", offset / 60, offset % 60));
                }
            }
        }
        if let Some(form) = self.date {
            let hyphen = if self.is_extended { "-" } else { "" };
            out = match form {
                DateForm::Calendar => {
                    let date = date_of_integer(day)?;
                    format!("{:04}{hyphen}{:02}{hyphen}{:02}", date / 10000, date / 100 % 100, date % 100)
                }
                DateForm::Ordinal => {
                    let date = day_of_integer(day)?;
                    format!("{:04}{hyphen}{:03}", date / 1000, date % 1000)
                }
                DateForm::Week => {
                    let of_week = (day - 1).rem_euclid(7) + 1;
                    // A week is in the year in which its Thursday is.
                    let thursday = day_of_integer(day).and(day_of_integer(day - of_week + 4))?;
                    format!("{:04}{hyphen}W{:02}{hyphen}{of_week}", thursday / 1000, (thursday % 1000 - 1) / 7 + 1)
                }
            };
            if self.time.is_some() {
                out.push('T');
            }
        }
        Some(out + &time)
    }

    /// Reads what is in this format. If it is not, gives the position of the
    /// first character from which that can be told, from 1 on.
    pub fn read(&self, text: &[u8]) -> Result<Moment, usize> {
        let mut r = Reader { text, at: 0 };
        let mut moment = Moment::default();
        let hyphen = |r: &mut Reader| if self.is_extended { r.one_of(b"-").map(|_| ()) } else { Ok(()) };
        let colon = |r: &mut Reader| if self.is_extended { r.one_of(b":").map(|_| ()) } else { Ok(()) };
        if let Some(form) = self.date {
            let year = r.number(4, 1601, 9999)?;
            hyphen(&mut r)?;
            moment.day = match form {
                DateForm::Calendar => {
                    let month = r.number(2, 1, 12)?;
                    hyphen(&mut r)?;
                    let of = |day: i128| integer_of_date((year * 100 + month) * 100 + day);
                    let last = (28..=31).rev().find(|&d| of(d).is_some()).expect("is a month");
                    of(r.number(2, 1, last)?)
                }
                DateForm::Ordinal => {
                    let last = if integer_of_day(year * 1000 + 366).is_some() { 366 } else { 365 };
                    integer_of_day(year * 1000 + r.number(3, 1, last)?)
                }
                DateForm::Week => {
                    r.one_of(b"W")?;
                    // The fourth of January is always in the first one, and the 28th of
                    // December in the last one.
                    let monday = |date: i128| integer_of_date(date).map(|n| n - (n - 1).rem_euclid(7)).expect("is a date");
                    let first = monday(year * 10000 + 104);
                    let week = r.number(2, 1, (monday(year * 10000 + 1228) - first) / 7 + 1)?;
                    hyphen(&mut r)?;
                    Some(first + (week - 1) * 7 + r.number(1, 1, 7)? - 1)
                }
            };
        }
        if self.date.is_some() && self.time.is_some() {
            r.one_of(b"T")?;
        }
        if let Some(form) = self.time {
            let hour = r.number(2, 0, 23)?;
            colon(&mut r)?;
            let minute = r.number(2, 0, 59)?;
            colon(&mut r)?;
            let mut seconds = (hour * 60 + minute) * 60 + r.number(2, 0, 59)?;
            if form.decimals > 0 {
                r.one_of(b".")?;
                let unit = 10i128.pow(form.decimals);
                seconds = seconds * unit + r.number(form.decimals as usize, 0, unit - 1)?;
            }
            moment.seconds = Some(Decimal::new(seconds, form.decimals as i32));
            match form.zone {
                Zone::Local => {}
                Zone::Utc => drop(r.one_of(b"Z")?),
                Zone::Offset => {
                    r.one_of(b"+-")?;
                    r.number(2, 0, 23)?;
                    colon(&mut r)?;
                    r.number(2, 0, 59)?;
                }
            }
        }
        // There can be spaces after it.
        match text[r.at..].iter().position(|b| *b != b' ') {
            Some(i) => Err(r.at + i + 1),
            None => Ok(moment),
        }
    }
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn one_of(&mut self, these: &[u8]) -> Result<u8, usize> {
        let found = self.text.get(self.at).copied().filter(|b| these.contains(b));
        self.at += 1;
        found.ok_or(self.at)
    }

    /// A number with that many digits.
    fn number(&mut self, digits: usize, least: i128, most: i128) -> Result<i128, usize> {
        let mut n = 0;
        for left in (0..digits as u32).rev() {
            n = n * 10 + (self.one_of(b"0123456789")? - b'0') as i128;
            // Whatever comes after it.
            let (lowest, highest) = (n * 10i128.pow(left), (n + 1) * 10i128.pow(left) - 1);
            if highest < least || lowest > most {
                return Err(self.at);
            }
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(format: &str, day: i128, seconds: &str, offset: i128) -> Option<String> {
        DateTimeFormat::new(format).unwrap().write(day, Decimal::parse(seconds).unwrap(), offset)
    }

    /// All as cobc 3.2 does it.
    #[test]
    fn writes_dates_and_times() {
        for (format, day, seconds, offset, expected) in [
            ("YYYYMMDD", 143951, "0", 0, "19950215"),
            ("YYYY-MM-DD", 143951, "0", 0, "1995-02-15"),
            ("YYYYDDD", 143951, "0", 0, "1995046"),
            ("YYYY-DDD", 143951, "0", 0, "1995-046"),
            ("YYYYWwwD", 143951, "0", 0, "1995W073"),
            ("YYYY-Www-D", 150115, "0", 0, "2011-W52-7"),
            ("YYYY-Www-D", 1, "0", 0, "1601-W01-1"),
            ("YYYYMMDD", 3067671, "0", 0, "99991231"),
            ("hh:mm:ssZ", 0, "45296", 60, "11:34:56Z"),
            ("hh:mm:ss+hh:mm", 0, "45296", 60, "12:34:56+01:00"),
            ("hhmmss+hhmm", 0, "45296", -90, "123456-0130"),
            ("hh:mm:ss.ss", 0, "45296.789", 0, "12:34:56.78"),
            ("hhmmss.sss", 0, "45296.5", 0, "123456.500"),
            ("hh:mm:ssZ", 0, "100", 60, "23:01:40Z"),
            ("hh:mm:ssZ", 0, "86399", -60, "00:59:59Z"),
            ("YYYY-MM-DDThh:mm:ssZ", 143951, "100", 60, "1995-02-14T23:01:40Z"),
            ("YYYY-DDDThh:mm:ss.sss", 143951, "100.5", 0, "1995-046T00:01:40.500"),
        ] {
            assert_eq!(write(format, day, seconds, offset).as_deref(), Some(expected), "{format}");
        }
        assert_eq!(write("YYYYMMDD", 0, "0", 0), None);
        assert_eq!(write("YYYYMMDD", 3067672, "0", 0), None);
        assert_eq!(write("hhmmss", 0, "86400", 0), None);
        assert_eq!(write("hhmmss", 0, "-1", 0), None);
    }

    #[test]
    fn knows_the_formats() {
        for wrong in [
            "", "YYMMDD", "yyyymmdd", "YYYYMMDD ", "hhmmss,sss", "hh:mm:ss.ssssssssss", "hh:mm:ss.", "hh:mm:ss+hhmm", "T",
            "YYYYMMDDThh:mm:ss", "YYYY-MM-DD hh:mm:ss", "YYYY-MM-DDThhmmss", "hhmm", "hhmmssZZ", "YYYYMMDDT",
        ] {
            assert_eq!(DateTimeFormat::new(wrong), None, "{wrong}");
        }
    }

    /// As cobc 3.2, and the examples in the Language Reference of IBM.
    #[test]
    fn finds_the_first_error() {
        for (format, text, position) in [
            ("YYYYMMDD", "19950215", 0),
            ("YYYYMMDD", "19950215 ", 0),
            ("YYYYMMDD", "19950230", 7),
            ("YYYYMMDD", "19951315", 6),
            ("YYYYMMDD", "1995A215", 5),
            ("YYYYMMDD", "19959215", 5),
            ("YYYYMMDD", "15990316", 2),
            ("YYYY-MM-DD", "1995/02-15", 5),
            ("YYYY-MM-DD", "1995-02-1", 10),
            ("YYYY-Www-D", "1995-W07-8", 10),
            ("YYYY-Www-D", "1995-W53-1", 8),
            ("YYYYDDD", "1995366", 7),
            ("hh:mm:ss", "24:00:00", 2),
            ("hh:mm:ss", "12:60:00", 4),
            ("hh:mm:ss", "12:00:60", 7),
            ("hh:mm:ssZ", "12:00:00", 9),
            ("hh:mm:ss+hh:mm", "12:00:00-25:00", 11),
            ("hh:mm:ss.ss", "12:00:00,00", 9),
            ("YYYY-MM-DDThh:mm:ss", "1995-02-15 01:02:03", 11),
            ("YYYY-MM-DDThh:mm:ss", "1995-02-15T01:02:03", 0),
            ("YYYYMMDDThhmmss", "19950215T0514:27", 14),
        ] {
            let found = DateTimeFormat::new(format).unwrap().read(text.as_bytes());
            assert_eq!(found.err().unwrap_or(0), position, "{format} {text}");
        }
    }

    #[test]
    fn reads_what_it_writes() {
        let seconds = Decimal::parse("3723.25").unwrap();
        for format in ["YYYYMMDDThhmmss.ss", "YYYY-DDDThh:mm:ss.ssZ", "YYYY-Www-DThh:mm:ss.ss+hh:mm"] {
            let format = DateTimeFormat::new(format).unwrap();
            for day in (1..=3067671).step_by(97).chain([3067671]) {
                let text = format.write(day, seconds, 0).unwrap();
                let read = format.read(text.as_bytes()).unwrap();
                assert_eq!(read.day, Some(day), "{text}");
                assert!(read.seconds.unwrap().compare(seconds).is_eq(), "{text}");
            }
        }
    }
}
