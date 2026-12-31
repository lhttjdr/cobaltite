//! Editing: numbers with commas and currency signs, and text with slashes.

use num_traits::{Signed, ToPrimitive, Zero};

use crate::{charset, Arithmetic, Decimal, Fault};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Symbol {
    /// `9`, or a position of an alphanumeric-edited item.
    Place,
    /// `Z` or `*`: the character for leading zeros.
    Suppress(u8),
    /// `+`, `-` or the currency sign: a single one.
    Fixed(u8),
    /// One of several, which go in front of the first digit.
    Floating(u8),
    /// `,`, `0`, `/`, and a space for `B`.
    Insert(u8),
    Point(u8),
    /// `V`
    AssumedPoint,
    Credit,
    Debit,
}

/// An edited picture.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Editing {
    symbols: Vec<Symbol>,
    pub is_numeric: bool,
    digits: u32,
    scale: i32,
    blank_when_zero: bool,
    /// As it is written, for those which translate the program.
    picture: String,
    /// The currency symbol of the picture, or [`BEYOND_ASCII`] for one which is not in ASCII, and the bytes of the currency
    /// string which it stands for, where that is not the symbol itself.
    #[serde(default)]
    currency: Option<(u8, Vec<u8>)>,
    /// [MF] See [`Editing::with_zero_for_others`].
    #[serde(default)]
    others_are_zero: bool,
    /// [MF] See [`Editing::with_digits_as_they_stand`].
    #[serde(default)]
    ignores_picture: bool,
}

/// The symbol which stands for a currency symbol of a picture which is not in ASCII, as `€` without PICTURE SYMBOL: no
/// character of a picture is it.
const BEYOND_ASCII: u8 = 1;

impl Editing {
    /// As [`Editing::numeric`], where the currency symbol `symbol` of the picture stands for `string`, the bytes of a
    /// currency string in the encoding of the source. The first occurrence of the symbol adds the characters of the string to
    /// the size of the item, and each other one adds one; editing puts in the string where the symbol puts
    /// in itself (the CURRENCY SIGN clause and "Fixed insertion editing" and "Floating insertion editing" in
    /// the Language Reference of Enterprise COBOL 6.4, p. 129-130 and 221-223; HRLHLHPDF205, HRLHLHPDF40G).
    #[allow(clippy::too_many_arguments)]
    pub fn with_currency_string(picture: &str, digits: u32, scale: i32, comma_is_point: bool, blank_when_zero: bool, symbol: char, string: &[u8]) -> Result<Editing, String> {
        let mut editing = Editing::numeric_by(picture, digits, scale, comma_is_point, blank_when_zero, Some(symbol).filter(|c| !c.is_ascii()))?;
        let byte = if symbol.is_ascii() { symbol as u8 } else { BEYOND_ASCII };
        let is_it = |c: u8| c.eq_ignore_ascii_case(&byte);
        if editing.symbols.iter().any(|s| matches!(*s, Symbol::Fixed(c) | Symbol::Floating(c) if is_it(c))) {
            editing.currency = Some((byte, string.to_vec()));
        }
        Ok(editing)
    }

    /// The currency string which the currency symbol of its picture stands for, if it is not the symbol.
    pub fn currency_string(&self) -> Option<&[u8]> {
        self.currency.as_ref().map(|(_, s)| s.as_slice())
    }

    /// [MF] The same, whose number is zero where its characters are not what its picture can give: "If the data item contains data
    /// which does not conform to the edited picture, zero is moved to the target" (HRLHLHPDFA02).
    pub fn with_zero_for_others(self) -> Editing {
        Editing { others_are_zero: true, ..self }
    }

    /// [MF] The same as a sender of a MOVE with DE-EDIT"1", which ignores its picture (HRCDRHCDIR2K): the digits which it holds
    /// are an unsigned integer. The page tells it for contents which are all digits only: with others it has no number, which
    /// is refused before the MOVE (point UDI033).
    pub fn with_digits_as_they_stand(self) -> Editing {
        Editing { ignores_picture: true, ..self }
    }

    pub fn ignores_picture(&self) -> bool {
        self.ignores_picture
    }

    /// Whether all of its characters can be digits: a picture with a point, a comma, a slash, a space, a sign, CR, DB or a
    /// currency symbol always has another one.
    pub fn can_be_all_digits(&self) -> bool {
        self.symbols.iter().all(|s| matches!(s, Symbol::Place | Symbol::Suppress(_) | Symbol::Insert(b'0') | Symbol::AssumedPoint))
    }

    /// The same without BLANK WHEN ZERO.
    pub fn without_blank_when_zero(self) -> Editing {
        Editing { blank_when_zero: false, ..self }
    }

    pub fn others_are_zero(&self) -> bool {
        self.others_are_zero
    }

    pub fn blank_when_zero(&self) -> bool {
        self.blank_when_zero
    }

    /// The picture as it is written.
    pub fn picture(&self) -> &str {
        &self.picture
    }

    /// For the picture of a numeric-edited item, with how many digits it has
    /// and how many of them are after the decimal point.
    pub fn numeric(picture: &str, digits: u32, scale: i32, comma_is_point: bool, blank_when_zero: bool) -> Result<Editing, String> {
        Editing::numeric_by(picture, digits, scale, comma_is_point, blank_when_zero, None)
    }

    /// `beyond`: a currency symbol which is not in ASCII.
    fn numeric_by(picture: &str, digits: u32, scale: i32, comma_is_point: bool, blank_when_zero: bool, beyond: Option<char>) -> Result<Editing, String> {
        let all = expanded(picture)?;
        let (point, comma) = if comma_is_point { ('.', ',') } else { (',', '.') };
        let (insert, point) = (point, comma);
        let count = |c: char| all.iter().filter(|&&x| x == c).count();
        if all.contains(&'P') && !has_valid_scaling(&all, point, &|c| count(c) > 1) {
            return Err(format!("P in the edited picture {picture} is not supported, as it is not at one of its ends"));
        }
        let mut symbols = Vec::new();
        let mut chars = all.iter().copied().peekable();
        while let Some(c) = chars.next() {
            // It only counts for the scale.
            if c == 'P' {
                continue;
            }
            symbols.push(match c {
                '9' => Symbol::Place,
                'Z' => Symbol::Suppress(b' '),
                '*' => Symbol::Suppress(b'*'),
                'B' => Symbol::Insert(b' '),
                '0' | '/' => Symbol::Insert(c as u8),
                'V' => Symbol::AssumedPoint,
                'C' if chars.next_if_eq(&'R').is_some() => Symbol::Credit,
                'D' if chars.next_if_eq(&'B').is_some() => Symbol::Debit,
                c if c == insert => Symbol::Insert(c as u8),
                c if c == point => Symbol::Point(c as u8),
                c if Some(c) == beyond && count(c) > 1 => Symbol::Floating(BEYOND_ASCII),
                c if Some(c) == beyond => Symbol::Fixed(BEYOND_ASCII),
                c if !c.is_ascii() => return Err(format!("the currency sign {c} is not supported")),
                c if count(c) > 1 => Symbol::Floating(c as u8),
                c => Symbol::Fixed(c as u8),
            });
        }
        Ok(Editing { symbols, is_numeric: true, digits, scale, blank_when_zero, picture: picture.to_string(), currency: None, others_are_zero: false, ignores_picture: false })
    }

    /// For the picture of an alphanumeric-edited item, or a national-edited one.
    pub fn text(picture: &str) -> Result<Editing, String> {
        let symbols = expanded(picture)?
            .into_iter()
            .map(|c| match c {
                'X' | 'A' | '9' | 'N' => Ok(Symbol::Place),
                'B' => Ok(Symbol::Insert(b' ')),
                '0' | '/' => Ok(Symbol::Insert(c as u8)),
                _ => Err(format!("unexpected {c} in the edited picture {picture}")),
            })
            .collect::<Result<_, _>>()?;
        Ok(Editing { symbols, is_numeric: false, digits: 0, scale: 0, blank_when_zero: false, picture: picture.to_string(), currency: None, others_are_zero: false, ignores_picture: false })
    }

    /// The symbols, for code which checks or makes edited characters as this
    /// module does, such as the Java of a program. One or two characters each,
    /// in the order of the picture, without `P`:
    ///
    /// | Symbol | Code |
    /// | --- | --- |
    /// | `9`, or a position of an alphanumeric-edited item | `9` |
    /// | `Z` or `*`, which put this character for leading zeros | `Z` and ` ` or `*` |
    /// | a single `+`, `-` or currency sign | `F` and that character |
    /// | one of several, which go in front of the first digit | `L` and that character |
    /// | `,`, `0`, `/`, and a space for `B` | `I` and that character |
    /// | the decimal point | `.` and that character |
    /// | `V` | `V` |
    /// | `CR` | `C` |
    /// | `DB` | `D` |
    pub fn symbol_codes(&self) -> String {
        let mut out = String::new();
        for s in &self.symbols {
            let (code, c) = match *s {
                Symbol::Place => ('9', None),
                Symbol::Suppress(c) => ('Z', Some(c)),
                Symbol::Fixed(c) => ('F', Some(c)),
                Symbol::Floating(c) => ('L', Some(c)),
                Symbol::Insert(c) => ('I', Some(c)),
                Symbol::Point(c) => ('.', Some(c)),
                Symbol::AssumedPoint => ('V', None),
                Symbol::Credit => ('C', None),
                Symbol::Debit => ('D', None),
            };
            out.push(code);
            out.extend(c.map(char::from));
        }
        out
    }

    /// [`Editing::symbol_codes`] as bytes, with `S`, the currency symbol and its string at the end where that is not the
    /// symbol itself.
    pub fn codes(&self) -> Vec<u8> {
        let mut out: Vec<u8> = self.symbol_codes().chars().map(|c| c as u8).collect();
        if let Some((symbol, string)) = &self.currency {
            out.extend([b'S', *symbol]);
            out.extend(string);
        }
        out
    }

    /// How many digits it has, and how many of them are decimals.
    pub(crate) fn size(&self) -> (usize, usize) {
        (self.digits as usize, self.scale.max(0) as usize)
    }

    /// Whether it shows that a number is negative.
    pub fn has_sign(&self) -> bool {
        self.symbols.iter().any(|s| matches!(s, Symbol::Fixed(b'+' | b'-') | Symbol::Floating(b'+' | b'-') | Symbol::Credit | Symbol::Debit))
    }

    /// Whether its characters are only the digits of its number, with zeros, commas and spaces put between them, and the decimal
    /// point where the number has it: no sign, currency symbol, `*` or `/`, and neither `V` nor `P`.
    pub fn shows_number_alone(&self) -> bool {
        let is_plain = |s: &Symbol| matches!(s, Symbol::Place | Symbol::Suppress(b' ') | Symbol::Insert(b',' | b'.' | b'0' | b' ') | Symbol::Point(_));
        let point = self.symbols.iter().position(|s| matches!(s, Symbol::Point(_))).unwrap_or(self.symbols.len());
        let decimals = self.symbols[point..].iter().filter(|s| matches!(s, Symbol::Place | Symbol::Suppress(_))).count();
        self.symbols.iter().all(is_plain) && i32::try_from(decimals) == Ok(self.scale)
    }

    /// How many digits a value can have before the decimal point (below zero with `P` after the
    /// point): for code which checks a size error, such as the Java of a program.
    pub fn digits_before_point(&self) -> i32 {
        self.digits as i32 - self.scale
    }

    pub fn decimals(&self) -> u32 {
        self.scale.max(0) as u32
    }

    /// The scale of the number: that of `decimals`, and negative with P at the end of the picture.
    pub fn scale(&self) -> i32 {
        self.scale
    }

    /// As [`Number::put`](crate::Number::put), for a numeric-edited item.
    pub fn put(&self, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool) -> bool {
        let value = number.digits(self.scale, rounded);
        let range = num_bigint::BigInt::from(10).pow(self.digits);
        if checked && value.abs() >= range {
            return false;
        }
        let value = (value % range).to_i128().expect("a number which fits its field");
        // [MF] The sign is moved independently of the digits which are cut (HRLHLHDPF60RS005). [HI] What is left is "positive or zero"
        // (ISO/IEC FCD 1989:2001, pp. 330 and 331).
        let minus = crate::number::zero_is_edited_with_sign() && crate::number::is_below_zero(&number);
        bytes.copy_from_slice(&self.edit_signed(Decimal::new(value, self.scale), minus));
        true
    }

    /// The same for one with USAGE NATIONAL.
    pub fn put_national(&self, bytes: &mut [u8], number: impl Arithmetic, rounded: bool, checked: bool) -> bool {
        let mut narrow = vec![0; bytes.len() / 2];
        let fits = self.put(&mut narrow, number, rounded, checked);
        if fits {
            bytes.copy_from_slice(&crate::national::widen(&narrow));
        }
        fits
    }

    /// The number which was edited. Every character has to be one which its
    /// symbol can give, or see [`Editing::with_zero_for_others`].
    pub(crate) fn number(&self, bytes: &[u8]) -> Result<Decimal, Fault> {
        if self.ignores_picture {
            return digits_as_they_stand(bytes);
        }
        match self.shown_number(bytes) {
            Err(Fault::NotNumeric) if self.others_are_zero => Ok(Decimal::new(0, self.scale)),
            number => number,
        }
    }

    fn shown_number(&self, bytes: &[u8]) -> Result<Decimal, Fault> {
        // With EBCDIC, the same ASCII characters (8.11 of prnals).
        if charset::ebcdic() {
            let ascii = charset::ascii_view(bytes);
            return charset::as_ascii(|| self.shown_number(&ascii));
        }
        let Some((symbol, string)) = &self.currency else { return self.number_by_symbols(bytes) };
        // The currency string back to its symbol, as editing put it in; where there is none, the item is zero,
        // and the positions which the string adds are spaces or asterisks, as `edit_number` makes them.
        let found = bytes.windows(string.len().max(1)).position(|w| w == string.as_slice());
        let extra = string.len().saturating_sub(1);
        let is_filled = |c: &u8| *c == b' ' || *c == self.zero_fill();
        let bytes = match found {
            Some(i) => [&bytes[..i], &[*symbol][..], &bytes[i + string.len()..]].concat(),
            None if bytes.len() >= extra && bytes[..extra].iter().all(is_filled) => bytes[extra..].to_vec(),
            None => return Err(Fault::NotNumeric),
        };
        self.number_by_symbols(&bytes)
    }

    fn number_by_symbols(&self, bytes: &[u8]) -> Result<Decimal, Fault> {
        let (value, negative) = self.signed_by_symbols(bytes)?;
        // [MF] No page tells whether de-editing gives a zero which is shown with a minus sign the sign too.
        if negative && value.is_zero() {
            crate::number::negative_zero_edited()?;
        }
        Ok(value)
    }

    /// The number, and whether the item shows the sign of a negative one.
    fn signed_by_symbols(&self, bytes: &[u8]) -> Result<(Decimal, bool), Fault> {
        let fill = if self.symbols.contains(&Symbol::Suppress(b'*')) { b'*' } else { b' ' };
        let is_zero = |c: &u8| *c == fill || fill == b'*' && self.symbols.contains(&Symbol::Point(*c));
        if bytes.iter().all(|&c| c == b' ') || !self.symbols.contains(&Symbol::Place) && bytes.iter().all(is_zero) {
            return Ok((Decimal::new(0, self.scale), false));
        }
        let sign = self.symbols.iter().find_map(|s| if let Symbol::Floating(c) = *s { Some(c) } else { None });
        let (mut value, mut negative, mut started, mut in_string) = (0i128, false, false, false);
        let mut at = 0;
        for s in &self.symbols {
            let part = bytes.get(at..at + s.width()).ok_or(Fault::NotNumeric)?;
            at += s.width();
            let c = part.first().copied().unwrap_or(0);
            // What is in front of the first digit.
            let is_sign = sign.is_some_and(|s| c == s || s == b'+' && c == b'-');
            let mut digit = || {
                if c.is_ascii_digit() {
                    started = true;
                    value = value * 10 + (c - b'0') as i128;
                    return true;
                }
                false
            };
            let is_right = match *s {
                Symbol::Place => digit(),
                // It has no digit itself.
                Symbol::Floating(_) if !std::mem::replace(&mut in_string, true) => {
                    negative |= c == b'-';
                    c == fill || is_sign
                }
                Symbol::Suppress(_) | Symbol::Floating(_) => {
                    in_string = true;
                    let is_digit = digit();
                    value *= if is_digit { 1 } else { 10 };
                    negative |= c == b'-';
                    is_digit || !started && (c == fill || is_sign)
                }
                Symbol::Insert(i) => {
                    negative |= c == b'-';
                    c == i || !started && (c == fill || is_sign)
                }
                Symbol::Point(p) => {
                    started = true;
                    c == p
                }
                Symbol::AssumedPoint => {
                    started = true;
                    true
                }
                Symbol::Fixed(f @ (b'+' | b'-')) => {
                    negative |= c == b'-';
                    c == b'-' || c == if f == b'+' { b'+' } else { b' ' }
                }
                Symbol::Fixed(f) => c == f,
                Symbol::Credit | Symbol::Debit => {
                    let is_negative = part == if *s == Symbol::Credit { b"CR" } else { b"DB" };
                    negative |= is_negative;
                    is_negative || part == b"  "
                }
            };
            if !is_right {
                return Err(Fault::NotNumeric);
            }
        }
        Ok((Decimal::new(if negative { -value } else { value }, self.scale), negative))
    }

    /// How many characters of a text an alphanumeric-edited item takes.
    pub fn places(&self) -> usize {
        self.symbols.iter().filter(|s| !matches!(s, Symbol::Insert(_))).count()
    }

    pub(crate) fn edit_text(&self, text: &[u8]) -> Vec<u8> {
        let mut text = text.iter().copied();
        let one = |s: &Symbol| match *s {
            Symbol::Insert(c) => charset::local(c),
            _ => text.next().unwrap_or(charset::local(b' ')),
        };
        self.symbols.iter().map(one).collect()
    }

    pub(crate) fn edit_national(&self, text: &[u8]) -> Vec<u8> {
        let mut text = text.chunks_exact(2);
        let one = |s: &Symbol| match *s {
            Symbol::Insert(c) => [0, c],
            _ => text.next().map_or([0, b' '], |c| [c[0], c[1]]),
        };
        self.symbols.iter().flat_map(one).collect()
    }

    pub(crate) fn edit_number(&self, number: Decimal) -> Vec<u8> {
        self.edit_signed(number, crate::number::zero_is_edited_with_sign() && number.is_negative())
    }

    /// The same; `minus`: with the sign of a negative number, also if the digits which are left are zero.
    fn edit_signed(&self, number: Decimal, minus: bool) -> Vec<u8> {
        // Made as for ASCII, then converted (8.11 of prnals).
        if charset::ebcdic() {
            return charset::from_ascii_view(&charset::as_ascii(|| self.edit_signed(number, minus)));
        }
        let out = self.edit_by_symbols(number, minus);
        let Some((symbol, string)) = &self.currency else { return out };
        // The string where the symbol went, which is the first one there (CR and DB are after it). Without
        // it the value is zero and the item is all spaces, or all asterisks but the decimal point where `*`
        // stands for every digit (p. 224 of the Language Reference of Enterprise COBOL 6.4, HRLHLHPDF40G),
        // so the positions which the string adds are that too.
        match out.iter().position(|c| c.eq_ignore_ascii_case(symbol)) {
            Some(i) => [&out[..i], string, &out[i + 1..]].concat(),
            None => [vec![self.zero_fill(); string.len().saturating_sub(1)], out].concat(),
        }
    }

    /// What an item without its currency symbol, as zero, is filled with.
    fn zero_fill(&self) -> u8 {
        if !self.blank_when_zero && self.symbols.contains(&Symbol::Suppress(b'*')) { b'*' } else { b' ' }
    }

    fn edit_by_symbols(&self, number: Decimal, minus: bool) -> Vec<u8> {
        let value = number.rescaled(self.scale, false).abs() % num_bigint::BigInt::from(10).pow(self.digits);
        let digits = format!("{value:0>width$}", width = self.digits as usize).into_bytes();
        let zero = value.is_zero();
        // Zero has no sign, also if other digits were cut off, but for Micro Focus.
        let negative = minus || number.is_negative() && !zero;
        let fill = if self.symbols.contains(&Symbol::Suppress(b'*')) { b'*' } else { b' ' };
        let suppresses = |s: &Symbol| matches!(s, Symbol::Suppress(_) | Symbol::Floating(_));

        let width: usize = self.symbols.iter().map(Symbol::width).sum();
        if zero && self.blank_when_zero {
            return vec![b' '; width];
        }
        if zero && !self.symbols.contains(&Symbol::Place) && self.symbols.iter().any(suppresses) {
            let one = |s: &Symbol| {
                let c = match *s {
                    Symbol::Point(c) if fill == b'*' => c,
                    _ => fill,
                };
                std::iter::repeat_n(c, s.width())
            };
            return self.symbols.iter().flat_map(one).collect();
        }

        let mut out: Vec<u8> = Vec::with_capacity(width);
        let mut digits = digits.into_iter();
        // Whether we are in front of the first digit to be shown, after a
        // symbol which suppresses zeros; and the sign to put there.
        let mut leading = false;
        let mut started = false;
        let mut floating: Option<u8> = None;
        let mut in_string = false;
        let sign = |c: u8| match c {
            b'+' if negative => b'-',
            b'-' if !negative => b' ',
            c => c,
        };
        let end = |out: &mut Vec<u8>, leading: &mut bool, floating: Option<u8>| {
            if std::mem::take(leading) {
                if let (Some(c), Some(last)) = (floating, out.last_mut()) {
                    *last = sign(c);
                }
            }
        };
        for &s in &self.symbols {
            match s {
                Symbol::Place => {
                    end(&mut out, &mut leading, floating);
                    started = true;
                    out.push(digits.next().unwrap_or(b'0'));
                }
                Symbol::Floating(c) if !in_string => {
                    in_string = true;
                    floating = Some(c);
                    leading = !started;
                    out.push(fill);
                }
                Symbol::Suppress(_) | Symbol::Floating(_) => {
                    if !in_string {
                        in_string = true;
                        leading = !started;
                    }
                    let d = digits.next().unwrap_or(b'0');
                    if leading && d == b'0' {
                        out.push(fill);
                    } else {
                        end(&mut out, &mut leading, floating);
                        started = true;
                        out.push(d);
                    }
                }
                Symbol::Insert(_) if leading => out.push(fill),
                Symbol::Insert(c) => out.push(c),
                Symbol::Point(c) => {
                    end(&mut out, &mut leading, floating);
                    started = true;
                    out.push(c);
                }
                Symbol::AssumedPoint => {
                    end(&mut out, &mut leading, floating);
                    started = true;
                }
                Symbol::Fixed(c) => out.push(sign(c)),
                Symbol::Credit => out.extend(if negative { b"CR" } else { b"  " }),
                Symbol::Debit => out.extend(if negative { b"DB" } else { b"  " }),
            }
        }
        out
    }
}

impl Symbol {
    fn width(&self) -> usize {
        match self {
            Symbol::AssumedPoint => 0,
            Symbol::Credit | Symbol::Debit => 2,
            _ => 1,
        }
    }
}

/// Whether P is where its meaning is clear: right after all digits, or right
/// before them if none of them can be suppressed.
fn has_valid_scaling(all: &[char], point: char, is_repeated: &dyn Fn(char) -> bool) -> bool {
    let (first, last) = (all.iter().position(|&c| c == 'P'), all.iter().rposition(|&c| c == 'P'));
    let (Some(first), Some(last)) = (first, last) else { return true };
    let suppresses = |c: char| matches!(c, 'Z' | '*') || is_repeated(c) && !"9PVB0/,.".contains(c);
    let has_digit = |part: &[char]| part.iter().any(|&c| c == '9' || suppresses(c));
    let (before, after) = (&all[..first], &all[last + 1..]);
    !all.contains(&point)
        && all[first..last].iter().all(|&c| c == 'P')
        && !before.contains(&'V')
        && match (has_digit(before), has_digit(after)) {
            (true, false) => !after.iter().skip(1).any(|&c| c == 'V'),
            (false, true) => !all.contains(&'V') && !all.iter().any(|&c| suppresses(c)),
            _ => false,
        }
}

/// `Z(3)9` as `ZZZ9`.
pub fn expanded(picture: &str) -> Result<Vec<char>, String> {
    let mut out: Vec<char> = Vec::new();
    let mut rest = picture.chars();
    while let Some(c) = rest.next() {
        if c != '(' {
            out.push(c);
            continue;
        }
        let number: String = rest.by_ref().take_while(|&c| c != ')').collect();
        let times = number.parse::<usize>().ok().filter(|&n| n > 0);
        let (Some(&last), Some(times)) = (out.last(), times) else {
            return Err(format!("bad repetition in the picture {picture}"));
        };
        out.extend(std::iter::repeat_n(last, times - 1));
    }
    Ok(out)
}

/// See [`Editing::with_digits_as_they_stand`].
fn digits_as_they_stand(bytes: &[u8]) -> Result<Decimal, Fault> {
    let zero = charset::local(b'0');
    let digit = |b: &u8| b.checked_sub(zero).filter(|d| *d <= 9);
    let value = bytes.iter().try_fold(0i128, |n, b| n.checked_mul(10)?.checked_add(digit(b)?.into()));
    value.map(|n| Decimal::new(n, 0)).ok_or(Fault::NotNumeric)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pictures whose characters are the number itself, and others (cobc 3.2, FILES-972 to 975 of `file_cases`).
    #[test]
    fn pictures_which_show_a_number_alone_cobc_3_2() {
        for (picture, digits, scale, alone) in [
            ("ZZ9", 3, 0, true), ("Z,ZZ9.99", 6, 2, true), ("9B99", 3, 0, true), ("ZZ909", 4, 0, true),
            ("ZZ9-", 3, 0, false), ("+ZZ9", 3, 0, false), ("---9", 3, 0, false), ("ZZ9CR", 3, 0, false), ("ZZ9DB", 3, 0, false),
            ("$ZZ9", 3, 0, false), ("***9", 4, 0, false), ("ZZ9/9", 4, 0, false), ("ZZ9V9", 4, 1, false), ("ZZ9PP", 3, -2, false),
        ] {
            assert_eq!(Editing::numeric(picture, digits, scale, false, false).unwrap().shows_number_alone(), alone, "{picture}");
        }
    }

    /// A currency string by its bytes, whatever they are, and what other back ends get of it (HRLHLHPDF205, HRLHLHPDF40G).
    #[test]
    fn currency_strings_by_their_bytes_hrlhlhpdf205() {
        for string in [&b"EUR"[..], b"\xE2\x82\xAC", b"\x80"] {
            let e = Editing::with_currency_string("QQQ,QQ9", 5, 0, false, false, 'Q', string).unwrap();
            assert_eq!(e.edit_number(Decimal::parse("1234").unwrap()), [b" ", string, b"1,234"].concat());
            assert!(e.codes().ends_with(&[b"SQ", string].concat()), "{:?}", e.codes());
        }
        // A symbol which is not in ASCII, and stands for itself.
        let e = Editing::with_currency_string("\u{20AC}99", 2, 0, false, false, '\u{20AC}', b"\x80").unwrap();
        assert_eq!(e.edit_number(Decimal::parse("5").unwrap()), b"\x8005");
        assert!(e.codes().ends_with(b"S\x01\x80"), "{:?}", e.codes());
    }

    #[track_caller]
    fn check(picture: &str, digits: u32, scale: i32, number: &str, expected: &str) {
        let e = Editing::numeric(picture, digits, scale, false, false).unwrap();
        let edited = e.edit_number(Decimal::parse(number).unwrap());
        assert_eq!(String::from_utf8(edited).unwrap(), expected, "{number} in {picture}");
    }

    #[test]
    fn numbers() {
        check("Z(3)9", 4, 0, "12", "  12");
        check("-(4)9", 4, 0, "-12", "  -12");
        check("+(3)", 2, 0, "0", "   ");
        check("$ZZ9.99DB", 5, 2, "-1234", "$234.00DB");
        check("ZZZ,ZZZ", 6, 0, "1234", "  1,234");
        check("*,***.99", 6, 2, "12", "***12.00");
        check("**.**CR", 4, 2, "0", "**.****");
        check("ZZ.ZZ", 4, 2, "0.05", "  .05");
        check("$$,999", 4, 0, "5", "  $005");
        check("$$,$$9.99", 6, 2, "234.5", "  $234.50");
        check("Z9.9-", 3, 1, "-0.01", " 0.0 ");
        check("0(2)9(2)/99", 4, 0, "12", "0000/12");
        check("-9(3)", 3, 0, "-5", "-005");
        check("ZZZPP", 3, -2, "1299", " 12");
        check("ZZZPP", 3, -2, "99", "   ");
        check("-ZZPP", 2, -2, "-12345", "-23");
        check("$$$$PP", 3, -2, "100", "  $1");
        check("99PP", 2, -2, "100", "01");
        check("PP99B9", 3, 5, "12.00345", "34 5");
    }

    #[test]
    fn scaling() {
        let is_valid = |picture: &str| Editing::numeric(picture, 2, 0, false, false).is_ok();
        for picture in ["ZZPPV", "Z,ZZPP", "ZZPPCR", "+PP99", "PP9/9-", "$ZZPP", "9PPB"] {
            assert!(is_valid(picture), "{picture}");
        }
        for picture in ["ZPPZ", "ZZPP.", "PPZZ", "PP--", "PP$$", "VPP99-", "Z9VPP", "99PPBV", "PP"] {
            assert!(!is_valid(picture), "{picture}");
        }
    }

    #[test]
    fn symbol_codes() {
        let codes = |picture: &str, comma_is_point| Editing::numeric(picture, 4, 2, comma_is_point, false).unwrap().symbol_codes();
        assert_eq!(codes("Z9V99", false), "Z 9V99");
        assert_eq!(codes("**9.99CR", false), "Z*Z*9..99C");
        assert_eq!(codes("$$,$$9.99DB", false), "L$L$I,L$L$9..99D");
        assert_eq!(codes("+9B0/9-", false), "F+9I I0I/9F-");
        assert_eq!(codes("--99", false), "L-L-99");
        assert_eq!(codes("ZZ.Z9,99", true), "Z Z I.Z 9.,99");
        assert_eq!(codes("99PP", false), "99");
        assert_eq!(Editing::text("XXBXX/X").unwrap().symbol_codes(), "99I 99I/9");
    }

    /// DE-EDIT"1" of Micro Focus "ignores the PICTURE clause of the sending field": PIC 909V99 with 30456 is 30456, and 34.56 by
    /// its picture (HRCDRHCDIR2K). Characters which are not all digits have no number then.
    #[test]
    fn digits_as_they_stand_hrcdrhcdir2k() {
        let picture = |p: &str, digits, scale| Editing::numeric(p, digits, scale, false, false).unwrap();
        let number = |e: &Editing, text: &str| e.number(text.as_bytes()).map(|n| (n.value, n.scale));
        let edited = picture("909V99", 4, 2);
        assert_eq!(number(&edited, "30456"), Ok((3456, 2)));
        let edited = edited.with_digits_as_they_stand();
        assert_eq!(number(&edited, "30456"), Ok((30456, 0)));
        for others in [" 0456", "3.456", "-0456", "     ", "*0456"] {
            assert_eq!(number(&edited, others), Err(Fault::NotNumeric), "{others}");
        }
        for (p, is_possible) in [("909V99", true), ("Z(5)", true), ("**9", true), ("ZZPP", true), ("ZZ9.99", false), ("Z,ZZ9", false), ("99/99", false), ("99B99", false), ("-99", false), ("99CR", false), ("99DB", false), ("$99", false)] {
            assert_eq!(picture(p, 4, 0).can_be_all_digits(), is_possible, "{p}");
        }
    }

    #[test]
    fn text() {
        assert_eq!(Editing::text("XXBXX/X").unwrap().edit_text(b"ABCD"), b"AB CD/ ");
    }
}
