//! SET OPTION DATE, TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP and DETECTDATE of OpenESQL: they are the directives of the same
//! names, set while the program runs ("For a full description of the DATE, TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP, and
//! DETECTDATE options and their corresponding parameters, see the equivalent SQL Compiler Directive Options topic", SET OPTION,
//! zao1742952516965 of Visual COBOL 12.0). DATE gxg1742952483267, TIME lnr1742952483182, DATEDELIM erg1742952523196,
//! TIMEDELIM ica1742952526758, TSTAMPSEP kih1742952526947, DETECTDATE xcz1742952523748.

use cobaltite_rules::options::{DateFormat, OpenEsqlOptions, TimeFormat};

use crate::words;

const PAGE: &str = "zao1742952516965 of Visual COBOL 12.0";

/// What one SET OPTION sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Setting {
    Date(DateFormat),
    Time(TimeFormat),
    DateDelimiter(char),
    TimeDelimiter(char),
    TimestampSeparator(char),
    DetectDate(bool),
    /// DETECTDATE SERVER.
    DetectDateByServer,
}

/// What is to be done with a SET OPTION of dates and times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Set(Setting),
    /// DEFAULT, where the directive gave another format than that of its default: the point USQ099. What it sets when it is
    /// accepted, and the text of the place.
    Default(Setting, String),
    /// TIME EXTERNAL, which the page of TIME does not have: the point USQ100, with the text of the place.
    External(String),
    /// DETECTDATE SERVER, which needs a database; with the text of the place without one.
    ByServer(String),
    /// Refused.
    Not(String),
}

/// What the SET OPTIONs which ran set, instead of the directives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct DateOptions {
    date: Option<DateFormat>,
    time: Option<TimeFormat>,
    date_delimiter: Option<char>,
    time_delimiter: Option<char>,
    timestamp_separator: Option<char>,
    /// Whether it detects, and by what the database says of the parameter.
    detect_date: Option<(bool, bool)>,
}

impl DateOptions {
    pub(super) fn take(&mut self, setting: Setting) {
        match setting {
            Setting::Date(f) => self.date = Some(f),
            Setting::Time(f) => self.time = Some(f),
            Setting::DateDelimiter(c) => self.date_delimiter = Some(c),
            Setting::TimeDelimiter(c) => self.time_delimiter = Some(c),
            Setting::TimestampSeparator(c) => self.timestamp_separator = Some(c),
            Setting::DetectDate(on) => self.detect_date = Some((on, false)),
            Setting::DetectDateByServer => self.detect_date = Some((true, true)),
        }
    }

    /// The options of the directives `o` with what is set here in place of theirs. DATEDELIM and TIMEDELIM stay when DATE and
    /// TIME change, as "set with DATE" they override the delimiter of the DATE which is specified (erg1742952523196).
    pub(super) fn over(&self, o: OpenEsqlOptions) -> OpenEsqlOptions {
        let (detect_date, detect_by_server) = self.detect_date.unwrap_or((o.detect_date, o.detect_by_server));
        OpenEsqlOptions {
            date: self.date.unwrap_or(o.date),
            time: self.time.unwrap_or(o.time),
            date_delimiter: self.date_delimiter.or(o.date_delimiter),
            time_delimiter: self.time_delimiter.or(o.time_delimiter),
            timestamp_separator: self.timestamp_separator.unwrap_or(o.timestamp_separator),
            detect_date,
            detect_by_server,
            ..o
        }
    }
}

/// What the statement `text` asks for, when it is a SET OPTION of dates and times; `directives` are those of its source file.
pub(super) fn asked(text: &str, directives: &OpenEsqlOptions) -> Option<Asked> {
    let w = words(text);
    if w.first().map(String::as_str) != Some("SET") || w.get(1).map(String::as_str) != Some("OPTION") {
        return None;
    }
    let name = w.get(2)?.as_str();
    if !["DATE", "TIME", "DATEDELIM", "TIMEDELIM", "TSTAMPSEP", "DETECTDATE"].contains(&name) {
        return None;
    }
    // "you can place an equals (=) sign between an option and its parameter".
    let value: Vec<&str> = w.iter().skip(3).map(String::as_str).skip_while(|x| *x == "=").collect();
    let short = super::short(text);
    if value.first() == Some(&":") {
        return Some(Asked::Not(format!(
            "not supported: SET OPTION {name} with a host variable, which its page has for APPLICATION, HOST, LOGINTIME and QUERYTIME ({PAGE}): {short}"
        )));
    }
    let one = if let [one] = value[..] { one } else { "" };
    let set = |s: Setting| Some(Asked::Set(s));
    let default = |s: Setting, is_default: bool, page: &str| {
        Some(if is_default {
            Asked::Set(s)
        } else {
            Asked::Default(s, format!(
                "not supported: SET OPTION {name} DEFAULT where the directive {name} gives another format than its default ODBC, as no page says whether DEFAULT is that of the directive or ODBC ({PAGE}; {page}): {short}"
            ))
        })
    };
    let not_there = || {
        Some(Asked::Not(format!("not supported: SET OPTION {name} with a value which its page does not have ({PAGE}): {short}")))
    };
    match (name, one) {
        ("DATE", "ODBC" | "ISO" | "JIS") => set(Setting::Date(DateFormat::Iso)),
        ("DATE", "USA") => set(Setting::Date(DateFormat::Usa)),
        ("DATE", "EUR") => set(Setting::Date(DateFormat::Eur)),
        ("DATE", "DEFAULT") => default(Setting::Date(directives.date), directives.date == DateFormat::Iso, "DATE, gxg1742952483267"),
        ("DATE", "EXTERNAL") => Some(Asked::Not(format!(
            "not supported: SET OPTION DATE EXTERNAL, the format of NLS_DATE_FORMAT and NLS_TIMESTAMP_FORMAT of Oracle (DATE, gxg1742952483267 of Visual COBOL 12.0), which is no database of OpenESQL here: {short}"
        ))),
        ("TIME", "ODBC" | "JIS") => set(Setting::Time(TimeFormat::Odbc)),
        ("TIME", "ISO" | "EUR") => set(Setting::Time(TimeFormat::Dots)),
        ("TIME", "USA") => set(Setting::Time(TimeFormat::Usa)),
        ("TIME", "DEFAULT") => default(Setting::Time(directives.time), directives.time == TimeFormat::Odbc, "TIME, lnr1742952483182"),
        ("TIME", "EXTERNAL") => Some(Asked::External(format!(
            "not supported: SET OPTION TIME EXTERNAL, which the page of SET OPTION draws ({PAGE}) and that of TIME does not have (lnr1742952483182), so no page says which format it is: {short}"
        ))),
        ("DETECTDATE", "CLIENT") => set(Setting::DetectDate(true)),
        ("DETECTDATE", "OFF") => set(Setting::DetectDate(false)),
        ("DETECTDATE", "SERVER") => Some(Asked::ByServer(format!(
            "not supported: SET OPTION DETECTDATE SERVER with the answers of a description, as it asks the database which host variables are for columns of dates and times (DETECTDATE, xcz1742952523748 of Visual COBOL 12.0), which they do not tell: {short}"
        ))),
        ("DATEDELIM" | "TIMEDELIM" | "TSTAMPSEP", _) => match character(text, &value) {
            Some(c) if name == "DATEDELIM" => set(Setting::DateDelimiter(c)),
            Some(c) if name == "TIMEDELIM" => set(Setting::TimeDelimiter(c)),
            Some(c) => set(Setting::TimestampSeparator(c)),
            None => Some(Asked::Not(format!("not supported: SET OPTION {name} with other than one character, which its page has ({PAGE}): {short}"))),
        },
        _ => not_there(),
    }
}

/// The one character of the value of the statement `text`, whose words are `value`: of a literal the one in its quotes, else the
/// one as it is written, as `words` has it in upper case. `words` ends a literal at each of its quotes, so a doubled quote, which
/// is one character, is between two words which stand together.
fn character(text: &str, value: &[&str]) -> Option<char> {
    let quote = value.first()?.chars().next().filter(|c| matches!(c, '"' | '\''));
    let inner: String = match quote {
        Some(_) if !text.contains(&value.concat()) => return None,
        Some(q) => value.iter().map(|w| w.strip_prefix(q)?.strip_suffix(q)).collect::<Option<Vec<&str>>>()?.join(&q.to_string()),
        None => value.concat(),
    };
    let mut chars = inner.chars();
    let c = chars.next().filter(|_| chars.next().is_none())?;
    match quote {
        Some(_) => Some(c),
        None => text.chars().rev().find(|x| x.eq_ignore_ascii_case(&c)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each option and each value of SET OPTION for dates and times (zao1742952516965 of Visual COBOL 12.0), with what the page
    /// of its directive makes of it: DATE gxg1742952483267, TIME lnr1742952483182, DATEDELIM erg1742952523196, TIMEDELIM
    /// ica1742952526758, TSTAMPSEP kih1742952526947, DETECTDATE xcz1742952523748.
    #[test]
    fn options_of_dates_and_times_zao1742952516965() {
        let o = OpenEsqlOptions::default();
        for (text, setting) in [
            ("SET OPTION DATE ODBC", Setting::Date(DateFormat::Iso)),
            ("SET OPTION DATE ISO", Setting::Date(DateFormat::Iso)),
            ("SET OPTION DATE JIS", Setting::Date(DateFormat::Iso)),
            ("SET OPTION DATE USA", Setting::Date(DateFormat::Usa)),
            ("set option date eur", Setting::Date(DateFormat::Eur)),
            ("SET OPTION DATE=EUR", Setting::Date(DateFormat::Eur)),
            ("SET OPTION DATE DEFAULT", Setting::Date(DateFormat::Iso)),
            ("SET OPTION TIME ODBC", Setting::Time(TimeFormat::Odbc)),
            ("SET OPTION TIME JIS", Setting::Time(TimeFormat::Odbc)),
            ("SET OPTION TIME ISO", Setting::Time(TimeFormat::Dots)),
            ("SET OPTION TIME EUR", Setting::Time(TimeFormat::Dots)),
            ("SET OPTION TIME = USA", Setting::Time(TimeFormat::Usa)),
            ("SET OPTION TIME DEFAULT", Setting::Time(TimeFormat::Odbc)),
            ("SET OPTION DATEDELIM '/'", Setting::DateDelimiter('/')),
            ("SET OPTION TIMEDELIM = \".\"", Setting::TimeDelimiter('.')),
            ("SET OPTION DATEDELIM ''''", Setting::DateDelimiter('\'')),
            ("SET OPTION TIMEDELIM=\"'\"", Setting::TimeDelimiter('\'')),
            ("SET OPTION TSTAMPSEP \"\"\"\"", Setting::TimestampSeparator('"')),
            ("SET OPTION TSTAMPSEP '-'", Setting::TimestampSeparator('-')),
            ("SET OPTION TSTAMPSEP 't'", Setting::TimestampSeparator('t')),
            ("set option tstampsep T", Setting::TimestampSeparator('T')),
            ("SET OPTION DETECTDATE CLIENT", Setting::DetectDate(true)),
            ("SET OPTION DETECTDATE=OFF", Setting::DetectDate(false)),
        ] {
            assert_eq!(asked(text, &o), Some(Asked::Set(setting)), "{text}");
        }
        for (text, why) in [
            ("SET OPTION DATE EXTERNAL", "gxg1742952483267"),
            ("SET OPTION DATE :D", "with a host variable"),
            ("SET OPTION DATE LOCAL", "a value which its page does not have"),
            ("SET OPTION DATE", "a value which its page does not have"),
            ("SET OPTION DATEDELIM 'AB'", "other than one character"),
            ("SET OPTION TIMEDELIM ''", "other than one character"),
            ("SET OPTION DATEDELIM '' ''", "other than one character"),
            ("SET OPTION DATEDELIM 'A''B'", "other than one character"),
            ("SET OPTION DATEDELIM - -", "other than one character"),
            ("SET OPTION TSTAMPSEP", "other than one character"),
        ] {
            assert!(matches!(asked(text, &o), Some(Asked::Not(w)) if w.contains(why)), "{text}");
        }
        assert!(matches!(asked("SET OPTION TIME EXTERNAL", &o), Some(Asked::External(_))));
        assert!(matches!(asked("SET OPTION DETECTDATE SERVER", &o), Some(Asked::ByServer(w)) if w.contains("xcz1742952523748")));
        let usa = OpenEsqlOptions { date: DateFormat::Usa, time: TimeFormat::Dots, ..o };
        assert!(matches!(asked("SET OPTION DATE DEFAULT", &usa), Some(Asked::Default(Setting::Date(DateFormat::Usa), _))));
        assert!(matches!(asked("SET OPTION TIME DEFAULT", &usa), Some(Asked::Default(Setting::Time(TimeFormat::Dots), _))));
        for text in ["SET OPTION LOGINTIME 5", "SET OPTION HOST 'A'", "SET :H = OPTION DATE EUR", "SELECT 1"] {
            assert_eq!(asked(text, &o), None, "{text}");
        }
    }

    /// What SET OPTION set stands in place of the directives, and the delimiter of DATEDELIM stays when DATE changes ("set with
    /// DATE overrides the default delimiter for the specified DATE", erg1742952523196 of Visual COBOL 12.0).
    #[test]
    fn set_option_over_the_directives_erg1742952523196() {
        let o = OpenEsqlOptions { date: DateFormat::Usa, date_delimiter: Some('-'), ..OpenEsqlOptions::default() };
        let mut set = DateOptions::default();
        assert_eq!(set.over(o), o);
        set.take(Setting::Date(DateFormat::Eur));
        set.take(Setting::DetectDate(true));
        assert_eq!(set.over(o), OpenEsqlOptions { date: DateFormat::Eur, detect_date: true, ..o });
        set.take(Setting::DetectDateByServer);
        assert_eq!(set.over(o), OpenEsqlOptions { date: DateFormat::Eur, detect_date: true, detect_by_server: true, ..o });
        // CLIENT and OFF take the place of SERVER of the directive too.
        let by_server = OpenEsqlOptions { detect_date: true, detect_by_server: true, ..o };
        for on in [true, false] {
            let mut set = DateOptions::default();
            assert_eq!(set.over(by_server), by_server);
            set.take(Setting::DetectDate(on));
            assert_eq!(set.over(by_server), OpenEsqlOptions { detect_date: on, ..o });
        }
    }
}
