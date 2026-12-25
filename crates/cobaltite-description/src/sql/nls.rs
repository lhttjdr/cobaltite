//! The character set of the client of Oracle, in which Pro*COBOL takes and gives the text of host
//! variables: that of NLS_LANG for PIC X, and that of NLS_NCHAR, or else of NLS_LANG, for PIC N
//! (Pro*COBOL Programmer's Guide 12.2, 4.9 and 4.9.7, 4-31 to 4-34). Without NLS_LANG it is
//! AMERICAN_AMERICA.US7ASCII (Database Globalization Support Guide 19 and 23, "Choosing a Locale
//! with the NLS_LANG Environment Variable").
//!
//! JA16SJIS and JA16EUC are Shift-JIS and EUC of Japanese; JA16SJISTILDE and JA16EUCTILDE are
//! "the same ... except for the way that the wave dash and the tilde are mapped to and from
//! Unicode" (Globalization Support Guide 23, Table A-4). The guides do not give the mappings, so
//! they are those of Oracle AI Database 26ai Free 23.26.4.0.0 (gvenzl/oracle-free:23-slim), taken
//! by UTL_I18N for every code of the sets and every character of the BMP, and checked for some
//! through SQL*Plus with NLS_LANG:
//!
//! - JA16SJISTILDE takes bytes as Shift_JIS of the Encoding Standard (that of Windows: the NEC
//!   and IBM extensions, X'8160' U+FF5E, X'8161' U+2225, X'817C' U+FF0D, X'8191' U+FFE0, X'8192'
//!   U+FFE1, X'81CA' U+FFE2, the user-defined X'F040' to X'F9FC' U+E000 to U+E757); JA16SJIS
//!   the same, but X'8160' is U+301C.
//! - JA16EUC has JIS X 0208 with X'A1C1' U+301C, X'A1C2' U+2016 and X'A1DD' U+2212 (U+FF5E in
//!   JA16EUCTILDE), half-width katakana after X'8E', and JIS X 0212 after X'8F', but not the
//!   rows of NEC (X'AD') and IBM (X'F9' to X'FC').
//! - Bytes which are no character are U+FFFD: a lone byte (and a first byte of a row which has
//!   none, of Shift-JIS) for itself, two bytes of a code which has none for both.
//! - A first byte of Shift-JIS before a byte which cannot follow it is U+FFFD with that byte, and
//!   at the end of the text it is dropped, as Oracle converts them, measured through OCI for
//!   every first byte (`sjis_lead_without_trail`, T0335). Before blanks at the end it is U+FFFD
//!   with the first blank where the blanks go (CHARF, VARCHAR, LONG; Cobaltite takes them away
//!   from the bytes first where they do not, T0342, T0453). Refused alone, and before blanks
//!   which are not known to go.
//! - Refused: X'EAA5' to X'EAFC' of Shift-JIS, which are no character, but for some of which
//!   Oracle gives characters which are no mapping, and the characters which it puts as those
//!   ([`GARBLED_SJIS`]); and bytes of EUC which are not one code (a first byte at the end, or
//!   before a byte which cannot follow it), which were not measured.
//! - A character goes to its code, and some more to that of a character like them, such as
//!   U+00A5 and U+301C to X'5C' and X'8160' of JA16SJISTILDE, and U+00C0 to X'41' (the tables
//!   [`ONE_WAY_SJIS`] and so on); any other to the replacement character, X'8148' and X'A1A9'.

use std::collections::HashMap;
use std::sync::OnceLock;

use cobaltite_runtime::sql::Codes;
use encoding_rs::{EUC_JP, SHIFT_JIS};

/// A character set of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Charset {
    UsAscii,
    /// AL32UTF8: UTF-8.
    Al32Utf8,
    /// UTF8: UTF-8 with the characters beyond U+FFFF as surrogates (CESU-8), which are refused.
    Utf8,
    /// JA16SJIS, and JA16SJISTILDE with `tilde`.
    ShiftJis { tilde: bool },
    /// JA16EUC, and JA16EUCTILDE with `tilde`.
    Euc { tilde: bool },
    /// AL16UTF16, which only NLS_NCHAR can have (4-33).
    Al16Utf16,
}

/// Where Oracle Free 23.26.4 shows the mappings of the Japanese sets: see the module.
pub(crate) const ORACLE_FREE: &str = "Oracle AI Database 26ai Free 23.26.4.0.0";

const REPLACEMENT_SJIS: &[u8] = b"\x81\x48";
const REPLACEMENT_EUC: &[u8] = b"\xA1\xA9";

/// The characters which Oracle Free 23.26.4 puts as the code of another one, with that code: for
/// JA16SJIS and JA16SJISTILDE beyond the Shift_JIS of the Encoding Standard, and for JA16EUC and
/// JA16EUCTILDE beyond the codes of their characters (U+301C is that of X'8160' and X'A1C1' of
/// JA16SJIS and JA16EUC).
const ONE_WAY_SJIS: &[(char, u32)] = &[
    ('\u{00A1}', 0x21), ('\u{00A2}', 0x8191), ('\u{00A3}', 0x8192), ('\u{00A6}', 0x7C), ('\u{00A9}', 0x63), ('\u{00AA}', 0x61),
    ('\u{00AB}', 0x81E1), ('\u{00AC}', 0x81CA), ('\u{00AD}', 0x2D), ('\u{00AE}', 0x52), ('\u{00AF}', 0x8150), ('\u{00B2}', 0x32),
    ('\u{00B3}', 0x33), ('\u{00B5}', 0x83CA), ('\u{00B7}', 0x8145), ('\u{00B8}', 0x8143), ('\u{00B9}', 0x31), ('\u{00BA}', 0x6F),
    ('\u{00BB}', 0x81E2), ('\u{00C0}', 0x41), ('\u{00C1}', 0x41), ('\u{00C2}', 0x41), ('\u{00C3}', 0x41), ('\u{00C4}', 0x41),
    ('\u{00C5}', 0x41), ('\u{00C6}', 0x41), ('\u{00C7}', 0x43), ('\u{00C8}', 0x45), ('\u{00C9}', 0x45), ('\u{00CA}', 0x45),
    ('\u{00CB}', 0x45), ('\u{00CC}', 0x49), ('\u{00CD}', 0x49), ('\u{00CE}', 0x49), ('\u{00CF}', 0x49), ('\u{00D0}', 0x44),
    ('\u{00D1}', 0x4E), ('\u{00D2}', 0x4F), ('\u{00D3}', 0x4F), ('\u{00D4}', 0x4F), ('\u{00D5}', 0x4F), ('\u{00D6}', 0x4F),
    ('\u{00D8}', 0x4F), ('\u{00D9}', 0x55), ('\u{00DA}', 0x55), ('\u{00DB}', 0x55), ('\u{00DC}', 0x55), ('\u{00DD}', 0x59),
    ('\u{00DE}', 0x54), ('\u{00DF}', 0x73), ('\u{00E0}', 0x61), ('\u{00E1}', 0x61), ('\u{00E2}', 0x61), ('\u{00E3}', 0x61),
    ('\u{00E4}', 0x61), ('\u{00E5}', 0x61), ('\u{00E6}', 0x61), ('\u{00E7}', 0x63), ('\u{00E8}', 0x65), ('\u{00E9}', 0x65),
    ('\u{00EB}', 0x65), ('\u{00EC}', 0x69), ('\u{00ED}', 0x69), ('\u{00EE}', 0x69), ('\u{00EF}', 0x69), ('\u{00F0}', 0x64),
    ('\u{00F1}', 0x6E), ('\u{00F2}', 0x6F), ('\u{00F3}', 0x6F), ('\u{00F4}', 0x6F), ('\u{00F5}', 0x6F), ('\u{00F6}', 0x6F),
    ('\u{00F8}', 0x6F), ('\u{00F9}', 0x75), ('\u{00FA}', 0x75), ('\u{00FB}', 0x75), ('\u{00FC}', 0x75), ('\u{00FD}', 0x79),
    ('\u{00FE}', 0x74), ('\u{00FF}', 0x79), ('\u{2014}', 0x815C), ('\u{2016}', 0x8161), ('\u{301C}', 0x8160), ('\u{3094}', 0x8394),
    ('\u{4D65}', 0x8D56),
];
const ONE_WAY_EUC: &[(char, u32)] = &[
    ('\u{00A2}', 0xA1F1), ('\u{00A3}', 0xA1F2), ('\u{00A5}', 0x5C), ('\u{00AC}', 0xA2CC), ('\u{0303}', 0x8FA2B7), ('\u{0304}', 0x8FA2B4),
    ('\u{0306}', 0x8FA2AF), ('\u{0307}', 0x8FA2B2), ('\u{030A}', 0x8FA2B6), ('\u{030B}', 0x8FA2B3), ('\u{030C}', 0x8FA2B0), ('\u{030D}', 0x8FA2B8),
    ('\u{0327}', 0x8FA2B1), ('\u{0328}', 0x8FA2B5), ('\u{0344}', 0x8FA2B9), ('\u{2014}', 0xA1BD), ('\u{2225}', 0xA1C2), ('\u{301C}', 0xA1C1),
    ('\u{FF0D}', 0xA1DD),
];

/// The codes X'EAA5' to X'EAFC' of JA16SJIS, which are no character, for which Oracle Free 23.26.4 gives
/// characters which are no mapping of Shift-JIS (some read as ASCII are "SJIS TO UTF2"), and the
/// characters which it puts as some of them: both are refused.
const GARBLED_SJIS: std::ops::RangeInclusive<u16> = 0xEAA5..=0xEAFC;
const TO_GARBLED_SJIS: [char; 11] =
    ['\u{00EA}', '\u{0110}', '\u{2054}', '\u{4632}', '\u{4953}', '\u{4F20}', '\u{5554}', '\u{6C78}', '\u{7332}', '\u{800F}', '\u{8083}'];

impl Charset {
    /// That of a name of Oracle.
    pub(crate) fn of(name: &str) -> Result<Charset, String> {
        Ok(match name.trim().to_ascii_uppercase().as_str() {
            "US7ASCII" => Charset::UsAscii,
            "AL32UTF8" => Charset::Al32Utf8,
            "UTF8" => Charset::Utf8,
            "JA16SJIS" => Charset::ShiftJis { tilde: false },
            "JA16SJISTILDE" => Charset::ShiftJis { tilde: true },
            "JA16EUC" => Charset::Euc { tilde: false },
            "JA16EUCTILDE" => Charset::Euc { tilde: true },
            "AL16UTF16" => Charset::Al16Utf16,
            other => {
                return Err(format!(
                    "not supported: the character set {other}; those which are are US7ASCII, AL32UTF8, UTF8, JA16SJIS, JA16SJISTILDE, \
                     JA16EUC, JA16EUCTILDE and, for NLS_NCHAR, AL16UTF16"
                ))
            }
        })
    }

    /// That of a value of NLS_LANG, `language_territory.charset`. Without the character set it is
    /// the default one of the language (Globalization Support Guide), which is not known here.
    pub(crate) fn of_nls_lang(value: &str) -> Result<(String, Charset), String> {
        let Some((_, name)) = value.rsplit_once('.').filter(|(_, n)| !n.trim().is_empty()) else {
            return Err(format!(
                "not supported: NLS_LANG = {value:?} without a character set, which is then the default one of the language, which is not \
                 known here: NLS_LANG has to be language_territory.charset, such as JAPANESE_JAPAN.JA16SJIS"
            ));
        };
        let charset = Charset::of(name)?;
        if charset == Charset::Al16Utf16 {
            return Err("NLS_LANG cannot have AL16UTF16, which is for NLS_NCHAR (Pro*COBOL Programmer's Guide 12.2, 4-31)".to_string());
        }
        Ok((name.trim().to_ascii_uppercase(), charset))
    }

    /// The characters of the bytes of a host variable, where it is not known whether blanks at
    /// their end go with them to the database: a first byte of JA16SJIS before such blanks is
    /// refused ([`sjis_lead_without_trail`]).
    pub(crate) fn decode(self, bytes: &[u8]) -> Result<String, String> {
        self.decode_as(bytes, false)
    }

    /// The characters of bytes which go to the database as they are, blanks at their end too, as
    /// the database converts them: a first byte of JA16SJIS before such blanks is one U+FFFD with
    /// the first blank ([`sjis_lead_without_trail`], T0453).
    pub(crate) fn decode_sent(self, bytes: &[u8]) -> Result<String, String> {
        self.decode_as(bytes, true)
    }

    /// [`Charset::decode_sent`] with `sent`, else [`Charset::decode`].
    pub(crate) fn decode_as(self, bytes: &[u8], sent: bool) -> Result<String, String> {
        match self {
            Charset::ShiftJis { tilde } => return decode_sjis(tilde, bytes, sent),
            Charset::Euc { tilde } => return decode_euc(tilde, bytes),
            Charset::Al16Utf16 => {
                if bytes.len() % 2 != 0 {
                    return Err(no(&bytes[bytes.len() - 1..]));
                }
                let units: Vec<u16> = bytes.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                return String::from_utf16(&units).map_err(|_| "it has a surrogate without its other half".to_string());
            }
            _ => {}
        }
        let mut out = String::new();
        let mut at = 0;
        while at < bytes.len() {
            let b = bytes[at];
            if b < 0x80 {
                out.push(b as char);
                at += 1;
                continue;
            }
            let n = match b {
                _ if self == Charset::UsAscii => return Err(no(&bytes[at..at + 1])),
                0xC2..=0xDF => 2,
                0xE0..=0xEF => 3,
                0xF0..=0xF4 if self == Charset::Al32Utf8 => 4,
                _ => return Err(no(&bytes[at..at + 1])),
            };
            match bytes.get(at..at + n).and_then(|s| std::str::from_utf8(s).ok()) {
                Some(s) => out.push_str(s),
                None => return Err(no(&bytes[at..(at + n).min(bytes.len())])),
            }
            at += n;
        }
        Ok(out)
    }

    /// The bytes of a text in this set. `Err` has a character which it does not have (the Japanese
    /// sets put the replacement character for those), or of JA16SJIS one which Oracle puts as bytes
    /// which are no character.
    pub(crate) fn encode(self, text: &str) -> Result<Vec<u8>, char> {
        let mut out = Vec::new();
        for c in text.chars() {
            out.extend(self.encode_char(c)?);
        }
        Ok(out)
    }

    pub(crate) fn encode_char(self, c: char) -> Result<Vec<u8>, char> {
        match self {
            Charset::Al16Utf16 => Ok(c.encode_utf16(&mut [0; 2]).iter().flat_map(|u| u.to_be_bytes()).collect()),
            _ if c.is_ascii() => Ok(vec![c as u8]),
            Charset::UsAscii => Err(c),
            Charset::Utf8 if u32::from(c) > 0xFFFF => Err(c),
            Charset::Al32Utf8 | Charset::Utf8 => Ok(c.encode_utf8(&mut [0; 4]).as_bytes().to_vec()),
            Charset::ShiftJis { .. } => encode_sjis(c),
            Charset::Euc { tilde } => Ok(encode_euc(tilde, c)),
        }
    }
}

/// How Oracle converts a first byte of JA16SJIS where it cannot start a character, measured
/// through OCI with NLS_LANG in JA16SJIS and a database in AL32UTF8 for each of the 55 first
/// bytes (X'81' to X'9F' and X'E0' to X'FC' but X'85', X'86', X'EB', X'EC' and X'EF'; tests/oracle
/// `sjislead`, `sjiscut`, T0335), and through the conversion of the server to UTF-8 for JDBC
/// (Database Globalization Support Guide 19, Table 7-6, GUID-B53EF51C; tests/oracle_sjis.rs):
/// - before a byte which cannot follow it (X'00' to X'3F', X'7F', X'FD' to X'FF'), both bytes are
///   one U+FFFD (X'822041' is U+FFFD A);
/// - at the end of the text it is dropped (X'4182' is A), and alone it is no character, so that
///   the text is NULL; refused here, as a database in the character set of NLS_LANG keeps it
///   (GUID-372A5104), and there is no character before it to tell which bytes change
///   ([`Charset::first_changed`]);
/// - before blanks at the end: which of the two applies depends on whether the blanks go, which
///   Pro*COBOL takes away from PIC X with PICX=VARCHAR2 and sends with CHARF, VARCHAR and LONG
///   (Programmer's Guide 10.2, 4-23, 14-25). Cobaltite takes them away from the bytes before it
///   reads them where they do not go (`without_blanks` of sql.rs, T0342: X'82A08220' is あ), so
///   that with `sent` (the bytes are those which go, [`Charset::decode_sent`]) the first byte is
///   one U+FFFD with the first blank, as before any other byte which cannot follow it (tests/oracle
///   `sjiscut`: X'8220' of a CHARF PIC X(2) is stored as X'EFBFBD'; T0453). Without `sent` it is
///   refused: the text is one whose blanks are not known to go, such as the name of a descriptor.
fn sjis_lead_without_trail(bytes: &[u8], at: usize, sent: bool) -> Result<Option<usize>, String> {
    let lead = bytes[at];
    match bytes.get(at + 1) {
        None if at == 0 => Err(format!(
            "the byte X'{lead:02X}' is a first byte of a character alone, which Oracle converts to no character, so that the text is NULL \
             ({ORACLE_FREE}), while a database in this character set keeps it as it is (Database Globalization Support Guide 19, \
             GUID-372A5104)"
        )),
        None => Ok(None),
        Some(_) if !sent && bytes[at + 1..].iter().all(|&b| b == b' ') => Err(format!(
            "the bytes X'{}' are a first byte of a character before blanks at the end, which Oracle converts with the first blank to U+FFFD, \
             but drops where the blanks are taken away first, as Pro*COBOL does with PIC X (PICX=VARCHAR2, Pro*COBOL Programmer's Guide \
             10.2, 14-25) ({ORACLE_FREE}), while it is not known whether the blanks of this text go with it",
            hex(&bytes[at..])
        )),
        Some(_) => Ok(Some(2)),
    }
}

/// The length of what Oracle converts as one at the start of `bytes`, which is not empty, of
/// JA16SJIS: a first byte and the next one, whatever it is ([`sjis_lead_without_trail`]), and one
/// byte otherwise.
fn sjis_unit(bytes: &[u8]) -> usize {
    match bytes[0] {
        0x00..=0x80 | 0xA0..=0xDF | 0xFD..=0xFF | 0x85 | 0x86 | 0xEB | 0xEC | 0xEF => 1,
        _ => bytes.len().min(2),
    }
}

fn decode_sjis(tilde: bool, bytes: &[u8], sent: bool) -> Result<String, String> {
    let mut out = String::new();
    let mut at = 0;
    while at < bytes.len() {
        let b = bytes[at];
        match b {
            0x00..=0x7F => out.push(b as char),
            0xA1..=0xDF => out.push(kana(b)),
            0x80 | 0xA0 | 0xFD..=0xFF | 0x85 | 0x86 | 0xEB | 0xEC | 0xEF => out.push('\u{FFFD}'),
            _ => {
                let pair = match bytes.get(at + 1) {
                    Some(&t @ (0x40..=0x7E | 0x80..=0xFC)) => [b, t],
                    _ => match sjis_lead_without_trail(bytes, at, sent)? {
                        // Dropped at the end.
                        None => break,
                        Some(n) => {
                            out.push('\u{FFFD}');
                            at += n;
                            continue;
                        }
                    },
                };
                if GARBLED_SJIS.contains(&u16::from_be_bytes(pair)) {
                    return Err(garbled(&pair));
                }
                let c = match pair {
                    [0x81, 0x60] if !tilde => Some('\u{301C}'),
                    _ => one(SHIFT_JIS.decode_without_bom_handling_and_without_replacement(&pair).as_deref()),
                };
                out.push(c.unwrap_or('\u{FFFD}'));
                at += 1;
            }
        }
        at += 1;
    }
    Ok(out)
}

fn decode_euc(tilde: bool, bytes: &[u8]) -> Result<String, String> {
    let mut out = String::new();
    let mut at = 0;
    while at < bytes.len() {
        let b = bytes[at];
        let n = match b {
            0x00..=0x7F => {
                out.push(b as char);
                1
            }
            0x8E => match bytes.get(at + 1) {
                Some(&k @ 0xA1..=0xDF) => {
                    out.push(kana(k));
                    2
                }
                _ => return Err(not_known(&bytes[at..(at + 2).min(bytes.len())])),
            },
            0x8F | 0xA1..=0xFE => {
                let n = if b == 0x8F { 3 } else { 2 };
                let code = &bytes[at..(at + n).min(bytes.len())];
                if code.len() < n || !code[n - 2..].iter().all(|t| (0xA1..=0xFE).contains(t)) {
                    return Err(not_known(code));
                }
                out.push(euc_char(tilde, code).unwrap_or('\u{FFFD}'));
                n
            }
            _ => return Err(not_known(&bytes[at..at + 1])),
        };
        at += n;
    }
    Ok(out)
}

/// The character of a code of JA16EUC of two or three bytes, if it has one.
fn euc_char(tilde: bool, code: &[u8]) -> Option<char> {
    match code {
        [0xA1, 0xC1] => Some(if tilde { '\u{FF5E}' } else { '\u{301C}' }),
        [0xA1, 0xC2] => Some('\u{2016}'),
        [0xA1, 0xDD] => Some('\u{2212}'),
        [0xAD | 0xF9..=0xFC, _] => None,
        _ => one(EUC_JP.decode_without_bom_handling_and_without_replacement(code).as_deref()),
    }
}

fn encode_sjis(c: char) -> Result<Vec<u8>, char> {
    let code = u32::from(c);
    if TO_GARBLED_SJIS.contains(&c) {
        return Err(c);
    }
    if (0xE000..=0xE757).contains(&code) {
        let (row, cell) = ((code - 0xE000) / 188, (code - 0xE000) % 188);
        let trail = 0x40 + cell + u32::from(cell >= 0x3F);
        return Ok(vec![(0xF0 + row) as u8, trail as u8]);
    }
    if c != '\u{80}' && c != '\u{203E}' {
        let mut buffer = [0; 4];
        let (bytes, _, unmappable) = SHIFT_JIS.encode(c.encode_utf8(&mut buffer));
        if !unmappable {
            return Ok(bytes.into_owned());
        }
    }
    Ok(one_way(ONE_WAY_SJIS, c).unwrap_or_else(|| REPLACEMENT_SJIS.to_vec()))
}

fn encode_euc(tilde: bool, c: char) -> Vec<u8> {
    static CODES: OnceLock<[HashMap<char, Vec<u8>>; 2]> = OnceLock::new();
    let codes = &CODES.get_or_init(|| [euc_codes(false), euc_codes(true)])[usize::from(tilde)];
    if let Some(bytes) = codes.get(&c) {
        return bytes.clone();
    }
    one_way(ONE_WAY_EUC, c).unwrap_or_else(|| REPLACEMENT_EUC.to_vec())
}

/// The code of each character of JA16EUC: that of JIS X 0208 before that of JIS X 0212.
fn euc_codes(tilde: bool) -> HashMap<char, Vec<u8>> {
    let mut codes = HashMap::new();
    for k in 0xA1..=0xDF {
        codes.insert(kana(k), vec![0x8E, k]);
    }
    for prefix in [&[][..], &[0x8F]] {
        for first in 0xA1..=0xFE {
            for second in 0xA1..=0xFE {
                let code: Vec<u8> = prefix.iter().copied().chain([first, second]).collect();
                if let Some(c) = euc_char(tilde, &code) {
                    codes.entry(c).or_insert(code);
                }
            }
        }
    }
    codes
}

fn one_way(table: &[(char, u32)], c: char) -> Option<Vec<u8>> {
    let (_, code) = table.iter().find(|(d, _)| *d == c)?;
    Some(code.to_be_bytes().into_iter().skip_while(|b| *b == 0).collect())
}

/// With the character set of the client the same as that of the database, Oracle converts nothing
/// (Globalization Support Guide 19, "Should the NLS_LANG Setting Match the Database Character
/// Set?", GUID-372A5104): it stores the bytes of a host variable as they are, and gives those of
/// the database. Cobaltite sends and gets characters, so it can only do the same where the bytes
/// come back from the characters as they were.
impl Charset {
    /// The first code of `bytes` which does not come back as it is from the character which this
    /// set reads it as: the code, the character, and what that becomes (`None` if it is refused).
    /// `None` if all do, or if the bytes are no text of the set (which is refused before).
    ///
    /// A first byte of JA16SJIS which Oracle drops at the end of the text ([`sjis_lead_without_trail`])
    /// does not come back either: it is given with the code before it, which the set reads as the
    /// character before it (X'4182' as A, which comes back as X'41'). The bytes are read as sent
    /// ([`Charset::decode_sent`]): one before blanks at the end is U+FFFD with the first blank
    /// (X'8220' of X'822020' as U+FFFD, which comes back as X'8148'); where they are not known
    /// to go, `decode` refuses them before.
    pub(crate) fn first_changed(self, bytes: &[u8]) -> Option<(Vec<u8>, char, Option<Vec<u8>>)> {
        let text = self.decode_sent(bytes).ok()?;
        let mut at = 0;
        let mut last = None;
        for c in text.chars() {
            let back = self.encode_char(c).ok();
            if let Some(b) = back.as_ref().filter(|b| bytes[at..].starts_with(b)) {
                let n = b.len();
                last = Some((at, c, back));
                at += n;
                continue;
            }
            // The code of the character: what Shift-JIS converts as one, or the shortest bytes
            // from here which are read as it alone.
            let rest = bytes.len() - at;
            let n = match self {
                Charset::ShiftJis { .. } => sjis_unit(&bytes[at..]),
                _ => (1..=rest.min(4)).find(|&n| self.decode(&bytes[at..at + n]).is_ok_and(|t| t.chars().eq(std::iter::once(c)))).unwrap_or(1),
            };
            return Some((bytes[at..at + n].to_vec(), c, back));
        }
        // `decode` refuses a first byte alone, so that there is a character before a dropped one.
        let (start, c, back) = last.filter(|_| at < bytes.len())?;
        Some((bytes[start..].to_vec(), c, back))
    }

    /// The codes which this set reads as `c`, if it has more than one (vendor codes of the same
    /// character in JA16SJIS, such as X'81E0' and X'8790' for U+2252, or X'ED40' and X'FA5C' for
    /// U+7E8A); empty otherwise.
    pub(crate) fn several_codes(self, c: char) -> &'static [Vec<u8>] {
        static SJIS: OnceLock<HashMap<char, Vec<Vec<u8>>>> = OnceLock::new();
        static SJIS_TILDE: OnceLock<HashMap<char, Vec<Vec<u8>>>> = OnceLock::new();
        static EUC: OnceLock<HashMap<char, Vec<Vec<u8>>>> = OnceLock::new();
        static EUC_TILDE: OnceLock<HashMap<char, Vec<Vec<u8>>>> = OnceLock::new();
        let table = match self {
            Charset::ShiftJis { tilde: false } => &SJIS,
            Charset::ShiftJis { tilde: true } => &SJIS_TILDE,
            Charset::Euc { tilde: false } => &EUC,
            Charset::Euc { tilde: true } => &EUC_TILDE,
            // Each character of UTF-8 and ASCII has one code.
            _ => return &[],
        };
        table.get_or_init(|| self.duplicates()).get(&c).map(Vec::as_slice).unwrap_or(&[])
    }

    /// The characters of the Japanese sets which more than one code is read as, with those codes.
    fn duplicates(self) -> HashMap<char, Vec<Vec<u8>>> {
        let mut codes: Vec<Vec<u8>> = (0x80..=0xFFu8).map(|b| vec![b]).collect();
        match self {
            Charset::ShiftJis { .. } => {
                for lead in (0x81..=0x9Fu8).chain(0xE0..=0xFC) {
                    codes.extend((0x40..=0x7Eu8).chain(0x80..=0xFC).map(|t| vec![lead, t]));
                }
            }
            _ => {
                codes.extend((0xA1..=0xDFu8).map(|k| vec![0x8E, k]));
                for a in 0xA1..=0xFEu8 {
                    for b in 0xA1..=0xFEu8 {
                        codes.push(vec![a, b]);
                        codes.push(vec![0x8F, a, b]);
                    }
                }
            }
        }
        let mut all: HashMap<char, Vec<Vec<u8>>> = HashMap::new();
        for code in codes {
            let Ok(text) = self.decode(&code) else { continue };
            let mut chars = text.chars();
            if let (Some(c), None) = (chars.next(), chars.next()) {
                if c != '\u{FFFD}' {
                    all.entry(c).or_default().push(code);
                }
            }
        }
        all.retain(|_, codes| codes.len() > 1);
        all
    }
}

/// The codes of the bytes of the client, which reach a database as they are: Cobaltite connects to
/// it in the character set of NLS_LANG, as OCI does for Pro*COBOL (Globalization Support Guide 19,
/// GUID-372A5104), sends the bytes of host variables and gets those of the database, and the
/// database converts them where its character set is another. Each code stays bytes: one which
/// is no character, or not the only code of its character, is put into a host variable as it is,
/// and cut before, never inside (Pro*COBOL Programmer's Guide 12.2, 4-33; 10.2, 4-19).
impl Charset {
    /// Whether `decode` reads a code which is no character of the set as U+FFFD, as Oracle does
    /// for JA16SJIS and JA16EUC (the module); the other sets refuse such bytes.
    pub(crate) fn replaces_no_character(self) -> bool {
        matches!(self, Charset::ShiftJis { .. } | Charset::Euc { .. })
    }

    /// The length of the code at the start of `bytes`, which is not empty, of JA16SJIS or JA16EUC.
    /// As `decode_sjis` and `decode_euc` read them: X'85', X'86', X'EB', X'EC' and X'EF' of Shift-JIS,
    /// first bytes of rows which have no character, are one byte each, as Oracle Free 23.26.4
    /// gives U+FFFD for each of them alone (the module; measured with UTL_I18N for every code).
    fn code_length(self, bytes: &[u8]) -> usize {
        let next = |i: usize, ok: &dyn Fn(u8) -> bool| bytes.get(i).is_some_and(|&b| ok(b));
        match (self, bytes[0]) {
            (_, 0x00..=0x7F) => 1,
            (Charset::ShiftJis { .. }, 0xA1..=0xDF | 0x80 | 0xA0 | 0xFD..=0xFF | 0x85 | 0x86 | 0xEB | 0xEC | 0xEF) => 1,
            (Charset::ShiftJis { .. }, _) if next(1, &|t| matches!(t, 0x40..=0x7E | 0x80..=0xFC)) => 2,
            (Charset::Euc { .. }, 0x8E) if next(1, &|t| (0xA1..=0xDF).contains(&t)) => 2,
            (Charset::Euc { .. }, 0x8F) if next(1, &|t| (0xA1..=0xFE).contains(&t)) && next(2, &|t| (0xA1..=0xFE).contains(&t)) => 3,
            (Charset::Euc { .. }, 0xA1..=0xFE) if next(1, &|t| (0xA1..=0xFE).contains(&t)) => 2,
            _ => 1,
        }
    }

    /// The characters of bytes of the client, for what is only shown: each code which is no
    /// character of the set is U+FFFD.
    pub(crate) fn decode_shown(self, bytes: &[u8]) -> String {
        let mut out = String::new();
        let mut at = 0;
        while at < bytes.len() {
            let n = code_at(Some(self), &bytes[at..]);
            match self.decode(&bytes[at..at + n]) {
                Ok(t) => out.push_str(&t),
                Err(_) => out.push('\u{FFFD}'),
            }
            at += n;
        }
        out
    }

    /// Whether the set is UTF8 or AL32UTF8, with which Pro*COBOL supports only a source in ASCII
    /// (Pro*COBOL Programmer's Guide 19, 4.9, GUID-E8EED541).
    pub(crate) fn is_unicode(self) -> bool {
        matches!(self, Charset::Al32Utf8 | Charset::Utf8)
    }

    /// Whether the bytes of a source in `encoding` (UTF-8 for `None`) are those of this set for
    /// the same characters: JA16SJIS and JA16SJISTILDE for Shift_JIS, JA16EUC and JA16EUCTILDE for
    /// EUC-JP. Where a code of the source is not the one which the set gives its character, the
    /// text has it (`Sql::codes`). Pro*COBOL sends the bytes of the source, which Oracle takes as
    /// bytes of this set (Database Globalization Support Guide 19, GUID-50BE1BB8).
    pub(crate) fn is_that_of(self, encoding: Option<&str>) -> bool {
        use cobaltite_core::util::DoubleByteCode;
        match (self, encoding.and_then(DoubleByteCode::of)) {
            (Charset::ShiftJis { .. }, Some(DoubleByteCode::ShiftJis)) | (Charset::Euc { .. }, Some(DoubleByteCode::Euc)) => true,
            _ => false,
        }
    }
}

/// The length of the code at the start of `bytes`, which is not empty, in the set `set` (UTF-8
/// for `None`): one character, or bytes which are none, as the set reads them.
pub(crate) fn code_at(set: Option<Charset>, bytes: &[u8]) -> usize {
    let n = match set {
        Some(c @ (Charset::ShiftJis { .. } | Charset::Euc { .. })) => c.code_length(bytes),
        Some(Charset::UsAscii) => 1,
        Some(Charset::Al16Utf16) if (0xD8..=0xDB).contains(&bytes[0]) => 4,
        Some(Charset::Al16Utf16) => 2,
        _ => match bytes[0] {
            0xF0..=0xF7 => 4,
            0xE0..=0xEF => 3,
            0xC0..=0xDF => 2,
            _ => 1,
        },
    };
    n.min(bytes.len())
}

fn kana(b: u8) -> char {
    char::from_u32(0xFF61 + u32::from(b - 0xA1)).expect("a half-width katakana")
}

fn one(text: Option<&str>) -> Option<char> {
    let mut chars = text?.chars();
    chars.next().filter(|_| chars.next().is_none())
}

fn no(bytes: &[u8]) -> String {
    format!("the bytes X'{}' are no character of it", hex(bytes))
}

/// Bytes of JA16EUC which are no character and not one code of it, for which what Oracle does
/// was not measured: Oracle does not document the layout of its character sets (Database
/// Globalization Support Guide 19, "Character Sets", GUID-344E34CA), and the measurement of
/// JA16SJIS (`sjis_lead_without_trail`) was made at a database of that set.
fn not_known(bytes: &[u8]) -> String {
    format!(
        "the bytes X'{}' are no character of it, and it is not known what Oracle takes for them: Oracle does not document the layout of \
         its character sets (Database Globalization Support Guide 19, GUID-344E34CA), and {ORACLE_FREE} was measured for JA16SJIS only",
        hex(bytes)
    )
}

fn garbled(bytes: &[u8]) -> String {
    format!(
        "the bytes X'{}' are no character of it, and {ORACLE_FREE} gives characters for them which are no mapping of Shift-JIS \
         (X'EAA5' to X'EAFC'), so they are not supported",
        hex(bytes)
    )
}

/// Bytes of a text in the set `set` (UTF-8 for `None`) without the white space at their end, as
/// `str::trim_end` takes it away from their characters: the message of an error, whose end the
/// Oracle client gives with a line break (U+3000 at the end is X'8140' of JA16SJIS). Bytes which
/// are no character of the set stay, as any code which is no white space.
#[cfg(any(feature = "oracle", test))]
pub(crate) fn trim_end_in(set: Option<Charset>, bytes: &[u8]) -> &[u8] {
    let (mut at, mut end) = (0, 0);
    while at < bytes.len() {
        let n = code_at(set, &bytes[at..]);
        let code = &bytes[at..at + n];
        let text = match set {
            None => std::str::from_utf8(code).ok().map(str::to_string),
            Some(c) => c.decode(code).ok(),
        };
        at += n;
        if !text.is_some_and(|t| !t.is_empty() && t.chars().all(char::is_whitespace)) {
            end = at;
        }
    }
    &bytes[..end]
}

/// How many of `bytes`, in the set `set` (UTF-8 for `None`), its first `n` characters are, one
/// for each code ([`code_at`]): the AMOUNT of characters of a WRITE of a CLOB (Pro*COBOL
/// Programmer's Guide 10.2, 13-17), sent as the bytes of the client.
pub(crate) fn bytes_of_chars(set: Option<Charset>, bytes: &[u8], n: usize) -> usize {
    let mut at = 0;
    for _ in 0..n {
        if at >= bytes.len() {
            break;
        }
        at += code_at(set, &bytes[at..]);
    }
    at
}

/// How many of `bytes`, in the set `set` (UTF-8 for `None`), the first `n` characters of `sent_text`
/// of sql.rs are, which the AMOUNT of a WRITE of a CLOB counts (Pro*COBOL Programmer's Guide 10.2,
/// 13-17): where `decode` reads the bytes, as it reads them, a first byte of JA16SJIS with the
/// byte after it whatever that is ([`sjis_unit`]: X'822041' is U+FFFD A, two characters of three
/// bytes), a first byte at the end, which it drops, the last; where it refuses them, one code each
/// ([`bytes_of_chars`]), as `decode_shown` gives one U+FFFD for each (T0454).
pub(crate) fn bytes_of_sent_chars(set: Option<Charset>, bytes: &[u8], n: usize) -> usize {
    match set {
        Some(c @ Charset::ShiftJis { .. }) if c.decode(bytes).is_ok() => {
            let mut at = 0;
            for _ in 0..n {
                if at >= bytes.len() {
                    break;
                }
                at += sjis_unit(&bytes[at..]);
            }
            at
        }
        _ => bytes_of_chars(set, bytes, n),
    }
}

/// How many of `bytes`, in the set `set`, fit into `room` bytes with whole codes, and how many
/// codes those are: a text of the database is cut before a character, never inside one
/// (Pro*COBOL Programmer's Guide 10.2, 4-19; 12.2, 4-33).
pub(crate) fn fitting(set: Option<Charset>, bytes: &[u8], room: usize) -> (usize, usize) {
    let (mut at, mut codes) = (0, 0);
    while at < bytes.len() {
        let n = code_at(set, &bytes[at..]);
        if at + n > room {
            break;
        }
        at += n;
        codes += 1;
    }
    (at, codes)
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// The text of a statement, which Cobaltite reads as characters, goes to the database with the
/// bytes which the program has for it: Pro*COBOL sends them, and a database with the character
/// set of NLS_LANG keeps them as they are (Globalization Support Guide 19, GUID-372A5104). A
/// character which the set has at more than one code is held with the code which the text has
/// for it ([`Codes`]), where that is not the one which [`Charset::encode_char`] gives it.
impl Charset {
    /// The characters of the bytes of the text of a statement in `what`, and the code of each
    /// character which does not come back from it as it is. `Err` for bytes which are no
    /// character of the set, which the text of a statement cannot have. A character which the
    /// text has at two codes has an empty code in the codes, as a text holds one code for each,
    /// and the third part tells it ([`two_codes`]): a database of the set keeps the two apart,
    /// while one of another set converts both to the character (GUID-372A5104).
    pub(crate) fn decode_coded(self, bytes: &[u8], what: &str) -> Result<(String, Codes, Option<String>), String> {
        let not_of = |why: String| format!("{what} has a text which is not of {}, the character set of NLS_LANG: {why}", self.name());
        let (mut codes, mut seen, mut two) = (Codes::default(), Codes::default(), None);
        if !matches!(self, Charset::ShiftJis { .. } | Charset::Euc { .. }) {
            // Each character of UTF-8, ASCII and UTF-16 has one code.
            return Ok((self.decode(bytes).map_err(not_of)?, codes, None));
        }
        let mut out = String::new();
        let mut at = 0;
        while at < bytes.len() {
            let code = &bytes[at..at + self.code_length(&bytes[at..])];
            let text = self.decode(code).map_err(not_of)?;
            let c = match one(Some(text.as_str())) {
                Some(c) if c != '\u{FFFD}' => c,
                _ => return Err(not_of(no(code))),
            };
            // The code of each character beyond ASCII, so that one at two codes is seen, whichever
            // comes first; only those which do not come back from the character are kept.
            let again = match c.is_ascii() {
                true => Ok(()),
                false => seen.add(c, code),
            };
            match again {
                // One which has two codes already keeps its empty code (`add` gives `Err`).
                Ok(()) if self.encode_char(c).ok().as_deref() != Some(code) => {
                    let _ = codes.add(c, code);
                }
                Ok(()) => {}
                Err(had) => {
                    two.get_or_insert_with(|| two_codes(c, &had, code, what));
                    match codes.0.iter_mut().find(|(k, _)| *k == c) {
                        Some((_, kept)) => kept.clear(),
                        None => codes.0.push((c, Vec::new())),
                    }
                }
            }
            out.push(c);
            at += code.len();
        }
        Ok((out, codes, two))
    }

    /// Whether `code` is a code of `c` in this set.
    pub(crate) fn is_code_of(self, code: &[u8], c: char) -> bool {
        c != '\u{FFFD}' && one(self.decode(code).ok().as_deref()) == Some(c)
    }

    /// The name of Oracle of the set ([`Charset::of`]).
    pub(crate) fn name(self) -> &'static str {
        match self {
            Charset::UsAscii => "US7ASCII",
            Charset::Al32Utf8 => "AL32UTF8",
            Charset::Utf8 => "UTF8",
            Charset::ShiftJis { tilde: false } => "JA16SJIS",
            Charset::ShiftJis { tilde: true } => "JA16SJISTILDE",
            Charset::Euc { tilde: false } => "JA16EUC",
            Charset::Euc { tilde: true } => "JA16EUCTILDE",
            Charset::Al16Utf16 => "AL16UTF16",
        }
    }
}

/// Why a text with the codes `had` and `code` for `c` is refused.
pub(crate) fn two_codes(c: char, had: &[u8], code: &[u8], what: &str) -> String {
    format!(
        "not supported: {what} has the character {c} (U+{:04X}) both as X'{}' and as X'{}', and a text goes to the database with one code \
         for each character",
        u32::from(c),
        hex(had),
        hex(code)
    )
}

/// The bytes of a text in the set `set` (UTF-8 for `None`) with the codes `codes` for some of its
/// characters ([`Charset::decode_coded`]); `encode` gives those of the others. `Err` for a code
/// which is not one of its character in the set, such as one of a source in another encoding.
pub(crate) fn encode_coded(set: Option<Charset>, text: &str, codes: &Codes, encode: impl Fn(&str) -> Result<Vec<u8>, String>) -> Result<Vec<u8>, String> {
    if codes.is_empty() {
        return encode(text);
    }
    for (c, code) in &codes.0 {
        let fits = match set {
            Some(set) => set.is_code_of(code, *c),
            None => std::str::from_utf8(code).ok().and_then(|t| one(Some(t))) == Some(*c),
        };
        if !fits {
            let name = set.map_or("AL32UTF8", Charset::name);
            return Err(format!(
                "not supported: the code X'{}' of the character {c} (U+{:04X}) in the text of the statement, which is not one of it in {name}, the \
                 character set of NLS_LANG, in which the text is sent",
                hex(code),
                u32::from(*c)
            ));
        }
    }
    let mut out = Vec::new();
    let mut run = String::new();
    for c in text.chars() {
        match codes.of(c) {
            Some(code) => {
                out.extend(encode(&run)?);
                run.clear();
                out.extend_from_slice(code);
            }
            None => run.push(c),
        }
    }
    out.extend(encode(&run)?);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sjis(tilde: bool) -> Charset {
        Charset::ShiftJis { tilde }
    }
    fn euc(tilde: bool) -> Charset {
        Charset::Euc { tilde }
    }
    fn decoded(set: Charset, bytes: &[u8]) -> String {
        set.decode(bytes).unwrap()
    }
    fn encoded(set: Charset, c: char) -> Vec<u8> {
        set.encode_char(c).unwrap()
    }

    #[test]
    fn character_sets_of_the_client() {
        let sjis = Charset::of("JA16SJIS").unwrap();
        // あ日, the half-width katakana ｱ, and ASCII.
        assert_eq!(sjis.decode(b"A\x82\xa0\x93\xfa\xb1"), Ok("A\u{3042}\u{65E5}\u{FF71}".to_string()));
        assert_eq!(sjis.encode("A\u{3042}\u{65E5}\u{FF71}"), Ok(b"A\x82\xa0\x93\xfa\xb1".to_vec()));
        assert_eq!(Charset::of("ja16sjistilde"), Ok(sjis_of(true)));
        let euc = Charset::of("JA16EUC").unwrap();
        assert_eq!(euc.decode(b"\xa4\xa2\xc6\xfc\x8e\xb1"), Ok("\u{3042}\u{65E5}\u{FF71}".to_string()));
        assert_eq!(euc.encode("\u{3042}\u{65E5}\u{FF71}"), Ok(b"\xa4\xa2\xc6\xfc\x8e\xb1".to_vec()));
        assert_eq!(Charset::of("JA16EUCTILDE"), Ok(Charset::Euc { tilde: true }));
        let utf8 = Charset::of("AL32UTF8").unwrap();
        assert_eq!(utf8.decode("\u{3042}\u{1F600}".as_bytes()), Ok("\u{3042}\u{1F600}".to_string()));
        assert_eq!(Charset::Utf8.encode("\u{1F600}"), Err('\u{1F600}'));
        assert!(Charset::UsAscii.decode(b"\x82\xa0").unwrap_err().contains("X'82' are no character"));
        assert_eq!(Charset::UsAscii.encode("\u{3042}"), Err('\u{3042}'));
        assert_eq!(Charset::Al16Utf16.encode("A\u{3042}"), Ok(b"\x00A\x30\x42".to_vec()));
        assert!(Charset::of("WE8EBCDIC37").unwrap_err().starts_with("not supported: the character set WE8EBCDIC37"));
        assert_eq!(Charset::of_nls_lang("JAPANESE_JAPAN.JA16SJIS"), Ok(("JA16SJIS".to_string(), sjis_of(false))));
        assert!(Charset::of_nls_lang("JAPANESE_JAPAN").unwrap_err().contains("without a character set"));
        assert!(Charset::of_nls_lang("AMERICAN_AMERICA.AL16UTF16").unwrap_err().contains("for NLS_NCHAR"));
    }

    fn sjis_of(tilde: bool) -> Charset {
        sjis(tilde)
    }

    /// The characters which other tables of Shift-JIS map differently, as Oracle Free 23.26.4
    /// maps them (UTL_I18N for all codes, SQL*Plus with NLS_LANG for these), with the TILDE sets
    /// differing in the wave dash only, as the Globalization Support Guide 23 tells (Table A-4).
    #[test]
    fn wave_dash_and_the_others_as_oracle_free_maps_them() {
        for tilde in [false, true] {
            let (s, e) = (sjis(tilde), euc(tilde));
            // 〜: X'8160' and X'A1C1' are U+301C, or U+FF5E with TILDE; both go to them, but
            // U+FF5E of JA16EUC goes to the tilde of JIS X 0212.
            let wave = if tilde { "\u{FF5E}" } else { "\u{301C}" };
            assert_eq!(decoded(s, b"\x81\x60"), wave);
            assert_eq!(decoded(e, b"\xA1\xC1"), wave);
            assert_eq!(encoded(s, '\u{301C}'), b"\x81\x60");
            assert_eq!(encoded(s, '\u{FF5E}'), b"\x81\x60");
            assert_eq!(encoded(e, '\u{301C}'), b"\xA1\xC1");
            assert_eq!(encoded(e, '\u{FF5E}'), if tilde { &b"\xA1\xC1"[..] } else { b"\x8F\xA2\xB7" });
            assert_eq!(decoded(e, b"\x8F\xA2\xB7"), "\u{FF5E}");
            // ‖ − ¢ £ ¬ — and ＼: the code of Shift-JIS is the character of Windows, that of EUC
            // the one of JIS (but for the signs); the other goes to the same code.
            for (code, ours, other) in [
                (&b"\x81\x61"[..], '\u{2225}', '\u{2016}'),
                (b"\x81\x7C", '\u{FF0D}', '\u{2212}'),
                (b"\x81\x91", '\u{FFE0}', '\u{00A2}'),
                (b"\x81\x92", '\u{FFE1}', '\u{00A3}'),
                (b"\x81\xCA", '\u{FFE2}', '\u{00AC}'),
                (b"\x81\x5C", '\u{2015}', '\u{2014}'),
            ] {
                assert_eq!(decoded(s, code), ours.to_string(), "{code:X?}");
                assert_eq!(encoded(s, ours), code);
                assert_eq!(encoded(s, other), code);
            }
            for (code, ours, other) in [
                (&b"\xA1\xC2"[..], '\u{2016}', '\u{2225}'),
                (b"\xA1\xDD", '\u{2212}', '\u{FF0D}'),
                (b"\xA1\xF1", '\u{FFE0}', '\u{00A2}'),
                (b"\xA1\xF2", '\u{FFE1}', '\u{00A3}'),
                (b"\xA2\xCC", '\u{FFE2}', '\u{00AC}'),
                (b"\xA1\xBD", '\u{2015}', '\u{2014}'),
            ] {
                assert_eq!(decoded(e, code), ours.to_string(), "{code:X?}");
                assert_eq!(encoded(e, ours), code);
                assert_eq!(encoded(e, other), code);
            }
            assert_eq!(decoded(s, b"\x81\x5F"), "\u{FF3C}");
            assert_eq!(decoded(e, b"\xA1\xC0"), "\u{FF3C}");
            // ¥ goes to X'5C', which is the backslash; ‾ to the replacement character.
            assert_eq!(decoded(s, b"\x5C\x7E"), "\\~");
            assert_eq!(encoded(s, '\u{00A5}'), b"\x5C");
            assert_eq!(encoded(e, '\u{00A5}'), b"\x5C");
            assert_eq!(encoded(s, '\u{203E}'), b"\x81\x48");
            assert_eq!(encoded(e, '\u{203E}'), b"\xA1\xA9");
        }
    }

    /// The extensions of NEC and IBM, and the characters defined by users, as Oracle Free 23.26.4
    /// maps them.
    #[test]
    fn extensions_and_characters_of_users_as_oracle_free_maps_them() {
        for tilde in [false, true] {
            let (s, e) = (sjis(tilde), euc(tilde));
            // Shift-JIS: the row 13 of NEC (①, Ⅰ, Ⅸ, №, ≒), the NEC-selected IBM extensions
            // (X'ED40' 纊, X'EEEF' ⅰ) and the IBM ones (X'FA5C' 纊, X'FA40' ⅰ, X'FA54' ￢); a
            // character goes to the code of IBM, or of JIS X 0208 when it has one.
            for (code, c) in [
                (&b"\x87\x40"[..], '\u{2460}'),
                (b"\x87\x54", '\u{2160}'),
                (b"\x87\x5C", '\u{2168}'),
                (b"\x87\x82", '\u{2116}'),
                (b"\x87\x90", '\u{2252}'),
                (b"\xED\x40", '\u{7E8A}'),
                (b"\xEE\xEF", '\u{2170}'),
                (b"\xFA\x5C", '\u{7E8A}'),
                (b"\xFA\x40", '\u{2170}'),
                (b"\xFA\x54", '\u{FFE2}'),
                (b"\xFA\x55", '\u{FFE4}'),
            ] {
                assert_eq!(decoded(s, code), c.to_string(), "{code:X?}");
            }
            for (c, code) in [
                ('\u{2460}', &b"\x87\x40"[..]),
                ('\u{2160}', b"\x87\x54"),
                ('\u{2116}', b"\x87\x82"),
                ('\u{2252}', b"\x81\xE0"),
                ('\u{2261}', b"\x81\xDF"),
                ('\u{222B}', b"\x81\xE7"),
                ('\u{2235}', b"\x81\xE6"),
                ('\u{7E8A}', b"\xFA\x5C"),
                ('\u{2170}', b"\xFA\x40"),
                ('\u{FFE4}', b"\xFA\x55"),
            ] {
                assert_eq!(encoded(s, c), code, "U+{:04X}", u32::from(c));
            }
            // The characters of users: X'F040' to X'F9FC' are U+E000 to U+E757.
            assert_eq!(decoded(s, b"\xF0\x40\xF0\x7E\xF0\x80\xF9\xFC"), "\u{E000}\u{E03E}\u{E03F}\u{E757}");
            assert_eq!(encoded(s, '\u{E03F}'), b"\xF0\x80");
            assert_eq!(encoded(s, '\u{E757}'), b"\xF9\xFC");
            assert_eq!(encoded(s, '\u{E758}'), b"\x81\x48");
            // EUC has none of these: X'ADA1' and X'F9A1' are no character, and ① goes to the
            // replacement character; but 纊 and № are in JIS X 0212, ¦ too.
            assert_eq!(decoded(e, b"\xAD\xA1\xF9\xA1\xF5\xA1"), "\u{FFFD}\u{FFFD}\u{FFFD}");
            assert_eq!(encoded(e, '\u{2460}'), b"\xA1\xA9");
            assert_eq!(encoded(e, '\u{E000}'), b"\xA1\xA9");
            assert_eq!(encoded(e, '\u{7E8A}'), b"\x8F\xD4\xE3");
            assert_eq!(encoded(e, '\u{2116}'), b"\x8F\xA2\xF1");
            assert_eq!(encoded(e, '\u{4E28}'), b"\x8F\xB0\xA9");
            assert_eq!(decoded(e, b"\x8F\xA2\xC3"), "\u{00A6}");
            assert_eq!(encoded(e, '\u{00A6}'), b"\x8F\xA2\xC3");
        }
    }

    /// What Oracle Free 23.26.4 does with what the sets do not have.
    #[test]
    fn what_the_japanese_sets_do_not_have() {
        for tilde in [false, true] {
            let (s, e) = (sjis(tilde), euc(tilde));
            // A character goes to one like it, or to the replacement character ？.
            assert_eq!(s.encode("\u{C0}\u{E9}\u{A9}\u{B5}"), Ok(b"Ae\x63\x83\xCA".to_vec()));
            assert_eq!(s.encode("\u{0E01}\u{1F600}"), Ok(b"\x81\x48\x81\x48".to_vec()));
            assert_eq!(e.encode("\u{C0}\u{0E01}"), Ok(b"\x8F\xAA\xA2\xA1\xA9".to_vec()));
            assert_eq!(e.encode("\u{0303}"), Ok(b"\x8F\xA2\xB7".to_vec()));
            // Bytes which are no character are U+FFFD: a lone byte, or a first byte of a row
            // without characters, for itself, and the code of no character for both bytes.
            assert_eq!(decoded(s, b"\x80\xA0\xFD"), "\u{FFFD}\u{FFFD}\u{FFFD}");
            assert_eq!(decoded(s, b"\x85\x40\x86\xB1"), "\u{FFFD}@\u{FFFD}\u{FF71}");
            assert_eq!(decoded(s, b"\x81\xAD\xFC\x80"), "\u{FFFD}\u{FFFD}");
            assert_eq!(decoded(e, b"\xA9\xA1\x8F\xA1\xA1"), "\u{FFFD}\u{FFFD}");
            // Where it is not known what Oracle does, refused (GUID-344E34CA): JA16EUC was not
            // measured; for Shift-JIS see `a_first_byte_without_its_second_t0335`.
            assert!(e.decode(b"\xA4").unwrap_err().contains("X'A4' are no character"));
            assert!(e.decode(b"\xA4").unwrap_err().contains("GUID-344E34CA"));
            assert!(e.decode(b"\x8E\xE0").unwrap_err().contains("X'8EE0' are no character"));
            assert!(e.decode(b"\x80").unwrap_err().contains("X'80' are no character"));
            // X'EAA5' to X'EAFC', for some of which Oracle gives characters which are no mapping
            // (X'EAA7' is U+4953), and those characters.
            assert!(s.decode(b"\xEA\xA4").is_ok());
            assert!(s.decode(b"\xEA\xA7").unwrap_err().starts_with("the bytes X'EAA7' are no character of it"));
            assert!(s.decode(b"\xEA\xFC").unwrap_err().contains("X'EAA5' to X'EAFC'"));
            assert_eq!(s.encode("\u{4953}"), Err('\u{4953}'));
            assert_eq!(s.encode("\u{EA}"), Err('\u{EA}'));
            assert_eq!(e.encode("\u{EA}"), Ok(b"\x8F\xAB\xB4".to_vec()));
        }
    }

    /// A first byte of JA16SJIS without a second, as Oracle AI Database Free 23.26.4 converts it
    /// from a host variable through OCI to AL32UTF8 for each of the 55 first bytes (tests/oracle
    /// `sjislead` and `sjiscut`), and on the server to UTF-8 for JDBC (Database Globalization
    /// Support Guide 19, Table 7-6, GUID-B53EF51C; `jdbc_gets_what_the_server_converts_guid_b53ef51c`):
    /// before a byte which cannot follow it one U+FFFD for both, at the end dropped.
    #[test]
    fn a_first_byte_without_its_second_t0335() {
        let leads = || (0x81..=0x9Fu8).chain(0xE0..=0xFC).filter(|b| ![0x85, 0x86, 0xEB, 0xEC, 0xEF].contains(b));
        assert_eq!(leads().count(), 55);
        for s in [sjis(false), sjis(true)] {
            for lead in leads() {
                assert_eq!(decoded(s, &[b'A', lead]), "A", "X'41{lead:02X}'");
                for trail in (0x00..=0x3Fu8).chain([0x7F, 0xFD, 0xFE, 0xFF]) {
                    assert_eq!(decoded(s, &[lead, trail, b'A']), "\u{FFFD}A", "X'{lead:02X}{trail:02X}41'");
                }
                // Alone, the text is NULL, which a database of the set does not make of it.
                assert!(s.decode(&[lead]).unwrap_err().contains("a first byte of a character alone, which Oracle converts to no character"));
            }
            // X'85' and the like are U+FFFD of their own, the byte after them too.
            assert_eq!(decoded(s, b"\x85\x20A"), "\u{FFFD} A");
            assert_eq!(decoded(s, b"A\x85"), "A\u{FFFD}");
            assert_eq!(decoded(s, b"\x82\xA0\x82"), "\u{3042}");
            assert_eq!(decoded(s, b"\x82\x20\x20A"), "\u{FFFD} A");
            // Before blanks at the end: Pro*COBOL takes them away from PIC X first with
            // PICX=VARCHAR2 (14-25), so that X'8220' of PIC X(2) is NULL, and sends them with CHARF,
            // VARCHAR and LONG (4-23), so that it is U+FFFD (tests/oracle `sjiscut`, T0453), as
            // X'822041' is U+FFFD A. Refused where it is not known whether they go.
            let e = s.decode(b"A\x82\x20\x20").unwrap_err();
            assert!(e.starts_with("the bytes X'822020' are a first byte of a character before blanks at the end") && e.contains("14-25"), "{e}");
            assert!(e.ends_with("while it is not known whether the blanks of this text go with it"), "{e}");
            assert_eq!(s.decode_sent(b"A\x82\x20\x20").as_deref(), Ok("A\u{FFFD} "));
            assert_eq!(s.decode_sent(b"\x82\x20").as_deref(), Ok("\u{FFFD}"));
            assert_eq!(s.decode_sent(b"A\x82").as_deref(), Ok("A"));
            assert!(s.decode_sent(b"\x82").is_err());
            assert_eq!(s.first_changed(b"A\x82\x20\x20"), Some((b"\x82\x20".to_vec(), '\u{FFFD}', Some(b"\x81\x48".to_vec()))));
            // What would not come back as it is: the dropped byte with the code before it, the
            // pair with U+FFFD.
            assert_eq!(s.first_changed(b"A\x82"), Some((b"A\x82".to_vec(), 'A', Some(b"A".to_vec()))));
            assert_eq!(s.first_changed(b"\x82\xA0\x82"), Some((b"\x82\xA0\x82".to_vec(), '\u{3042}', Some(b"\x82\xA0".to_vec()))));
            assert_eq!(s.first_changed(b"A\x82\x0AB"), Some((b"\x82\x0A".to_vec(), '\u{FFFD}', Some(b"\x81\x48".to_vec()))));
            assert_eq!(s.first_changed(b"A\x82\x41"), Some((b"\x82\x41".to_vec(), '\u{FFFD}', Some(b"\x81\x48".to_vec()))));
            assert_eq!(s.first_changed(b"A\x82\xA0"), None);
            // A text of a statement keeps its codes: no first byte without its second.
            assert!(s.decode_coded(b"A\x82", "Q").is_err());
            assert!(s.decode_coded(b"\x82\x0AA", "Q").is_err());
            assert_eq!(s.decode_shown(b"\x82\x0AA"), "\u{FFFD}\nA");
        }
    }

    /// With the same character set on the client and in the database Oracle converts nothing
    /// (Globalization Support Guide 19, GUID-372A5104): the bytes which would not come back as
    /// they are, and the characters which more than one code is read as.
    #[test]
    fn codes_which_do_not_come_back_as_they_are_guid_372a5104() {
        let s = sjis(false);
        // The NEC-selected IBM extension X'ED40' is U+7E8A, which goes to the IBM extension X'FA5C'.
        assert_eq!(s.first_changed(b"A\x82\xa0\xED\x40"), Some((b"\xED\x40".to_vec(), '\u{7E8A}', Some(b"\xFA\x5C".to_vec()))));
        // The NEC row 13 X'8790' is U+2252, which goes to X'81E0' of JIS X 0208.
        assert_eq!(s.first_changed(b"\x87\x90"), Some((b"\x87\x90".to_vec(), '\u{2252}', Some(b"\x81\xE0".to_vec()))));
        // A byte which is no character is U+FFFD, which goes to the replacement character X'8148'.
        assert_eq!(s.first_changed(b"\x80"), Some((b"\x80".to_vec(), '\u{FFFD}', Some(b"\x81\x48".to_vec()))));
        assert_eq!(s.first_changed(b"A\x82\xa0\xFA\x5C\x81\xE0\x81\x60"), None);
        assert_eq!(Charset::Al32Utf8.first_changed("\u{3042}".as_bytes()), None);
        assert!(s.several_codes('\u{7E8A}').contains(&b"\xED\x40".to_vec()));
        assert!(s.several_codes('\u{7E8A}').contains(&b"\xFA\x5C".to_vec()));
        assert!(s.several_codes('\u{2252}').contains(&b"\x87\x90".to_vec()));
        assert!(s.several_codes('\u{3042}').is_empty());
        assert!(Charset::Al32Utf8.several_codes('\u{2252}').is_empty());
        // JA16EUC has no NEC and IBM rows: あ has one code.
        assert!(euc(false).several_codes('\u{3042}').is_empty());
    }

    /// The text of a statement goes to the database with the bytes which the program has for it,
    /// in the character set of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33), which a
    /// database with that set keeps as they are (Globalization Support Guide 19, GUID-372A5104):
    /// Cobaltite reads it as characters, with the code of each character which does not come back
    /// from it as it is, and sends it with those codes.
    #[test]
    fn statement_texts_with_their_codes_guid_372a5104() {
        let s = sjis(false);
        let put = |set: Option<Charset>, text: &str, codes: &Codes| {
            let encode = |t: &str| match set {
                Some(set) => set.encode(t).map_err(|c| format!("no {c}")),
                None => Ok(t.as_bytes().to_vec()),
            };
            encode_coded(set, text, codes, encode)
        };
        // X'8790' of the NEC row 13 is U+2252, whose code is X'81E0'; X'ED40' is U+7E8A, whose
        // code is X'FA5C'.
        let nec = b"'\x87\x90' AND '\x82\xa0\xED\x40'";
        let (text, codes, two) = s.decode_coded(nec, "Q").unwrap();
        assert_eq!((text.as_str(), two), ("'\u{2252}' AND '\u{3042}\u{7E8A}'", None));
        assert_eq!(codes, Codes(vec![('\u{2252}', b"\x87\x90".to_vec()), ('\u{7E8A}', b"\xED\x40".to_vec())]));
        assert_eq!(put(Some(s), &text, &codes).unwrap(), nec);
        // The same code again, and the codes which the set gives.
        assert_eq!(s.decode_coded(b"\x87\x90\x87\x90", "Q").unwrap().1.0.len(), 1);
        assert_eq!(s.decode_coded(b"\x81\xe0\xFA\x5C", "Q").unwrap(), ("\u{2252}\u{7E8A}".to_string(), Codes::default(), None));
        assert_eq!(put(Some(s), "\u{2252}", &Codes::default()).unwrap(), b"\x81\xe0");
        // Two codes of one character, in either order and again: the character has an empty code,
        // and the third part tells why a database of the set would get other bytes (T0290 review
        // F2: refused only there, see `statement_chars` of sql.rs).
        let two = "not supported: Q has the character \u{2252} (U+2252) both as X'8790' and as X'81E0', and a text goes to the database with one code for each character";
        let both = Codes(vec![('\u{2252}', Vec::new())]);
        assert_eq!(s.decode_coded(b"\x87\x90\x81\xe0", "Q").unwrap(), ("\u{2252}\u{2252}".to_string(), both.clone(), Some(two.to_string())));
        let (_, codes, why) = s.decode_coded(b"\x81\xe0\x87\x90\x87\x90", "Q").unwrap();
        assert_eq!((codes, why.unwrap().contains("both as X'81E0' and as X'8790'")), (both, true));
        // Bytes which are no character.
        let e = s.decode_coded(b"A\x85", "Q").unwrap_err();
        assert_eq!(e, "Q has a text which is not of JA16SJIS, the character set of NLS_LANG: the bytes X'85' are no character of it");
        assert!(s.decode_coded(b"A\x82", "Q").unwrap_err().starts_with("Q has a text which is not of JA16SJIS"));
        // F6 of the T0290 review: the message of X'EAA5' to X'EAFC' has one "not supported".
        let e = s.decode_coded(b"\xEA\xA7", "Q").unwrap_err();
        assert!(e.starts_with("Q has a text which is not of JA16SJIS, the character set of NLS_LANG: the bytes X'EAA7' are no character of it") && !e.contains("not supported:"), "{e}");
        // Every code of two bytes of JA16SJIS and JA16SJISTILDE comes back as it is.
        for s in [sjis(false), sjis(true)] {
            for lead in (0x81..=0x9Fu8).chain(0xE0..=0xFC) {
                for trail in (0x40..=0x7Eu8).chain(0x80..=0xFC) {
                    let code = [lead, trail];
                    if let Ok((text, codes, None)) = s.decode_coded(&code, "Q") {
                        assert_eq!(put(Some(s), &text, &codes).unwrap(), code, "{} X'{}'", s.name(), hex(&code));
                    }
                }
            }
        }
        // Every code of JA16EUC and JA16EUCTILDE (F4 of the T0290 review): two bytes, the kana of
        // X'8E', and JIS X 0212 of X'8F', three bytes. Only JA16EUCTILDE has a code which is not the
        // one of its character, X'8FA2B7' of U+FF5E (whose code is X'A1C1').
        let row = || 0xA1..=0xFEu8;
        let mut kept = Vec::new();
        for e in [euc(false), euc(true)] {
            let mut all: Vec<Vec<u8>> = row().flat_map(|a| row().map(move |b| vec![a, b])).collect();
            all.extend((0xA1..=0xDFu8).map(|b| vec![0x8E, b]));
            all.extend(row().flat_map(|a| row().map(move |b| vec![0x8F, a, b])));
            let mut other = Vec::new();
            for code in all {
                if let Ok((text, codes, None)) = e.decode_coded(&code, "Q") {
                    assert_eq!(put(Some(e), &text, &codes).unwrap(), code, "{} X'{}'", e.name(), hex(&code));
                    other.extend((!codes.is_empty()).then(|| code.clone()));
                }
            }
            kept.push(other);
        }
        assert_eq!(kept, [Vec::<Vec<u8>>::new(), vec![b"\x8f\xa2\xb7".to_vec()]]);
        let (text, codes, _) = euc(false).decode_coded(b"\x8f\xa2\xaf", "Q").unwrap();
        assert_eq!(put(Some(euc(false)), &text, &codes).unwrap(), b"\x8f\xa2\xaf");
        // The TILDE sets: X'8160' of JA16SJISTILDE, X'A1C1' and X'8FA2B7' of JA16EUCTILDE.
        for (set, code) in [(sjis(true), &b"\x81\x60"[..]), (euc(true), b"\xa1\xc1"), (euc(true), b"\x8f\xa2\xb7")] {
            let (text, codes, two) = set.decode_coded(code, "Q").unwrap();
            assert_eq!((put(Some(set), &text, &codes).unwrap().as_slice(), two), (code, None), "{} X'{}'", set.name(), hex(code));
        }
        let (a, _, _) = euc(true).decode_coded(b"\xa1\xc1", "Q").unwrap();
        let (b, _, _) = euc(true).decode_coded(b"\x8f\xa2\xb7", "Q").unwrap();
        // Both are U+FF5E there, so that one text with both has two codes of it.
        assert_eq!((a.as_str(), b.as_str()), ("\u{FF5E}", "\u{FF5E}"));
        assert!(euc(true).decode_coded(b"\xa1\xc1\x8f\xa2\xb7", "Q").unwrap().2.is_some());
        assert_eq!(Charset::Al32Utf8.decode_coded("\u{2252}".as_bytes(), "Q").unwrap(), ("\u{2252}".to_string(), Codes::default(), None));
        // A code which is not one of its character in the set of NLS_LANG, as one of a source in
        // another encoding, is refused.
        let wrong = Codes(vec![('\u{2252}', b"\x81\x48".to_vec())]);
        let e = put(Some(s), "\u{2252}", &wrong).unwrap_err();
        assert!(e.starts_with("not supported: the code X'8148' of the character \u{2252} (U+2252) in the text of the statement, which is not one of it in JA16SJIS"), "{e}");
        let nec = Codes(vec![('\u{2252}', b"\x87\x90".to_vec())]);
        assert!(put(None, "\u{2252}", &nec).unwrap_err().contains("which is not one of it in AL32UTF8"));
        let utf8 = Codes(vec![('\u{2252}', "\u{2252}".as_bytes().to_vec())]);
        assert_eq!(put(None, "A\u{2252}", &utf8).unwrap(), "A\u{2252}".as_bytes());
        // One code for each character.
        let mut codes = Codes::default();
        assert_eq!(codes.add('\u{2252}', b"\x87\x90"), Ok(()));
        assert_eq!(codes.add('\u{2252}', b"\x87\x90"), Ok(()));
        assert_eq!(codes.add('\u{2252}', b"\x81\xe0"), Err(b"\x87\x90".to_vec()));
        assert_eq!(Charset::of(s.name()), Ok(s));
    }

    /// Connected in the character set of NLS_LANG, as OCI is for Pro*COBOL, the bytes of a host
    /// variable go to the database as they are, and those of the database come back as they are
    /// (Globalization Support Guide 19, GUID-372A5104): a text is cut by its codes, whatever they
    /// are, and never inside one (Pro*COBOL Programmer's Guide 10.2, 4-19; 12.2, 4-33).
    #[test]
    fn bytes_as_they_are_guid_372a5104() {
        let s = Some(sjis(false));
        // あ, NEC row 13 X'8790' (U+2252, as X'81E0'), X'85' (no character), B.
        let bytes = b"A\x82\xa0\x87\x90\x85B";
        assert_eq!(fitting(s, bytes, 2), (1, 1));
        assert_eq!(fitting(s, bytes, 3), (3, 2));
        assert_eq!(fitting(s, bytes, 4), (3, 2));
        assert_eq!(fitting(s, bytes, 5), (5, 3));
        assert_eq!(fitting(s, bytes, 99), (7, 5));
        // JA16EUC of three bytes, and UTF-8.
        assert_eq!(fitting(Some(euc(false)), b"\x8f\xa2\xaf\xa4\xa2", 4), (3, 1));
        assert_eq!(fitting(None, "a\u{3042}".as_bytes(), 3), (1, 1));
        // A trail byte X'5C' (表, X'955C') is inside its code, not a backslash of its own.
        assert_eq!(fitting(s, b"\x95\x5cA", 1), (0, 0));
        assert_eq!(fitting(s, b"\x95\x5cA", 2), (2, 1));
        assert_eq!(fitting(s, b"A\x95\x5c\x95\x5c", 4), (3, 2));
        // A field shorter than the first character gets none of it.
        assert_eq!(fitting(s, b"\x82\xa0", 1), (0, 0));
        assert_eq!(fitting(Some(euc(false)), b"\x8f\xa2\xaf", 2), (0, 0));
        assert_eq!(fitting(None, "\u{3042}".as_bytes(), 2), (0, 0));
        assert_eq!(fitting(s, b"", 0), (0, 0));
        // What is only shown: U+FFFD for a code which is no character.
        assert_eq!(sjis(false).decode_shown(bytes), "A\u{3042}\u{2252}\u{FFFD}B");
        assert_eq!(sjis(false).decode_shown(b"A\x82"), "A\u{FFFD}");
        // A character of the private use planes is no longer anything but a character, which the
        // set does not have, and for which Oracle puts its replacement character.
        let s = sjis(false);
        assert_eq!(s.encode("\u{108790}"), Ok(REPLACEMENT_SJIS.to_vec()));
        assert!(s.replaces_no_character() && !Charset::Al32Utf8.replaces_no_character());
    }

    /// The message of an error of the database loses the white space at its end, as its
    /// characters did before they were bytes (`str::trim_end`; T0287 review L3): U+3000 is
    /// X'8140' of JA16SJIS, U+00A0 is X'C2A0' of UTF-8; a byte of ASCII where they are not of the
    /// set (GUID-372A5104).
    #[test]
    fn messages_without_the_white_space_at_their_end() {
        let s = Some(sjis(false));
        assert_eq!(trim_end_in(s, b"ORA-00001: \x82\xa0\x81\x40 \n"), b"ORA-00001: \x82\xa0");
        // X'8790' of the NEC row 13 and ＝ (X'8181'), which is no white space, stay.
        assert_eq!(trim_end_in(s, b"ORA-1: \x87\x90\x81\x81\n"), b"ORA-1: \x87\x90\x81\x81");
        assert_eq!(trim_end_in(None, "ORA-1: \u{3042}\u{A0}\u{3000}\r\n".as_bytes()), "ORA-1: \u{3042}".as_bytes());
        assert_eq!(trim_end_in(Some(Charset::UsAscii), b"ORA-1: x\t \n"), b"ORA-1: x");
        assert_eq!(trim_end_in(None, b"ORA-1: \xff \n"), b"ORA-1: \xff");
    }

    /// WRITE of a CLOB sends AMOUNT characters (Pro*COBOL Programmer's Guide 10.2, 13-17) as the
    /// bytes of the client (12.2, 4-33): as many bytes as those characters have, each code one,
    /// X'8790' and X'85' of JA16SJIS too, as `code_at` reads them.
    #[test]
    fn the_bytes_of_the_first_characters_13_17() {
        let s = Some(sjis(false));
        assert_eq!(bytes_of_chars(s, b"A\x82\xa0\x87\x90\x85B", 3), 5);
        assert_eq!(bytes_of_chars(s, b"A\x82\xa0\x87\x90\x85B", 4), 6);
        assert_eq!(bytes_of_chars(s, b"A\x82\xa0", 9), 3);
        assert_eq!(bytes_of_chars(Some(euc(false)), b"\x8f\xa2\xaf\xa4\xa2", 1), 3);
        assert_eq!(bytes_of_chars(None, "a\u{3042}\u{1F600}b".as_bytes(), 3), 8);
        assert_eq!(bytes_of_chars(Some(Charset::UsAscii), b"abc", 2), 2);
    }

    /// The bytes of the first characters of `sent_text`, which WRITE of a CLOB sends (Pro*COBOL
    /// Programmer's Guide 10.2, 13-17), cut as `decode` reads them where it does (T0454): X'822041' is
    /// U+FFFD A, so its two characters are all three bytes, and X'4182' is A, one byte; where `decode`
    /// refuses them (X'8220' before blanks at the end), one code each, as `decode_shown`.
    #[test]
    fn the_bytes_of_the_characters_which_are_sent_13_17() {
        let s = Some(sjis(false));
        assert_eq!(sjis(false).decode(b"\x82\x20A").unwrap(), "\u{FFFD}A");
        assert_eq!(bytes_of_sent_chars(s, b"\x82\x20A", 2), 3);
        assert_eq!(bytes_of_sent_chars(s, b"\x82\x20A", 1), 2);
        assert_eq!(bytes_of_sent_chars(s, b"A\x82", 1), 1);
        assert_eq!(bytes_of_sent_chars(s, b"A\x82\xa0\x87\x90\x85B", 4), 6);
        assert!(sjis(false).decode(b"A\x82 ").is_err());
        assert_eq!(sjis(false).decode_shown(b"A\x82 "), "A\u{FFFD} ");
        assert_eq!(bytes_of_sent_chars(s, b"A\x82 ", 2), 2);
        assert_eq!(bytes_of_sent_chars(None, "a\u{3042}b".as_bytes(), 2), 4);
    }
}
