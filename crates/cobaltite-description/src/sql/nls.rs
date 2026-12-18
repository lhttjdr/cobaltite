//! The character set of the client of Oracle, in which Pro*COBOL takes and gives the text of host
//! variables: that of NLS_LANG for PIC X, and that of NLS_NCHAR, or else of NLS_LANG, for PIC N
//! (Pro*COBOL Programmer's Guide 12.2, 4.9 and 4.9.7, 4-31 to 4-34). Without NLS_LANG it is
//! AMERICAN_AMERICA.US7ASCII (Database Globalization Support Guide 19 and 23, "Choosing a Locale
//! with the NLS_LANG Environment Variable").
//!
//! JA16SJIS and JA16EUC are Shift-JIS and EUC of Japanese; JA16SJISTILDE and JA16EUCTILDE are
//! "the same ... except for the way that the wave dash and the tilde are mapped to and from
//! Unicode" (Globalization Support Guide 23, Table A-4). Neither guide tells to which characters
//! of Unicode these sets map the characters of JIS X 0208 which other tables of Shift-JIS map
//! differently (the wave dash, the double vertical line, the minus sign, the cent, pound and not
//! signs), nor whether they have the extensions of NEC and IBM or the user-defined characters:
//! these are refused. JA16EUC is "24-bit", so it has JIS X 0212 too.

use encoding_rs::{EUC_JP, SHIFT_JIS};

/// A character set of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Charset {
    UsAscii,
    /// AL32UTF8: UTF-8.
    Al32Utf8,
    /// UTF8: UTF-8 with the characters beyond U+FFFF as surrogates (CESU-8), which are refused.
    Utf8,
    /// JA16SJIS and JA16SJISTILDE.
    ShiftJis,
    /// JA16EUC and JA16EUCTILDE.
    Euc,
    /// AL16UTF16, which only NLS_NCHAR can have (4-33).
    Al16Utf16,
}

/// Those whose characters these sets give is not known: see the module.
const UNSURE_SHIFT_JIS: [[u8; 2]; 6] = [[0x81, 0x60], [0x81, 0x61], [0x81, 0x7C], [0x81, 0x91], [0x81, 0x92], [0x81, 0xCA]];
const UNSURE_EUC: [&[u8]; 7] = [b"\xA1\xC1", b"\xA1\xC2", b"\xA1\xDD", b"\xA1\xF1", b"\xA1\xF2", b"\xA2\xCC", b"\x8F\xA2\xB7"];

impl Charset {
    /// That of a name of Oracle.
    pub(crate) fn of(name: &str) -> Result<Charset, String> {
        Ok(match name.trim().to_ascii_uppercase().as_str() {
            "US7ASCII" => Charset::UsAscii,
            "AL32UTF8" => Charset::Al32Utf8,
            "UTF8" => Charset::Utf8,
            "JA16SJIS" | "JA16SJISTILDE" => Charset::ShiftJis,
            "JA16EUC" | "JA16EUCTILDE" => Charset::Euc,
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

    /// The characters of the bytes of a host variable.
    pub(crate) fn decode(self, bytes: &[u8]) -> Result<String, String> {
        let no = |at: usize, n: usize| Err(format!("the bytes X'{}' are no character of it", hex(&bytes[at..(at + n).min(bytes.len())])));
        let mut out = String::new();
        let mut at = 0;
        while at < bytes.len() {
            let b = bytes[at];
            if b < 0x80 && self != Charset::Al16Utf16 {
                out.push(b as char);
                at += 1;
                continue;
            }
            let n = match self {
                Charset::UsAscii => return no(at, 1),
                Charset::Al32Utf8 | Charset::Utf8 => {
                    let n = match b {
                        0xC2..=0xDF => 2,
                        0xE0..=0xEF => 3,
                        0xF0..=0xF4 if self == Charset::Al32Utf8 => 4,
                        _ => return no(at, 1),
                    };
                    match bytes.get(at..at + n).and_then(|s| std::str::from_utf8(s).ok()) {
                        Some(s) => out.push_str(s),
                        None => return no(at, n),
                    }
                    n
                }
                Charset::ShiftJis => {
                    if (0xA1..=0xDF).contains(&b) {
                        out.push(char::from_u32(0xFF61 + u32::from(b - 0xA1)).expect("a half-width katakana"));
                        at += 1;
                        continue;
                    }
                    let is_lead = matches!(b, 0x81..=0x84 | 0x88..=0x9F | 0xE0..=0xEA);
                    let pair = bytes.get(at..at + 2).filter(|p| is_lead && matches!(p[1], 0x40..=0x7E | 0x80..=0xFC));
                    let Some(pair) = pair else { return no(at, 2) };
                    if UNSURE_SHIFT_JIS.iter().any(|u| u == pair) {
                        return Err(unsure(pair));
                    }
                    match one(SHIFT_JIS.decode_without_bom_handling_and_without_replacement(pair).as_deref()) {
                        Some(c) => out.push(c),
                        None => return no(at, 2),
                    }
                    2
                }
                Charset::Euc => {
                    let n = match b {
                        0x8E => {
                            match bytes.get(at + 1) {
                                Some(&k @ 0xA1..=0xDF) => out.push(char::from_u32(0xFF61 + u32::from(k - 0xA1)).expect("a half-width katakana")),
                                _ => return no(at, 2),
                            }
                            at += 2;
                            continue;
                        }
                        0x8F => 3,
                        0xA1..=0xA8 | 0xB0..=0xF4 => 2,
                        _ => return no(at, 1),
                    };
                    let Some(code) = bytes.get(at..at + n).filter(|c| c[1..].iter().all(|t| (0xA1..=0xFE).contains(t))) else { return no(at, n) };
                    if UNSURE_EUC.contains(&code) {
                        return Err(unsure(code));
                    }
                    match one(EUC_JP.decode_without_bom_handling_and_without_replacement(code).as_deref()) {
                        Some(c) => out.push(c),
                        None => return no(at, n),
                    }
                    n
                }
                Charset::Al16Utf16 => {
                    let units: Vec<u16> = bytes.chunks(2).map(|c| u16::from_be_bytes([c[0], *c.get(1).unwrap_or(&0)])).collect();
                    if bytes.len() % 2 != 0 {
                        return no(bytes.len() - 1, 1);
                    }
                    return String::from_utf16(&units).map_err(|_| "it has a surrogate without its other half".to_string());
                }
            };
            at += n;
        }
        Ok(out)
    }

    /// The bytes of a text in this set. `Err` has a character which it does not have, or whose
    /// bytes are not known (see [`Charset::decode`]).
    pub(crate) fn encode(self, text: &str) -> Result<Vec<u8>, char> {
        let mut out = Vec::new();
        for c in text.chars() {
            out.extend(self.encode_char(c)?);
        }
        Ok(out)
    }

    pub(crate) fn encode_char(self, c: char) -> Result<Vec<u8>, char> {
        let mut buffer = [0; 4];
        let bytes = match self {
            Charset::Al16Utf16 => return Ok(c.encode_utf16(&mut [0; 2]).iter().flat_map(|u| u.to_be_bytes()).collect()),
            _ if c.is_ascii() => return Ok(vec![c as u8]),
            Charset::UsAscii => return Err(c),
            Charset::Utf8 if u32::from(c) > 0xFFFF => return Err(c),
            Charset::Al32Utf8 | Charset::Utf8 => return Ok(c.encode_utf8(&mut buffer).as_bytes().to_vec()),
            Charset::ShiftJis => SHIFT_JIS.encode(c.encode_utf8(&mut buffer)),
            Charset::Euc => EUC_JP.encode(c.encode_utf8(&mut buffer)),
        };
        let (bytes, _, unmappable) = bytes;
        // Back to the same character by the rules of `decode`: so U+00A5, which encoding_rs
        // puts as X'5C', is not taken.
        match unmappable {
            false if self.decode(&bytes).is_ok_and(|t| t.chars().eq([c])) => Ok(bytes.into_owned()),
            _ => Err(c),
        }
    }
}

fn one(text: Option<&str>) -> Option<char> {
    let mut chars = text?.chars();
    chars.next().filter(|_| chars.next().is_none())
}

fn unsure(bytes: &[u8]) -> String {
    format!(
        "not supported: X'{}', as the Oracle documentation does not tell to which character of Unicode it maps (Globalization \
         Support Guide 23, Table A-4)",
        hex(bytes)
    )
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_sets_of_the_client() {
        let sjis = Charset::of("JA16SJIS").unwrap();
        // あ日, the half-width katakana ｱ, and ASCII.
        assert_eq!(sjis.decode(b"A\x82\xa0\x93\xfa\xb1"), Ok("A\u{3042}\u{65E5}\u{FF71}".to_string()));
        assert_eq!(sjis.encode("A\u{3042}\u{65E5}\u{FF71}"), Ok(b"A\x82\xa0\x93\xfa\xb1".to_vec()));
        assert_eq!(Charset::of("ja16sjistilde"), Ok(Charset::ShiftJis));
        // The wave dash, and the IBM extension 纊 (X'FA5C', also X'ED40').
        assert!(sjis.decode(b"\x81\x60").unwrap_err().contains("not supported: X'8160'"));
        assert_eq!(sjis.encode("\u{301C}"), Err('\u{301C}'));
        assert_eq!(sjis.encode("\u{FF5E}"), Err('\u{FF5E}'));
        assert!(sjis.decode(b"\xfa\x5c").unwrap_err().contains("X'FA5C' are no character"));
        assert_eq!(sjis.encode("\u{7E8A}"), Err('\u{7E8A}'));
        assert_eq!(sjis.encode("\u{A5}"), Err('\u{A5}'));
        assert!(sjis.decode(b"\x82").unwrap_err().contains("X'82' are no character"));
        let euc = Charset::of("JA16EUC").unwrap();
        assert_eq!(euc.decode(b"\xa4\xa2\xc6\xfc\x8e\xb1"), Ok("\u{3042}\u{65E5}\u{FF71}".to_string()));
        assert_eq!(euc.encode("\u{3042}\u{65E5}\u{FF71}"), Ok(b"\xa4\xa2\xc6\xfc\x8e\xb1".to_vec()));
        assert!(euc.decode(b"\xa1\xc1").unwrap_err().contains("not supported: X'A1C1'"));
        let utf8 = Charset::of("AL32UTF8").unwrap();
        assert_eq!(utf8.decode("\u{3042}\u{1F600}".as_bytes()), Ok("\u{3042}\u{1F600}".to_string()));
        assert_eq!(Charset::Utf8.encode("\u{1F600}"), Err('\u{1F600}'));
        assert!(Charset::UsAscii.decode(b"\x82\xa0").unwrap_err().contains("X'82' are no character"));
        assert_eq!(Charset::UsAscii.encode("\u{3042}"), Err('\u{3042}'));
        assert_eq!(Charset::Al16Utf16.encode("A\u{3042}"), Ok(b"\x00A\x30\x42".to_vec()));
        assert!(Charset::of("WE8EBCDIC37").unwrap_err().starts_with("not supported: the character set WE8EBCDIC37"));
        assert_eq!(Charset::of_nls_lang("JAPANESE_JAPAN.JA16SJIS"), Ok(("JA16SJIS".to_string(), Charset::ShiftJis)));
        assert!(Charset::of_nls_lang("JAPANESE_JAPAN").unwrap_err().contains("without a character set"));
        assert!(Charset::of_nls_lang("AMERICAN_AMERICA.AL16UTF16").unwrap_err().contains("for NLS_NCHAR"));
    }
}
