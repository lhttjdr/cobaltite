//! ASKTIME, FORMATTIME and DELAY.

use chrono::{Datelike, Days, NaiveDate, NaiveTime, Timelike};
use cobaltite_runtime::cics::{CicsCommand, Command, Value};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::{Decimal, Kind, Repr};

use super::{has, option, raised, wrong, Done, Executes};
use crate::executing::Problem;

/// In milliseconds, as ABSTIME has them.
const DAY: i128 = 86_400_000;

/// Where ABSTIME starts.
fn start() -> NaiveDate {
    NaiveDate::from_ymd_opt(1900, 1, 1).expect("is a date")
}


const SIX_HOURS: u64 = 6 * 3600;

/// How long it is from `now` to a time of day, the seconds since midnight of
/// both, as "Expiration times" of the programming guide of CICS
/// (dfhp3mq) has it: the time is after the midnight before now, but if it was
/// within the six hours before now, even before that midnight, it is due at
/// once (`None`), and if it was earlier than that, it is the next day.
pub fn until(now: u64, time: u64, text: &str) -> Done<Option<u64>> {
    let ago = match time {
        _ if time < now => now - time,
        _ if time < 86_400 => now + 86_400 - time,
        _ => SIX_HOURS + 1,
    };
    match ago {
        _ if ago < SIX_HOURS => Ok(None),
        SIX_HOURS => wrong(format!(
            "not supported: {text}, as the time is just six hours before now, and the page \"Expiration times\" of CICS only says \"within the previous six hours\""
        )),
        _ if time < now => Ok(Some(time + 86_400 - now)),
        _ => Ok(Some(time - now)),
    }
}

/// The seconds of a time, unless it is out of range. If there is only one of
/// the three it can be larger.
pub fn checked(h: i128, m: i128, s: i128, is_alone: bool) -> Done<u64> {
    match () {
        _ if !(0..=99).contains(&h) => raised("INVREQ", 4),
        _ if !(0..=if is_alone { 5999 } else { 59 }).contains(&m) => raised("INVREQ", 5),
        _ if !(0..=if is_alone { 359_999 } else { 59 }).contains(&s) => raised("INVREQ", 6),
        _ => Ok((h * 3600 + m * 60 + s) as u64),
    }
}

/// The commands of the time.
pub trait Times: Executes {
    /// EIBDATE and EIBTIME
    fn eib_time(&mut self, now: &Now) {
        super::eib::put_time(self.eib_bytes(), now);
    }

    /// The seconds of HOURS, MINUTES and SECONDS, or of an option which has them
    /// as hhmmss.
    fn seconds(&self, c: &Command<Self::Parts>, packed: &str) -> Done<u64> {
        if let Some(n) = self.count(c, packed)? {
            return checked(n / 10000, n / 100 % 100, n % 100, false);
        }
        let one = |name| Ok::<_, Problem>(self.count(c, name)?.unwrap_or(0));
        let is_alone = ["HOURS", "MINUTES", "SECONDS"].iter().filter(|n| has(c, n)).count() == 1;
        checked(one("HOURS")?, one("MINUTES")?, one("SECONDS")?, is_alone)
    }

    fn time_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        match c.command {
            CicsCommand::AskTime => {
                let now = self.time()?;
                self.eib_time(&now);
                let Some(Value::Target(p)) = option(c, "ABSTIME") else { return Ok(()) };
                let t = self.target(p);
                if !matches!(t.kind, Kind::Number(n) if n.repr == Repr::Packed && n.scale == 0 && t.size == 8) {
                    return wrong(format!("ABSTIME needs PIC S9(15) COMP-3, not {}", t.name));
                }
                let date = NaiveDate::from_ymd_opt(now.year, now.month, now.day);
                let days = date.map_or(0, |d| (d - start()).num_days()) as i128;
                let seconds = now.hour as i128 * 3600 + now.minute as i128 * 60 + now.second as i128;
                let n = days * DAY + seconds * 1000 + now.hundredths as i128 * 10;
                self.set_number(p, Decimal::new(n, 0))?;
                Ok(())
            }
            CicsCommand::Delay if has(c, "TIME") || has(c, "UNTIL") => {
                let time = self.seconds(c, "TIME")?;
                let now = self.time_now()?;
                match until((now.hour * 3600 + now.minute * 60 + now.second) as u64, time, &c.text)? {
                    Some(seconds) => self.delay(seconds),
                    // "Occurs if the time specified has already expired when the command is issued."
                    None => return raised("EXPIRED", 0),
                }
                Ok(())
            }
            CicsCommand::Delay => {
                let seconds = self.seconds(c, "INTERVAL")?;
                self.delay(seconds);
                Ok(())
            }
            _ => self.format_time(c),
        }
    }

    /// The text of DATESEP or TIMESEP.
    fn separator(&self, c: &Command<Self::Parts>, name: &str, usual: &str) -> Result<String, Problem> {
        Ok(match option(c, name) {
            None => String::new(),
            // In the characters of the program: EBCDIC with CHARSET"EBCDIC", put back by `puts_text`.
            Some(Value::Area(_)) => char::from(cobaltite_runtime::charset::to_ascii_bytes(self.sent_bytes(c, name, self.part_of(c, name, 1)?, 1)?)[0]).to_string(),
            Some(_) => usual.to_string(),
        })
    }

    fn format_time(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let all = self.count(c, "ABSTIME")?.unwrap_or(0);
        let date = u64::try_from(all / DAY).ok().and_then(|n| start().checked_add_days(Days::new(n)));
        let Some(date) = date.filter(|d| all >= 0 && d.year() <= 9999) else { return raised("INVREQ", 1) };
        let ms = (all % DAY) as u32;
        let time = NaiveTime::from_num_seconds_from_midnight_opt(ms / 1000, 0).expect("is less than a day");
        let separator = self.separator(c, "DATESEP", "/")?;
        let (yyyy, mm, dd) = (format!("{:04}", date.year()), format!("{:02}", date.month()), format!("{:02}", date.day()));
        let (yy, ddd) = (yyyy[2..].to_string(), format!("{:03}", date.ordinal()));
        // That of the system, which is only needed for these.
        let format = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.date_format);
        if format.is_none() && ["DATE", "FULLDATE", "DATEFORM"].iter().any(|o| has(c, o)) {
            return wrong(format!("the description of the input needs `cics.date-format`: {}", c.text));
        }
        let format = format.unwrap_or_default();
        let full = format.replace("YY", "YYYY");
        for (option, _) in &c.options {
            let (parts, size) = match option.as_str() {
                "DATEFORM" => {
                    self.puts_text(c, option, format.as_bytes(), 6)?;
                    continue;
                }
                "TIME" => {
                    let s = self.separator(c, "TIMESEP", ":")?;
                    let text = format!("{:02}{s}{:02}{s}{:02}", time.hour(), time.minute(), time.second());
                    self.puts_text(c, option, text.as_bytes(), 8)?;
                    continue;
                }
                "DATE" => (format, 8),
                "FULLDATE" => (full.as_str(), 10),
                "YYDDD" => (option.as_str(), 6),
                "YYYYDDD" | "DDMMYY" | "MMDDYY" | "YYDDMM" | "YYMMDD" => (option.as_str(), 8),
                "DDMMYYYY" | "MMDDYYYY" | "YYYYDDMM" | "YYYYMMDD" => (option.as_str(), 10),
                _ => continue,
            };
            let mut rest = parts;
            let mut texts = Vec::new();
            while !rest.is_empty() {
                let of = [("YYYY", &yyyy), ("YY", &yy), ("DDD", &ddd), ("DD", &dd), ("MM", &mm)];
                let (word, text) = of.iter().find(|(w, _)| rest.starts_with(w)).expect("is made of these");
                texts.push(text.as_str());
                rest = &rest[word.len()..];
            }
            self.puts_text(c, option, texts.join(&separator).as_bytes(), size)?;
        }
        let numbers = [
            ("DAYOFMONTH", date.day() as i128),
            ("DAYOFWEEK", date.weekday().num_days_from_sunday() as i128),
            ("MONTHOFYEAR", date.month() as i128),
            ("YEAR", date.year() as i128),
            ("MILLISECONDS", (ms % 1000) as i128),
        ];
        for (name, n) in numbers {
            self.puts_number(c, name, n, 4)?;
        }
        Ok(())
    }
}

impl<E: Executes + ?Sized> Times for E {}
