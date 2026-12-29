//! PICTURE character-strings.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;

use crate::syntax::{counts, text_of};

/// What a picture says an item can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Alphabetic,
    Alphanumeric,
    AlphanumericEdited,
    Numeric,
    NumericEdited,
    /// Numeric with an exponent, e.g. `+9.9(5)E+99`.
    ExternalFloat,
    National,
    NationalEdited,
    Dbcs,
    Boolean,
}

/// An analysed picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// The normalised (upper case) picture string.
    pub text: String,
    pub category: Category,
    /// Character positions, as occupied with USAGE DISPLAY. `S`, `V` and `P`
    /// do not take any.
    pub positions: u32,
    /// Digit positions, without those implied by `P`.
    pub digits: u32,
    /// Power of ten of the last digit, negated: `9(3)V99` has scale 2, and
    /// `9(3)PP` has scale -2.
    pub scale: i32,
    pub signed: bool,
    /// `LX(10) DEPENDING ON N` of GCOS and GnuCOBOL: only as many characters are used as
    /// another item says. It takes the room for all of them.
    pub variable: bool,
}

/// SPECIAL-NAMES settings which change the meaning of pictures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureSettings {
    pub decimal_point_is_comma: bool,
    /// Currency symbols. Unless the program says otherwise `$`, or the yen
    /// sign of Japanese compilers, which is where others have the backslash.
    pub currency: Vec<char>,
    /// Where the sign of items without a SIGN clause is: by NUMERIC SIGN, or else by the
    /// rule `storage.default-sign`.
    pub numeric_sign: Option<crate::storage::Sign>,
    /// The picture of an external floating-point item must have the form of HRLHLHPDF401IMG (rule 12 of
    /// HRLHLHPDF40G of Micro Focus, and p. 214 of the Language Reference of Enterprise COBOL 6.4): a sign, a
    /// significand of 1 to 16 nines with one decimal point, `E`, a sign and `99`. GnuCOBOL and ISO 2002 allow
    /// other forms, as `9(3)E+99`.
    pub floating_form: bool,
    /// Currency symbols of PICTURE SYMBOL with the currency string which they stand for, where
    /// that is not the symbol itself. The first occurrence of such a symbol in a picture adds the
    /// characters of the string to the size of the item (p. 210 of the Language Reference of
    /// Enterprise COBOL 6.4, HRLHLHPDF40G).
    pub currency_strings: Vec<CurrencyString>,
    /// A currency symbol in a picture is only the one of its case: IBM, "Unlike all other PICTURE clause symbols,
    /// currency symbols are case sensitive. For example, 'D' and 'd' specify different currency symbols" (the
    /// CURRENCY SIGN clause, p. 129 of the Language Reference of Enterprise COBOL 6.4). Otherwise a symbol in lower
    /// case is the same as in upper case: Micro Focus (HRLHLHPDF205), GnuCOBOL (an open item, T0022) and the
    /// others, whose pictures are read in upper case.
    pub currency_case_sensitive: bool,
    /// Why `$`, `\` or `¥` is no currency symbol here, where a rule of the dialect tells it: for Micro Focus that of the
    /// directive CURRENCY-SIGN (HRCDRHCDIR2B), until a CURRENCY SIGN clause takes its place.
    pub currency_rule: Option<String>,
}

/// A currency symbol with the currency string which it stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrencyString {
    pub symbol: char,
    pub string: String,
    /// Its bytes in the encoding of the source, which editing puts in. `None` where they are not known, or where the
    /// dialect has no page for characters other than ASCII: a picture with the symbol is then refused.
    pub bytes: Option<Vec<u8>>,
    /// Why no picture with the symbol has a length that is known, though the bytes are: the point UDT067.
    pub untold: Option<String>,
}

impl CurrencyString {
    /// Whether it has a character of several bytes, so that "the number of characters" which it adds to the size of an
    /// item (HRLHLHPDF40G) is not the number of its bytes.
    pub fn is_wide(&self) -> bool {
        self.bytes.as_ref().is_some_and(|b| b.len() != self.string.chars().count())
    }
}

impl PictureSettings {
    /// The currency symbol of `picture` with the currency string of PICTURE SYMBOL which it stands for, if
    /// that is not the symbol itself.
    pub fn currency_string(&self, picture: &str) -> Option<&CurrencyString> {
        let upper = picture.to_uppercase();
        self.currency_strings.iter().find(|s| upper.contains(s.symbol.to_ascii_uppercase()))
    }
}

impl Default for PictureSettings {
    fn default() -> PictureSettings {
        PictureSettings {
            decimal_point_is_comma: false,
            currency: vec!['$', '\\', '¥'],
            numeric_sign: None,
            floating_form: false,
            currency_strings: Vec::new(),
            currency_case_sensitive: false,
            currency_rule: None,
        }
    }
}

/// The ideographic space, which the parser leaves in a picture for GnuCOBOL alone: no symbol, so that the picture is refused, as by cobc
/// 3.2 (measured: design/probes/comma-after-picture/cobc-3.2.txt).
const IDEOGRAPHIC_SPACE: char = '\u{3000}';

/// Whether only blanks and comments stand between a picture and the period which ends its entry, and at least one of them does. The
/// parser leaves a comma or a period at the end of such a picture only for the dialects where it can belong to it.
pub fn is_before_a_space(string: &Rc<Tree>) -> bool {
    let entry = std::iter::successors(string.parent(), |n| n.parent()).find(|n| n.name().is_some_and(|n| n.ends_with("DescriptionEntry")));
    let (Some(entry), Some(last)) = (entry, string.tokens_after_preprocessing().last().cloned()) else { return false };
    let tokens = entry.tokens_after_preprocessing();
    let Some(at) = tokens.iter().position(|t| Rc::ptr_eq(t, &last)) else { return false };
    let behind = &tokens[at + 1..];
    // What the continuation of a line skips is no blank.
    let is_apart = behind.iter().take_while(|t| !counts(t)).any(|t| !t.has_tag(Tag::SKIPPED));
    let mut rest = behind.iter().filter(|t| counts(t));
    is_apart && rest.next().is_some_and(|t| t.text() == ".") && rest.next().is_none()
}

/// The text of a `pictureString`: all who read a picture take it from here. A comma or a period at its end with spaces and the period
/// of the entry behind it belongs to the picture only if the picture is valid with it, else it is the separator
/// (design/data-descriptions.md, "A space before the period"). `constant` gives the value of a name in it, as in `-(N)`; where constants
/// have no place, as in reports and screens, there is none.
pub fn string_of(string: &Rc<Tree>, settings: &PictureSettings, constant: &dyn Fn(&str) -> Option<u64>) -> String {
    let has_ideographic_space = |t: &TokenRef| t.text().contains(IDEOGRAPHIC_SPACE);
    let tokens = string.tokens_after_preprocessing();
    if tokens.iter().any(has_ideographic_space) {
        return tokens.iter().filter(|t| counts(t) || has_ideographic_space(t)).map(|t| t.text()).collect();
    }
    let text = text_of(string);
    match text.strip_suffix([',', '.']) {
        Some(without) if is_before_a_space(string) && !can_end_with_symbol(&text, settings, constant) => without.trim_end().to_string(),
        _ => text,
    }
}

/// Whether a picture is valid with the insertion character `,` or `.` at its end.
fn can_end_with_symbol(text: &str, settings: &PictureSettings, constant: &dyn Fn(&str) -> Option<u64>) -> bool {
    // A name whose value is not known counts as 1: the picture is refused for it.
    let mut plain = String::new();
    let mut rest = text;
    while let Some((before, (count, after))) = rest.split_once('(').and_then(|(before, rest)| Some((before, rest.split_once(')')?))) {
        let count = count.trim().parse::<u64>().ok().or_else(|| constant(count.trim())).unwrap_or(1);
        plain.push_str(&format!("{before}({count})"));
        rest = after;
    }
    let plain = (plain + rest).to_uppercase();
    let is_edited = Picture::parse(&plain, settings).is_ok_and(|p| p.category == Category::NumericEdited);
    if !is_edited || plain.starts_with('S') {
        return false;
    }
    let is_point = plain.ends_with(if settings.decimal_point_is_comma { ',' } else { '.' });
    let currency = |c: char| settings.currency.iter().any(|s| s.to_ascii_uppercase() == c);
    let Ok(before) = runs(&plain[..plain.len() - 1], &currency) else { return false };
    match before.split_last() {
        // P is on the other side of the decimal point than the digits, so none is beside it (Enterprise COBOL 6.4 Language Reference,
        // p. 211; HRLHLHPDF40G; ISO/IEC FCD 1989:2001, 13.16.38, rule 13).
        _ if is_point && before.iter().any(|r| r.0 == 'P') => false,
        // CR and DB are the rightmost characters (p. 221 there).
        Some((('C' | 'D' | 'P', _), _)) => false,
        // A fixed sign is the first or the last character; a floating one has another before it.
        Some((&(sign @ ('+' | '-'), n), first)) => {
            let others = first.iter().any(|r| r.0 == sign);
            (n > 1 || others) && first.iter().all(|r| r.0 == sign || matches!(r.0, '$' | ',' | '.' | 'B' | '0' | '/'))
        }
        _ => true,
    }
}

/// Longest string we are willing to expand; far beyond any compiler limit.
const MAX_POSITIONS: usize = 999_999_999;

impl Picture {
    pub fn parse(text: &str, settings: &PictureSettings) -> Result<Picture, String> {
        // With currency symbols of one case, a letter of the other case is no symbol of the picture: none of them
        // is a letter which is another symbol of pictures (p. 129 of the Language Reference of Enterprise COBOL 6.4).
        if settings.currency_case_sensitive {
            let other = |c: char| settings.currency.iter().find(|s| s.eq_ignore_ascii_case(&c)).copied().filter(|_| !settings.currency.contains(&c));
            if let Some((c, symbol)) = text.chars().filter(char::is_ascii_alphabetic).find_map(|c| other(c).map(|s| (c, s))) {
                return Err(format!(
                    "picture {text} has {c:?}, which is not the currency symbol {symbol:?}, as currency symbols are case sensitive \
                     (the CURRENCY SIGN clause, p. 129 of the Language Reference of Enterprise COBOL 6.4)"
                ));
            }
        }
        let text: String = text.chars().filter(|&c| !c.is_whitespace() || c == IDEOGRAPHIC_SPACE).collect::<String>().to_uppercase();
        let currency = |c: char| settings.currency.iter().any(|s| s.to_ascii_uppercase() == c);
        let (point, comma) = if settings.decimal_point_is_comma { (',', '.') } else { ('.', ',') };

        // (symbol, repetitions). CR and DB become the symbols 'C' and 'D'.
        let (variable, symbols) = match text.strip_prefix('L') {
            Some(rest) if rest.starts_with(['X', 'A']) => (true, rest),
            _ => (false, text.as_str()),
        };
        let runs = runs(symbols, &currency).map_err(|e| match (&settings.currency_rule, symbols.chars().find(|&c| matches!(c, '$' | '\\' | '¥') && !currency(c))) {
            (Some(rule), Some(c)) if e.starts_with(&format!("unsupported symbol {c} ")) => format!("{e}, {rule}"),
            _ => e,
        })?;
        if variable && runs.len() > 1 {
            return Err(format!("picture {text} must only have X or A after the L"));
        }
        if runs.is_empty() {
            return Err("empty picture".into());
        }
        let count = |c: char| runs.iter().filter(|r| r.0 == c).map(|r| r.1).sum::<usize>();
        let has = |c: char| count(c) > 0;

        if has('S') && (runs[0] != ('S', 1) || count('S') > 1) {
            return Err(format!("misplaced S in picture {text}"));
        }
        if count('V') + count(point) > 1 {
            return Err(format!("more than one decimal point in picture {text}"));
        }

        let float = has('E');
        if float && settings.floating_form {
            external_float(&runs, point).map_err(|why| {
                format!("picture {text} is not one of an external floating-point item: {why} (HRLHLHPDF401IMG, rule 12 of HRLHLHPDF40G)")
            })?;
        }
        let insertion = has('B') || has('0') || has('/');
        let currency_count: usize = runs.iter().filter(|r| r.0 == '$').map(|r| r.1).sum();
        let numeric_editing = has('Z') || has('*') || has('+') || has('-') || has('C') || has('D')
            || has(point) || has(comma) || currency_count > 0;

        let category = if has('N') {
            if insertion { Category::NationalEdited } else { Category::National }
        } else if has('G') {
            Category::Dbcs
        } else if has('1') {
            Category::Boolean
        } else if float {
            Category::ExternalFloat
        } else if has('X') || (has('A') && has('9')) {
            if numeric_editing {
                return Err(format!("picture {text} mixes alphanumeric and numeric editing symbols"));
            }
            if insertion { Category::AlphanumericEdited } else { Category::Alphanumeric }
        } else if has('A') {
            if numeric_editing {
                return Err(format!("picture {text} mixes alphabetic and numeric editing symbols"));
            }
            // For COBOL 85 one with B is alphabetic, but it is edited all the same.
            if insertion { Category::AlphanumericEdited } else { Category::Alphabetic }
        } else if numeric_editing || insertion {
            Category::NumericEdited
        } else if has('9') {
            Category::Numeric
        } else {
            return Err(format!("picture {text} has no character positions"));
        };

        let mut p = Picture { text: text.clone(), category, positions: 0, digits: 0, scale: 0, signed: false, variable };
        let positions: usize =
            runs.iter().map(|&(c, n)| match c { 'S' | 'V' | 'P' => 0, 'C' | 'D' => 2 * n, _ => n }).sum();
        // The currency string goes where the first currency symbol is.
        if let Some(why) = settings.currency_string(&text).filter(|_| currency_count > 0).and_then(|s| s.untold.as_ref()) {
            return Err(why.clone());
        }
        if let Some(s) = settings.currency_string(&text).filter(|s| currency_count > 0 && s.bytes.is_none()) {
            return Err(format!("not supported: the picture {text}, whose currency string {:?} has characters not in ASCII, whose bytes are not known here", s.string));
        }
        let string = settings.currency_string(&text).filter(|_| currency_count > 0).and_then(|s| s.bytes.as_ref()).map_or(0, |b| b.len().saturating_sub(1));
        p.positions = (positions + string) as u32;

        if matches!(category, Category::Numeric | Category::NumericEdited | Category::ExternalFloat) {
            p.signed = has('S') || has('+') || has('-') || has('C') || has('D');
            p.count_digits(&runs, point, comma);
        }
        Ok(p)
    }

    /// Finds `digits` and `scale`. In a floating insertion string the first
    /// symbol is not a digit position, the others are.
    fn count_digits(&mut self, runs: &[(char, usize)], point: char, comma: char) {
        let total = |c: char| runs.iter().filter(|r| r.0 == c).map(|r| r.1).sum::<usize>();
        let floating = ['+', '-', '$'].into_iter().find(|&c| total(c) > 1);
        let mut seen_floating = false;
        let mut after_point = false;
        let (mut p_before, mut p_after) = (0i32, 0i32);
        for &(c, n) in runs {
            let digits = match c {
                'E' => break,
                '9' | 'Z' | '*' => n,
                c if Some(c) == floating => {
                    let d = if seen_floating { n } else { n - 1 };
                    seen_floating = true;
                    d
                }
                'V' => {
                    after_point = true;
                    0
                }
                'P' => {
                    if self.digits == 0 { p_before += n as i32 } else { p_after += n as i32 }
                    0
                }
                c if c == point && c != comma => {
                    after_point = true;
                    0
                }
                _ => 0,
            };
            self.digits += digits as u32;
            if after_point {
                self.scale += digits as i32;
            }
        }
        if p_before > 0 {
            // PP9(3), or VPP9(3): all digits are to the right of the point.
            self.scale = p_before + self.digits as i32;
        } else if p_after > 0 {
            self.scale = -p_after;
        }
    }

    pub fn is_national(&self) -> bool {
        matches!(self.category, Category::National | Category::NationalEdited)
    }

    pub fn is_numeric(&self) -> bool {
        self.category == Category::Numeric
    }
}

/// Whether `runs` have the form `{+|-} significand E {+|-} 99` of HRLHLHPDF401IMG; if not, what is wrong.
fn external_float(runs: &[(char, usize)], point: char) -> Result<(), &'static str> {
    let sign = |r: Option<&(char, usize)>| matches!(r, Some(&('+' | '-', 1)));
    if !sign(runs.first()) {
        return Err("a sign must be right before the significand");
    }
    let e = runs.iter().position(|r| r.0 == 'E').unwrap_or(runs.len());
    let significand = &runs[1..e];
    if significand.iter().any(|&(c, _)| c != '9' && c != 'V' && c != point) {
        return Err("the significand has only 9, V and the decimal point");
    }
    if !significand.iter().any(|&(c, _)| c == 'V' || c == point) {
        return Err("the significand must have a decimal point, actual or assumed");
    }
    let nines: usize = significand.iter().filter(|r| r.0 == '9').map(|r| r.1).sum();
    if !(1..=16).contains(&nines) {
        return Err("the significand has 1 to 16 digits");
    }
    let rest = &runs[e..];
    if rest.first() != Some(&('E', 1)) {
        return Err("one E must be between the significand and the exponent");
    }
    if !sign(rest.get(1)) {
        return Err("a sign must be right before the exponent");
    }
    if rest[2..] != [('9', 2)] {
        return Err("the exponent is 99");
    }
    Ok(())
}

fn runs(text: &str, currency: &dyn Fn(char) -> bool) -> Result<Vec<(char, usize)>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut runs: Vec<(char, usize)> = Vec::new();
    let mut total = 0usize;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        let symbol = match c {
            'C' if chars.get(i) == Some(&'R') => {
                i += 1;
                'C'
            }
            'D' if chars.get(i) == Some(&'B') => {
                i += 1;
                'D'
            }
            c if currency(c) => '$',
            'A' | 'B' | 'E' | 'G' | 'N' | 'P' | 'S' | 'V' | 'X' | 'Z' | '9' | '0' | '1' | '/' | ',' | '.' | '+'
            | '-' | '*' => c,
            _ => return Err(format!("unsupported symbol {c} in picture {text}")),
        };
        let mut n = 1usize;
        if chars.get(i) == Some(&'(') {
            let close = chars[i..].iter().position(|&c| c == ')').ok_or_else(|| format!("missing ) in picture {text}"))?;
            let digits: String = chars[i + 1..i + close].iter().collect();
            n = digits.parse().map_err(|_| format!("bad repetition ({digits}) in picture {text}"))?;
            if n == 0 {
                return Err(format!("repetition of zero in picture {text}"));
            }
            i += close + 1;
        }
        total = total.saturating_add(n);
        if total > MAX_POSITIONS {
            return Err(format!("picture {text} is too long"));
        }
        match runs.last_mut() {
            Some(last) if last.0 == symbol => last.1 += n,
            _ => runs.push((symbol, n)),
        }
    }
    Ok(runs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (category, positions, digits, scale, signed)
    fn pic(text: &str) -> (Category, u32, u32, i32, bool) {
        let p = Picture::parse(text, &PictureSettings::default()).unwrap();
        (p.category, p.positions, p.digits, p.scale, p.signed)
    }

    #[test]
    fn variable_pictures() {
        let p = Picture::parse("LX(10)", &PictureSettings::default()).unwrap();
        assert_eq!((p.category, p.positions, p.variable), (Category::Alphanumeric, 10, true));
        assert!(Picture::parse("LX(3)9", &PictureSettings::default()).is_err());
        assert!(Picture::parse("L9", &PictureSettings::default()).is_err());
    }

    #[test]
    fn plain_pictures() {
        use Category::*;
        assert_eq!(pic("X(10)"), (Alphanumeric, 10, 0, 0, false));
        assert_eq!(pic("xxx"), (Alphanumeric, 3, 0, 0, false));
        assert_eq!(pic("A(3)"), (Alphabetic, 3, 0, 0, false));
        assert_eq!(pic("A9"), (Alphanumeric, 2, 0, 0, false));
        assert_eq!(pic("S9(5)V99"), (Numeric, 7, 7, 2, true));
        assert_eq!(pic("9(4)"), (Numeric, 4, 4, 0, false));
        assert_eq!(pic("V9(3)"), (Numeric, 3, 3, 3, false));
        assert_eq!(pic("N(4)"), (National, 4, 0, 0, false));
        assert_eq!(pic("G(4)"), (Dbcs, 4, 0, 0, false));
    }

    #[test]
    fn scaling_positions() {
        assert_eq!(pic("9(3)PP"), (Category::Numeric, 3, 3, -2, false));
        assert_eq!(pic("PP9(3)"), (Category::Numeric, 3, 3, 5, false));
        assert_eq!(pic("SVPP9(3)"), (Category::Numeric, 3, 3, 5, true));
        assert_eq!(pic("S9(3)PPV"), (Category::Numeric, 3, 3, -2, true));
    }

    #[test]
    fn edited_pictures() {
        use Category::*;
        assert_eq!(pic("ZZ,ZZ9.99"), (NumericEdited, 9, 7, 2, false));
        assert_eq!(pic("$$,$$9.99CR"), (NumericEdited, 11, 6, 2, true));
        assert_eq!(pic("-(5)9"), (NumericEdited, 6, 5, 0, true));
        assert_eq!(pic("+9(3)"), (NumericEdited, 4, 3, 0, true));
        assert_eq!(pic("***9DB"), (NumericEdited, 6, 4, 0, true));
        assert_eq!(pic("99/99/9999"), (NumericEdited, 10, 8, 0, false));
        assert_eq!(pic("XXBXX"), (AlphanumericEdited, 5, 0, 0, false));
        assert_eq!(pic("ABA"), (AlphanumericEdited, 3, 0, 0, false));
        assert_eq!(pic("+9.9(5)E+99"), (ExternalFloat, 12, 6, 5, true));
    }

    #[test]
    fn special_names_settings() {
        let s = PictureSettings { decimal_point_is_comma: true, currency: vec!['F'], ..PictureSettings::default() };
        let p = Picture::parse("FF.FF9,99", &s).unwrap();
        assert_eq!((p.category, p.positions, p.digits, p.scale), (Category::NumericEdited, 9, 6, 2));
    }

    /// HRLHLHPDF401IMG, rule 12 of HRLHLHPDF40G of Micro Focus (3.0 to 11.0), as p. 214 of the Language Reference
    /// of Enterprise COBOL 6.4: `{+|-} significand E {+|-} 99`, with 1 to 16 digits and one decimal point.
    #[test]
    fn external_floating_point_of_pdf401() {
        let pdf401 = PictureSettings { floating_form: true, ..PictureSettings::default() };
        for good in ["+9.9(5)E+99", "-9V9(9)E-99", "+.99E+99", "+99.E-99", "-V9E+9(2)", "+9(15)V9E-99", "+9(2).9(14)E+99"] {
            let p = Picture::parse(good, &pdf401).unwrap_or_else(|e| panic!("{good}: {e}"));
            assert_eq!(p.category, Category::ExternalFloat, "{good}");
        }
        assert_eq!(Picture::parse("+9.9(5)E+99", &pdf401).map(|p| (p.positions, p.digits, p.scale)), Ok((12, 6, 5)));
        let comma = PictureSettings { decimal_point_is_comma: true, ..pdf401.clone() };
        assert!(Picture::parse("+9,99E+99", &comma).is_ok());
        assert!(Picture::parse("+9.99E+99", &comma).is_err());
        for (bad, why) in [
            ("9.99E+99", "a sign must be right before the significand"),
            ("++9.99E+99", "a sign must be right before the significand"),
            ("+9.99E99", "a sign must be right before the exponent"),
            ("+9.99E-", "the exponent is 99"),
            ("+999E+99", "decimal point"),
            ("+9.99E+9", "the exponent is 99"),
            ("+9.99E+999", "the exponent is 99"),
            ("+9.9(16)E+99", "1 to 16 digits"),
            ("+.E+99", "1 to 16 digits"),
            ("+Z.99E+99", "only 9, V"),
            ("+9.99EE+99", "one E"),
            ("+9.99E+99E+99", "the exponent is 99"),
            ("+9.99E+99B", "the exponent is 99"),
        ] {
            let e = Picture::parse(bad, &pdf401).expect_err(bad);
            assert!(e.contains(why) && e.contains("HRLHLHPDF401IMG"), "{bad}: {e}");
        }
        assert!(Picture::parse("+9.9V9E+99", &pdf401).is_err(), "two decimal points");
        // GnuCOBOL and ISO 2002 take other forms.
        for other in ["9.99E+99", "9(3)E+99", "+9.99E+999"] {
            assert!(Picture::parse(other, &PictureSettings::default()).is_ok(), "{other}");
        }
    }

    #[test]
    fn invalid_pictures() {
        for bad in ["", "S", "9S", "9V9V9", "X(", "X(0)", "X(Y)", "Q", "XZ", "9(999999999999)"] {
            assert!(Picture::parse(bad, &PictureSettings::default()).is_err(), "{bad}");
        }
    }
}
