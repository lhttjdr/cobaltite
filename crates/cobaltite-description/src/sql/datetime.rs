//! Dates, times and timestamps of OpenESQL in PIC X host variables: how those of the database are put into
//! them, by DATE, DATEDELIM, TIME, TIMEDELIM and TSTAMPSEP, and with DETECTDATE how those which are sent are
//! found and sent as ISO 8601 has them (OpenESQL 日付時刻データ型の処理 GUID-E8BBD698, GUID-33CA5D04,
//! GUID-E47A78EC, GUID-CEFF4D8D, GUID-B051F24F, GUID-297498B4, HRDBRHSQLO0J of Visual COBOL 11.0).

use cobaltite_rules::options::{DateFormat, OpenEsqlOptions, TimeFormat};

use crate::{days_in, number, Datetime};

fn date_delimiter(o: &OpenEsqlOptions) -> char {
    o.date_delimiter.unwrap_or(match o.date {
        DateFormat::Iso => '-',
        DateFormat::Usa => '/',
        DateFormat::Eur => '.',
    })
}

fn time_delimiter(o: &OpenEsqlOptions) -> char {
    o.time_delimiter.unwrap_or(match o.time {
        TimeFormat::Odbc | TimeFormat::Usa => ':',
        TimeFormat::Dots => '.',
    })
}

/// What a PIC X host variable gets for a value of the database. A timestamp is yyyy-mm-dd hh:mm:ss with the
/// separator of TSTAMPSEP, but with TSTAMPSEP='-' yyyy-mm-dd-hh.mm.ss; DATE and TIME are not for it (GUID-E8BBD698).
pub fn shown(d: &Datetime, o: &OpenEsqlOptions) -> Result<String, String> {
    let fraction = d.fraction.as_ref().map_or(String::new(), |f| format!(".{f}"));
    match (d.date, d.time) {
        (Some((y, m, day)), Some((h, min, s))) if o.timestamp_separator == '-' => Ok(format!("{y:04}-{m:02}-{day:02}-{h:02}.{min:02}.{s:02}{fraction}")),
        (Some((y, m, day)), Some((h, min, s))) => Ok(format!("{y:04}-{m:02}-{day:02}{}{h:02}:{min:02}:{s:02}{fraction}", o.timestamp_separator)),
        (Some((y, m, day)), None) => {
            let c = date_delimiter(o);
            Ok(match o.date {
                DateFormat::Iso => format!("{y:04}{c}{m:02}{c}{day:02}"),
                DateFormat::Usa => format!("{m:02}{c}{day:02}{c}{y:04}"),
                DateFormat::Eur => format!("{day:02}{c}{m:02}{c}{y:04}"),
            })
        }
        (None, Some((h, min, s))) => {
            let c = time_delimiter(o);
            match o.time {
                TimeFormat::Odbc | TimeFormat::Dots => Ok(format!("{h:02}{c}{min:02}{c}{s:02}")),
                // The page has 00:00 AM as a special case of what is sent, but does not tell whether a time
                // before 1 AM is put as 12 or as 00 (GUID-CEFF4D8D).
                TimeFormat::Usa if h == 0 => Err(format!(
                    "not supported: the time {h:02}:{min:02}:{s:02} with TIME=USA, as its page has 00:00 AM as a special case, but does \
                     not tell whether a time before 1 AM is put as 12 or as 00 (GUID-CEFF4D8D)"
                )),
                TimeFormat::Usa => {
                    let (hour, half) = match h {
                        12 => (12, "PM"),
                        13.. => (h - 12, "PM"),
                        _ => (h, "AM"),
                    };
                    Ok(format!("{hour:02}{c}{min:02} {half}"))
                }
            }
        }
        (None, None) => unreachable!("a cell has a date, a time or both"),
    }
}

/// With DETECTDATE: the date, time or timestamp in a PIC X host variable which is sent, as ISO 8601 has it,
/// if it is in the form which DATE, DATEDELIM, TIME, TIMEDELIM and TSTAMPSEP tell (HRDBRHSQLO0J, GUID-E8BBD698).
pub fn detected(text: &str, o: &OpenEsqlOptions) -> Option<String> {
    timestamp(text, o).or_else(|| date(text, o)).or_else(|| time(text, o)).map(|d| d.iso())
}

/// Three numbers with a delimiter between them, of 2 or 4 digits as `widths` tells.
fn three(text: &str, c: char, widths: [usize; 3]) -> Option<[u32; 3]> {
    let parts: Vec<&str> = text.split(c).collect();
    let [a, b, d] = parts.as_slice() else { return None };
    let ok = |p: &str, w: usize| (p.len() == w).then(|| number(p)).flatten();
    Some([ok(a, widths[0])?, ok(b, widths[1])?, ok(d, widths[2])?])
}

fn valid_date(y: u32, m: u32, d: u32) -> Option<(u32, u32, u32)> {
    ((1..=12).contains(&m) && (1..=days_in(y, m)).contains(&d)).then_some((y, m, d))
}

fn valid_time(h: u32, m: u32, s: u32) -> Option<(u32, u32, u32)> {
    (h < 24 && m < 60 && s < 60).then_some((h, m, s))
}

fn date(text: &str, o: &OpenEsqlOptions) -> Option<Datetime> {
    let c = date_delimiter(o);
    let (y, m, d) = match o.date {
        DateFormat::Iso => three(text, c, [4, 2, 2]).map(|[y, m, d]| (y, m, d))?,
        DateFormat::Usa => three(text, c, [2, 2, 4]).map(|[m, d, y]| (y, m, d))?,
        DateFormat::Eur => three(text, c, [2, 2, 4]).map(|[d, m, y]| (y, m, d))?,
    };
    Some(Datetime { date: Some(valid_date(y, m, d)?), time: None, fraction: None })
}

fn time(text: &str, o: &OpenEsqlOptions) -> Option<Datetime> {
    let c = time_delimiter(o);
    let time = match o.time {
        TimeFormat::Odbc | TimeFormat::Dots => three(text, c, [2, 2, 2]).and_then(|[h, m, s]| valid_time(h, m, s))?,
        TimeFormat::Usa => usa_time(text, c)?,
    };
    Some(Datetime { date: None, time: Some(time), fraction: None })
}

/// `1 PM`, `01:30 am`: the minutes may be left out, AM and PM are of either case after a space, and the hour
/// is from 1 to 12, but for 00:00 AM (GUID-CEFF4D8D).
fn usa_time(text: &str, c: char) -> Option<(u32, u32, u32)> {
    let (clock, half) = text.rsplit_once(' ')?;
    let pm = match half.to_ascii_uppercase().as_str() {
        "AM" => false,
        "PM" => true,
        _ => return None,
    };
    let (h, m) = match clock.split_once(c) {
        Some((h, m)) if (1..=2).contains(&h.len()) && m.len() == 2 => (number(h)?, number(m)?),
        Some(_) => return None,
        None if (1..=2).contains(&clock.len()) => (number(clock)?, 0),
        None => return None,
    };
    let hour = match (h, pm) {
        (0, false) if m == 0 => 0,
        (12, false) => 0,
        (12, true) => 12,
        (1..=11, false) => h,
        (1..=11, true) => h + 12,
        _ => return None,
    };
    valid_time(hour, m, 0)
}

/// yyyy-mm-dd, the separator, hh:mm:ss and the fraction; with TSTAMPSEP='-' the separator is -, a space or T,
/// and the time hh.mm.ss, or hh:mm:ss after a space or T (GUID-297498B4).
fn timestamp(text: &str, o: &OpenEsqlOptions) -> Option<Datetime> {
    if text.len() < 21 || !text.is_char_boundary(10) || !text.is_char_boundary(11) {
        return None;
    }
    let (date, separator, rest) = (&text[..10], text[10..].chars().next()?, &text[11..]);
    if !rest.is_ascii() || rest.as_bytes().get(8) != Some(&b'.') {
        return None;
    }
    let (time, fraction) = (&rest[..8], &rest[9..]);
    if fraction.is_empty() || fraction.len() > 9 || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let delimiter = time.chars().nth(2)?;
    let allowed = if o.timestamp_separator == '-' {
        matches!((separator, delimiter), ('-', '.') | (' ' | 'T', '.' | ':'))
    } else {
        separator == o.timestamp_separator && delimiter == ':'
    };
    if !allowed {
        return None;
    }
    let date = three(date, '-', [4, 2, 2]).and_then(|[y, m, d]| valid_date(y, m, d))?;
    let time = three(time, delimiter, [2, 2, 2]).and_then(|[h, m, s]| valid_time(h, m, s))?;
    Some(Datetime { date: Some(date), time: Some(time), fraction: Some(fraction.to_string()) })
}
