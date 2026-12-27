//! Conversions between NUMBER, text and datetimes which PL/SQL does by itself (SQL Language
//! Reference 23, "Implicit Data Conversion", 2-59 to 2-61) and those of TO_CHAR, TO_NUMBER,
//! TO_DATE and TO_TIMESTAMP (chapter 7), with the number and datetime format models of chapter 2
//! ("Format Models", 2-82 to 2-101). The session is that of Oracle Database Free 23.26.4 with its
//! default settings: the numeric characters ".,", the currency "$", the date format DD-MON-RR and
//! the timestamp format DD-MON-RR HH.MI.SSXFF AM, as the cases check.

use crate::datetime::{days_from_civil, days_in_month, DateTime, Interval, NANOS_PER_SECOND};
use crate::number::Number;

/// Why a conversion is not one which this does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lost {
    /// ORA-06502 "PL/SQL: value or conversion error", with the detail after the colon when there
    /// is one.
    Value(Option<&'static str>),
    /// An ORA error with the message of Oracle Database Free 23.26.
    Ora(i32, &'static str),
    /// What is not done yet.
    NotYet(String),
}

pub type Converted<T> = Result<T, Lost>;

fn number_error() -> Lost {
    Lost::Value(Some("character to number conversion error"))
}

fn invalid_number_format() -> Lost {
    Lost::Ora(1481, "ORA-01481: invalid number format model")
}

fn bad_date_format() -> Lost {
    Lost::Ora(1821, "ORA-01821: date format not recognized")
}

const NO_YEAR: &str = "ORA-01841: (full) year must be between -4713 and +9999, and not be 0";
const NO_MONTH: &str = "ORA-01843: An invalid month was specified.";
const NO_DAY_OF_YEAR: &str = "ORA-01848: day of year must be between 1 and 365 (366 for leap year)";

/// What a text has for the punctuation and the blanks of the format before an element.
#[derive(Clone, Copy, PartialEq)]
enum Before {
    /// A character for each of them, or the format has none.
    Plain,
    /// Fewer characters than the format.
    Fewer,
    /// None.
    Omitted,
}

/// How a run of punctuation and blanks of a format without FX goes with a text at `at`, which it moves (measured, tests/measured/dates-of-texts.txt;
/// the rule that both can be left out, and that other punctuation goes for it, is in the SQL Language Reference 19, ch. 2, "String-to-Date
/// Conversion Rules"):
///
/// - blanks at the start of the run take all the blanks of the text there;
/// - each character left takes one of the text, punctuation or a blank, up to a letter or a digit; blanks before punctuation are skipped first.
fn match_punctuation(run: &str, chars: &[char], at: &mut usize) -> Before {
    let is_blank = |i: usize| chars.get(i) == Some(&' ');
    let from = *at;
    let mut mark = *at;
    while is_blank(mark) {
        mark += 1;
    }
    let has_mark = chars.get(mark).is_some_and(|c| !c.is_alphanumeric());
    let rest = run.trim_start_matches(' ');
    let wanted = if rest.is_empty() {
        if !has_mark {
            *at = mark;
            return if mark > from { Before::Plain } else { Before::Omitted };
        }
        run.len()
    } else {
        if rest.len() < run.len() {
            *at = mark;
        }
        rest.chars().count()
    };
    if has_mark {
        *at = mark;
    }
    let start = *at;
    while *at - start < wanted && chars.get(*at).is_some_and(|c| !c.is_alphanumeric()) {
        *at += 1;
    }
    match *at - start {
        0 => Before::Omitted,
        n if n < wanted => Before::Fewer,
        _ => Before::Plain,
    }
}

fn literal_does_not_match() -> Lost {
    Lost::Ora(1861, "ORA-01861: literal does not match format string")
}

/// The characters and the format of the session which conversions use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nls {
    pub decimal: char,
    pub group: char,
    pub currency: String,
}

impl Default for Nls {
    fn default() -> Nls {
        Nls { decimal: '.', group: ',', currency: "$".into() }
    }
}

pub const DEFAULT_DATE_FORMAT: &str = "DD-MON-RR";
pub const DEFAULT_TIMESTAMP_FORMAT: &str = "DD-MON-RR HH.MI.SSXFF AM";
/// NLS_TIMESTAMP_TZ_FORMAT of a new session of Oracle Database Free 23.26.4 (measured).
pub const DEFAULT_TIMESTAMP_TZ_FORMAT: &str = "DD-MON-RR HH.MI.SSXFF AM TZR";

/// `'nlsparam'` of TO_CHAR and TO_NUMBER: `NLS_NUMERIC_CHARACTERS = 'dg'`, `NLS_CURRENCY =
/// 'text'`, and for datetimes `NLS_DATE_LANGUAGE = AMERICAN` (SQL Language Reference 23, TO_CHAR
/// (number), p. 431). A name which is not one of these is ORA-06502, as measured; one which this
/// does not do yet is refused.
pub fn nls_params(text: &str, datetime: bool) -> Converted<Nls> {
    let mut nls = Nls::default();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let Some(eq) = rest.find('=') else { return Err(Lost::Value(None)) };
        let name = rest[..eq].trim().to_ascii_uppercase();
        let after = rest[eq + 1..].trim_start();
        // The value is in single quotes, with two of them for one inside, or without them up to
        // a blank (measured: 'NLS_CURRENCY=EUR' and 'NLS_CURRENCY=''EUR''' are the same).
        let mut value = String::new();
        if after.starts_with('\'') {
            let mut chars = after[1..].chars();
            let mut closed = false;
            while let Some(c) = chars.next() {
                if c == '\'' {
                    if chars.as_str().starts_with('\'') {
                        value.push('\'');
                        chars.next();
                    } else {
                        closed = true;
                        break;
                    }
                } else {
                    value.push(c);
                }
            }
            if !closed {
                return Err(Lost::Value(None));
            }
            rest = chars.as_str().trim_start();
        } else {
            let end = after.find(char::is_whitespace).unwrap_or(after.len());
            value = after[..end].to_string();
            rest = after[end..].trim_start();
        }
        match name.as_str() {
            "NLS_NUMERIC_CHARACTERS" if !datetime => {
                let v: Vec<char> = value.chars().collect();
                if v.len() != 2 || v[0] == v[1] {
                    return Err(Lost::Value(None));
                }
                nls.decimal = v[0];
                nls.group = v[1];
            }
            "NLS_CURRENCY" if !datetime => nls.currency = value,
            "NLS_DATE_LANGUAGE" if datetime => {
                if !value.eq_ignore_ascii_case("AMERICAN") {
                    return Err(Lost::NotYet(format!("the date language {value}, as only AMERICAN is done")));
                }
            }
            // Accepted for the C format element; NLS_DUAL_CURRENCY is not a parameter of this
            // function (measured: ORA-06502).
            "NLS_ISO_CURRENCY" if !datetime => {}
            "NLS_DUAL_CURRENCY" if !datetime => return Err(Lost::Value(None)),
            _ => return Err(Lost::Value(None)),
        }
    }
    Ok(nls)
}

// -- NUMBER and text by themselves -----------------------------------------------------------

/// A text as a NUMBER by itself: implicit conversion, and TO_NUMBER without a format (measured:
/// blanks may be around; a sign must touch the digits, '- 3' is an error; '.5' and '5.' are
/// numbers; an exponent with E or e; the decimal character of the session; no group separators).
pub fn parse_number(s: &str, nls: &Nls) -> Converted<Number> {
    let t = s.trim_matches([' ', '\t', '\n', '\r']);
    if t.is_empty() {
        return Err(number_error());
    }
    let (negative, t) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let (mantissa, exponent): (&str, i64) = match t.find(['e', 'E']) {
        Some(i) => {
            let e = &t[i + 1..];
            let (neg, digits) = match e.strip_prefix('-') {
                Some(d) => (true, d),
                None => (false, e.strip_prefix('+').unwrap_or(e)),
            };
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return Err(number_error());
            }
            match digits.parse::<i64>() {
                Ok(v) => (&t[..i], if neg { -v } else { v }),
                Err(_) => return Err(Lost::Ora(1426, "ORA-01426: numeric overflow")),
            }
        }
        None => (t, 0),
    };
    let (mut before, mut after) = (Vec::new(), Vec::new());
    let mut seen_decimal = false;
    for c in mantissa.chars() {
        if c == nls.decimal && !seen_decimal {
            seen_decimal = true;
        } else if c.is_ascii_digit() {
            if seen_decimal {
                after.push(c as u8 - b'0');
            } else {
                before.push(c as u8 - b'0');
            }
        } else {
            return Err(number_error());
        }
    }
    if before.is_empty() && after.is_empty() {
        return Err(number_error());
    }
    let point = before.len() as i64 + exponent;
    before.extend(after);
    Number::from_decimal_rounded(negative, &before, point).map_err(|_| Lost::Ora(1426, "ORA-01426: numeric overflow"))
}

/// A NUMBER as TO_CHAR without a format writes it. Table 2-16 (TM9) says "fixed notation unless
/// the output exceeds 64 characters"; Oracle Database Free 23.26.4 does it up to 100 characters,
/// and from there a form of 100 characters in scientific notation with zeros after its digits
/// (measured: 1e99 is fixed with 100 characters and 1e100 is '1.000...E+100').
pub fn format_number_default(n: &Number) -> String {
    let plain = n.plain();
    if plain.chars().count() <= 100 {
        return plain;
    }
    let (d, point) = n.decimal();
    let e = point - 1;
    let sign = if n.is_negative() { "-" } else { "" };
    let exponent = format!("E{e:+04}");
    let mantissa_digits = 100 - sign.len() - 1 - exponent.chars().count();
    let mut out = String::from(sign);
    out.push(char::from(b'0' + d[0]));
    out.push('.');
    for i in 1..mantissa_digits {
        out.push(d.get(i).map_or('0', |&x| char::from(b'0' + x)));
    }
    out.push_str(&exponent);
    out
}

// -- number format models --------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NTok {
    Nine,
    Zero,
    Dec(char),
    Group,
    Dollar,
    Local,
    B,
    S,
    Mi,
    Pr,
    V,
    Eeee,
    Roman(bool),
    Hex,
    Tm,
    Tme,
}

fn number_tokens(fmt: &str) -> Converted<Vec<(NTok, bool)>> {
    let cs: Vec<char> = fmt.chars().collect();
    let u = |i: usize| cs.get(i).map(|c| c.to_ascii_uppercase());
    let mut out = Vec::new();
    let mut fm = false;
    let mut i = 0;
    while i < cs.len() {
        let n = cs.len() - i;
        if n >= 2 && u(i) == Some('F') && u(i + 1) == Some('M') {
            fm = !fm;
            i += 2;
            continue;
        }
        if n >= 4 && (0..4).all(|k| u(i + k) == Some('E')) {
            out.push((NTok::Eeee, fm));
            i += 4;
            continue;
        }
        if n >= 2 && u(i) == Some('M') && u(i + 1) == Some('I') {
            out.push((NTok::Mi, fm));
            i += 2;
            continue;
        }
        if n >= 2 && u(i) == Some('P') && u(i + 1) == Some('R') {
            out.push((NTok::Pr, fm));
            i += 2;
            continue;
        }
        if n >= 2 && u(i) == Some('R') && u(i + 1) == Some('N') {
            out.push((NTok::Roman(cs[i].is_ascii_uppercase()), fm));
            i += 2;
            continue;
        }
        if n >= 2 && u(i) == Some('T') && u(i + 1) == Some('M') {
            if n >= 3 && cs[i + 2] == '9' {
                out.push((NTok::Tm, fm));
                i += 3;
                continue;
            }
            if n >= 3 && u(i + 2) == Some('E') {
                out.push((NTok::Tme, fm));
                i += 3;
                continue;
            }
            out.push((NTok::Tm, fm));
            i += 2;
            continue;
        }
        let tok = match u(i).unwrap_or(' ') {
            'S' => NTok::S,
            'B' => NTok::B,
            'L' => NTok::Local,
            '$' => NTok::Dollar,
            '9' => NTok::Nine,
            '0' => NTok::Zero,
            '.' => NTok::Dec('.'),
            'D' => NTok::Dec('\0'),
            ',' => NTok::Group,
            'G' => NTok::Group,
            'V' => NTok::V,
            'X' => NTok::Hex,
            'C' => return Err(Lost::NotYet("the C number format element".into())),
            'U' => return Err(Lost::NotYet("the U number format element".into())),
            _ => return Err(invalid_number_format()),
        };
        out.push((tok, fm));
        i += 1;
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IItem {
    Nine,
    Zero,
    Group,
    Dollar,
    Local,
    B,
}

struct Layout {
    int: Vec<IItem>,
    int_slots: usize,
    frac: Vec<bool>,
    decimal: Option<char>,
    sign_lead: Option<char>,
    sign_trail: Option<char>,
}

fn layout(toks: &[(NTok, bool)], nls: &Nls) -> Converted<Layout> {
    let (mut first, mut last) = (0, toks.len());
    let mut sign_lead = None;
    let mut sign_trail = None;
    let mut signs = 0;
    if first < last && toks[first].0 == NTok::S {
        sign_lead = Some('+');
        first += 1;
        signs += 1;
    }
    if last > first && toks[last - 1].0 == NTok::S {
        sign_trail = Some('+');
        last -= 1;
        signs += 1;
    }
    if last > first && toks[last - 1].0 == NTok::Mi {
        sign_trail = Some('-');
        last -= 1;
        signs += 1;
    }
    if last > first && toks[last - 1].0 == NTok::Pr {
        sign_lead = Some('<');
        sign_trail = Some('>');
        last -= 1;
        signs += 1;
    }
    if signs > 1 {
        return Err(invalid_number_format());
    }
    let mut int = Vec::new();
    let mut frac = Vec::new();
    let mut decimal = None;
    let mut in_frac = false;
    for &(t, _) in &toks[first..last] {
        match t {
            NTok::Dec(c) => {
                if in_frac {
                    return Err(invalid_number_format());
                }
                in_frac = true;
                decimal = Some(if c == '\0' { nls.decimal } else { c });
            }
            NTok::Nine | NTok::Zero => {
                if in_frac {
                    frac.push(t == NTok::Zero);
                } else {
                    int.push(if t == NTok::Nine { IItem::Nine } else { IItem::Zero });
                }
            }
            NTok::Group => {
                if in_frac {
                    return Err(invalid_number_format());
                }
                int.push(IItem::Group);
            }
            NTok::Dollar => {
                if in_frac {
                    return Err(invalid_number_format());
                }
                int.push(IItem::Dollar);
            }
            NTok::Local => {
                if in_frac {
                    return Err(invalid_number_format());
                }
                int.push(IItem::Local);
            }
            NTok::B => {
                if in_frac {
                    return Err(invalid_number_format());
                }
                int.push(IItem::B);
            }
            _ => return Err(invalid_number_format()),
        }
    }
    if matches!(int.first(), Some(IItem::Group)) {
        return Err(invalid_number_format());
    }
    let int_slots = int.iter().filter(|i| matches!(i, IItem::Nine | IItem::Zero)).count();
    if int_slots == 0 {
        return Err(invalid_number_format());
    }
    Ok(Layout { int, int_slots, frac, decimal, sign_lead, sign_trail })
}

/// TO_CHAR(number) with a format model (Table 2-16, p. 84 to 92). `explicit_nls` is whether the
/// call gave 'nlsparam', which removes the blanks before the number (measured on Oracle Database
/// Free 23.26.4, docs/evidence/plsql.md).
pub fn format_number(n: &Number, fmt: &str, nls: &Nls, explicit_nls: bool) -> Converted<String> {
    let toks = number_tokens(fmt)?;
    let fmt_len = fmt.chars().count();
    let out = if toks.is_empty() {
        format_number_default(n)
    } else if toks.len() == 1 && matches!(toks[0].0, NTok::Tm | NTok::Tme) {
        format_text_minimum(n, toks[0].0 == NTok::Tme)
    } else if toks.iter().any(|t| t.0 == NTok::Eeee) {
        format_scientific(n, &toks, nls)?
    } else if let Some((pos, &(NTok::Roman(upper), _))) = toks.iter().enumerate().find(|(_, (t, _))| matches!(t, NTok::Roman(_))) {
        let fm = toks[pos].1;
        if toks.len() != 1 {
            return Err(invalid_number_format());
        }
        let r = match n.round_scale(0).as_integer() {
            Some(v) if (1..=3999).contains(&v) => roman(v as u32, upper),
            _ => return Err(Lost::NotYet("an RN number which is no integer from 1 to 3999".into())),
        };
        if fm { r } else { format!("{r:>15}") }
    } else if toks.iter().all(|t| t.0 == NTok::Hex) {
        let count = toks.len();
        let fm = toks[0].1;
        let upper = fmt.chars().next().is_some_and(|c| c.is_ascii_uppercase());
        let v = match n.round_scale(0).as_integer() {
            Some(v) if v >= 0 => v as u64,
            _ => return Err(Lost::NotYet("a negative number or no integer in a hexadecimal format".into())),
        };
        let text = if upper { format!("{v:X}") } else { format!("{v:x}") };
        if text.len() > count {
            "#".repeat(count + 1)
        } else if fm {
            text
        } else {
            format!(" {text:>width$}", width = count)
        }
    } else if let Some(v) = toks.iter().position(|t| t.0 == NTok::V) {
        // V: the value times 10^n, n the number of 9s after it, without a decimal point.
        let k = toks[v + 1..].iter().take_while(|t| t.0 == NTok::Nine).count();
        if k != toks.len() - v - 1 {
            return Err(invalid_number_format());
        }
        let factor = Number::parse(&format!("1e{k}")).ok_or_else(|| Lost::Ora(1426, "ORA-01426: numeric overflow"))?;
        let scaled = n.mul(&factor).map_err(|_| Lost::Ora(1426, "ORA-01426: numeric overflow"))?;
        // The 9s after V become integer digits after those before it.
        let mut t2: Vec<(NTok, bool)> = toks[..v].to_vec();
        t2.extend(toks[v + 1..].iter().copied());
        format_plain(&scaled, &t2, fmt_len, nls, explicit_nls)?
    } else {
        format_plain(n, &toks, fmt_len, nls, explicit_nls)?
    };
    Ok(if explicit_nls { out.trim_start_matches(' ').to_string() } else { out })
}

/// TM, TM9 and TME (Table 2-16, p. 2-89): the plain number while it has 64 characters or fewer,
/// and otherwise in scientific notation with the fewest digits and an exponent of a sign and two
/// digits, as TME always is (measured on Oracle Database Free 23.26.4: TM9 of 1e63 is 64 digits,
/// of 1e64 '1E+64', of -1e64 '-1E+64' and of 1e-64 '1E-64'; TME of 100 is '1E+02', of 0 '0E+00'
/// and of 1.5 '1.5E+00').
fn format_text_minimum(n: &Number, scientific: bool) -> String {
    let plain = n.plain();
    if !scientific && plain.chars().count() <= 64 {
        return plain;
    }
    if n.is_zero() {
        return "0E+00".into();
    }
    let (d, point) = n.decimal();
    let digit = |x: &u8| char::from(b'0' + x);
    let mut out = String::new();
    if n.is_negative() {
        out.push('-');
    }
    out.push(digit(&d[0]));
    if d.len() > 1 {
        out.push('.');
        for x in &d[1..] {
            out.push(digit(x));
        }
    }
    out.push_str(&format!("E{:+03}", point - 1));
    out
}

fn roman(v: u32, upper: bool) -> String {
    let table: &[(u32, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut n = v;
    let mut out = String::new();
    for &(value, sym) in table {
        while n >= value {
            out.push_str(sym);
            n -= value;
        }
    }
    if upper { out } else { out.to_lowercase() }
}

fn format_plain(n: &Number, toks: &[(NTok, bool)], fmt_len: usize, nls: &Nls, explicit_nls: bool) -> Converted<String> {
    let fm = toks.first().is_some_and(|t| t.1);
    let l = layout(toks, nls)?;
    let has_local = l.int.iter().any(|i| *i == IItem::Local);
    let has_b = l.int.iter().any(|i| *i == IItem::B);
    // Without FM the blanks before the number are there (and a blank for a positive sign), but
    // not: with 'nlsparam' (measured: TO_CHAR(12, '9999', 'NLS_NUMERIC_CHARACTERS=''.,''') is
    // '12'), nor with L and no 'nlsparam', where the number is put at the right of a field ten
    // characters wider (measured: TO_CHAR(1234.5, 'L9999.99') is ten blanks and '$1234.50',
    // while with 'NLS_CURRENCY=''$''' it is '$1234.50'; docs/evidence/plsql.md).
    let suppress_leading = fm || explicit_nls || has_local;
    // B: the blank for the sign goes too (measured: TO_CHAR(0.5, 'B90.99') is '  0.50', six characters).
    let suppress_sign = suppress_leading || has_b;
    let negative = n.is_negative();
    let abs = if negative { n.negated() } else { n.clone() };
    let frac_slots = l.frac.len();
    let rounded = abs.round_scale(frac_slots as i32);
    let is_zero = rounded.is_zero();
    let has_zero_slot = l.int.iter().any(|i| *i == IItem::Zero);
    if is_zero && has_b {
        return Ok(" ".repeat(fmt_len));
    }
    let (d, point) = if is_zero { (Vec::new(), 0i64) } else { rounded.decimal() };
    let mut int_digits = String::new();
    if !is_zero && point > 0 {
        for i in 0..point as usize {
            int_digits.push(d.get(i).map_or('0', |&x| char::from(b'0' + x)));
        }
    }
    if int_digits.len() > l.int_slots {
        return Ok("#".repeat(fmt_len + 1));
    }
    let mut frac_digits = String::new();
    if is_zero {
        frac_digits = "0".repeat(frac_slots);
    } else {
        for i in 0..frac_slots {
            let idx = point + i as i64;
            frac_digits.push(if idx >= 0 { d.get(idx as usize).map_or('0', |&x| char::from(b'0' + x)) } else { '0' });
        }
    }
    let mut zone = String::new();
    let mut printed = false;
    let mut seen = 0;
    for &item in &l.int {
        match item {
            IItem::Nine | IItem::Zero => {
                let from_right = l.int_slots - seen - 1;
                seen += 1;
                let ch = if from_right < int_digits.len() {
                    int_digits.as_bytes()[int_digits.len() - 1 - from_right] as char
                } else if is_zero {
                    match item {
                        IItem::Zero => '0',
                        _ if l.decimal.is_none() && from_right == 0 && !has_zero_slot => '0',
                        _ => ' ',
                    }
                } else {
                    match item {
                        IItem::Zero => '0',
                        _ => ' ',
                    }
                };
                if ch != ' ' {
                    printed = true;
                }
                if !(suppress_leading && ch == ' ') {
                    zone.push(ch);
                }
            }
            IItem::Group => {
                if printed {
                    zone.push(nls.group);
                } else if !suppress_leading {
                    zone.push(' ');
                }
            }
            IItem::Dollar => zone.push('$'),
            IItem::Local => zone.push_str(&nls.currency),
            IItem::B => {
                if !suppress_leading {
                    zone.push(' ');
                }
            }
        }
    }
    let mut frac = frac_digits;
    let mut slots = l.frac.clone();
    if fm {
        while let Some(&zero_slot) = slots.last() {
            if !zero_slot && frac.ends_with('0') {
                frac.pop();
                slots.pop();
            } else {
                break;
            }
        }
    }
    if fm && is_zero && zone.is_empty() {
        zone.push('0');
    }
    let mut body = zone;
    if let Some(c) = l.decimal {
        body.push(c);
    }
    body.push_str(&frac);
    // The sign: a leading one goes where the first non-blank character of the number is, after
    // the blanks of leading 9s (measured: TO_CHAR(-0.4, '9.9') is ' -.4').
    let prefix: String = if let Some(c) = l.sign_lead {
        if c == '<' {
            if negative {
                "<".into()
            } else if fm {
                String::new()
            } else {
                " ".into()
            }
        } else if negative {
            "-".into()
        } else {
            "+".into()
        }
    } else if l.sign_trail.is_some() {
        // MI, PR and a trailing S have their own signs.
        String::new()
    } else if negative {
        "-".into()
    } else if suppress_sign {
        String::new()
    } else {
        " ".into()
    };
    if !prefix.is_empty() {
        let idx = body.find(|c: char| c != ' ').unwrap_or(body.len());
        body.insert_str(idx, &prefix);
    }
    if has_local && !explicit_nls && !fm {
        let width = fmt_len + 10;
        let len = body.chars().count();
        if len < width {
            body = " ".repeat(width - len) + &body;
        }
    }
    if let Some(c) = l.sign_trail {
        // MI: '-' or a blank; PR: '>' or a blank; a trailing S: '-' or '+'. FM drops the blank.
        let suffix: String = match (c, negative) {
            ('+', true) => "-".into(),
            ('+', false) => "+".into(),
            (c, true) => c.to_string(),
            (_, false) if fm => String::new(),
            (_, false) => " ".into(),
        };
        body.push_str(&suffix);
    }
    Ok(body)
}

/// `9.9EEEE` and the like: one digit before the decimal point, the fractional digits of the
/// format, and E with the sign and at least two digits of the exponent. Without FM a blank comes
/// first, then the sign (a blank for a positive number, or + with S), as measured: TO_CHAR(123.456,
/// '9.9EEEE') is '  1.2E+02', TO_CHAR(-123.456, '9.9EEEE') is ' -1.2E+02', TO_CHAR(123.456,
/// 'FM9.9EEEE') is '1.2E+02'; the digits of the integer part of the format do not change it.
fn format_scientific(n: &Number, toks: &[(NTok, bool)], nls: &Nls) -> Converted<String> {
    let e_pos = toks.iter().position(|t| t.0 == NTok::Eeee).unwrap_or(0);
    let mant_toks: Vec<(NTok, bool)> = toks[..e_pos].to_vec();
    let fm = toks.first().is_some_and(|t| t.1);
    let l = layout(&mant_toks, nls)?;
    let frac_slots = l.frac.len();
    let negative = n.is_negative();
    let abs = if negative { n.negated() } else { n.clone() };
    let ten = Number::parse("10").expect("10");
    let (exp10, mant) = if abs.is_zero() {
        (0i64, Number::from_decimal_rounded(false, &[], 0).map_err(|_| Lost::Ora(1426, "ORA-01426: numeric overflow"))?)
    } else {
        let (d, point) = abs.decimal();
        let mut e = point - 1;
        let m = Number::from_decimal_rounded(false, &d, 1).map_err(|_| Lost::Ora(1426, "ORA-01426: numeric overflow"))?;
        let r = m.round_scale(frac_slots as i32);
        let (_, rp) = r.decimal();
        let mut mant = r;
        if !mant.is_zero() && rp > 1 {
            if let Ok(v) = mant.div(&ten) {
                mant = v;
                e += 1;
            }
        }
        (e, mant)
    };
    let (d, point) = if mant.is_zero() { (Vec::new(), 0i64) } else { mant.decimal() };
    let digit = |i: i64| -> char {
        if i >= 0 && (i as usize) < d.len() {
            char::from(b'0' + d[i as usize])
        } else if i == 0 && d.is_empty() {
            '0'
        } else {
            '0'
        }
    };
    let _ = point;
    let mut out = String::new();
    // The width is fixed: a third digit of the exponent takes the place of the first blank
    // (measured: TO_CHAR(1E+123, '9.9EEEE') is ' 1.0E+123').
    if !fm && exp10.abs() < 100 {
        out.push(' ');
    }
    let signed = l.sign_lead.is_some();
    if negative {
        out.push('-');
    } else if signed {
        out.push('+');
    } else if !fm {
        out.push(' ');
    }
    out.push(digit(0));
    if l.decimal.is_some() {
        out.push(l.decimal.unwrap_or('.'));
        for i in 1..=frac_slots as i64 {
            out.push(digit(i));
        }
    }
    out.push_str(&format!("E{exp10:+03}"));
    Ok(out)
}

/// TO_NUMBER(text, fmt): the text against the layout of the format (measured: the text must
/// follow the format in its blanks, group separators and decimal point exactly; ' 1234.5' with
/// '9,999.99' is an error, and so is '1234.5').
pub fn parse_number_format(s: &str, fmt: &str, nls: &Nls) -> Converted<Number> {
    let toks = number_tokens(fmt)?;
    if toks.len() == 1 && toks[0].0 == NTok::Tm {
        return parse_number(s, nls);
    }
    if toks.iter().any(|t| t.0 == NTok::Tme) {
        return Err(Lost::NotYet("a TME number format in TO_NUMBER".into()));
    }
    if toks.iter().any(|t| matches!(t.0, NTok::Eeee | NTok::Roman(_) | NTok::Hex | NTok::V)) {
        return Err(Lost::NotYet("this number format model in TO_NUMBER".into()));
    }
    let fm = toks.first().is_some_and(|t| t.1);
    let l = layout(&toks, nls)?;
    let chars: Vec<char> = s.chars().collect();
    let mut at = 0usize;
    let mut negative = false;
    let mut digits = String::new();
    let mut frac_used: i64 = 0;
    if l.sign_lead.is_some() {
        match chars.get(at) {
            Some('-') => {
                negative = true;
                at += 1;
            }
            Some('+') => at += 1,
            _ => return Err(Lost::Value(None)),
        }
    } else if chars.get(at) == Some(&'-') {
        negative = true;
        at += 1;
    }
    for &item in &l.int {
        match item {
            IItem::Nine | IItem::Zero => match chars.get(at) {
                Some(c) if c.is_ascii_digit() => {
                    digits.push(*c);
                    at += 1;
                }
                Some(' ') if !fm => at += 1,
                _ => return Err(Lost::Value(None)),
            },
            IItem::Group => match chars.get(at) {
                Some(c) if *c == nls.group => at += 1,
                _ => return Err(Lost::Value(None)),
            },
            IItem::Dollar => match chars.get(at) {
                Some('$') => at += 1,
                _ => return Err(Lost::Value(None)),
            },
            IItem::Local => {
                for c in nls.currency.chars() {
                    if chars.get(at) != Some(&c) {
                        return Err(Lost::Value(None));
                    }
                    at += 1;
                }
            }
            IItem::B => {
                if chars.get(at) == Some(&' ') {
                    at += 1;
                }
            }
        }
    }
    if let Some(dec) = l.decimal {
        if chars.get(at) == Some(&dec) {
            at += 1;
        }
    }
    // The fraction of the text may be shorter than the format (measured: '1,234.5' with
    // '9,999.99' is 1234.5).
    for _ in &l.frac {
        match chars.get(at) {
            Some(c) if c.is_ascii_digit() => {
                digits.push(*c);
                frac_used += 1;
                at += 1;
            }
            _ => break,
        }
    }
    if let Some(c) = l.sign_trail {
        match chars.get(at) {
            Some('-') if c == '-' || c == '+' => {
                negative = true;
                at += 1;
            }
            Some('+') if c == '+' => at += 1,
            Some('>') if c == '>' && negative => at += 1,
            Some(' ') if (c == '-' || c == '>') && !fm => at += 1,
            None if c == '-' || (c == '>' && !negative) => {}
            _ => return Err(Lost::Value(None)),
        }
    }
    while at < chars.len() && chars[at] == ' ' {
        at += 1;
    }
    if at != chars.len() || digits.is_empty() {
        return Err(Lost::Value(None));
    }
    let decimal: Vec<u8> = digits.bytes().map(|b| b - b'0').collect();
    let point = (digits.len() as i64 - frac_used).max(0);
    Number::from_decimal_rounded(negative, &decimal, point).map_err(|_| Lost::Ora(1426, "ORA-01426: numeric overflow"))
}

// -- datetime format models ------------------------------------------------------------------

const MONTHS: [&str; 12] = [
    "JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE", "JULY", "AUGUST", "SEPTEMBER", "OCTOBER", "NOVEMBER", "DECEMBER",
];
const DAYS: [&str; 7] = ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Upper,
    Lower,
    Title,
}

fn cased(word: &str, case: Case) -> String {
    match case {
        Case::Upper => word.to_ascii_uppercase(),
        Case::Lower => word.to_ascii_lowercase(),
        Case::Title => {
            let mut it = word.chars();
            match it.next() {
                Some(c) => c.to_ascii_uppercase().to_string() + &it.as_str().to_ascii_lowercase(),
                None => String::new(),
            }
        }
    }
}

fn case_of(text: &str) -> Case {
    let letters: Vec<char> = text.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    if letters.iter().all(|c| c.is_ascii_uppercase()) {
        Case::Upper
    } else if letters.iter().all(|c| c.is_ascii_lowercase()) {
        Case::Lower
    } else {
        Case::Title
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DElem {
    Yyyy,
    Yy,
    Rr,
    Rrrr,
    Mm,
    Mon,
    Month,
    Dd,
    Ddd,
    D,
    Day,
    Dy,
    Hh,
    Hh12,
    Hh24,
    Mi,
    Ss,
    Sssss,
    /// FF with the number of digits (0 for none given: the precision of the value).
    Ff(usize),
    /// AM, PM, A.M. or P.M.; `dotted` for the two with periods.
    Meridian(bool),
    /// X: the decimal character of the session.
    DecimalChar,
    J,
    Q,
    /// TZH, TZM, TZD and TZR: the time zone (measured on Oracle Database Free 23.26.4:
    /// TO_CHAR of a TIMESTAMP WITH TIME ZONE, TZH '+05', TZM '30', TZR '+05:30' and TZD
    /// empty for an offset; of the other datetimes as [`ZoneFormat`] tells).
    Tzh,
    Tzm,
    Tzd,
    Tzr,
}

#[derive(Clone, Debug)]
enum DItem {
    Elem(DElem, Case, bool /* fm */),
    Literal(String),
}

struct DateFormat {
    items: Vec<DItem>,
    fx: bool,
}

fn datetime_tokens(fmt: &str) -> Converted<DateFormat> {
    let cs: Vec<char> = fmt.chars().collect();
    let up = |i: usize| cs.get(i).map(|c| c.to_ascii_uppercase());
    let mut items = Vec::new();
    let mut fm = false;
    let mut fx = false;
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '"' {
            let mut j = i + 1;
            let mut text = String::new();
            while j < cs.len() && cs[j] != '"' {
                text.push(cs[j]);
                j += 1;
            }
            if j >= cs.len() {
                return Err(bad_date_format());
            }
            items.push(DItem::Literal(text));
            i = j + 1;
            continue;
        }
        // A vertical bar is nothing (measured on Oracle Database Free 23.26.4: TO_CHAR with
        // 'MI|SS' writes 3000, and TO_DATE('20240305', 'YYYY|MM|DD') is 5 March 2024; the other
        // characters of ASCII which are not letters, the punctuation of Table 2-17 among them,
        // are written as they are).
        if c == '|' {
            i += 1;
            continue;
        }
        if !c.is_ascii_alphabetic() {
            items.push(DItem::Literal(c.to_string()));
            i += 1;
            continue;
        }
        if up(i) == Some('F') && up(i + 1) == Some('M') {
            fm = !fm;
            i += 2;
            continue;
        }
        if up(i) == Some('F') && up(i + 1) == Some('X') {
            fx = true;
            i += 2;
            continue;
        }
        // FF with its digits, before the other elements: FF1 to FF9, or FF.
        if up(i) == Some('F') && up(i + 1) == Some('F') {
            let mut len = 2;
            let mut digits = 0;
            if let Some(d) = cs.get(i + 2).filter(|c| c.is_ascii_digit()) {
                let v = *d as usize - '0' as usize;
                if v == 0 {
                    return Err(bad_date_format());
                }
                digits = v;
                len = 3;
            }
            let text: String = cs[i..i + len].iter().collect();
            items.push(DItem::Elem(DElem::Ff(digits), case_of(&text), fm));
            i += len;
            continue;
        }
        // Elements, the longest first.
        let candidates: &[(&str, Option<DElem>)] = &[
            ("A.M.", Some(DElem::Meridian(true))),
            ("P.M.", Some(DElem::Meridian(true))),
            ("SYYYY", None),
            ("RRRR", Some(DElem::Rrrr)),
            ("MONTH", Some(DElem::Month)),
            ("SSSSS", Some(DElem::Sssss)),
            ("YEAR", None),
            ("SYEAR", None),
            ("Y,YYY", None),
            ("SY,YYY", None),
            ("HH24", Some(DElem::Hh24)),
            ("HH12", Some(DElem::Hh12)),
            ("IYYY", None),
            ("YYYY", Some(DElem::Yyyy)),
            ("DDD", Some(DElem::Ddd)),
            ("DAY", Some(DElem::Day)),
            ("TZH", Some(DElem::Tzh)),
            ("TZM", Some(DElem::Tzm)),
            ("TZD", Some(DElem::Tzd)),
            ("TZR", Some(DElem::Tzr)),
            ("A.D.", None),
            ("B.C.", None),
            ("MON", Some(DElem::Mon)),
            ("IYY", None),
            ("YYY", None),
            ("HH", Some(DElem::Hh)),
            ("MI", Some(DElem::Mi)),
            ("SS", Some(DElem::Ss)),
            ("AM", Some(DElem::Meridian(false))),
            ("PM", Some(DElem::Meridian(false))),
            ("AD", None),
            ("BC", None),
            ("RM", None),
            ("IW", None),
            ("CC", None),
            ("WW", None),
            ("DL", None),
            ("DS", None),
            ("TS", None),
            ("YY", Some(DElem::Yy)),
            ("RR", Some(DElem::Rr)),
            ("MM", Some(DElem::Mm)),
            ("DD", Some(DElem::Dd)),
            ("DY", Some(DElem::Dy)),
            ("SYY", None),
            ("J", Some(DElem::J)),
            ("Q", Some(DElem::Q)),
            ("D", Some(DElem::D)),
            ("W", None),
            ("I", None),
            ("Y", None),
            ("E", None),
            ("S", None),
            ("X", Some(DElem::DecimalChar)),
        ];
        let mut matched = None;
        for &(name, elem) in candidates {
            let chars: Vec<char> = name.chars().collect();
            if i + chars.len() <= cs.len() && chars.iter().enumerate().all(|(k, &nc)| cs[i + k].to_ascii_uppercase() == nc.to_ascii_uppercase()) {
                // A shorter name must not leave a letter of a longer word: handled by the order.
                matched = Some((name, elem));
                break;
            }
        }
        match matched {
            Some((name, Some(elem))) => {
                let len = name.chars().count();
                let text: String = cs[i..i + len].iter().collect();
                items.push(DItem::Elem(elem, case_of(&text), fm));
                i += len;
            }
            Some((name, None)) => return Err(Lost::NotYet(format!("the datetime format element {name}"))),
            None => return Err(bad_date_format()),
        }
    }
    Ok(DateFormat { items, fx })
}

/// A datetime as a format model writes it (Table 2-18, p. 93 to 101). `fraction` is `None` for a
/// DATE, which has no FF, and for a TIMESTAMP the digits which FF without a number writes: "the
/// precision specified for the datetime data type" (Table 2-18, FF), 9 for a literal (measured).
pub fn format_datetime(dt: &DateTime, fmt: &str, fraction: Option<u32>, nls: &Nls) -> Converted<String> {
    format_datetime_zone(dt, fmt, fraction, nls, ZoneFormat::None)
}

/// Which time zone the text of a datetime may write with TZH, TZM, TZD and TZR (measured on
/// Oracle Database Free 23.26.4 in sessions at +00:00 and +02:00).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneFormat {
    /// A DATE: the four elements are ORA-01821.
    None,
    /// A TIMESTAMP without a zone: TZR writes +00:00 whatever the session's zone, TZD nothing,
    /// and TZH and TZM are ORA-01821.
    Plain,
    /// A TIMESTAMP WITH TIME ZONE of this offset in minutes: TZH, TZM and TZR write it, TZD
    /// nothing.
    Offset(i32),
    /// A TIMESTAMP WITH LOCAL TIME ZONE: its wall clock is that of the session, whose offset TZR
    /// writes; TZD writes nothing, and TZH and TZM are ORA-01821.
    Local(i32),
}

/// A datetime as a format model writes it, with what its time zone writes (Table 2-18, 2-97 to
/// 2-100, TZH, TZM, TZD and TZR; measured on Oracle Database Free 23.26.4).
pub fn format_datetime_zone(dt: &DateTime, fmt: &str, fraction: Option<u32>, nls: &Nls, zone: ZoneFormat) -> Converted<String> {
    let f = datetime_tokens(fmt)?;
    let (y, mo, d) = dt.ymd();
    let (hh, mi, ss, nanos) = dt.hmsn();
    let mut out = String::new();
    for (k, item) in f.items.iter().enumerate() {
        match item {
            DItem::Literal(t) => out.push_str(t),
            DItem::Elem(elem, case, fm) => {
                let num = |v: i64, width: usize, fm: bool| -> String {
                    if fm {
                        v.to_string()
                    } else {
                        format!("{v:0width$}")
                    }
                };
                match elem {
                    DElem::Yyyy | DElem::Rrrr => out.push_str(&num(y, 4, *fm && false)),
                    DElem::Yy | DElem::Rr => out.push_str(&format!("{:02}", y.rem_euclid(100))),
                    DElem::Mm => out.push_str(&num(mo as i64, 2, *fm)),
                    DElem::Mon => out.push_str(&cased(&MONTHS[mo as usize - 1][..3], *case)),
                    DElem::Month => {
                        let name = cased(MONTHS[mo as usize - 1], *case);
                        out.push_str(&name);
                        if !fm {
                            for _ in name.len()..9 {
                                out.push(' ');
                            }
                        }
                    }
                    DElem::Dd => out.push_str(&num(d as i64, 2, *fm)),
                    DElem::Ddd => out.push_str(&num(dt.day_of_year() as i64, 3, *fm)),
                    DElem::D => out.push_str(&num(dt.weekday() as i64 + 1, 1, true)),
                    DElem::Day => {
                        let name = cased(DAYS[dt.weekday() as usize], *case);
                        out.push_str(&name);
                        if !fm {
                            for _ in name.len()..9 {
                                out.push(' ');
                            }
                        }
                    }
                    DElem::Dy => out.push_str(&cased(&DAYS[dt.weekday() as usize][..3], *case)),
                    DElem::Hh | DElem::Hh12 => {
                        let h = if hh % 12 == 0 { 12 } else { hh % 12 };
                        out.push_str(&num(h as i64, 2, *fm));
                    }
                    DElem::Hh24 => out.push_str(&num(hh as i64, 2, *fm)),
                    DElem::Mi => out.push_str(&num(mi as i64, 2, *fm)),
                    DElem::Ss => out.push_str(&num(ss as i64, 2, *fm)),
                    DElem::Sssss => out.push_str(&num((hh * 3600 + mi * 60 + ss) as i64, 5, *fm)),
                    DElem::Ff(digits) => {
                        let Some(own) = fraction else { return Err(bad_date_format()) };
                        let n = if *digits == 0 { own as usize } else { *digits };
                        let s = format!("{nanos:09}");
                        out.push_str(&s[..n.min(9)]);
                    }
                    DElem::Meridian(dotted) => {
                        let pm = hh >= 12;
                        let word = match (pm, *dotted) {
                            (false, false) => "AM",
                            (true, false) => "PM",
                            (false, true) => "A.M.",
                            (true, true) => "P.M.",
                        };
                        out.push_str(&cased(word, *case));
                    }
                    // X before an FF which writes no digit, that of a TIMESTAMP(0) in its default
                    // format, writes nothing either (measured on Oracle Database Free 23.26.4: a
                    // TIMESTAMP(0) variable of 00:00:00.7 is 01-JAN-24 12.00.01 AM, without a
                    // decimal point).
                    DElem::DecimalChar => {
                        let no_digits = matches!(f.items.get(k + 1), Some(DItem::Elem(DElem::Ff(0), _, _))) && fraction == Some(0);
                        if !no_digits {
                            out.push(nls.decimal);
                        }
                    }
                    DElem::Tzh | DElem::Tzm | DElem::Tzd | DElem::Tzr => {
                        let offset = match (zone, elem) {
                            (ZoneFormat::Offset(o), _) => o,
                            (ZoneFormat::Local(o), DElem::Tzr | DElem::Tzd) => o,
                            (ZoneFormat::Plain, DElem::Tzr | DElem::Tzd) => 0,
                            _ => return Err(Lost::Ora(1821, "ORA-01821: date format not recognized")),
                        };
                        let sign = if offset < 0 { '-' } else { '+' };
                        let a = offset.unsigned_abs();
                        let (h, m) = (a / 60, a % 60);
                        match elem {
                            DElem::Tzh => out.push_str(&format!("{sign}{h:02}")),
                            DElem::Tzm => out.push_str(&format!("{m:02}")),
                            DElem::Tzd => {}
                            _ => out.push_str(&format!("{sign}{h:02}:{m:02}")),
                        }
                    }
                    DElem::J => out.push_str(&format!("{}", dt.julian_day())),
                    DElem::Q => out.push_str(&(((mo - 1) / 3 + 1).to_string())),
                }
            }
        }
    }
    Ok(out)
}

/// A text as a datetime by a format model (TO_DATE and TO_TIMESTAMP, and the conversion of a text
/// compared with a DATE).
pub fn parse_datetime(text: &str, fmt: &str, nls: &Nls) -> Converted<DateTime> {
    parse_datetime_zone(text, fmt, nls).and_then(|(d, zone)| match zone {
        None => Ok(d),
        Some(_) => Err(Lost::NotYet("a time zone in a text where no zone is taken".into())),
    })
}

/// A text as a datetime by a format model, with the text of its TZR if the format has one
/// (TO_TIMESTAMP_TZ and the default format of a TIMESTAMP WITH TIME ZONE: measured on Oracle
/// Database Free 23.26.4 in PL/SQL, a text without the zone takes the session's).
pub fn parse_datetime_zone(text: &str, fmt: &str, nls: &Nls) -> Converted<(DateTime, Option<String>)> {
    let f = datetime_tokens(fmt)?;
    let mut zone: Option<String> = None;
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0usize;
    let mut year: Option<i64> = None;
    let mut rr_two: Option<i64> = None;
    let mut month: Option<u32> = None;
    let mut day: Option<u32> = None;
    let mut doy: Option<u32> = None;
    let mut hour24: Option<u32> = None;
    let mut hour12: Option<u32> = None;
    let mut pm: Option<bool> = None;
    let mut minute = 0u32;
    let mut second = 0u32;
    let mut nanos = 0i64;
    let mut sssss: Option<u32> = None;
    let mut jdn: Option<i64> = None;
    let skip_blanks = |at: &mut usize| {
        if !f.fx {
            while *at < chars.len() && chars[*at] == ' ' {
                *at += 1;
            }
        }
    };
    // A number: its value, whether it has a minus, and how many digits. From 1 to `most` digits, or exactly `most` with FX, where a sign is one of them.
    let read_num = |at: &mut usize, most: usize, year: bool| -> Converted<(i64, bool, usize)> {
        skip_blanks(at);
        let sign = chars.get(*at).copied().filter(|c| matches!(c, '+' | '-'));
        *at += usize::from(sign.is_some());
        let room = most - usize::from(f.fx && sign.is_some());
        let (mut v, mut count) = (0i64, 0);
        while let Some(c) = chars.get(*at).filter(|c| count < room && c.is_ascii_digit()) {
            v = v * 10 + (*c as i64 - '0' as i64);
            *at += 1;
            count += 1;
        }
        if f.fx && count > 0 && (count < room || sign.is_some() && chars.get(*at).is_some_and(char::is_ascii_digit)) {
            return Err(Lost::Ora(1862, "ORA-01862: the numeric value does not match the length of the format item"));
        }
        match (count, sign) {
            // A sign at the end of the text is 0, or with FX a number which is too short.
            (0, Some(_)) if *at >= chars.len() && !f.fx => Ok((0, true, 0)),
            (0, Some(_)) if *at >= chars.len() => Err(Lost::Ora(1862, "ORA-01862: the numeric value does not match the length of the format item")),
            (0, Some(_)) if f.fx => Err(Lost::Ora(1858, "ORA-01858: A non-numeric character was found instead of a numeric character.")),
            (0, _) if year => Err(Lost::Ora(1841, NO_YEAR)),
            (0, _) => Err(Lost::Ora(1858, "ORA-01858: A non-numeric character was found instead of a numeric character.")),
            _ => Ok((v, sign == Some('-'), count)),
        }
    };
    // A number which is refused at once where it is not from `low` to `high`.
    let read_in = |at: &mut usize, most: usize, low: i64, high: i64, code: i32, message: &'static str| -> Converted<u32> {
        let (v, negative, count) = read_num(at, most, false)?;
        match v {
            // A sign alone at the end of the text is no time (measured: '10:-' with HH24:MI), and -0 is 0.
            0 if count == 0 && low == 0 => Err(Lost::Ora(1830, "ORA-01830: Date format picture ends before converting entire input string.")),
            0 if low == 0 => Ok(0),
            _ if negative || !(low..=high).contains(&v) => Err(Lost::Ora(code, message)),
            _ => Ok(v as u32),
        }
    };
    let read_year = |at: &mut usize, most: usize| -> Converted<(i64, usize)> {
        let (v, negative, count) = read_num(at, most, true)?;
        match v {
            // -0 is 0: as a year it is an error, and as that of RR 2000 (measured).
            0 => Ok((0, count)),
            _ if negative => Err(Lost::Ora(1841, NO_YEAR)),
            _ => Ok((v, count)),
        }
    };
    // The name of a month, also where the format has the other form of it.
    let read_month = |at: &mut usize| -> Option<u32> {
        let rest = chars[*at..].iter().collect::<String>().to_ascii_uppercase();
        let (i, len) = [false, true].into_iter().find_map(|short| {
            MONTHS.iter().enumerate().map(|(i, n)| (i, if short { &n[..3] } else { *n })).find(|(_, n)| rest.starts_with(n)).map(|(i, n)| (i, n.len()))
        })?;
        *at += len;
        Some(i as u32 + 1)
    };
    let mut before = Before::Plain;
    // The punctuation and the blanks of the format since the last element or letter, which go together.
    let mut run = String::new();
    for (k, item) in f.items.iter().enumerate() {
        // When the input is used up, the time elements left take their defaults (measured:
        // TO_DATE('2024-01-31', 'YYYY-MM-DD HH24:MI:SS') is midnight); any other element missing
        // is ORA-01840.
        let exhausted = {
            let mut probe = at;
            skip_blanks(&mut probe);
            probe >= chars.len()
        };
        if exhausted {
            match item {
                DItem::Literal(_) => continue,
                DItem::Elem(DElem::Hh | DElem::Hh12 | DElem::Hh24 | DElem::Mi | DElem::Ss | DElem::Sssss | DElem::Ff(_) | DElem::Meridian(_) | DElem::DecimalChar | DElem::Tzr, _, _) => continue,
                _ => return Err(Lost::Ora(1840, "ORA-01840: input value not long enough for date format")),
            }
        }
        match item {
            DItem::Literal(t) => {
                // With FX each character has to be that of the text. Without it, only the letters and the digits, before which blanks are skipped
                // (measured: '31 -JAN-24' is a date with DD-MON-RR), and the punctuation goes by [`match_punctuation`].
                for (i, c) in t.char_indices() {
                    if !f.fx && !c.is_alphanumeric() {
                        run.push(c);
                        let more = match t[i + c.len_utf8()..].chars().next() {
                            Some(next) => !next.is_alphanumeric(),
                            None => matches!(f.items.get(k + 1), Some(DItem::Literal(next)) if next.chars().next().is_none_or(|c| !c.is_alphanumeric())),
                        };
                        if more {
                            continue;
                        }
                        // The sign of a time zone is no punctuation.
                        let of_zone = matches!(f.items.get(k + 1), Some(DItem::Elem(DElem::Tzr, ..))) && i + c.len_utf8() == t.len();
                        before = if of_zone && run.chars().all(|c| c == ' ') { Before::Plain } else { match_punctuation(&run, &chars, &mut at) };
                        run.clear();
                        continue;
                    }
                    skip_blanks(&mut at);
                    match chars.get(at) {
                        None => return Err(Lost::Ora(1840, "ORA-01840: input value not long enough for date format")),
                        Some(x) if *x != c => return Err(literal_does_not_match()),
                        Some(_) => at += 1,
                    }
                    before = Before::Plain;
                }
            }
            DItem::Elem(elem, case, _) => {
                let start = at;
                let read = (|| -> Converted<()> {
                    match elem {
                        DElem::Yyyy => year = Some(read_year(&mut at, 4)?.0),
                        DElem::Rrrr => rr_two = Some(read_year(&mut at, 4)?.0),
                        DElem::Rr => {
                            // With FX, RR takes exactly two digits (measured: '31-JAN-24' with
                            // 'FXDD-MON-RR' is 2024-01-31).
                            let (v, count) = read_year(&mut at, if f.fx { 2 } else { 4 })?;
                            if count <= 2 {
                                rr_two = Some(v);
                            } else {
                                year = Some(v);
                            }
                        }
                        DElem::Yy => return Err(Lost::NotYet("YY in TO_DATE, whose century is that of the current year".into())),
                        DElem::Mm => {
                            skip_blanks(&mut at);
                            month = Some(match if f.fx { None } else { read_month(&mut at) } {
                                Some(m) => m,
                                None => read_in(&mut at, 2, 1, 12, 1843, NO_MONTH)?,
                            });
                        }
                        DElem::Mon | DElem::Month => {
                            skip_blanks(&mut at);
                            if !f.fx {
                                month = Some(read_month(&mut at).ok_or(Lost::Ora(1843, NO_MONTH))?);
                                return Ok(());
                            }
                            let full = *elem == DElem::Month;
                            let mut found = None;
                            for (i, name) in MONTHS.iter().enumerate() {
                                let n = if full { *name } else { &name[..3] };
                                // With FX the case must be that of the format.
                                if chars[at..].iter().take(n.len()).collect::<String>() == cased(n, *case) {
                                    found = Some((i, n.len()));
                                    break;
                                }
                            }
                            match found {
                                Some((i, len)) => {
                                    month = Some(i as u32 + 1);
                                    at += len;
                                }
                                None => return Err(Lost::Ora(1843, NO_MONTH)),
                            }
                        }
                        DElem::Dd => day = Some(read_in(&mut at, 2, 1, 31, 1847, "ORA-01847: day of month must be between 1 and last day of month")?),
                        DElem::Ddd => doy = Some(read_in(&mut at, 3, 1, 366, 1848, NO_DAY_OF_YEAR)?),
                        DElem::Day | DElem::Dy => {
                            skip_blanks(&mut at);
                            let rest: String = chars[at..].iter().collect();
                            let rest_up = rest.to_ascii_uppercase();
                            let n = if *elem == DElem::Day { 0 } else { 3 };
                            let mut len = 0;
                            for (i, name) in DAYS.iter().enumerate() {
                                if rest_up.starts_with(&name[..n]) && rest_up.starts_with(&name[..3]) {
                                    len = if n == 0 { name.len() } else { 3 };
                                    let _ = i;
                                    break;
                                }
                            }
                            if len == 0 {
                                return Err(Lost::Ora(1846, "ORA-01846: not a valid day of the week"));
                            }
                            at += len;
                        }
                        DElem::D | DElem::Q => return Err(Lost::NotYet("this element in TO_DATE".into())),
                        DElem::Hh | DElem::Hh12 => hour12 = Some(read_in(&mut at, 2, 1, 12, 1849, "ORA-01849: hour must be between 1 and 12")?),
                        DElem::Hh24 => hour24 = Some(read_in(&mut at, 2, 0, 23, 1850, "ORA-01850: hour must be between 0 and 23")?),
                        DElem::Mi => minute = read_in(&mut at, 2, 0, 59, 1851, "ORA-01851: minutes must be between 0 and 59")?,
                        DElem::Ss => second = read_in(&mut at, 2, 0, 59, 1852, "ORA-01852: seconds must be between 0 and 59")?,
                        DElem::Sssss => sssss = Some(read_in(&mut at, 5, 0, 86399, 1853, "ORA-01853: seconds in day must be between 0 and 86399")?),
                        DElem::Ff(digits) => {
                            skip_blanks(&mut at);
                            let n = if *digits == 0 { if f.fx { 9 } else { 9 } } else { *digits };
                            let mut v = 0i64;
                            let mut count = 0;
                            while count < n {
                                match chars.get(at) {
                                    Some(c) if c.is_ascii_digit() => {
                                        v = v * 10 + (*c as i64 - '0' as i64);
                                        at += 1;
                                        count += 1;
                                    }
                                    _ => break,
                                }
                            }
                            if count == 0 {
                                return Err(literal_does_not_match());
                            }
                            while count < 9 {
                                v *= 10;
                                count += 1;
                            }
                            nanos = v;
                        }
                        DElem::Meridian(_) => {
                            skip_blanks(&mut at);
                            let rest: String = chars[at..].iter().collect();
                            let rest_up = rest.to_ascii_uppercase();
                            let (val, len) = if rest_up.starts_with("A.M.") || rest_up.starts_with("P.M.") {
                                (rest_up.starts_with("P"), 4)
                            } else if rest_up.starts_with("AM") || rest_up.starts_with("PM") {
                                (rest_up.starts_with("P"), 2)
                            } else {
                                return Err(Lost::Ora(1855, "ORA-01855: AM/A.M. or PM/P.M. required"));
                            };
                            pm = Some(val);
                            at += len;
                        }
                        DElem::DecimalChar => {
                            skip_blanks(&mut at);
                            if chars.get(at) != Some(&nls.decimal) {
                                return Err(literal_does_not_match());
                            }
                            at += 1;
                        }
                        DElem::J => jdn = Some(read_in(&mut at, 7, 1, 5_373_484, 1854, "ORA-01854: julian date must be between 1 and 5373484")? as i64),
                        DElem::Tzr => {
                            skip_blanks(&mut at);
                            let start = at;
                            while at < chars.len() && chars[at] != ' ' {
                                at += 1;
                            }
                            if at == start {
                                return Err(literal_does_not_match());
                            }
                            zone = Some(chars[start..at].iter().collect());
                        }
                        DElem::Tzh | DElem::Tzm | DElem::Tzd => return Err(Lost::NotYet("TZH, TZM or TZD in the parse of a datetime".into())),
                    }
                    Ok(())
                })();
                // Where the text has fewer characters than the punctuation and the blanks of the format, what does not fit is ORA-01861; where it has
                // none, the digits have to be all of those of the element.
                let width = match elem {
                    DElem::Yyyy | DElem::Rrrr | DElem::Rr => 4,
                    DElem::Mm | DElem::Dd | DElem::Hh | DElem::Hh12 | DElem::Hh24 | DElem::Mi | DElem::Ss => 2,
                    DElem::Ddd => 3,
                    DElem::Sssss => 5,
                    DElem::J => 7,
                    _ => 0,
                };
                let taken = &chars[start..at];
                let is_short = taken.iter().all(char::is_ascii_digit) && taken.len() < width && !(*elem == DElem::Rr && taken.len() == 2);
                match (before, read) {
                    (Before::Omitted | Before::Fewer, Err(Lost::Ora(..))) => return Err(literal_does_not_match()),
                    (Before::Omitted, Ok(())) if is_short => return Err(literal_does_not_match()),
                    (_, read) => read?,
                }
                before = Before::Plain;
            }
        }
    }
    if !f.fx {
        while at < chars.len() && chars[at] == ' ' {
            at += 1;
        }
    }
    if at < chars.len() {
        return Err(Lost::Ora(1830, "ORA-01830: Date format picture ends before converting entire input string."));
    }
    let (y, mo, d) = if let Some(j) = jdn {
        DateTime::from_julian_day(j).ymd()
    } else {
        let y = match (year, rr_two) {
            (Some(y), _) => y,
            (None, Some(v)) if v >= 100 => v,
            (None, Some(v)) if v < 100 => {
                if v < 50 {
                    2000 + v
                } else {
                    1900 + v
                }
            }
            _ => return Err(Lost::NotYet("a date without a year in TO_DATE, whose year is that of the current date".into())),
        };
        if y == 0 || y > 9999 {
            return Err(Lost::Ora(1841, "ORA-01841: (full) year must be between -4713 and +9999, and not be 0"));
        }
        let (mo, d) = if let Some(doy) = doy {
            let start = days_from_civil(y, 1, 1);
            let (yy, mm, dd) = DateTime { days: start + doy as i64 - 1, nanos: 0 }.ymd();
            if yy != y {
                return Err(Lost::Ora(1848, NO_DAY_OF_YEAR));
            }
            (mm, dd)
        } else {
            match month {
                Some(m) if (1..=12).contains(&m) => {
                    let d = day.unwrap_or(1);
                    if d == 0 || d > 31 {
                        return Err(Lost::Ora(1847, "ORA-01847: day of month must be between 1 and last day of month"));
                    }
                    if d > days_in_month(y, m) {
                        return Err(Lost::Ora(1839, "ORA-01839: date not valid for month specified"));
                    }
                    (m, d)
                }
                Some(_) => return Err(Lost::Ora(1843, "ORA-01843: An invalid month was specified.")),
                None => return Err(Lost::NotYet("a date without a month in TO_DATE, whose month is that of the current date".into())),
            }
        };
        return finish(y, mo, d, hour24, hour12, pm, minute, second, nanos, sssss).map(|d| (d, zone));
    };
    finish(y, mo, d, hour24, hour12, pm, minute, second, nanos, sssss).map(|d| (d, zone))
}

fn finish(
    y: i64,
    mo: u32,
    d: u32,
    hour24: Option<u32>,
    hour12: Option<u32>,
    pm: Option<bool>,
    minute: u32,
    second: u32,
    nanos: i64,
    sssss: Option<u32>,
) -> Converted<DateTime> {
    let hour = match (hour24, hour12) {
        (Some(h), _) => h,
        (None, Some(h)) => match pm {
            Some(false) => h % 12,
            Some(true) => (h % 12) + 12,
            None => h,
        },
        (None, None) => 0,
    };
    let (h, mi, s) = match sssss {
        Some(t) => (t / 3600, t / 60 % 60, t % 60),
        None => (hour, minute, second),
    };
    let days = days_from_civil(y, mo, d);
    let dt = DateTime { days, nanos: (h as i64 * 3600 + mi as i64 * 60 + s as i64) * NANOS_PER_SECOND as i64 + nanos };
    dt.checked().map_err(|e| match e {
        crate::datetime::Outside::Year => Lost::Ora(1841, "ORA-01841: (full) year must be between -4713 and +9999, and not be 0"),
        crate::datetime::Outside::BeforeChrist => Lost::NotYet("dates before Christ".into()),
    })
}

/// An INTERVAL as TO_CHAR without a format writes it (measured: '+000000001-02',
/// '+000000004 05:12:10.222000000', negative with the sign in front of the fields).
pub fn format_interval(iv: Interval) -> String {
    match iv {
        Interval::YearMonth(m) => {
            let sign = if m < 0 { '-' } else { '+' };
            let a = m.unsigned_abs();
            format!("{sign}{:09}-{:02}", a / 12, a % 12)
        }
        Interval::DaySecond(n) => {
            let sign = if n < 0 { '-' } else { '+' };
            let a = n.unsigned_abs();
            let day = a / crate::datetime::NANOS_PER_DAY as u128;
            let rest = a % crate::datetime::NANOS_PER_DAY as u128;
            let secs = (rest / NANOS_PER_SECOND as u128) as u32;
            let frac = rest % NANOS_PER_SECOND as u128;
            format!("{sign}{day:09} {:02}:{:02}:{:02}.{frac:09}", secs / 3600, secs / 60 % 60, secs % 60)
        }
    }
}
