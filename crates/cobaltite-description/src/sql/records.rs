//! The groups of binary items which `SQL TYPE IS DATE-RECORD`, `TIME-RECORD`, `TIMESTAMP-RECORD` and
//! `TIMESTAMP-OFFSET-RECORD` of OpenESQL make: how they are sent, as ISO 8601 has a date and a time, and how they
//! get one (ick1742952543825, guj1742952543923, rkz1742952528124, iht1742952544101 of Visual COBOL 12.0).

use cobaltite_runtime::sql::{SqlForm, SqlFormKind};

use crate::Datetime;

/// The most characters which one gets or sends: those of `yyyy-mm-dd hh:mm:ss.fffffffff +hh:mm`.
pub const LONGEST: usize = 36;

/// Whether a kind has a date, a time, a fraction and an offset.
fn has(kind: SqlFormKind) -> (bool, bool, bool, bool) {
    match kind {
        SqlFormKind::DateRecord => (true, false, false, false),
        SqlFormKind::TimeRecord => (false, true, false, false),
        SqlFormKind::TimestampRecord => (true, true, true, false),
        SqlFormKind::TimestampOffsetRecord => (true, true, true, true),
        SqlFormKind::CharVarying | SqlFormKind::Datetime | SqlFormKind::LongVarchar => unreachable!("is no record"),
    }
}

/// What the record holds, as text. The fraction is "passed left justified": 678000000 is .678 (rkz1742952528124).
pub fn sent(form: SqlForm, bytes: &[u8]) -> Result<String, String> {
    let (date, time, fraction, offset) = has(form.kind);
    let mut at = 0;
    let mut next = |size: usize| {
        let mut b = bytes.get(at..at + size).ok_or("it has too few bytes, which is a defect of Cobaltite")?.to_vec();
        at += size;
        if form.is_little {
            b.reverse();
        }
        Ok::<u32, String>(b.iter().fold(0, |n, &b| n << 8 | u32::from(b)))
    };
    let mut out = Vec::new();
    if date {
        let (y, m, d) = (next(2)? as u16 as i16, next(2)?, next(2)?);
        let text = format!("{y:04}-{m:02}-{d:02}");
        if Datetime::date_of(&text).is_none() {
            return Err(format!("it holds the date {text}, which there is not"));
        }
        out.push(text);
    }
    if time {
        let mut text = format!("{:02}:{:02}:{:02}", next(2)?, next(2)?, next(2)?);
        if Datetime::time_of(&text).is_none() {
            return Err(format!("it holds the time {text}, which there is not"));
        }
        if fraction {
            let n = next(4)?;
            if n > 999_999_999 {
                return Err(format!("it holds the fraction {n}, which has more than 9 digits"));
            }
            if n > 0 {
                text.push('.');
                text.push_str(format!("{n:09}").trim_end_matches('0'));
            }
        }
        out.push(text);
    }
    if offset {
        let (h, m) = (next(2)? as u16 as i16, next(2)? as u16 as i16);
        if !(-14..=14).contains(&h) || !(-59..=59).contains(&m) || i32::from(h) * i32::from(m) < 0 {
            return Err(format!("it holds the offset of {h} hours and {m} minutes, which are not of one sign, from -14 to 14 and from -59 to 59"));
        }
        out.push(format!("{}{:02}:{:02}", if h < 0 || m < 0 { '-' } else { '+' }, h.abs(), m.abs()));
    }
    Ok(out.join(" "))
}

/// What a record gets for a text of its form.
pub struct Received {
    pub bytes: Vec<u8>,
    /// It has a fraction which is not 0: "right justified when returned", of how many digits no page tells (USQ135).
    pub has_fraction: bool,
    /// It has an offset before UTC with minutes, whose sign no page tells (USQ136).
    pub has_negative_minutes: bool,
    /// It is a TIME-RECORD, which has no item for a fraction, and the time has one which is not 0.
    pub loses_fraction: bool,
}

/// The items of the record for `yyyy-mm-dd`, `hh:mm:ss`, both with a space and the fraction, or those and the offset
/// `+hh:mm`; `None` for another text. The fraction is the number of its digits, as the text has them; a time can have one too, as
/// the driver of SQL Server gives that of a TIME column, `13:05:09.0000000`.
pub fn received(form: SqlForm, text: &str) -> Option<Received> {
    let (date, time, fraction, offset) = has(form.kind);
    let mut words = text.trim_end_matches(' ').split(' ');
    let mut out = Received { bytes: Vec::new(), has_fraction: false, has_negative_minutes: false, loses_fraction: false };
    let mut put = |n: i64, size: usize| {
        let all = n.to_be_bytes();
        let mut b = all[all.len() - size..].to_vec();
        if form.is_little {
            b.reverse();
        }
        out.bytes.extend(b);
    };
    if date {
        let (y, m, d) = Datetime::date_of(words.next()?)?;
        [y, m, d].into_iter().for_each(|n| put(n.into(), 2));
    }
    if time {
        let word = words.next()?;
        let (clock, digits) = word.split_once('.').unwrap_or((word, "0"));
        if digits.is_empty() || digits.len() > 9 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let (h, m, s) = Datetime::time_of(clock)?;
        [h, m, s].into_iter().for_each(|n| put(n.into(), 2));
        let n: i64 = digits.parse().ok()?;
        if fraction {
            put(n, 4);
            out.has_fraction = n != 0;
        } else {
            out.loses_fraction = n != 0;
        }
    }
    if offset {
        let zone = words.next()?;
        let negative = match zone.chars().next()? {
            '+' => false,
            '-' => true,
            _ => return None,
        };
        let (h, m, _) = Datetime::time_of(&format!("{}:00", &zone[1..]))?;
        if h > 14 {
            return None;
        }
        let sign = if negative { -1 } else { 1 };
        put(sign * i64::from(h), 2);
        put(sign * i64::from(m), 2);
        out.has_negative_minutes = negative && m != 0;
    }
    words.next().is_none().then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values of the example of dbdtyp (Server Express 5.1 WrapPack 2): 678000000 is sent as .678; and the offset of
    /// obn1742952541195 of Visual COBOL 12.0.
    #[test]
    fn records_of_dates_rkz1742952528124_iht1742952544101_obn1742952541195() {
        for is_little in [true, false] {
            let form = |kind| SqlForm { kind, is_little };
            let bytes = |all: &[(i64, usize)]| -> Vec<u8> {
                let one = |&(n, size): &(i64, usize)| {
                    let mut b = n.to_be_bytes()[8 - size..].to_vec();
                    if is_little {
                        b.reverse();
                    }
                    b
                };
                all.iter().flat_map(one).collect()
            };
            let date = [(2005, 2), (4, 2), (16, 2)];
            let time = [(16, 2), (55, 2), (58, 2)];
            let whole = |fraction: i64, offset: &[(i64, usize)]| bytes(&[&date[..], &time[..], &[(fraction, 4)], offset].concat());
            assert_eq!(sent(form(SqlFormKind::DateRecord), &bytes(&date)).unwrap(), "2005-04-16");
            assert_eq!(sent(form(SqlFormKind::TimeRecord), &bytes(&time)).unwrap(), "16:55:58");
            let stamp = form(SqlFormKind::TimestampRecord);
            assert_eq!(sent(stamp, &whole(678_000_000, &[])).unwrap(), "2005-04-16 16:55:58.678");
            assert_eq!(sent(stamp, &whole(0, &[])).unwrap(), "2005-04-16 16:55:58");
            assert!(sent(stamp, &whole(1_000_000_000, &[])).unwrap_err().contains("more than 9 digits"));
            assert!(sent(form(SqlFormKind::DateRecord), &bytes(&[(2005, 2), (13, 2), (1, 2)])).unwrap_err().contains("2005-13-01"));
            let zone = form(SqlFormKind::TimestampOffsetRecord);
            assert_eq!(sent(zone, &whole(0, &[(2, 2), (30, 2)])).unwrap(), "2005-04-16 16:55:58 +02:30");
            assert_eq!(sent(zone, &whole(0, &[(0, 2), (-30, 2)])).unwrap(), "2005-04-16 16:55:58 -00:30");
            assert!(sent(zone, &whole(0, &[(-2, 2), (30, 2)])).unwrap_err().contains("not of one sign"));

            let got = |kind, text: &str| received(form(kind), text).map(|r| (r.bytes, r.has_fraction, r.has_negative_minutes));
            assert_eq!(got(SqlFormKind::DateRecord, "2005-04-16"), Some((bytes(&date), false, false)));
            assert_eq!(got(SqlFormKind::TimeRecord, "16:55:58"), Some((bytes(&time), false, false)));
            assert_eq!(got(SqlFormKind::TimeRecord, "16:55:58.0000000"), Some((bytes(&time), false, false)));
            let lost = |text: &str| received(form(SqlFormKind::TimeRecord), text).unwrap().loses_fraction;
            assert_eq!((lost("16:55:58.0000000"), lost("16:55:58.1000000")), (false, true));
            assert_eq!(got(SqlFormKind::TimestampRecord, "2005-04-16 16:55:58"), Some((whole(0, &[]), false, false)));
            assert_eq!(got(SqlFormKind::TimestampRecord, "2005-04-16 16:55:58.000"), Some((whole(0, &[]), false, false)));
            assert_eq!(got(SqlFormKind::TimestampRecord, "2005-04-16 16:55:58.678"), Some((whole(678, &[]), true, false)));
            assert_eq!(got(SqlFormKind::TimestampOffsetRecord, "2005-04-16 16:55:58.0 +02:30"), Some((whole(0, &[(2, 2), (30, 2)]), false, false)));
            assert_eq!(got(SqlFormKind::TimestampOffsetRecord, "2005-04-16 16:55:58 -05:00"), Some((whole(0, &[(-5, 2), (0, 2)]), false, false)));
            assert!(got(SqlFormKind::TimestampOffsetRecord, "2005-04-16 16:55:58 -05:30").unwrap().2);
            for (kind, text) in [
                (SqlFormKind::DateRecord, "2005-04-16 16:55:58"),
                (SqlFormKind::DateRecord, "16.04.2005"),
                (SqlFormKind::TimeRecord, "16:55:58."),
                (SqlFormKind::TimeRecord, "2005-04-16"),
                (SqlFormKind::TimestampRecord, "2005-04-16"),
                (SqlFormKind::TimestampRecord, "2005-04-16 16:55:58 +02:00"),
                (SqlFormKind::TimestampOffsetRecord, "2005-04-16 16:55:58"),
                (SqlFormKind::TimestampOffsetRecord, "2005-04-16 16:55:58 02:00"),
            ] {
                assert_eq!(got(kind, text), None, "{text}");
            }
        }
    }
}
