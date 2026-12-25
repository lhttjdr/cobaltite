//! BMS mapsets: the macros DFHMSD, DFHMDI and DFHMDF, from which BMS makes the physical map
//! and the symbolic map, and the screen of a 3270 which SEND MAP writes.
//!
//! Enterprise Developer 11.0 has no page with the operands of the macros, only the messages
//! of its loader (CASXB) and compiler (BMSCH, BMSCM), so what they mean is from the CICS TS
//! pages of IBM: DFHMSD (dfhp47j), DFHMDI (dfhp47g), DFHMDF (dfhp473), "Writing BMS macros"
//! (dfhp3cf) and "Building the output screen" (dfhp3c3). See docs/execution/cics.md.

use super::exec::{decide, unsettled_text};

/// A mapset: what one file of macros has, from DFHMSD to DFHMSD TYPE=FINAL.
#[derive(Clone, Debug)]
pub struct Mapset {
    /// The label of DFHMSD.
    pub name: String,
    /// The encoding of the file of macros (None: UTF-8), in which INITIAL has its bytes.
    pub encoding: Option<String>,
    pub ctrl: Ctrl,
    /// The types of extended attributes in the symbolic map, by DSATTS (or EXTATT=YES).
    /// CURSLOC=YES: RECEIVE MAP flags the field which has the cursor.
    pub cursloc: bool,
    pub dsatts: Vec<Extended>,
    pub maps: Vec<Map>,
}

/// CTRL of DFHMSD or DFHMDI: the write control character.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ctrl {
    pub freekb: bool,
    pub alarm: bool,
    pub frset: bool,
}

/// The types of extended attributes, in the order in which Micro Focus puts them into the
/// symbolic map, that of CICS/ESA 3.3 (GUID-F62B3657).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Extended {
    Color,
    Ps,
    Hilight,
    Validn,
    Outline,
    Sosi,
    Transp,
}

const EXTENDED: [(&str, Extended); 7] = [
    ("COLOR", Extended::Color),
    ("PS", Extended::Ps),
    ("HILIGHT", Extended::Hilight),
    ("VALIDN", Extended::Validn),
    ("OUTLINE", Extended::Outline),
    ("SOSI", Extended::Sosi),
    ("TRANSP", Extended::Transp),
];

/// A map: DFHMDI and the fields after it.
#[derive(Clone, Debug)]
pub struct Map {
    pub name: String,
    /// SIZE: lines and columns.
    pub size: Option<(usize, usize)>,
    /// LINE and COLUMN, from 1 on.
    pub line: Place,
    pub column: Place,
    /// JUSTIFY=RIGHT: COLUMN counts from the right edge.
    pub is_right: bool,
    /// JUSTIFY=BOTTOM.
    pub is_bottom: bool,
    /// JUSTIFY=FIRST and LAST, for ACCUM.
    pub is_first: bool,
    pub is_last: bool,
    /// HEADER=YES and TRAILER=YES, for the overflow of ACCUM.
    pub is_header: bool,
    pub is_trailer: bool,
    pub ctrl: Option<Ctrl>,
    pub cursloc: bool,
    pub dsatts: Vec<Extended>,
    pub fields: Vec<Field>,
}

/// LINE or COLUMN of DFHMDI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// From 1 on.
    Number(usize),
    Next,
    Same,
}

/// A field: DFHMDF.
#[derive(Clone, Debug)]
pub struct Field {
    /// Its label; a field without one is a constant.
    pub name: Option<String>,
    /// POS, from 0: the place of its attribute byte in the map, by line and column.
    pub at: (usize, usize),
    /// LENGTH, without the attribute byte.
    pub length: usize,
    /// ATTRB, as the low six bits of the attribute byte of a 3270.
    pub attribute: u8,
    /// ATTRB=IC.
    pub is_cursor: bool,
    /// INITIAL or XINIT.
    pub initial: Vec<u8>,
    /// Whether it is the text of INITIAL, in the encoding of the mapset, rather than the bytes of XINIT.
    pub is_text: bool,
    pub occurs: usize,
    /// JUSTIFY of input: to the right, and filled with zeros rather than blanks.
    pub is_right: bool,
    pub is_zero: bool,
}

/// The bits of an attribute byte (3270 Data Stream Programmer's Reference, as "ATTRB" of
/// DFHMDF names them).
pub mod bits {
    pub const PROTECTED: u8 = 0x20;
    pub const NUMERIC: u8 = 0x10;
    pub const INTENSITY: u8 = 0x0C;
    pub const DETECTABLE: u8 = 0x04;
    pub const BRIGHT: u8 = 0x08;
    pub const DARK: u8 = 0x0C;
    pub const MODIFIED: u8 = 0x01;
}

/// The characters of the 64 attribute bytes, by their six bits, as a 3270 has them in EBCDIC;
/// a program has them in ASCII, as the other characters (docs/execution/cics.md). `\0` for those which
/// are not in ASCII (cent sign, not sign, broken bar).
const ATTRIBUTES: &[u8; 64] = b" ABCDEFGHI\0.<(+|&JKLMNOPQR!$*);\0-/STUVWXYZ\0,%_>?0123456789:#@'=\"";

/// The six bits of an attribute byte of the program; `None` if no attribute byte has it.
pub fn attribute_bits(byte: u8) -> Option<u8> {
    ATTRIBUTES.iter().position(|&c| c == byte && c != 0).map(|i| i as u8)
}

/// The byte of the program for six bits.
pub fn attribute_byte(bits: u8) -> u8 {
    ATTRIBUTES[(bits & 0x3F) as usize]
}

/// A problem in a file of macros, with the line from 1 on.
pub type Problem = (String, usize);

/// One macro: its label, what it is, its operands, and its first line.
struct Statement {
    label: Option<String>,
    verb: String,
    operands: Vec<(String, Operand)>,
    line: usize,
}

#[derive(Clone, Debug, PartialEq)]
enum Operand {
    /// A word or number, in upper case.
    Word(String),
    /// A text in quotes, with doubled quotes and ampersands as one.
    Quoted(Vec<u8>),
    /// A list in parentheses.
    List(Vec<Operand>),
    /// A keyword without a value.
    Bare,
}

/// The statements of a file of macros. The rules are those of the assembler: the label in
/// column 1, the operation after blanks, then the operands up to column 71, which end at a
/// blank outside quotes; a mark in column 72 continues them on the next line (dfhp3cf).
/// Micro Focus also takes lower case outside quotes, as upper case (CASXB0032), a
/// continuation which begins in columns 2 to 16 (CASXB0027), blank lines (CASXB0033), and
/// TITLE, EJECT, SPACE and PRINT, which it ignores (CASXB0003).
///
/// The columns are bytes of the file, in `encoding` (None: UTF-8). A character whose bytes are in
/// both columns 71 and 72 is refused, as it is not known whether column 72 then continues the line,
/// and so are bytes which are no character of the encoding, naming them: they are never read as
/// some other character.
fn statements(source: &[u8], encoding: Option<&str>) -> Result<Vec<Statement>, Problem> {
    let lines = lines_of(source);
    let mut out = Vec::new();
    let mut i = 0;
    // Whether column 72 of a line, from 1 on, has a mark which continues it.
    // In ISO-2022-JP every byte is one of ASCII, also those of a kanji after ESC $ B (WHATWG Encoding Standard 12.2.1
    // "ISO-2022-JP decoder"): an escape sequence is looked for too.
    let marked = |l: &[u8], number: usize| -> Result<bool, Problem> {
        if l.len() > 71 && l[..72].iter().any(|&b| !b.is_ascii() || b == ESC) {
            let units = cobaltite_core::util::characters_with(l, encoding);
            let at = units.iter().position(|(r, _)| r.contains(&71)).expect("each byte is in one");
            let (range, c) = &units[at];
            let unsettled = |what: String| Err((unsettled_text(decide("UCI001"), &format!("{what}, so it is not known whether column 72 continues the line")), number));
            if is_escape(l, range, *c) {
                return unsettled(format!("the escape sequence X'{}' is in column 72", hex(&l[range.clone()])));
            }
            if range.start != 71 {
                return unsettled(format!("the character X'{}' is in columns 71 and 72", hex(&l[range.clone()])));
            }
            // Columns 1 to 71 have to end in ASCII, else what goes on after them would be read in another set.
            let last = units[..at].iter().rev().find(|(r, c)| is_escape(l, r, *c)).map(|(r, _)| &l[r.clone()]);
            if let Some(escape) = last.filter(|e| *e != ASCII) {
                return unsettled(format!("columns 1 to 71 end after the escape sequence X'{}', not after ESC ( B", hex(escape)));
            }
        }
        Ok(l.get(71).copied().unwrap_or(b' ') != b' ')
    };
    // The bytes of columns 1 to 71 of a line, which have to be characters of the encoding. They
    // stay bytes: a text in quotes is put on the screen as its bytes are in the file.
    let code = |l: &[u8], number: usize| -> Result<Vec<u8>, Problem> {
        let part = &l[..l.len().min(71)];
        cobaltite_core::util::decode_strict_with(part, encoding).map_err(|why| (why, number))?;
        Ok(masked(part, encoding))
    };
    while i < lines.len() {
        let first = i;
        let line = lines[i];
        i += 1;
        if line.first() == Some(&b'*') {
            // A comment which is continued goes on on the next line (CASXB0056).
            while marked(lines[i - 1], i)? && i < lines.len() {
                i += 1;
            }
            continue;
        }
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let mut continued = marked(line, first + 1)?;
        let mut all = code(line, first + 1)?;
        while continued {
            let Some(next) = lines.get(i) else { return Err(("the last line is continued, but there is no line after it".into(), i)) };
            i += 1;
            continued = marked(next, i)?;
            let rest = code(next, i)?;
            // No byte of a character of more than one byte is a quote in Shift_JIS, EUC-JP or UTF-8, nor in ISO-2022-JP
            // once masked.
            let in_quotes = all.iter().filter(|&&b| b == b'\'').count() % 2 == 1;
            if in_quotes {
                // A text in quotes goes on in column 16 (dfhp3cf, CASXB0027).
                if !rest.starts_with(&[b' '; 15]) {
                    return Err(("a text in quotes which is continued goes on in column 16".into(), i));
                }
                all.extend_from_slice(&rest[15..]);
            } else {
                let kept = all.trim_ascii_end().len();
                all.truncate(kept);
                let begins = rest.len() - rest.trim_ascii_start().len();
                if !(1..=15).contains(&begins) {
                    return Err(("a continued line goes on in one of columns 2 to 16".into(), i));
                }
                all.extend_from_slice(rest.trim_ascii());
            }
        }
        let split_once = |t: &'_ [u8]| -> (Vec<u8>, Vec<u8>) {
            match t.iter().position(|&b| b == b' ') {
                Some(k) => (t[..k].to_vec(), t[k + 1..].to_vec()),
                None => (t.to_vec(), Vec::new()),
            }
        };
        let (label, after_label) = match line.first() != Some(&b' ') {
            true => {
                let (label, rest) = split_once(&all);
                (Some(word_of(&label, encoding).map_err(|e| (e, first + 1))?), rest)
            }
            false => (None, all.clone()),
        };
        let (verb, operands) = split_once(after_label.trim_ascii_start());
        let verb = word_of(&verb, encoding).map_err(|e| (e, first + 1))?;
        if verb.is_empty() {
            return Err(("a statement needs an operation after its label".into(), first + 1));
        }
        if matches!(verb.as_str(), "TITLE" | "EJECT" | "SPACE" | "PRINT") {
            continue;
        }
        let operands = operands_of(operands.trim_ascii_start(), encoding).map_err(|e| (e, first + 1))?;
        out.push(Statement { label, verb, operands, line: first + 1 });
    }
    Ok(out)
}

/// The lines of a file, without the `\r` of `\r\n`, as `str::lines` has them.
fn lines_of(source: &[u8]) -> Vec<&[u8]> {
    let source = source.strip_suffix(b"\n").unwrap_or(source);
    if source.is_empty() {
        return Vec::new();
    }
    source.split(|&b| b == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).collect()
}

/// The byte which begins an escape sequence of ISO-2022-JP, and the escape sequence ESC ( B, after which the bytes are
/// read in ASCII (WHATWG Encoding Standard 12.2.1 "ISO-2022-JP decoder").
const ESC: u8 = 0x1B;
const ASCII: &[u8] = b"\x1B(B";

/// Whether a run of bytes of [`cobaltite_core::util::characters_with`] is an escape sequence of ISO-2022-JP: three
/// bytes from ESC which are no character.
fn is_escape(bytes: &[u8], range: &std::ops::Range<usize>, c: Option<char>) -> bool {
    c.is_none() && range.len() == 3 && bytes[range.start] == ESC
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// The bytes of columns 1 to 71 of a line, as the statements are read. In ISO-2022-JP the bytes of a character beyond
/// ASCII and of an escape sequence are bytes of ASCII, so that 日, ESC $ B F| ESC ( B, would have a quote, a comma or
/// a letter (WHATWG Encoding Standard 12.2.1): such bytes get the bit X'80', which no byte of ISO-2022-JP has, so
/// that none of them is read as a quote, a separator or a letter, and [`unmasked`] gives them back. In other encodings
/// no byte of a character of more than one byte is of ASCII, and the bytes stay as they are.
fn masked(part: &[u8], encoding: Option<&str>) -> Vec<u8> {
    let mut out = part.to_vec();
    if !encoding.is_some_and(crate::screens::is_iso_2022_jp) {
        return out;
    }
    for (range, c) in cobaltite_core::util::characters_with(part, encoding) {
        if !matches!(c, Some(c) if range.len() == 1 && c.is_ascii() && part[range.start] == c as u8) {
            out[range].iter_mut().for_each(|b| *b |= 0x80);
        }
    }
    out
}

/// The bytes of the file again, of bytes which [`masked`] gave.
fn unmasked(bytes: &[u8], encoding: Option<&str>) -> Vec<u8> {
    match encoding.is_some_and(crate::screens::is_iso_2022_jp) {
        true => bytes.iter().map(|b| b & 0x7F).collect(),
        false => bytes.to_vec(),
    }
}

/// A label, an operation, a keyword or a value which is not in quotes, in upper case. They are of
/// letters, digits and signs of ASCII; other bytes are refused, as no macro of BMS has them.
fn word_of(bytes: &[u8], encoding: Option<&str>) -> Result<String, String> {
    ascii_of(bytes, "outside quotes", encoding).map(|w| w.to_ascii_uppercase())
}

/// Bytes which have to be ASCII, `place` in the macros: other bytes are refused, naming them. In ISO-2022-JP, whose
/// characters beyond ASCII are bytes of ASCII after an escape sequence, those characters are refused (see [`masked`]),
/// naming them and their bytes.
fn ascii_of(bytes: &[u8], place: &str, encoding: Option<&str>) -> Result<String, String> {
    const ARE: &str = "which the labels, operations, operands, pictures and XINIT of the macros are";
    let real = unmasked(bytes, encoding);
    if real != bytes || (encoding.is_some_and(crate::screens::is_iso_2022_jp) && real.contains(&ESC)) {
        let shown = cobaltite_core::util::decode_strict_with(&real, encoding).unwrap_or_default();
        return Err(format!("the characters {shown} (bytes X'{}') {place} are not ASCII, {ARE}", hex(&real)));
    }
    match bytes.is_ascii() {
        true => Ok(String::from_utf8(bytes.to_vec()).expect("it is ASCII")),
        false => Err(format!("the bytes X'{}' {place} are not ASCII, {ARE}", hex(&bytes.iter().copied().filter(|b| !b.is_ascii()).collect::<Vec<_>>()))),
    }
}

/// `KEY=value,KEY=(a,b),KEY='text'`, up to the first blank outside quotes, of bytes which [`masked`] gave.
fn operands_of(bytes: &[u8], encoding: Option<&str>) -> Result<Vec<(String, Operand)>, String> {
    let real = unmasked(bytes, encoding);
    let text = cobaltite_core::util::decode_strict_with(&real, encoding).unwrap_or_else(|_| String::from_utf8_lossy(&real).into_owned());
    let mut at = 0;
    let mut out = Vec::new();
    while at < bytes.len() && bytes[at] != b' ' {
        let start = at;
        while at < bytes.len() && !matches!(bytes[at], b'=' | b',' | b' ') {
            at += 1;
        }
        let key = word_of(&bytes[start..at], encoding)?;
        if key.is_empty() {
            return Err(format!("an operand has no name: {text}"));
        }
        let value = if bytes.get(at) == Some(&b'=') {
            at += 1;
            value(bytes, &mut at, encoding)?
        } else {
            Operand::Bare
        };
        out.push((key, value));
        match bytes.get(at) {
            Some(b',') => at += 1,
            None | Some(b' ') => break,
            Some(_) => return Err(format!("a comma or a blank was expected after an operand: {text}")),
        }
    }
    Ok(out)
}

fn value(bytes: &[u8], at: &mut usize, encoding: Option<&str>) -> Result<Operand, String> {
    match bytes.get(*at) {
        Some(b'\'') => {
            *at += 1;
            let mut text = Vec::new();
            loop {
                match (bytes.get(*at), bytes.get(*at + 1)) {
                    (Some(b'\''), Some(b'\'')) | (Some(b'&'), Some(b'&')) => {
                        text.push(bytes[*at]);
                        *at += 2;
                    }
                    (Some(b'\''), _) => {
                        *at += 1;
                        return Ok(Operand::Quoted(unmasked(&text, encoding)));
                    }
                    (Some(&b), _) => {
                        text.push(b);
                        *at += 1;
                    }
                    (None, _) => return Err("a text in quotes has no closing quote".into()),
                }
            }
        }
        Some(b'(') => {
            *at += 1;
            let mut all = Vec::new();
            loop {
                all.push(value(bytes, at, encoding)?);
                match bytes.get(*at) {
                    Some(b',') => *at += 1,
                    Some(b')') => {
                        *at += 1;
                        return Ok(Operand::List(all));
                    }
                    _ => return Err("a list in parentheses has no closing parenthesis".into()),
                }
            }
        }
        _ => {
            let start = *at;
            while *at < bytes.len() && !matches!(bytes[*at], b',' | b' ' | b')' | b'(') {
                *at += 1;
            }
            let word = word_of(&bytes[start..*at], encoding)?;
            // A word followed by a text in quotes, as X'C1C2'.
            if bytes.get(*at) == Some(&b'(') {
                return Err(format!("a value cannot have a parenthesis after {word}"));
            }
            Ok(Operand::Word(word))
        }
    }
}

impl Operand {
    fn words(&self) -> Vec<&str> {
        match self {
            Operand::Word(w) => vec![w.as_str()],
            Operand::List(all) => all.iter().flat_map(|o| o.words()).collect(),
            _ => Vec::new(),
        }
    }

    fn word(&self) -> Option<&str> {
        match self {
            Operand::Word(w) => Some(w),
            _ => None,
        }
    }

    fn number(&self) -> Option<usize> {
        self.word().and_then(|w| w.parse().ok())
    }
}

/// Reads a file of macros in UTF-8, see [`mapset_in`].
pub fn mapset(text: &str) -> Result<Mapset, Problem> {
    mapset_in(text.as_bytes(), None)
}

/// Reads a file of macros, whose bytes are in `encoding` (None: UTF-8). Only what SEND MAP needs
/// is taken; operands for other devices, for the language of the symbolic map, and the like, are
/// not looked at.
pub fn mapset_in(source: &[u8], encoding: Option<&str>) -> Result<Mapset, Problem> {
    let mut mapset: Option<Mapset> = None;
    let mut ended = false;
    for s in statements(source, encoding)? {
        let line = s.line;
        let wrong = |what: String| Err((what, line));
        if ended {
            if s.verb == "END" {
                continue;
            }
            return wrong("there is only one mapset in a file, which ends at DFHMSD TYPE=FINAL (CASXB0002)".into());
        }
        let is_final = s.operands.iter().any(|(k, v)| k == "TYPE" && v.word() == Some("FINAL"));
        match s.verb.as_str() {
            "DFHMSD" if is_final => {
                // Another label is only a warning of Micro Focus (BMSCH1040W).
                if mapset.is_none() {
                    return wrong("DFHMSD TYPE=FINAL comes before DFHMSD".into());
                }
                ended = true;
            }
            "DFHMSD" => {
                if mapset.is_some() {
                    return wrong("there is only one mapset in a file (BMSCH1013E)".into());
                }
                let Some(name) = s.label.clone() else { return wrong("DFHMSD needs a label, the name of the mapset (BMSCH1021E)".into()) };
                let mut m = Mapset { name, encoding: encoding.map(str::to_string), ctrl: Ctrl::default(), cursloc: false, dsatts: Vec::new(), maps: Vec::new() };
                for (key, v) in &s.operands {
                    match key.as_str() {
                        "CTRL" => m.ctrl = ctrl(v).map_err(|e| (e, line))?,
                        "DSATTS" => m.dsatts = extended(v).map_err(|e| (e, line))?,
                        "CURSLOC" => m.cursloc = v.word() == Some("YES"),
                        "EXTATT" => {
                            if v.word() == Some("YES") {
                                m.dsatts = vec![Extended::Color, Extended::Ps, Extended::Hilight, Extended::Validn];
                            }
                        }
                        "DATA" if v.word() == Some("BLOCK") => {
                            return wrong("not supported: DATA=BLOCK, a symbolic map laid out as the screen".into());
                        }
                        "TERM" | "SUFFIX" => return wrong(format!("not supported: {key}, as maps for other devices are not read")),
                        _ => {}
                    }
                }
                mapset = Some(m);
            }
            "DFHMDI" => {
                let Some(m) = mapset.as_mut() else { return wrong("DFHMDI comes before DFHMSD (BMSCH1073S)".into()) };
                let Some(name) = s.label.clone() else { return wrong("DFHMDI needs a label, the name of the map (BMSCH1037S)".into()) };
                if m.maps.iter().any(|x| x.name == name) {
                    return wrong(format!("the mapset has two maps {name} (BMSCH1043E)"));
                }
                let mut map = Map {
                    name,
                    size: None,
                    line: Place::Number(1),
                    column: Place::Number(1),
                    is_right: false,
                    is_bottom: false,
                    is_first: false,
                    is_last: false,
                    is_header: false,
                    is_trailer: false,
                    ctrl: None,
                    dsatts: m.dsatts.clone(),
                    cursloc: m.cursloc,
                    fields: Vec::new(),
                };
                for (key, v) in &s.operands {
                    match key.as_str() {
                        "SIZE" => match v {
                            Operand::List(l) if l.len() == 2 => match (l[0].number(), l[1].number()) {
                                (Some(a @ 1..=240), Some(b @ 1..=240)) => map.size = Some((a, b)),
                                _ => return wrong("SIZE has lines and columns, each from 1 to 240".into()),
                            },
                            _ => return wrong("SIZE has lines and columns, as SIZE=(24,80)".into()),
                        },
                        "LINE" | "COLUMN" => match v.number() {
                            Some(n @ 1..=240) => *(if key == "LINE" { &mut map.line } else { &mut map.column }) = Place::Number(n),
                            _ if matches!(v.word(), Some("NEXT" | "SAME")) => {
                                *(if key == "LINE" { &mut map.line } else { &mut map.column }) = if v.word() == Some("NEXT") { Place::Next } else { Place::Same };
                            }
                            _ => return wrong(format!("{key} is a number from 1 to 240")),
                        },
                        "JUSTIFY" => {
                            for w in v.words() {
                                match w {
                                    "LEFT" => map.is_right = false,
                                    "RIGHT" => map.is_right = true,
                                    "BOTTOM" => map.is_bottom = true,
                                    "FIRST" => map.is_first = true,
                                    "LAST" => map.is_last = true,
                                    _ => return wrong(format!("JUSTIFY of DFHMDI is LEFT, RIGHT, FIRST, LAST or BOTTOM, not {w}")),
                                }
                            }
                        }
                        "CTRL" => {
                            // Micro Focus keeps that of DFHMSD if both have one (CASXB0049).
                            if m.ctrl == Ctrl::default() {
                                map.ctrl = Some(ctrl(v).map_err(|e| (e, line))?);
                            }
                        }
                        "DSATTS" => map.dsatts = extended(v).map_err(|e| (e, line))?,
                        "CURSLOC" => map.cursloc = v.word() == Some("YES"),
                        "HEADER" => map.is_header = v.word() == Some("YES"),
                        "TRAILER" => map.is_trailer = v.word() == Some("YES"),
                        "DATA" if v.word() == Some("BLOCK") => {
                            return wrong("not supported: DATA=BLOCK, a symbolic map laid out as the screen".into());
                        }
                        "FIELDS" if v.word() == Some("NO") => return wrong("not supported: FIELDS=NO, a map which is only a hole".into()),
                        "TYPE" if v.word() == Some("FINAL") => {}
                        _ => {}
                    }
                }
                if is_final {
                    // Micro Focus ends the mapset at DFHMDI TYPE=FINAL (CASXB0058).
                    m.maps.push(map);
                    ended = true;
                    continue;
                }
                m.maps.push(map);
            }
            "DFHMDF" => {
                let Some(map) = mapset.as_mut().and_then(|m| m.maps.last_mut()) else {
                    return wrong("DFHMDF comes before DFHMDI (BMSCH1072S)".into());
                };
                let field = field(&s, map, encoding).map_err(|e| (e, line))?;
                if let Some(name) = &field.name {
                    if map.fields.iter().any(|f| f.name.as_ref() == Some(name)) {
                        return wrong(format!("the map {} has two fields {name} (BMSCH1047E)", map.name));
                    }
                }
                map.fields.push(field);
            }
            "END" => return wrong("END comes before DFHMSD TYPE=FINAL (CASXB0002)".into()),
            verb => return wrong(format!("{verb} is not one of DFHMSD, DFHMDI, DFHMDF and END (CASXB0003)")),
        }
    }
    match mapset {
        None => Err(("there is no DFHMSD (BMSCH1012S)".into(), 1)),
        Some(_) if !ended => Err(("the mapset does not end with DFHMSD TYPE=FINAL (CASXB0002)".into(), lines_of(source).len())),
        Some(m) if m.maps.is_empty() => Err(("the mapset has no map (BMSCH1096S)".into(), 1)),
        Some(m) => Ok(m),
    }
}

fn ctrl(v: &Operand) -> Result<Ctrl, String> {
    let mut c = Ctrl::default();
    for w in v.words() {
        match w {
            "FREEKB" => c.freekb = true,
            "ALARM" => c.alarm = true,
            "FRSET" => c.frset = true,
            "PRINT" | "L40" | "L64" | "L80" | "HONEOM" => return Err(format!("not supported: CTRL={w}, which is for printers")),
            _ => return Err(format!("CTRL is FREEKB, ALARM, FRSET, PRINT, L40, L64, L80 or HONEOM, not {w}")),
        }
    }
    Ok(c)
}

fn extended(v: &Operand) -> Result<Vec<Extended>, String> {
    let mut all = Vec::new();
    for w in v.words() {
        let Some(&(_, e)) = EXTENDED.iter().find(|x| x.0 == w) else {
            return Err(format!("DSATTS is some of COLOR, HILIGHT, OUTLINE, PS, SOSI, TRANSP and VALIDN, not {w}"));
        };
        all.push(e);
    }
    all.sort();
    all.dedup();
    Ok(all)
}

/// The length of the storage of a picture of display usage: what is not S, V or P.
fn picture_length(picture: &str) -> Option<usize> {
    let b = picture.as_bytes();
    let (mut at, mut n) = (0, 0);
    while at < b.len() {
        let c = b[at].to_ascii_uppercase();
        at += 1;
        let mut times = 1;
        if b.get(at) == Some(&b'(') {
            let end = at + picture[at..].find(')')?;
            times = picture[at + 1..end].parse().ok()?;
            at = end + 1;
        }
        if !matches!(c, b'S' | b'V' | b'P') {
            n += times;
        }
    }
    Some(n)
}

fn field(s: &Statement, map: &Map, encoding: Option<&str>) -> Result<Field, String> {
    let name = s.label.clone();
    let (mut pos, mut length, mut attrb, mut initial, mut occurs) = (None, None, None, None::<Vec<u8>>, 1);
    // Whether INITIAL is a text, rather than the bytes of XINIT.
    let mut is_text = false;
    let (mut right, mut zero) = (None, None);
    let mut pictures = Vec::new();
    for (key, v) in &s.operands {
        match key.as_str() {
            "POS" => {
                pos = Some(match v {
                    Operand::List(l) if l.len() == 2 => match (l[0].number(), l[1].number()) {
                        (Some(a @ 1..), Some(b @ 1..)) => (a - 1, b - 1),
                        _ => return Err("POS=(line,column) counts from 1 (CASXB0006)".into()),
                    },
                    _ => match v.number() {
                        Some(n) => {
                            let Some((_, columns)) = map.size else { return Err(format!("the map {} needs SIZE for POS", map.name)) };
                            (n / columns, n % columns)
                        }
                        None => return Err("POS is a number or (line,column) (CASXB0063)".into()),
                    },
                })
            }
            "LENGTH" => match v.number() {
                Some(n @ 0..=256) => length = Some(n),
                _ => return Err("LENGTH is from 0 to 256 (BMSCH1081S)".into()),
            },
            "ATTRB" => attrb = Some(v.words()),
            "INITIAL" => match v {
                Operand::Quoted(t) => {
                    initial = Some(t.clone());
                    is_text = true;
                }
                _ => return Err("INITIAL is a text in quotes".into()),
            },
            "XINIT" => {
                let hex = match v {
                    Operand::Quoted(t) => ascii_of(t, "in XINIT", encoding)?,
                    _ => v.word().unwrap_or_default().to_string(),
                };
                let bytes: Option<Vec<u8>> =
                    (hex.len() % 2 == 0).then(|| (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok()).collect()).flatten();
                match bytes {
                    Some(b) => {
                        initial = Some(b);
                        is_text = false;
                    }
                    None => return Err("XINIT has an even number of hexadecimal digits (CASXB0009, CASXB0010)".into()),
                }
            }
            "GINIT" => return Err("not supported: GINIT, data of the double-byte character set".into()),
            "OCCURS" => match v.number() {
                Some(n @ 1..) => occurs = n,
                _ => return Err("OCCURS is a number from 1 on".into()),
            },
            "GRPNAME" => {
                return Err("not supported: GRPNAME, as no page found shows the symbolic map of a group (searched dfhp473, dfhp4b00178, dfhp3bn)".into())
            }
            "PICIN" | "PICOUT" => match v {
                Operand::Quoted(t) => pictures.push(ascii_of(t, &format!("in {key}"), encoding)?),
                _ => return Err(format!("{key} is a picture in quotes")),
            },
            "JUSTIFY" => {
                for w in v.words() {
                    match w {
                        "LEFT" | "RIGHT" => right = Some(w == "RIGHT"),
                        "BLANK" | "ZERO" => zero = Some(w == "ZERO"),
                        _ => return Err(format!("JUSTIFY of DFHMDF is LEFT, RIGHT, BLANK or ZERO, not {w}")),
                    }
                }
            }
            "COLOR" | "HILIGHT" | "PS" | "VALIDN" | "OUTLINE" | "SOSI" | "TRANSP" | "CASE" => {}
            _ => {}
        }
    }
    let Some(at) = pos else { return Err("DFHMDF needs POS (CASXB0063)".into()) };
    if let Some((lines, columns)) = map.size {
        if at.0 >= lines || at.1 >= columns {
            return Err(format!("POS is outside the map {}, which has {lines} lines and {columns} columns (CASXB0006)", map.name));
        }
    } else {
        return Err(format!("the map {} needs SIZE, as its fields have POS (dfhp47g)", map.name));
    }
    let lengths: Vec<usize> = pictures.iter().map(|p| picture_length(p).ok_or_else(|| format!("the picture {p} is not right"))).collect::<Result<_, _>>()?;
    let length = match (length, lengths.iter().min()) {
        (Some(n), Some(&p)) if n != p => return Err(format!("the picture has {p} characters, but LENGTH is {n} (BMSCH1075E)")),
        (Some(n), _) => n,
        (None, Some(&p)) => p,
        (None, None) if name.is_some() => return Err("a field with a label needs LENGTH, or a picture (BMSCH1081S)".into()),
        (None, None) => 0,
    };
    if length == 0 && name.is_some() {
        return Err("only a field without a label has LENGTH=0 (dfhp473)".into());
    }
    // Without ATTRB (ASKIP,NORM); with it, UNPROT and NORM unless it says otherwise (dfhp473).
    let (mut attribute, mut is_cursor) = (bits::PROTECTED | bits::NUMERIC, false);
    if let Some(words) = attrb {
        attribute = 0;
        for w in words {
            match w {
                "ASKIP" => attribute |= bits::PROTECTED | bits::NUMERIC,
                "PROT" => attribute |= bits::PROTECTED,
                "UNPROT" => {}
                "NUM" => attribute |= bits::NUMERIC,
                "BRT" => attribute = (attribute & !bits::INTENSITY) | bits::BRIGHT,
                "NORM" => attribute &= !bits::INTENSITY,
                "DRK" => attribute = (attribute & !bits::INTENSITY) | bits::DARK,
                "DET" if attribute & bits::INTENSITY == bits::DARK => return Err("ATTRB cannot have both DET and DRK (dfhp473)".into()),
                "DET" if attribute & bits::INTENSITY == 0 => attribute |= bits::DETECTABLE,
                "DET" => {}
                "IC" => is_cursor = true,
                "FSET" => attribute |= bits::MODIFIED,
                _ => return Err(format!("ATTRB is ASKIP, PROT, UNPROT, NUM, BRT, NORM, DRK, DET, IC or FSET, not {w}")),
            }
        }
    }
    let mut initial = initial.unwrap_or_default();
    // Micro Focus cuts it to LENGTH (BMSCH1083W).
    // A character whose bytes LENGTH cuts is refused: what BMS then puts on the screen is not told. So is, in
    // ISO-2022-JP, an escape sequence which it cuts, and a cut after ESC $ B before the ESC ( B which ends its kanji, as
    // what comes after INITIAL would be read in that set.
    if is_text && initial.len() > length {
        let units = cobaltite_core::util::characters_with(&initial, encoding);
        let cut = |what: String| Err(unsettled_text(decide("UCI002"), &format!("LENGTH={length} {what}; the pages do not say what BMS then does (BMSCH1083W)")));
        if let Some((range, c)) = units.iter().find(|(r, _)| r.start < length && length < r.end) {
            return match is_escape(&initial, range, *c) {
                true => cut(format!("cuts the escape sequence X'{}' of INITIAL", hex(&initial[range.clone()]))),
                false => cut("cuts a character of INITIAL in two".into()),
            };
        }
        let last = units.iter().filter(|(r, c)| r.end <= length && is_escape(&initial, r, *c)).last().map(|(r, _)| &initial[r.clone()]);
        if let Some(escape) = last.filter(|e| *e != ASCII) {
            return cut(format!("cuts INITIAL after the escape sequence X'{}', before the ESC ( B which ends what it begins", hex(escape)));
        }
    }
    initial.truncate(length);
    // LEFT goes with BLANK and RIGHT with ZERO; without JUSTIFY, RIGHT,ZERO with NUM and
    // LEFT,BLANK without it (dfhp473).
    let is_right = right.or(zero).unwrap_or(attribute & bits::NUMERIC != 0 && attribute & bits::PROTECTED == 0);
    let is_zero = zero.unwrap_or(is_right);
    Ok(Field { name, at, length, attribute, is_cursor, initial, is_text, occurs, is_right, is_zero })
}

/// Where a field of a map is in its symbolic map: from the start of the record, the length
/// (2 bytes), the attribute or flag byte, the extended attributes, then the data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Symbolic {
    pub field: usize,
    /// From 0, of OCCURS.
    pub occurrence: usize,
    pub length_at: usize,
    pub attribute_at: usize,
    pub data_at: usize,
}

impl Mapset {
    /// The first field with a text of INITIAL which is not ASCII, if the mapset is in another
    /// encoding than `program`, that of the source of the program which sends it: the bytes of such
    /// a text would not be those which the program has for its characters.
    pub fn text_in_other_encoding(&self, program: Option<&str>) -> Option<(&Map, &Field)> {
        if same_encoding(self.encoding.as_deref(), program) {
            return None;
        }
        // In ISO-2022-JP a character beyond ASCII is bytes of ASCII after an escape sequence.
        let stateful = self.encoding.as_deref().is_some_and(crate::screens::is_iso_2022_jp);
        let beyond = |t: &[u8]| !t.is_ascii() || (stateful && t.contains(&ESC));
        self.maps.iter().flat_map(|m| m.fields.iter().map(move |f| (m, f))).find(|(_, f)| f.is_text && beyond(&f.initial))
    }
}

/// Whether two encodings, as `--encoding` names them (None: UTF-8), are the same: by their names,
/// or by the WHATWG encoding which their labels name, except windows-1252, which Latin-1 is not
/// (`cobaltite_core::util::decode_bytes_with`).
pub fn same_encoding(a: Option<&str>, b: Option<&str>) -> bool {
    let name = |e: Option<&str>| e.map(|e| e.trim().to_ascii_lowercase().replace('_', "-")).filter(|e| !e.is_empty()).unwrap_or_else(|| "utf-8".to_string());
    let (a, b) = (name(a), name(b));
    if a == b {
        return true;
    }
    match (encoding_rs::Encoding::for_label(a.as_bytes()), encoding_rs::Encoding::for_label(b.as_bytes())) {
        (Some(x), Some(y)) => x == y && x != encoding_rs::WINDOWS_1252,
        _ => false,
    }
}

impl Map {
    /// The named fields in the symbolic map, after the prefix of 12 bytes, which Micro Focus
    /// always has (CASXB0035).
    pub fn symbolic(&self) -> (Vec<Symbolic>, usize) {
        let mut at = 12;
        let mut all = Vec::new();
        for (i, f) in self.fields.iter().enumerate().filter(|(_, f)| f.name.is_some()) {
            for occurrence in 0..f.occurs {
                let attribute_at = at + 2;
                let data_at = attribute_at + 1 + self.dsatts.len();
                all.push(Symbolic { field: i, occurrence, length_at: at, attribute_at, data_at });
                at = data_at + f.length;
            }
        }
        (all, at)
    }
}

/// The buffer of a 3270: a character or an attribute in each place.
#[derive(Clone, Debug)]
pub struct Screen {
    pub lines: usize,
    pub columns: usize,
    /// The characters; 0 is null.
    pub data: Vec<u8>,
    /// Where the fields begin: the six bits of the attribute byte.
    pub attributes: Vec<Option<u8>>,
    pub cursor: usize,
}

impl Screen {
    /// Erased: no fields, all null.
    pub fn new(lines: usize, columns: usize) -> Screen {
        Screen { lines, columns, data: vec![0; lines * columns], attributes: vec![None; lines * columns], cursor: 0 }
    }

    /// The attribute of the field which a place is in, if there are fields.
    pub fn attribute_of(&self, at: usize) -> Option<u8> {
        let n = self.data.len();
        (0..n).map(|back| (at + n - back) % n).find_map(|i| self.attributes[i])
    }

    /// ERASEAUP: the unprotected fields become null.
    pub fn erase_unprotected(&mut self) {
        for i in 0..self.data.len() {
            if self.attributes[i].is_none() && self.attribute_of(i).is_some_and(|a| a & bits::PROTECTED == 0) {
                self.data[i] = 0;
            }
        }
    }

    /// FRSET: the modified data tags are off.
    pub fn reset_modified(&mut self) {
        for a in self.attributes.iter_mut().flatten() {
            *a &= !bits::MODIFIED;
        }
    }

    /// The lines which have something to show, as the operator sees them: with numbers from
    /// 1 on, attribute bytes, nulls and fields with DRK as blanks. The bytes are characters of
    /// `encoding`, that of the source of the program (None: UTF-8): a character of more than one
    /// byte, all of them shown, is itself, with blanks after it for its bytes beyond two (the
    /// columns of a wide character); bytes which are no character are blanks, also those of a character which goes on
    /// from the end of a line to the next, and the escape sequences of ISO-2022-JP, which take their three places.
    pub fn shown(&self, encoding: Option<&str>) -> Vec<String> {
        let n = self.data.len();
        let visible = |i: usize| {
            let hidden = self.attributes[i].is_some() || self.attribute_of(i).is_some_and(|a| a & bits::INTENSITY == bits::DARK);
            !hidden && self.data[i] != 0
        };
        // What each place shows: a character, nothing (the second column of a wide character) or a blank.
        let mut cells: Vec<Option<char>> = vec![Some(' '); n];
        for (at, len, c) in self.characters(encoding) {
            let in_one_line = at + len <= n && at % self.columns + len <= self.columns;
            match c {
                Some(c) if in_one_line && len == 1 && (c.is_ascii_graphic() || !c.is_ascii() && !c.is_control()) && visible(at) => cells[at] = Some(c),
                Some(c) if in_one_line && len > 1 && !c.is_control() && (at..at + len).all(visible) => {
                    cells[at] = Some(c);
                    cells[at + 1] = None;
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for line in 0..self.lines {
            let text: String = cells[line * self.columns..(line + 1) * self.columns].iter().flatten().collect();
            let text = text.trim_end();
            if !text.is_empty() {
                out.push(format!("{:02}|{text}", line + 1));
            }
        }
        out
    }

    /// The characters of the buffer, in `encoding`: where each begins, its bytes and the character (None: bytes which
    /// are no character, or an escape sequence of ISO-2022-JP). Each field, from its attribute byte to the next, is
    /// read by itself, as the program has the text of its data, and so from ASCII on in ISO-2022-JP, whose escape
    /// sequences choose the set in which the bytes after them are read (WHATWG Encoding Standard 12.2.1
    /// "ISO-2022-JP decoder"): ESC $ B at the end of one line is read with the kanji on the next. A field which goes on
    /// from the end of the buffer goes on at its start; without fields the buffer is read from its start.
    fn characters(&self, encoding: Option<&str>) -> Vec<(usize, usize, Option<char>)> {
        let n = self.data.len();
        let starts: Vec<usize> = (0..n).filter(|&i| self.attributes[i].is_some()).collect();
        let fields: Vec<(usize, usize)> = match starts.first() {
            None => vec![(0, n)],
            Some(&first) => starts.iter().enumerate().map(|(k, &s)| (s, starts.get(k + 1).copied().unwrap_or(first + n) - s)).collect(),
        };
        let stateful = encoding.is_some_and(crate::screens::is_iso_2022_jp);
        let mut all = Vec::new();
        for (start, len) in fields {
            let bytes: Vec<u8> = (start..start + len).map(|i| self.data[i % n]).collect();
            let units = match bytes.is_ascii() && !stateful {
                true => (0..bytes.len()).map(|k| (k..k + 1, Some(bytes[k] as char))).collect(),
                false => cobaltite_core::util::characters_with(&bytes, encoding),
            };
            all.extend(units.into_iter().map(|(r, c)| ((start + r.start) % n, r.len(), c)));
        }
        all
    }
}

/// A map on a page of a logical message of ACCUM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    /// Its first line and column, from 0, and its size.
    pub line: usize,
    pub column: usize,
    pub lines: usize,
    pub columns: usize,
    pub is_right: bool,
    pub is_header: bool,
    pub is_trailer: bool,
    /// A header which was placed in overflow processing.
    pub in_overflow: bool,
}

/// Where a map goes on a page of ACCUM (dfhp332).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    At(usize, usize),
    /// It goes onto a new page: it does not fit, or JUSTIFY=FIRST, or LINE above the last map.
    NewPage,
    /// Wider than the page, INVMPSZ.
    TooWide,
}

/// The page which a logical message of ACCUM is building.
#[derive(Clone, Debug)]
pub struct Page {
    pub screen: Screen,
    /// The places which the maps wrote: only they go to the terminal.
    pub written: Vec<bool>,
    pub maps: Vec<Placed>,
    /// The lines above the last map placed are not available (dfhp332).
    floor: usize,
    last_used: Option<usize>,
    /// Of each line, how many columns from the left and from the right are not available.
    left_used: Vec<usize>,
    right_used: Vec<usize>,
}

impl Page {
    pub fn new(lines: usize, columns: usize) -> Page {
        Page {
            screen: Screen::new(lines, columns),
            written: vec![false; lines * columns],
            maps: Vec::new(),
            floor: 0,
            last_used: None,
            left_used: vec![0; lines],
            right_used: vec![0; lines],
        }
    }

    /// Where a map of this size goes, by the rules of dfhp332, with `reserved` lines at the
    /// bottom kept for the largest trailer.
    pub fn place(&self, map: &Map, (lines, columns): (usize, usize), reserved: usize) -> Fit {
        let (page_lines, page_columns) = (self.screen.lines, self.screen.columns);
        if columns > page_columns {
            return Fit::TooWide;
        }
        let bottom = page_lines.saturating_sub(reserved);
        let last = self.maps.last();
        let only_headers = self.maps.iter().all(|m| m.in_overflow);
        let is_last = map.is_last || map.is_bottom;
        let mut line = if map.is_first && !only_headers {
            return Fit::NewPage;
        } else if is_last {
            match bottom.checked_sub(lines) {
                Some(l) => l,
                None => return Fit::NewPage,
            }
        } else {
            match map.line {
                Place::Number(n) if last.is_some_and(|l| n - 1 < l.line) => return Fit::NewPage,
                Place::Number(n) => n - 1,
                Place::Next => self.last_used.map_or(0, |u| u + 1),
                Place::Same => last.map_or(0, |l| l.line),
            }
        };
        // SAME: that of the last map with the same JUSTIFY which is no header or trailer.
        let same = self.maps.iter().rev().find(|m| m.is_right == map.is_right && !m.is_header && !m.is_trailer);
        loop {
            if line < self.floor || line + lines > bottom {
                return Fit::NewPage;
            }
            // COLUMN is the left edge from the left, or with RIGHT the right edge from the right.
            let from_edge = match map.column {
                Place::Number(n) => Some(n - 1),
                Place::Next if map.is_right => Some(self.right_used[line]),
                Place::Next => Some(self.left_used[line]),
                Place::Same => Some(same.map_or(0, |m| if m.is_right { page_columns - m.column - m.columns } else { m.column })),
            };
            let column = from_edge.and_then(|e| if map.is_right { page_columns.checked_sub(e + columns) } else { Some(e).filter(|e| e + columns <= page_columns) });
            if let Some(column) = column {
                let free = (line..line + lines).all(|l| column >= self.left_used[l] && column + columns + self.right_used[l] <= page_columns);
                if free {
                    return Fit::At(line, column);
                }
            }
            if is_last {
                return Fit::NewPage;
            }
            line += 1;
        }
    }

    /// Takes the room of a map placed there (dfhp332): the lines above it, and the columns from
    /// its far edge to the edge of the page it is justified to, down to the last line used.
    pub fn take(&mut self, placed: Placed) {
        self.floor = placed.line;
        let last = self.last_used.map_or(placed.line + placed.lines - 1, |u| u.max(placed.line + placed.lines - 1));
        self.last_used = Some(last);
        let page_columns = self.screen.columns;
        for l in placed.line..=last {
            if placed.is_right {
                self.right_used[l] = self.right_used[l].max(page_columns - placed.column);
            } else {
                self.left_used[l] = self.left_used[l].max(placed.column + placed.columns);
            }
        }
        self.maps.push(placed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines which end in `~` are continued: the mark goes into column 72.
    pub fn columns(text: &str) -> String {
        text.lines().map(|l| match l.strip_suffix('~') { Some(l) => format!("{l:<71}X\n"), None => format!("{l}\n") }).collect()
    }

    fn set() -> String {
        columns(
            "\
* A comment, as dfhp3cf has them
S        DFHMSD TYPE=&&SYSPARM,MODE=INOUT,LANG=COBOL,TIOAPFX=YES,~
               CTRL=(FREEKB,FRSET)
M1       DFHMDI SIZE=(24,80),LINE=1,COLUMN=1
         DFHMDF POS=(1,1),LENGTH=5,INITIAL='Name:',ATTRB=(ASKIP,BRT)
NAME     DFHMDF POS=(1,7),LENGTH=5,ATTRB=(UNPROT,IC)
         DFHMDF POS=(1,13),LENGTH=0
TOWN     dfhmdf pos=(2,7),length=5,initial='it''s'
         DFHMDF POS=(3,1),LENGTH=30,INITIAL='a text which goes on in th~
               e next line'
* Another label at the end is only a warning (BMSCH1040W)
X        DFHMSD TYPE=FINAL
         END",
        )
    }

    #[test]
    fn macros() {
        let m = mapset(&set()).unwrap();
        assert_eq!(m.name, "S");
        assert_eq!(m.ctrl, Ctrl { freekb: true, alarm: false, frset: true });
        let map = &m.maps[0];
        assert_eq!((map.name.as_str(), map.size, map.fields.len()), ("M1", Some((24, 80)), 5));
        let f = &map.fields;
        assert_eq!((f[0].name.as_deref(), f[0].at, f[0].attribute, f[0].initial.as_slice()), (None, (0, 0), 0x38, &b"Name:"[..]));
        assert_eq!((f[1].name.as_deref(), f[1].attribute, f[1].is_cursor), (Some("NAME"), 0, true));
        // Lower case outside quotes is upper case (CASXB0032); doubled quotes are one (dfhp3cf).
        assert_eq!((f[3].name.as_deref(), f[3].attribute, f[3].initial.as_slice()), (Some("TOWN"), 0x30, &b"it's"[..]));
        assert_eq!(f[4].initial, b"a text which goes on in the next line"[..30].to_vec());
        // The prefix of 12 bytes, then length, attribute and data of each named field.
        let (symbolic, size) = map.symbolic();
        assert_eq!(symbolic[1], Symbolic { field: 3, occurrence: 0, length_at: 20, attribute_at: 22, data_at: 23 });
        assert_eq!(size, 28);
    }

    #[test]
    fn what_is_wrong() {
        let wrong = |text: &str, expected: &str| {
            let e = mapset(text).unwrap_err();
            assert!(e.0.contains(expected), "{e:?}");
        };
        wrong("M1       DFHMDI SIZE=(24,80)\n", "DFHMDI comes before DFHMSD");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(24,80)\n", "does not end with DFHMSD TYPE=FINAL");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI\nA        DFHMDF POS=(1,1),LENGTH=2\nS        DFHMSD TYPE=FINAL\n", "needs SIZE");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,8)\nA        DFHMDF POS=(1,1)\nS        DFHMSD TYPE=FINAL\n", "needs LENGTH");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,8)\nA        DFHMDF POS=(3,1),LENGTH=1\nS        DFHMSD TYPE=FINAL\n", "outside the map");
        wrong("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,8)\nA        DFHMDF POS=(1,1),LENGTH=1,GRPNAME=G\nS        DFHMSD TYPE=FINAL\n", "GRPNAME");
        wrong("S        DFHMSD TYPE=MAP\n         COPY X\nS        DFHMSD TYPE=FINAL\n", "COPY is not one of");
    }

    #[test]
    fn what_micro_focus_also_takes() {
        // Blank lines (CASXB0033), PRINT and TITLE (CASXB0003), a continuation in column 7
        // (CASXB0027), CTRL on both macros, of which that of DFHMDI is ignored (CASXB0049),
        // INITIAL cut to LENGTH (BMSCH1083W), and TYPE=FINAL on DFHMDI (CASXB0058).
        let text = "S        DFHMSD TYPE=MAP,CTRL=ALARM\n\n         PRINT NOGEN\n         TITLE 'maps'\n\
            M1       DFHMDI SIZE=(2,8),CTRL=FREEKB,JUSTIFY=(RIGHT,BOTTOM),COLUMN=2\n\
            A        DFHMDF POS=(1,1),LENGTH=3,INITIAL='abcdef',~\n      ATTRB=PROT\n\
            B        DFHMDF POS=(2,1),LENGTH=1,XINIT=41,OCCURS=2\n\
            M2       DFHMDI SIZE=(1,4),TYPE=FINAL\n";
        let m = mapset(&columns(text)).unwrap();
        assert_eq!((m.ctrl.alarm, m.maps.len()), (true, 2));
        let map = &m.maps[0];
        assert_eq!((map.ctrl, map.is_right, map.is_bottom, map.column), (None, true, true, Place::Number(2)));
        assert_eq!((map.fields[0].initial.as_slice(), map.fields[0].attribute), (&b"abc"[..], bits::PROTECTED));
        assert_eq!((map.fields[1].initial.as_slice(), map.fields[1].occurs), (&b"A"[..], 2));
        // Each of OCCURS has its own length, attribute byte and data (dfhp3bo).
        let (symbolic, size) = map.symbolic();
        assert_eq!(symbolic.iter().map(|s| (s.field, s.occurrence, s.data_at)).collect::<Vec<_>>(), [(0, 0, 15), (1, 0, 21), (1, 1, 25)]);
        assert_eq!(size, 26);
        // The extended attributes of DSATTS after the attribute byte, in the order C, P, H
        // (GUID-F62B3657), whichever order DSATTS has them in.
        let text = "S        DFHMSD TYPE=DSECT,DSATTS=(HILIGHT,COLOR,PS)\nM1       DFHMDI SIZE=(1,8)\nA        DFHMDF POS=(1,1),LENGTH=2\nS        DFHMSD TYPE=FINAL\n";
        let m = mapset(text).unwrap();
        assert_eq!(m.dsatts, [Extended::Color, Extended::Ps, Extended::Hilight]);
        assert_eq!((m.maps[0].symbolic().0[0].data_at, m.maps[0].symbolic().1), (18, 20));
    }

    #[test]
    fn placement_on_a_page_of_accum() {
        let text = "S        DFHMSD TYPE=MAP\nA        DFHMDI SIZE=(2,10)\nB        DFHMDI SIZE=(1,10),COLUMN=NEXT\n\
            C        DFHMDI SIZE=(1,5),JUSTIFY=RIGHT\nN        DFHMDI SIZE=(1,4),LINE=NEXT\nT        DFHMDI SIZE=(2,80),JUSTIFY=LAST,TRAILER=YES\n\
            F        DFHMDI SIZE=(1,4),JUSTIFY=FIRST\nW        DFHMDI SIZE=(1,81)\nS        DFHMSD TYPE=FINAL\n";
        let m = mapset(text).unwrap();
        let map = |name: &str| m.maps.iter().find(|x| x.name == name).unwrap();
        let mut page = Page::new(24, 80);
        let put = |page: &mut Page, name: &str, at: (usize, usize)| {
            let x = map(name);
            let (lines, columns) = x.size.unwrap();
            assert_eq!(page.place(x, (lines, columns), 0), Fit::At(at.0, at.1), "{name}");
            page.take(Placed { line: at.0, column: at.1, lines, columns, is_right: x.is_right, is_header: x.is_header, is_trailer: x.is_trailer, in_overflow: false });
        };
        // JUSTIFY=FIRST on an empty page goes there; wider than the page is INVMPSZ.
        assert_eq!(page.place(map("F"), (1, 4), 0), Fit::At(0, 0));
        assert_eq!(page.place(map("W"), (1, 81), 0), Fit::TooWide);
        // COLUMN=NEXT: the first column which is not used on its line; RIGHT counts from the
        // right edge; LINE=1 again moves down past the map on it (dfhp332).
        put(&mut page, "A", (0, 0));
        put(&mut page, "B", (0, 10));
        put(&mut page, "C", (0, 75));
        put(&mut page, "A", (2, 0));
        // LINE=NEXT: the first line below all maps.
        put(&mut page, "N", (4, 0));
        // JUSTIFY=LAST: as low as it fits; with lines kept for a trailer, higher.
        assert_eq!(page.place(map("T"), (2, 80), 0), Fit::At(22, 0));
        assert_eq!(page.place(map("T"), (2, 80), 3), Fit::At(19, 0));
        // JUSTIFY=FIRST on a page with maps, and a map which does not fit above the lines kept,
        // go to a new page.
        assert_eq!(page.place(map("F"), (1, 4), 0), Fit::NewPage);
        assert_eq!(page.place(map("A"), (2, 10), 19), Fit::NewPage);
    }

    #[test]
    fn attribute_bytes() {
        // ASKIP is the character 0 and UNPROT the blank, as the constants of DFHBMSCA.
        assert_eq!((attribute_byte(0x30), attribute_byte(0), attribute_byte(0x20)), (b'0', b' ', b'-'));
        assert_eq!(attribute_bits(b'Y'), Some(0x28));
        assert_eq!(attribute_bits(0), None);
    }

    /// The bytes of a file of macros in Shift_JIS or EUC-JP: a text in quotes keeps the bytes of the file, also
    /// across a continuation in column 16 (dfhp3cf, "Writing BMS macros"), and also of 表, whose second byte is
    /// X'5C' in Shift_JIS.
    #[test]
    fn macros_in_shift_jis_and_euc_jp_dfhp3cf() {
        for encoding in ["Shift_JIS", "EUC-JP"] {
            let enc = |t: &str| cobaltite_core::util::encode_with(t, Some(encoding)).unwrap();
            let text = "S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,40)\nA        DFHMDF POS=(1,1),LENGTH=8,INITIAL='日本表示'\n";
            // 45 bytes up to the quote, then 13 characters of 2 bytes to column 71, a mark in 72.
            let first = format!("B        DFHMDF POS=(2,1),LENGTH=30,INITIAL='{}", "日".repeat(13));
            let source = [enc(text), enc(&first), b"X\n".to_vec(), enc("               本本'\nS        DFHMSD TYPE=FINAL\n")].concat();
            let m = mapset_in(&source, Some(encoding)).unwrap();
            assert_eq!(m.encoding.as_deref(), Some(encoding));
            let f = &m.maps[0].fields;
            assert_eq!((f[0].initial.clone(), f[0].is_text), (enc("日本表示"), true), "{encoding}");
            assert_eq!(f[1].initial, enc(&format!("{}本本", "日".repeat(13))), "{encoding}");
            // XINIT is bytes, whatever the encoding.
            let xinit = enc("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(1,8)\nA        DFHMDF POS=(1,1),LENGTH=2,XINIT=81FD\nS        DFHMSD TYPE=FINAL\n");
            let m = mapset_in(&xinit, Some(encoding)).unwrap();
            assert_eq!((m.maps[0].fields[0].initial.as_slice(), m.maps[0].fields[0].is_text), (&[0x81, 0xFD][..], false));
        }
    }

    /// What the bytes of a file of macros cannot be: bytes which are no character of the encoding, named, never
    /// read as U+FFFD; a character in both columns 71 and 72, where column 72 would continue the line (dfhp3cf);
    /// LENGTH which cuts a character of INITIAL (BMSCH1083W cuts INITIAL to LENGTH, not a character); and bytes
    /// which are not ASCII outside quotes.
    #[test]
    fn what_the_bytes_of_macros_cannot_be_dfhp3cf_bmsch1083w() {
        let head = "S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,40)\n";
        let tail = "S        DFHMSD TYPE=FINAL\n";
        for (encoding, bad) in [("Shift_JIS", [0x81, 0xFD]), ("EUC-JP", [0x8E, 0xFF])] {
            let enc = |t: &str| cobaltite_core::util::encode_with(t, Some(encoding)).unwrap();
            let wrong = |source: Vec<u8>, expected: &str| {
                let e = mapset_in(&source, Some(encoding)).unwrap_err();
                assert!(e.0.contains(expected), "{encoding}: {e:?}");
                e.1
            };
            let source = [enc(head), b"A        DFHMDF POS=(1,1),LENGTH=4,INITIAL='".to_vec(), bad.to_vec(), enc("'\n"), enc(tail)].concat();
            let hex = format!("{:02X}{:02X}", bad[0], bad[1]);
            assert_eq!(wrong(source, &format!("bytes X'{hex}' at offset 44 are no character of {encoding}")), 3);
            // One byte more before the 13 characters: the last is in columns 71 and 72.
            let line = format!("A        DFHMDF POS=(1,1),LENGTH=30,INITIAL='a{}", "日".repeat(13));
            let source = [enc(head), enc(&line), b"\n".to_vec(), enc(tail)].concat();
            let both = format!("X'{}'", enc("日").iter().map(|b| format!("{b:02X}")).collect::<String>());
            assert_eq!(wrong(source, &format!("the character {both} is in columns 71 and 72")), 3);
            let source = enc(&format!("{head}A        DFHMDF POS=(1,1),LENGTH=3,INITIAL='日本'\n{tail}"));
            wrong(source, "LENGTH=3 cuts a character of INITIAL in two");
            let source = enc(&format!("{head}日本     DFHMDF POS=(1,1),LENGTH=3\n{tail}"));
            wrong(source, "outside quotes are not ASCII");
        }
    }

    /// INITIAL of a mapset in ISO-2022-JP cut by LENGTH (BMSCH1083W cuts INITIAL to LENGTH, not a character, UCI002):
    /// 日本 is ESC $ B, F| and K\, ESC ( B (WHATWG Encoding Standard 12.2.1 "ISO-2022-JP decoder": the two bytes after
    /// ESC $ B are one kanji, not two characters of ASCII). LENGTH=4 cuts 日 in two and is refused; LENGTH=1 and 8 cut
    /// an escape sequence, named as such; LENGTH=3, 5 and 7 cut after ESC $ B and before the ESC ( B which ends it, so
    /// that what follows INITIAL would be read in JIS X 0208; LENGTH=10 takes all of it.
    #[test]
    fn initial_in_iso_2022_jp_cut_by_length_bmsch1083w_whatwg_12_2_1() {
        let iso = |t: &str| cobaltite_core::util::encode_with(t, Some("ISO-2022-JP")).unwrap();
        assert_eq!(iso("日本"), b"\x1B$BF|K\\\x1B(B");
        let source = |length: usize| iso(&format!("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,40)\nA        DFHMDF POS=(1,1),LENGTH={length},INITIAL='日本'\nS        DFHMSD TYPE=FINAL\n"));
        let refused = |length: usize, what: &str| {
            let e = mapset_in(&source(length), Some("ISO-2022-JP")).unwrap_err();
            assert!(e.0.contains(&format!("LENGTH={length} {what}; the pages do not say")) && e.0.contains(" (UCI002 unspecified.cics."), "{length}: {e:?}");
            assert_eq!(e.1, 3);
        };
        refused(4, "cuts a character of INITIAL in two");
        refused(1, "cuts the escape sequence X'1B2442' of INITIAL");
        refused(8, "cuts the escape sequence X'1B2842' of INITIAL");
        for length in [3, 5, 7] {
            refused(length, "cuts INITIAL after the escape sequence X'1B2442', before the ESC ( B which ends what it begins");
        }
        let m = mapset_in(&source(10), Some("ISO-2022-JP")).unwrap();
        assert_eq!((m.maps[0].fields[0].initial.clone(), m.maps[0].fields[0].is_text), (iso("日本"), true));
    }

    /// Column 72 of a mapset in ISO-2022-JP, whose bytes are all those of ASCII (WHATWG Encoding Standard 12.2.1), where
    /// a mark continues the line (dfhp3cf, dfhp473): an escape sequence in column 72 (ESC ( B in columns 72 to 74, or
    /// 70 to 72), a kanji in columns 71 and 72, and columns 1 to 71 which end after ESC $ B (a kanji in columns 72 and
    /// 73) are refused (UCI001), as it is not known whether column 72 continues the line.
    #[test]
    fn column_72_in_iso_2022_jp_dfhp3cf_whatwg_12_2_1() {
        let iso = |t: &str| cobaltite_core::util::encode_with(t, Some("ISO-2022-JP")).unwrap();
        let head = "S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,80)\n";
        let refused = |start: &str, kanji: usize, at: usize, what: &str| {
            let line = iso(&format!("A        DFHMDF POS=(1,1),LENGTH=40,INITIAL='{start}{}'", "日".repeat(kanji)));
            assert_eq!(line[at], 0x1B, "{start} {kanji}: {line:?}");
            let source = [iso(head), line, b"\nS        DFHMSD TYPE=FINAL\n".to_vec()].concat();
            let e = mapset_in(&source, Some("ISO-2022-JP")).unwrap_err();
            assert!(e.0.contains(&format!("{what}, so it is not known whether column 72 continues the line")) && e.0.contains(" (UCI001 unspecified.cics."), "{e:?}");
            assert_eq!(e.1, 3);
        };
        // ESC ( B after 11 kanji: columns 72 to 74; after 10: 70 to 72.
        refused("a", 11, 71, "the escape sequence X'1B2842' is in column 72");
        refused("a", 10, 69, "the escape sequence X'1B2842' is in column 72");
        refused("ab", 11, 72, "the character X'467C' is in columns 71 and 72");
        refused("a", 12, 73, "columns 1 to 71 end after the escape sequence X'1B2442', not after ESC ( B");
    }

    /// The bytes of a kanji of ISO-2022-JP are bytes of ASCII (WHATWG Encoding Standard 12.2.1): 挨 is ESC $ B 0' and 穐
    /// 0, (JIS X 0208 0x3027 and 0x302C), whose quote and comma neither end INITIAL nor separate operands; a kanji
    /// outside quotes and in XINIT is refused as no character of ASCII, which they are (dfhp473), naming it.
    #[test]
    fn kanji_bytes_of_ascii_in_iso_2022_jp_dfhp473_whatwg_12_2_1() {
        let iso = |t: &str| cobaltite_core::util::encode_with(t, Some("ISO-2022-JP")).unwrap();
        assert_eq!(iso("挨穐"), b"\x1B$B0'0,\x1B(B");
        let mapset = |line: &str| iso(&format!("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,40)\n{line}\nS        DFHMSD TYPE=FINAL\n"));
        let m = mapset_in(&mapset("A        DFHMDF POS=(1,1),LENGTH=10,INITIAL='挨穐',ATTRB=PROT"), Some("ISO-2022-JP")).unwrap();
        let f = &m.maps[0].fields[0];
        assert_eq!((f.initial.clone(), f.attribute & bits::PROTECTED != 0), (iso("挨穐"), true));
        let e = mapset_in(&mapset("日本     DFHMDF POS=(1,1),LENGTH=3"), Some("ISO-2022-JP")).unwrap_err();
        assert!(e.0.contains("the characters 日本 (bytes X'1B2442467C4B5C1B2842') outside quotes are not ASCII"), "{e:?}");
        let e = mapset_in(&mapset("A        DFHMDF POS=(1,1),LENGTH=3,XINIT='日'"), Some("ISO-2022-JP")).unwrap_err();
        assert!(e.0.contains("the characters 日 (bytes X'1B2442467C1B2842') in XINIT are not ASCII"), "{e:?}");
    }

    /// The screen of a program in ISO-2022-JP shows its kanji, bytes of ASCII after ESC $ B (WHATWG Encoding Standard
    /// 12.2.1), as kanji, not as letters, and its escape sequences as blanks: also the kanji on line 2 after ESC $ B
    /// at the end of line 1 of the field. Each field is read from ASCII on, as the program has its text: AB of the
    /// field after one cut after 日 are letters, not a kanji.
    #[test]
    fn screen_shown_in_iso_2022_jp_whatwg_12_2_1() {
        let iso = |t: &str| cobaltite_core::util::encode_with(t, Some("ISO-2022-JP")).unwrap();
        let put = |s: &mut Screen, at: usize, bytes: &[u8]| {
            s.attributes[at] = Some(0);
            s.data[at + 1..at + 1 + bytes.len()].copy_from_slice(bytes);
        };
        let mut s = Screen::new(2, 10);
        put(&mut s, 0, &iso("ABCDEF日本"));
        assert_eq!(s.shown(Some("ISO-2022-JP")), ["01| ABCDEF", "02|日本"]);
        let mut s = Screen::new(1, 20);
        put(&mut s, 0, &iso("日本"));
        put(&mut s, 11, b"AB");
        assert_eq!(s.shown(Some("ISO-2022-JP")), ["01|    日本    AB"]);
        let mut s = Screen::new(1, 20);
        put(&mut s, 0, &iso("日本")[..5]);
        put(&mut s, 6, b"AB");
        assert_eq!(s.shown(Some("ISO-2022-JP")), ["01|    日 AB"]);
        // Read as plain ASCII, as other encodings have it, the same bytes are letters.
        assert_eq!(s.shown(Some("Shift_JIS")), ["01|  $BF| AB"]);
    }

    /// A character which goes on from the end of a line to the next is shown as blanks: ア of Shift_JIS, X'8341', whose
    /// second byte is the letter A, is not A on line 2.
    #[test]
    fn screen_shown_character_across_lines_dfhp3cf() {
        let mut s = Screen::new(2, 10);
        s.attributes[0] = Some(0);
        s.data[1..12].copy_from_slice(b"ABCDEFGH\x83\x41Z");
        assert_eq!(s.shown(Some("Shift_JIS")), ["01| ABCDEFGH", "02| Z"]);
    }

    /// A mapset in ISO-2022-JP whose INITIAL has kanji, bytes of ASCII after ESC $ B, is in another encoding than a
    /// program in Shift_JIS (dfhp3cf): its bytes would not be those of the program. Without kanji it is not.
    #[test]
    fn initial_in_iso_2022_jp_for_a_program_in_shift_jis_dfhp3cf() {
        let iso = |t: &str| cobaltite_core::util::encode_with(t, Some("ISO-2022-JP")).unwrap();
        let mapset = |text: &str| iso(&format!("S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,40)\nA        DFHMDF POS=(1,1),LENGTH=10,INITIAL='{text}'\nS        DFHMSD TYPE=FINAL\n"));
        let m = mapset_in(&mapset("日本"), Some("ISO-2022-JP")).unwrap();
        assert!(m.text_in_other_encoding(Some("Shift_JIS")).is_some());
        assert!(m.text_in_other_encoding(Some("ISO-2022-JP")).is_none());
        let m = mapset_in(&mapset("abc"), Some("ISO-2022-JP")).unwrap();
        assert!(m.text_in_other_encoding(Some("Shift_JIS")).is_none());
    }
}
