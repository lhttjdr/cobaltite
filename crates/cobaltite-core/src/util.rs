//! Small helpers (`koopa.core.util`).

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

/// The file name part of a path (after the last `/` or `\`).
pub fn file_name(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// The file name without its extension.
pub fn base_name(file_name: &str) -> &str {
    match file_name.rfind('.') {
        Some(i) => &file_name[..i],
        None => file_name,
    }
}

/// The extension of a file name, without the dot ("" if none).
pub fn extension(file_name: &str) -> &str {
    match file_name.rfind('.') {
        Some(i) => &file_name[i + 1..],
        None => "",
    }
}

// ---------------------------------------------------------------------------
// Encoding (`koopa.core.util.Encoding` + `Files.getReader`)
// ---------------------------------------------------------------------------

/// The source encoding: the `COBALTITE_ENCODING` environment variable (the
/// counterpart of Java's `koopa.encoding` system property), read on every
/// call. `None` means the default, UTF-8.
///
/// Java falls back to `Charset.defaultCharset()` when the property is unset
/// or names an unsupported charset; on Java 17 that is the platform charset
/// (e.g. windows-1252 or GBK on Windows, usually UTF-8 on Linux/macOS). This
/// port uses UTF-8 as the default instead (as Java 18+ does).
///
/// [`set_source_encoding`] takes precedence, and over that
/// [`set_thread_source_encoding`]. Those two are known encodings; that of `COBALTITE_ENCODING` is
/// given as it is set, which [`checked_source_encoding`] (what the reader of source files reads
/// in) and [`environment_encoding`] refuse where it is not known.
pub fn source_encoding() -> Option<String> {
    if let Some(e) = THREAD_ENCODING.with_borrow(|e| e.clone()) {
        return Some(e);
    }
    let set = ENCODING.read().unwrap_or_else(|e| e.into_inner()).clone();
    set.or_else(|| std::env::var("COBALTITE_ENCODING").ok())
}

/// The encoding which `COBALTITE_ENCODING` names: `None` where it is not set or empty, `Err` naming
/// the variable where it is no encoding which is known, as `--encoding` is refused. Never UTF-8 in
/// the place of a label which is not known.
pub fn environment_encoding() -> Result<Option<String>, String> {
    named_by_environment(std::env::var_os("COBALTITE_ENCODING").as_deref())
}

/// The encoding which `COBALTITE_ENCODING` names when it is set to `set` ([`environment_encoding`]).
fn named_by_environment(set: Option<&std::ffi::OsStr>) -> Result<Option<String>, String> {
    let Some(set) = set else { return Ok(None) };
    let Some(set) = set.to_str() else { return Err("COBALTITE_ENCODING is not text, and so names no encoding which is known".to_string()) };
    let e = set.trim();
    if e.is_empty() {
        return Ok(None);
    }
    check_encoding(e).map_err(|_| format!("Unknown encoding in COBALTITE_ENCODING: {e}"))?;
    Ok(Some(e.to_string()))
}

/// The [`source_encoding`], refused where it is that of `COBALTITE_ENCODING` and not known
/// ([`environment_encoding`]): what the reader of source files reads in.
pub fn checked_source_encoding() -> Result<Option<String>, String> {
    if let Some(e) = THREAD_ENCODING.with_borrow(|e| e.clone()) {
        return Ok(Some(e));
    }
    if let Some(e) = ENCODING.read().unwrap_or_else(|e| e.into_inner()).clone() {
        return Ok(Some(e));
    }
    environment_encoding()
}

/// Whether an encoding is known: no encoding and an empty one are UTF-8, as for [`check_encoding`].
/// The helpers which encode and decode know no character of one which is not known.
fn is_known(encoding: Option<&str>) -> bool {
    encoding.is_none_or(|e| check_encoding(e).is_ok())
}

static ENCODING: std::sync::RwLock<Option<String>> = std::sync::RwLock::new(None);

thread_local! {
    static THREAD_ENCODING: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Sets the source encoding for this thread only, so that threads can parse
/// files with different encodings. `None` goes back to that of the process.
pub fn set_thread_source_encoding(encoding: Option<&str>) -> Result<(), String> {
    let encoding = encoding.map(str::trim).filter(|e| !e.is_empty());
    encoding.map_or(Ok(()), check_encoding)?;
    THREAD_ENCODING.set(encoding.map(str::to_string));
    Ok(())
}

/// The source encoding of this thread only, as [`set_thread_source_encoding`] set it; `None` if it
/// has none and so goes by that of the process. Saving it and setting it again later gives back
/// what the thread had, without making the encoding of the process its own.
pub fn thread_source_encoding() -> Option<String> {
    THREAD_ENCODING.with_borrow(|e| e.clone())
}

/// Fails if the encoding is not known. An empty one is the default.
pub fn check_encoding(encoding: &str) -> Result<(), String> {
    let e = encoding.trim();
    if !e.is_empty() && !is_latin_1(&normalized(e)) && !is_ascii(&normalized(e)) && for_label(e).is_none() {
        return Err(format!("Unknown encoding: {e}"));
    }
    Ok(())
}

/// Sets the source encoding for the whole process, as Java did. Fails if the
/// encoding is not known. `None` leaves it to `COBALTITE_ENCODING`.
pub fn set_source_encoding(encoding: Option<&str>) -> Result<(), String> {
    let encoding = encoding.map(str::trim).filter(|e| !e.is_empty());
    encoding.map_or(Ok(()), check_encoding)?;
    *ENCODING.write().unwrap_or_else(|e| e.into_inner()) = encoding.map(str::to_string);
    Ok(())
}

fn normalized(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace('_', "-")
}

/// These are not what the WHATWG makes of them: windows-1252.
fn is_latin_1(name: &str) -> bool {
    matches!(name, "iso-8859-1" | "iso8859-1" | "latin1" | "l1" | "8859-1" | "iso-latin-1" | "cp819")
}

fn is_ascii(name: &str) -> bool {
    matches!(name, "us-ascii" | "ascii" | "646" | "iso646-us")
}

fn for_label(name: &str) -> Option<&'static encoding_rs::Encoding> {
    // Names used on Windows and by Java, which encoding_rs does not know.
    let name = match normalized(name).as_str() {
        "cp932" | "ms932" | "windows-932" => "shift_jis".to_string(),
        "cp936" | "ms936" | "windows-936" => "gbk".to_string(),
        "cp949" | "ms949" | "windows-949" => "euc-kr".to_string(),
        "cp950" | "ms950" | "windows-950" => "big5".to_string(),
        _ => name.trim().to_string(),
    };
    encoding_rs::Encoding::for_label_no_replacement(name.as_bytes())
}

/// A code set with characters of two bytes, whose space Micro Focus names: in Shift JIS X'8140',
/// in EUC X'A1A1' (the insertion character B, HRLHLHEDBC0N).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoubleByteCode {
    ShiftJis,
    Euc,
}

impl DoubleByteCode {
    /// That of an encoding, if it is one of them.
    pub fn of(encoding: &str) -> Option<DoubleByteCode> {
        match for_label(encoding) {
            Some(e) if e == encoding_rs::SHIFT_JIS => Some(DoubleByteCode::ShiftJis),
            Some(e) if e == encoding_rs::EUC_JP => Some(DoubleByteCode::Euc),
            _ => None,
        }
    }

    /// That of the configured [`source_encoding`].
    pub fn of_source() -> Option<DoubleByteCode> {
        source_encoding().as_deref().and_then(DoubleByteCode::of)
    }

    /// The space of two bytes.
    pub fn space(self) -> [u8; 2] {
        match self {
            DoubleByteCode::ShiftJis => [0x81, 0x40],
            DoubleByteCode::Euc => [0xA1, 0xA1],
        }
    }

    /// The bytes of the text, by [`encode_with`], if each character has two. `Err` has the first
    /// character which has not, or whose bytes are not known.
    pub fn encode(self, text: &str) -> Result<Vec<u8>, char> {
        let name = match self {
            DoubleByteCode::ShiftJis => encoding_rs::SHIFT_JIS.name(),
            DoubleByteCode::Euc => encoding_rs::EUC_JP.name(),
        };
        let mut bytes = Vec::new();
        let mut buffer = [0; 4];
        for c in text.chars() {
            match encode_with(c.encode_utf8(&mut buffer), Some(name)) {
                Ok(one) if one.len() == 2 => bytes.extend_from_slice(&one),
                _ => return Err(c),
            }
        }
        Ok(bytes)
    }
}

/// Decodes bytes with the given encoding: UTF-8 (for none), or anything
/// in the WHATWG encoding standard, such as Shift_JIS, GBK, GB18030, Big5,
/// EUC-JP, EUC-KR and windows-125x. Malformed input is replaced with
/// U+FFFD, as Java's `InputStreamReader` does. A UTF-8 byte order mark is
/// kept (Java does not strip it either). A label which is not known
/// ([`check_encoding`]) has no characters: each byte is one U+FFFD, never
/// read as UTF-8 (Java fell back to its default charset there).
pub fn decode_bytes_with(bytes: &[u8], encoding: Option<&str>) -> String {
    if !is_known(encoding) {
        return bytes.iter().map(|_| '\u{FFFD}').collect();
    }
    let name = encoding.map(normalized).unwrap_or_default();
    if is_latin_1(&name) {
        return bytes.iter().map(|&b| b as char).collect();
    }
    if is_ascii(&name) {
        return bytes.iter().map(|&b| if b < 0x80 { b as char } else { '\u{FFFD}' }).collect();
    }
    match encoding.and_then(for_label) {
        Some(e) if e != encoding_rs::UTF_8 => e.decode_without_bom_handling(bytes).0.into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Decodes bytes with the configured [`source_encoding`]
/// (`Encoding.getString`).
pub fn decode_bytes(bytes: &[u8]) -> String {
    decode_bytes_with(bytes, source_encoding().as_deref())
}

/// A sequence of bytes which is no character of the encoding: [`decode_bytes_with`] puts one
/// U+FFFD in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadBytes {
    /// Where the sequence begins, in bytes from the start of the input.
    pub offset: usize,
    pub bytes: Vec<u8>,
}

impl BadBytes {
    /// The bytes in hexadecimal, as in a COBOL literal X'..': `"81FF"`.
    pub fn hex(&self) -> String {
        self.bytes.iter().map(|b| format!("{b:02X}")).collect()
    }
}

/// The name under which messages give an encoding: the one asked for, or UTF-8 for none.
fn encoding_label(encoding: Option<&str>) -> &str {
    encoding.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("UTF-8")
}

/// Decodes as [`decode_bytes_with`] does, to the same text, and also gives every sequence of
/// bytes which is no character of the encoding, which that text holds as one U+FFFD each.
pub fn decode_checked_with(bytes: &[u8], encoding: Option<&str>) -> (String, Vec<BadBytes>) {
    let (text, bad) = decode_placed(bytes, encoding);
    (text, bad.into_iter().map(|(bad, _)| bad).collect())
}

/// As [`decode_checked_with`], to the same text and bad bytes, with the codes of the characters
/// which the encoding has more than one code for, by their places in the text, as
/// [`read_source_file_checked`] records them for a file (used by `cobaltite format`, which writes
/// them back).
pub fn decode_checked_kept(bytes: &[u8], encoding: Option<&str>) -> (String, Vec<BadBytes>, crate::sources::CharCodes) {
    let (text, bad, codes) = decode_kept(bytes, encoding);
    (text, bad.into_iter().map(|(bad, _)| bad).collect(), crate::sources::CharCodes::new(encoding, codes))
}

/// As [`decode_checked_with`], with each bad sequence the index in the text of its U+FFFD: the
/// text alone does not tell it from a U+FFFD which the input holds as a character.
fn decode_placed(bytes: &[u8], encoding: Option<&str>) -> (String, Vec<(BadBytes, usize)>) {
    let name = encoding.map(normalized).unwrap_or_default();
    let (mut text, mut bad) = (String::with_capacity(bytes.len()), Vec::new());
    if !is_known(encoding) {
        // No byte is a character of a label which is not known.
        for (offset, &b) in bytes.iter().enumerate() {
            bad.push((BadBytes { offset, bytes: vec![b] }, text.len()));
            text.push('\u{FFFD}');
        }
    } else if is_latin_1(&name) {
        text.extend(bytes.iter().map(|&b| b as char));
    } else if is_ascii(&name) {
        for (offset, &b) in bytes.iter().enumerate() {
            if b < 0x80 {
                text.push(b as char);
            } else {
                bad.push((BadBytes { offset, bytes: vec![b] }, text.len()));
                text.push('\u{FFFD}');
            }
        }
    } else {
        match encoding.and_then(for_label) {
            Some(e) if e != encoding_rs::UTF_8 => return decode_placed_whatwg(bytes, e),
            _ => {
                // The chunks which `String::from_utf8_lossy` takes too.
                let mut offset = 0;
                for chunk in bytes.utf8_chunks() {
                    text.push_str(chunk.valid());
                    offset += chunk.valid().len();
                    if !chunk.invalid().is_empty() {
                        bad.push((BadBytes { offset, bytes: chunk.invalid().to_vec() }, text.len()));
                        text.push('\u{FFFD}');
                        offset += chunk.invalid().len();
                    }
                }
            }
        }
    }
    (text, bad)
}

/// A decoder of the WHATWG encoding standard without replacement: where it stops at bytes which
/// are no character, the bytes are noted and a U+FFFD put in, as the decoder with replacement does.
fn decode_placed_whatwg(bytes: &[u8], encoding: &'static encoding_rs::Encoding) -> (String, Vec<(BadBytes, usize)>) {
    let mut decoder = encoding.new_decoder_without_bom_handling();
    let capacity = decoder.max_utf8_buffer_length_without_replacement(bytes.len()).unwrap_or(bytes.len().saturating_mul(3));
    let (mut text, mut bad, mut start) = (String::with_capacity(capacity), Vec::new(), 0);
    loop {
        let (result, read) = decoder.decode_to_string_without_replacement(&bytes[start..], &mut text, true);
        start += read;
        match result {
            encoding_rs::DecoderResult::InputEmpty => return (text, bad),
            encoding_rs::DecoderResult::OutputFull => text.reserve(3 * (bytes.len() - start) + 16),
            encoding_rs::DecoderResult::Malformed(length, after) => {
                // `length` bad bytes, then `after` bytes read beyond them, which come again.
                let end = start - after as usize;
                let offset = end - length as usize;
                bad.push((BadBytes { offset, bytes: bytes[offset..end].to_vec() }, text.len()));
                text.reserve(3);
                text.push('\u{FFFD}');
            }
        }
    }
}

/// Decodes bytes which must all be characters of the encoding; otherwise names the first bytes
/// which are not, where they are, and the encoding. For what is no source text, such as names and
/// files of settings, where a U+FFFD would silently stand for something else.
pub fn decode_strict_with(bytes: &[u8], encoding: Option<&str>) -> Result<String, String> {
    let (text, bad) = decode_checked_with(bytes, encoding);
    match bad.first() {
        None => Ok(text),
        Some(b) => Err(format!("bytes X'{}' at offset {} are no character of {}", b.hex(), b.offset, encoding_label(encoding))),
    }
}

/// The characters of bytes in the encoding, in order, each with its bytes: the shortest run of up to 4 bytes which
/// the decoder of the encoding (as [`decode_strict_with`]) reads as one character; a byte which starts none is one by
/// itself, without a character. For names whose bytes are matched against ASCII separators, quotes, escapes and
/// letters, where the second byte of a character of Shift_JIS can be one of them: 表 is X'955C', タ X'835E', ポ
/// X'837C', ア X'8341'.
///
/// In ISO-2022-JP the set which a byte is read in is chosen by the escape sequence before it (WHATWG Encoding
/// Standard 12.2.1 "ISO-2022-JP decoder"): ESC $ B and the two bytes F| after it are 日, F and | alone are ASCII. An
/// escape sequence is one by itself, without a character, and each run after it is read as the decoder reads it
/// there, after that escape sequence.
pub fn characters_with(bytes: &[u8], encoding: Option<&str>) -> Vec<(std::ops::Range<usize>, Option<char>)> {
    let stateful = encoding.and_then(for_label) == Some(encoding_rs::ISO_2022_JP);
    // The last escape sequence, which the bytes after it are read after.
    let mut escape: &[u8] = &[];
    let mut all = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if stateful && bytes[i] == 0x1B && bytes.len() - i >= 3 && decode_strict_with(&bytes[i..i + 3], encoding).is_ok_and(|t| t.is_empty()) {
            escape = &bytes[i..i + 3];
            all.push((i..i + 3, None));
            i += 3;
            continue;
        }
        let one = (1..=4.min(bytes.len() - i)).find_map(|n| {
            let text = decode_strict_with(&[escape, &bytes[i..i + n]].concat(), encoding).ok()?;
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Some((n, c)),
                _ => None,
            }
        });
        let (n, c) = one.map_or((1, None), |(n, c)| (n, Some(c)));
        all.push((i..i + n, c));
        i += n;
    }
    all
}

/// Whether each byte starts a character of the encoding, or an escape sequence of ISO-2022-JP, as [`characters_with`]
/// has them.
pub fn character_starts_with(bytes: &[u8], encoding: Option<&str>) -> Vec<bool> {
    let mut starts = vec![false; bytes.len()];
    for (range, _) in characters_with(bytes, encoding) {
        starts[range.start] = true;
    }
    starts
}

/// Bytes of a source file which are no character of its encoding, and where they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadSourceBytes {
    /// The line, from 1, as the tokens count lines (`sources::line_endings::source_endings`).
    pub line: usize,
    /// The column of their U+FFFD in the decoded line, in characters from 1.
    pub column: usize,
    /// The bytes, with their offset in the file (a byte order mark counted).
    pub bad: BadBytes,
}

impl std::fmt::Display for BadSourceBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: bytes X'{}'", self.line, self.column, self.bad.hex())
    }
}

/// What reading a source found of its bytes which its text does not tell: the bytes which are no
/// character of the encoding, and the codes of the characters which the encoding has more than one
/// code for ([`crate::sources::CharCodes`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadBytes {
    pub bad: Vec<BadSourceBytes>,
    pub codes: crate::sources::CharCodes,
}

/// Reads a source file as [`read_source_file_with`] does, to the same text, and gives also the
/// bytes which are no character of the configured [`source_encoding`], with lines and columns, and
/// the codes of its characters which the encoding has more than one code for, by their places in
/// the text.
pub fn read_source_file_checked(path: impl AsRef<std::path::Path>, cuts_ctrl_z: bool) -> std::io::Result<(String, ReadBytes)> {
    crate::inputs::file(path.as_ref());
    let bytes = std::fs::read(path.as_ref())?;
    let (mark, encoding) = marked(path.as_ref(), &bytes)?;
    let text = &bytes[mark..];
    let end = if cuts_ctrl_z { end_of_text(text) } else { text.len() };
    let (decoded, bad, codes) = decode_kept(&text[..end], encoding.as_deref());
    let placed = place_bad_bytes(&decoded, bad, mark);
    let endings = crate::sources::line_endings::mixed_in(&decoded);
    Ok((decoded, ReadBytes { bad: placed, codes: crate::sources::CharCodes::new(encoding.as_deref(), codes).with_endings(endings) }))
}

/// The places (in characters from 1) and bytes of the characters of the input which more than one
/// sequence of bytes of the encoding stands for ([`ambiguous`]).
type Codes = Vec<(i32, Box<[u8]>)>;

/// Decodes as [`decode_placed`] does, to the same text and bad bytes, and gives also the codes of
/// [`ambiguous`] characters. Only an encoding of the WHATWG standard other than UTF-8 has such
/// characters; the input is read a second time, a byte at a time, only if its text has one.
fn decode_kept(bytes: &[u8], encoding: Option<&str>) -> (String, Vec<(BadBytes, usize)>, Codes) {
    let (text, bad) = decode_placed(bytes, encoding);
    let name = encoding.map(normalized).unwrap_or_default();
    let e = match encoding.and_then(for_label) {
        Some(e) if e != encoding_rs::UTF_8 && !is_latin_1(&name) && !is_ascii(&name) => e,
        _ => return (text, bad, Vec::new()),
    };
    let twice = ambiguous(e);
    if twice.is_empty() || !text.chars().any(|c| twice.contains(&c)) {
        return (text, bad, Vec::new());
    }
    decode_codes_whatwg(bytes, e, &twice)
}

/// As [`decode_placed_whatwg`], to the same text and bad bytes (a decoder of the standard gives the
/// same however its input is cut), with the bytes of each character of `twice`: the decoder is
/// given one byte at a time, so that the bytes since the last character it gave are those of the
/// next one. Where one byte ends more than one character (Big5 has codes for two), the bytes of
/// each are not known, and those of `twice` among them are recorded with none.
fn decode_codes_whatwg(bytes: &[u8], encoding: &'static encoding_rs::Encoding, twice: &HashSet<char>) -> (String, Vec<(BadBytes, usize)>, Codes) {
    let mut decoder = encoding.new_decoder_without_bom_handling();
    let (mut text, mut bad, mut codes) = (String::with_capacity(bytes.len() * 3 / 2), Vec::new(), Vec::new());
    // Characters in `text`; the first byte of the next one; bytes which the decoder took.
    let (mut chars, mut from, mut at) = (0usize, 0usize, 0usize);
    loop {
        let last = at == bytes.len();
        text.reserve(16);
        let before = text.len();
        let (result, read) = decoder.decode_to_string_without_replacement(&bytes[at..(at + 1).min(bytes.len())], &mut text, last);
        at += read;
        let given = text[before..].chars().count();
        let first = chars + 1;
        chars += given;
        match result {
            encoding_rs::DecoderResult::InputEmpty | encoding_rs::DecoderResult::OutputFull => {
                let new = &text[before..];
                for (i, _) in new.chars().enumerate().filter(|(_, c)| twice.contains(c)) {
                    let code: Box<[u8]> = if given == 1 { bytes[from..at].into() } else { Box::new([]) };
                    codes.push((i32::try_from(first + i).unwrap_or(i32::MAX), code));
                }
                if given > 0 {
                    from = at;
                }
                if last && matches!(result, encoding_rs::DecoderResult::InputEmpty) {
                    return (text, bad, codes);
                }
            }
            encoding_rs::DecoderResult::Malformed(length, after) => {
                // As decode_placed_whatwg: `length` bad bytes, then `after` bytes taken beyond them.
                for (i, _) in text[before..].chars().enumerate().filter(|(_, c)| twice.contains(c)) {
                    codes.push((i32::try_from(first + i).unwrap_or(i32::MAX), Box::new([])));
                }
                let end = at - after as usize;
                let offset = end - length as usize;
                bad.push((BadBytes { offset, bytes: bytes[offset..end].to_vec() }, text.len()));
                text.push('\u{FFFD}');
                chars += 1;
                from = end;
            }
        }
    }
}

/// The lines and columns of the bad bytes from the indexes of their U+FFFD in the text.
fn place_bad_bytes(text: &str, bad: Vec<(BadBytes, usize)>, mark: usize) -> Vec<BadSourceBytes> {
    // The lines as the tokens have them: the configured line endings of COBOL source
    // (`sources::line_endings::source_endings`, T0411).
    let chars: Vec<char> = text.chars().collect();
    let starts: Vec<usize> = std::iter::once(0).chain(crate::sources::line_endings::source_endings(&chars).into_iter().map(|(at, len)| at + len)).collect();
    let mut placed = Vec::with_capacity(bad.len());
    for (mut bytes, index) in bad {
        let at = text[..index.min(text.len())].chars().count();
        let line = starts.partition_point(|&s| s <= at);
        let column = at - starts[line - 1] + 1;
        bytes.offset += mark;
        placed.push(BadSourceBytes { line, column, bad: bytes });
    }
    placed
}

/// Whether an encoding is UTF-8, which is also what no encoding and an empty one mean; a label which
/// is not known is not UTF-8.
pub fn is_utf8(encoding: Option<&str>) -> bool {
    let name = encoding.map(normalized).unwrap_or_default();
    name.is_empty() || (!is_latin_1(&name) && !is_ascii(&name) && encoding.and_then(for_label) == Some(encoding_rs::UTF_8))
}

/// Encodes a text which [`decode_bytes_with`] gave with the same encoding back into the bytes it
/// had, such as those of a literal in the source. `Err` has the first character for which these
/// bytes are not known: U+FFFD, which stands for bytes which were no character; one which more
/// than one sequence of bytes of the encoding stands for, such as the NEC-selected IBM extensions
/// of Shift_JIS (X'ED40' and X'FA5C' are both U+7E8A); and one which the encoding does not have.
/// Four bytes of GB18030 are for characters which two bytes do not have (the WHATWG encoding
/// standard), so that only those of two bytes are looked at. A character which the encoder writes as
/// the code of another one, which decoding gives instead, is not encoded either
/// ([`written_as_another`]): ¥ is no X'5C' of Shift_JIS. A label which is not known
/// ([`check_encoding`]) has no characters: `Err` has the first one of the text, never its UTF-8.
pub fn encode_with(text: &str, encoding: Option<&str>) -> Result<Vec<u8>, char> {
    if !is_known(encoding) {
        return text.chars().next().map_or(Ok(Vec::new()), Err);
    }
    let name = encoding.map(normalized).unwrap_or_default();
    if is_latin_1(&name) {
        return text.chars().map(|c| u8::try_from(u32::from(c)).map_err(|_| c)).collect();
    }
    if is_ascii(&name) {
        return text.chars().map(|c| if c.is_ascii() { Ok(c as u8) } else { Err(c) }).collect();
    }
    let e = match encoding.and_then(for_label) {
        Some(e) if e != encoding_rs::UTF_8 => e,
        _ => return Ok(text.as_bytes().to_vec()),
    };
    // UTF-16 is encoded as UTF-8 by encoding_rs: what is not ASCII is not known.
    let twice = ambiguous(e);
    let unknown = |c: &char| c == &'\u{FFFD}' || twice.contains(c) || (e.output_encoding() != e && !c.is_ascii());
    if let Some(c) = text.chars().find(unknown) {
        return Err(c);
    }
    // The user-defined characters (gaiji) of Shift_JIS, which its decoder reads as the private use area
    // but its encoder does not write: each goes back to its one code.
    if text.chars().any(|c| user_defined(c, e).is_some()) {
        let mut out = Vec::with_capacity(text.len() * 2);
        let mut buffer = [0; 4];
        for c in text.chars() {
            match user_defined(c, e) {
                Some(code) => out.extend(code),
                None => out.extend(encode_with(c.encode_utf8(&mut buffer), encoding)?),
            }
        }
        return Ok(out);
    }
    let (bytes, _, unmappable) = e.encode(text);
    if unmappable {
        let mut buffer = [0; 4];
        let c = text.chars().find(|c| e.encode(c.encode_utf8(&mut buffer)).2).unwrap_or('\u{FFFD}');
        return Err(c);
    }
    if let Some(c) = text.chars().find(|&c| !c.is_ascii() && written_as_another(c, e)) {
        return Err(c);
    }
    Ok(bytes.into_owned())
}

/// Whether the encoder of the WHATWG Encoding Standard writes for a character the code of another one,
/// which its decoder reads back as that other. In Shift_JIS and EUC-JP these are ¥ (U+00A5) as X'5C' and
/// ‾ (U+203E) as X'7E', which decode to U+005C and U+007E, and − (U+2212) as the code of － (U+FF0D),
/// X'817C' and X'A1DD' (12.1.2 "EUC-JP encoder" and 12.3.2 "Shift_JIS encoder" of the standard; the
/// mapping of CP932, unicode.org MICSFT/WINDOWS/CP932.TXT, has none of the three either). In ISO-2022-JP
/// these are − and the katakana of half width, U+FF61 to U+FF9F, which its encoder writes as those of full
/// width of JIS X 0208 (12.2.2 "ISO-2022-JP encoder", index ISO-2022-JP katakana), read back as U+30xx.
/// Such a code would not come back as the character, so it is not written for it (T0313).
fn written_as_another(c: char, e: &'static encoding_rs::Encoding) -> bool {
    let mut buffer = [0; 4];
    let text = c.encode_utf8(&mut buffer);
    let (bytes, _, unmappable) = e.encode(text);
    !unmappable && e.output_encoding().decode_without_bom_handling_and_without_replacement(&bytes).is_none_or(|back| back != *text)
}

/// The code of a user-defined character (gaiji) of Shift_JIS: X'F040' to X'F9FC', which the decoder of
/// the WHATWG encoding standard reads as U+E000 to U+E757 (the pointers 8836 to 10715 of index
/// Shift_JIS) and its encoder does not write, the mapping of CP932. `None` for another character
/// or encoding.
fn user_defined(c: char, e: &'static encoding_rs::Encoding) -> Option<[u8; 2]> {
    if e != encoding_rs::SHIFT_JIS || !('\u{E000}'..='\u{E757}').contains(&c) {
        return None;
    }
    let pointer = u32::from(c) - 0xE000 + 8836;
    let (lead, trail) = (pointer / 188, pointer % 188);
    let lead = lead + if lead < 0x1F { 0x81 } else { 0xC1 };
    let trail = trail + if trail < 0x3F { 0x40 } else { 0x41 };
    Some([lead as u8, trail as u8])
}

/// The bytes which the encoder of an encoding writes for a character, also for one which more than
/// one sequence of bytes stands for and which [`encode_with`] refuses: the one which the WHATWG
/// Encoding Standard gives, such as X'81E0' (JIS X 0208) for ≒ in Shift_JIS, not X'8790' (NEC row
/// 13). So a code which the source has is told apart from the one which encoding the text back
/// would give. `None` for U+FFFD, for a character which the encoding does not have, for one which
/// the encoder writes as the code of another ([`written_as_another`], ¥ in Shift_JIS), and for every
/// character of a label which is not known ([`check_encoding`]), never its UTF-8.
pub fn encoder_bytes(c: char, encoding: Option<&str>) -> Option<Vec<u8>> {
    if c == '\u{FFFD}' || !is_known(encoding) {
        return None;
    }
    let mut buffer = [0; 4];
    let text = c.encode_utf8(&mut buffer);
    let name = encoding.map(normalized).unwrap_or_default();
    if is_latin_1(&name) || is_ascii(&name) {
        return encode_with(text, encoding).ok();
    }
    let e = match encoding.and_then(for_label) {
        Some(e) if e != encoding_rs::UTF_8 => e,
        _ => return Some(text.as_bytes().to_vec()),
    };
    if e.output_encoding() != e {
        return c.is_ascii().then(|| vec![c as u8]);
    }
    if let Some(code) = user_defined(c, e) {
        return Some(code.to_vec());
    }
    if written_as_another(c, e) {
        return None;
    }
    let (bytes, _, unmappable) = e.encode(text);
    (!unmappable).then(|| bytes.into_owned())
}

/// The characters which more than one sequence of one or two bytes of the encoding decodes to, and
/// for EUC-JP also of three bytes (JIS X 0212, which encoding_rs decodes and never encodes).
fn ambiguous(e: &'static encoding_rs::Encoding) -> std::sync::Arc<HashSet<char>> {
    type Found = Vec<(&'static encoding_rs::Encoding, std::sync::Arc<HashSet<char>>)>;
    static FOUND: std::sync::Mutex<Found> = std::sync::Mutex::new(Vec::new());
    let mut found = FOUND.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, set)) = found.iter().find(|(x, _)| *x == e) {
        return set.clone();
    }
    let mut seen: HashMap<char, u32> = HashMap::new();
    let mut count = |bytes: &[u8]| {
        if let Some(text) = e.decode_without_bom_handling_and_without_replacement(bytes) {
            let mut chars = text.chars();
            if let (Some(c), None) = (chars.next(), chars.next()) {
                *seen.entry(c).or_default() += 1;
            }
        }
    };
    for a in 0..=255u8 {
        count(&[a]);
    }
    for a in 0x80..=255u8 {
        for b in 0..=255u8 {
            count(&[a, b]);
        }
    }
    if e == encoding_rs::EUC_JP {
        for b in 0xA1..=0xFEu8 {
            for c in 0xA1..=0xFEu8 {
                count(&[0x8F, b, c]);
            }
        }
    }
    let set = std::sync::Arc::new(seen.into_iter().filter(|(_, n)| *n > 1).map(|(c, _)| c).collect::<HashSet<char>>());
    found.push((e, set.clone()));
    set
}

/// How many bytes a character has in an encoding, where all the sequences of bytes of the encoding
/// which stand for it have as many, such as the NEC and IBM duplicates of Shift_JIS (two bytes each).
/// `None` for U+FFFD, which stands for bytes which were no character; for a character which the
/// encoding does not have or whose code the encoder gives to another one ([`written_as_another`]);
/// and for one whose sequences differ in length, as in EUC-JP one of JIS X 0208 (two bytes) and of
/// JIS X 0212 (three). `None` also for an encoding which is not known ([`check_encoding`]): no
/// encoding and an empty one are UTF-8, a label which is no encoding is not counted as UTF-8.
pub fn encoded_length(c: char, encoding: Option<&str>) -> Option<usize> {
    if c == '\u{FFFD}' {
        return None;
    }
    let name = encoding.map(normalized).unwrap_or_default();
    if is_latin_1(&name) || is_ascii(&name) {
        return encode_with(c.encode_utf8(&mut [0; 4]), encoding).ok().map(|b| b.len());
    }
    let e = match encoding.and_then(for_label) {
        Some(e) if e != encoding_rs::UTF_8 => e,
        Some(_) => return Some(c.len_utf8()),
        None if name.is_empty() => return Some(c.len_utf8()),
        None => return None,
    };
    if e.output_encoding() != e {
        return c.is_ascii().then_some(1);
    }
    if ambiguous(e).contains(&c) {
        return lengths_of_duplicates(e).get(&c).and_then(|&(least, most)| (least == most).then_some(least));
    }
    if let Some(code) = user_defined(c, e) {
        return Some(code.len());
    }
    if written_as_another(c, e) {
        return None;
    }
    let mut buffer = [0; 4];
    let (bytes, _, unmappable) = e.encode(c.encode_utf8(&mut buffer));
    (!unmappable).then_some(bytes.len())
}

/// The fewest and the most bytes of the sequences which stand for each character of [`ambiguous`].
fn lengths_of_duplicates(e: &'static encoding_rs::Encoding) -> std::sync::Arc<HashMap<char, (usize, usize)>> {
    type Found = Vec<(&'static encoding_rs::Encoding, std::sync::Arc<HashMap<char, (usize, usize)>>)>;
    static FOUND: std::sync::Mutex<Found> = std::sync::Mutex::new(Vec::new());
    if let Some((_, map)) = FOUND.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(x, _)| *x == e) {
        return map.clone();
    }
    let duplicates = ambiguous(e);
    let mut lengths: HashMap<char, (usize, usize)> = HashMap::new();
    let mut note = |bytes: &[u8]| {
        if let Some(text) = e.decode_without_bom_handling_and_without_replacement(bytes) {
            let mut chars = text.chars();
            if let (Some(c), None) = (chars.next(), chars.next()) {
                if duplicates.contains(&c) {
                    let (least, most) = lengths.entry(c).or_insert((bytes.len(), bytes.len()));
                    *least = (*least).min(bytes.len());
                    *most = (*most).max(bytes.len());
                }
            }
        }
    };
    for a in 0..=255u8 {
        note(&[a]);
    }
    for a in 0x80..=255u8 {
        for b in 0..=255u8 {
            note(&[a, b]);
        }
    }
    if e == encoding_rs::EUC_JP {
        for b in 0xA1..=0xFEu8 {
            for c in 0xA1..=0xFEu8 {
                note(&[0x8F, b, c]);
            }
        }
    }
    let map = std::sync::Arc::new(lengths);
    FOUND.lock().unwrap_or_else(|e| e.into_inner()).push((e, map.clone()));
    map
}

/// Whether a file which is named like a program is one, and not a copybook.
/// One which cannot be read is no copybook.
pub fn is_program(path: impl AsRef<std::path::Path>) -> bool {
    crate::inputs::file(path.as_ref());
    std::fs::read(path).map_or(true, |text| text.windows(10).any(|w| w.eq_ignore_ascii_case(b"PROGRAM-ID")))
}

/// Reads a source file with the configured [`source_encoding`]
/// (`Files.getReader`). Without the mark which some editors put in front of UTF-8, as it
/// would move the first line by a column, and without the Ctrl-Z with which files of DOS end.
pub fn read_source_file(path: impl AsRef<std::path::Path>) -> std::io::Result<String> {
    read_source_file_with(path, true)
}

/// As [`read_source_file`], with the Ctrl-Z after the text only if `cuts_ctrl_z` is false: for Micro Focus,
/// whose directive EOF-1A tells whether x"1A" ends the source (GUID-F58A04C3), where its characters are read.
pub fn read_source_file_with(path: impl AsRef<std::path::Path>, cuts_ctrl_z: bool) -> std::io::Result<String> {
    crate::inputs::file(path.as_ref());
    let bytes = std::fs::read(path.as_ref())?;
    let (mark, encoding) = marked(path.as_ref(), &bytes)?;
    let text = &bytes[mark..];
    let end = if cuts_ctrl_z { end_of_text(text) } else { text.len() };
    Ok(decode_bytes_with(&text[..end], encoding.as_deref()))
}

/// The byte order mark which a file begins with, which overrides the encoding of the sources (SOURCE-ENCODING of
/// Micro Focus "can be overridden if the source file includes a Unicode byte order mark (BOM) for UTF-8, UTF-16,
/// portable or native", GUID-8D8BB85B of Visual COBOL 11.0, eY4vVVGe4sV0CftO_viVtA of 12.0): how many bytes it
/// has, which the text leaves out, and the encoding in which the file is read. Notes the mark of UTF-8 for the
/// thread ([`was_read_with_byte_order_mark`]). A mark of UTF-16 is refused ([`utf16_mark_refused`]) unless the file
/// is read in that UTF-16 anyway.
fn marked(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<(usize, Option<String>)> {
    let utf8 = bytes.starts_with(b"\xEF\xBB\xBF");
    note_byte_order_mark(path, utf8);
    if utf8 {
        return Ok((3, encoding_with_mark(true)));
    }
    let source = checked_source_encoding().map_err(std::io::Error::other)?;
    match utf16_mark(bytes, source.as_deref()) {
        Some(Ok(())) => Ok((2, source)),
        Some(Err(why)) => Err(std::io::Error::other(why)),
        None => Ok((0, source)),
    }
}

/// Whether bytes begin with a byte order mark of UTF-16 (X'FFFE' little endian, X'FEFF' big endian), and if they
/// do, whether the encoding is that UTF-16, else why the file is refused: the mark would make the file UTF-16
/// (GUID-8D8BB85B), which the encoding of the sources is not, and reading it in that encoding would make text of
/// its bytes which is none.
fn utf16_mark(bytes: &[u8], encoding: Option<&str>) -> Option<Result<(), String>> {
    let (mark, name, which) = match bytes {
        [0xFF, 0xFE, ..] => ("FFFE", "UTF-16LE", encoding_rs::UTF_16LE),
        [0xFE, 0xFF, ..] => ("FEFF", "UTF-16BE", encoding_rs::UTF_16BE),
        _ => return None,
    };
    if encoding.and_then(for_label) == Some(which) {
        return Some(Ok(()));
    }
    Some(Err(utf16_mark_refused(mark, name, encoding)))
}

/// The refusal of a file which begins with the byte order mark of UTF-16 `name` (bytes `mark`) while the sources
/// are read in `encoding`.
fn utf16_mark_refused(mark: &str, name: &str, encoding: Option<&str>) -> String {
    format!(
        "not supported: the file begins with X'{mark}', the byte order mark of {name}, which makes it {name} for Micro Focus \
         (SOURCE-ENCODING, GUID-8D8BB85B), while the sources are read in {}; give it the encoding {name} (--encoding, or \
         `encoding` of the project), or save it without the mark",
        encoding_label(encoding)
    )
}

/// Why bytes of a whole file are not read as text, as [`read_source_file_checked`] refuses them: a byte order mark of
/// UTF-16 under another encoding. For those which read the bytes themselves (`cobaltite format`).
pub fn byte_order_mark_refused(bytes: &[u8], encoding: Option<&str>) -> Option<String> {
    utf16_mark(bytes, encoding).and_then(Result::err)
}

/// The encoding of a program file read in `encoding`: UTF-8 where it begins with the byte order mark of UTF-8
/// (GUID-8D8BB85B), else `encoding`. What it was compiled in, for the literals of the program.
pub fn program_encoding(path: &std::path::Path, encoding: &str) -> String {
    match has_byte_order_mark(path) == Some(true) && !is_utf8(Some(encoding)) {
        true => "UTF-8".to_string(),
        false => encoding.to_string(),
    }
}

/// The encoding in which a file is read: UTF-8 where it begins with the byte order mark of UTF-8, which
/// overrides the encoding of the sources (SOURCE-ENCODING of Micro Focus "can be overridden if the source
/// file includes a Unicode byte order mark (BOM) for UTF-8", GUID-8D8BB85B of Visual COBOL 11.0,
/// eY4vVVGe4sV0CftO_viVtA of 12.0); else [`source_encoding`]. Each file by its own mark: a copybook too.
fn encoding_with_mark(mark: bool) -> Option<String> {
    let source = source_encoding();
    match mark && !is_utf8(source.as_deref()) {
        true => Some("UTF-8".to_string()),
        false => source,
    }
}

thread_local! {
    /// The files which this thread last read with a byte order mark of UTF-8, by their canonical names, which
    /// the tokens of the parser have.
    static MARKED: std::cell::RefCell<HashSet<std::path::PathBuf>> = std::cell::RefCell::new(HashSet::new());
}

/// Notes whether a file which this thread reads begins with the byte order mark of UTF-8, by its canonical name
/// only ([`crate::sources::canonical_name`]), so that reading it by any path changes what is noted.
fn note_byte_order_mark(path: &std::path::Path, mark: bool) {
    if !mark && MARKED.with_borrow(HashSet::is_empty) {
        return;
    }
    let canonical = std::path::PathBuf::from(&*crate::sources::canonical_name(path));
    MARKED.with_borrow_mut(|m| match mark {
        true => m.insert(canonical),
        false => m.remove(&canonical),
    });
}

/// Whether this thread, when it last read the file (by any path: they are compared by the canonical name,
/// [`crate::sources::canonical_name`]), found the byte order mark of UTF-8, which made it read the file in
/// UTF-8 ([`read_source_file_checked`]). What it read is what counts: the text of a file which is not read
/// again (a copybook of an earlier parse) came from those bytes. False for a file it did not read.
pub fn was_read_with_byte_order_mark(path: &std::path::Path) -> bool {
    if MARKED.with_borrow(HashSet::is_empty) {
        return false;
    }
    // The names of tokens are canonical already.
    MARKED.with_borrow(|m| m.contains(path)) || {
        let canonical = std::path::PathBuf::from(&*crate::sources::canonical_name(path));
        MARKED.with_borrow(|m| m.contains(&canonical))
    }
}

/// Whether [`was_read_with_byte_order_mark`] is true of any file.
pub fn any_read_with_byte_order_mark() -> bool {
    MARKED.with_borrow(|m| !m.is_empty())
}

/// Whether a file begins with the byte order mark of UTF-8, which [`read_source_file`] takes away.
/// `None` if it cannot be read.
pub fn has_byte_order_mark(path: impl AsRef<std::path::Path>) -> Option<bool> {
    use std::io::Read;
    let mut start = [0u8; 3];
    let mut file = std::fs::File::open(path).ok()?;
    let n = file.read(&mut start).ok()?;
    Some(start[..n] == *b"\xEF\xBB\xBF")
}

/// Where the text of a source file ends: before a Ctrl-Z, which some editors put on lines of
/// their own after it. The byte order mark is to be taken away first.
pub fn end_of_text(text: &[u8]) -> usize {
    let blank = text.iter().rposition(|b| !matches!(b, 0x1A | b'\r' | b'\n')).map_or(0, |i| i + 1);
    text[blank..].iter().position(|&b| b == 0x1A).map_or(text.len(), |i| blank + i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_byte_codes() {
        for name in ["Shift_JIS", "sjis", "cp932", "windows-31j"] {
            assert_eq!(DoubleByteCode::of(name), Some(DoubleByteCode::ShiftJis), "{name}");
        }
        assert_eq!(DoubleByteCode::of("EUC-JP"), Some(DoubleByteCode::Euc));
        assert_eq!(DoubleByteCode::of("UTF-8"), None);
        assert_eq!(DoubleByteCode::ShiftJis.encode("\u{3042}\u{3000}"), Ok(vec![0x82, 0xA0, 0x81, 0x40]));
        assert_eq!(DoubleByteCode::Euc.encode("\u{3042}"), Ok(vec![0xA4, 0xA2]));
        // One byte, and two sequences of bytes (X'ED40' and X'FA5C' are both U+7E8A).
        assert_eq!(DoubleByteCode::ShiftJis.encode("\u{3042}a"), Err('a'));
        assert_eq!(DoubleByteCode::ShiftJis.encode("\u{7E8A}"), Err('\u{7E8A}'));
        assert_eq!(DoubleByteCode::ShiftJis.encode("\u{FFFD}"), Err('\u{FFFD}'));
        // Characters of one byte are no DBCS characters.
        assert_eq!(DoubleByteCode::ShiftJis.encode("A"), Err('A'));
        assert_eq!(DoubleByteCode::ShiftJis.encode("\u{FF71}"), Err('\u{FF71}'));
    }

    /// What the encoder writes for a character with two codes: the code of the WHATWG Encoding
    /// Standard (≒ X'81E0' of JIS X 0208, 纊 X'FA5C' of the IBM extensions), which `encode_with`
    /// refuses (T0280).
    #[test]
    fn encoder_bytes_of_two_code_characters() {
        assert_eq!(encode_with("\u{2252}", Some("Shift_JIS")), Err('\u{2252}'));
        assert_eq!(encoder_bytes('\u{2252}', Some("Shift_JIS")), Some(vec![0x81, 0xE0]));
        assert_eq!(encoder_bytes('\u{2252}', Some("cp932")), Some(vec![0x81, 0xE0]));
        assert_eq!(encoder_bytes('\u{7E8A}', Some("Shift_JIS")), Some(vec![0xFA, 0x5C]));
        assert_eq!(encoder_bytes('A', Some("Shift_JIS")), Some(vec![b'A']));
        assert_eq!(encoder_bytes('\u{2252}', None), Some("\u{2252}".as_bytes().to_vec()));
        assert_eq!(encoder_bytes('\u{FFFD}', Some("Shift_JIS")), None);
        assert_eq!(encoder_bytes('\u{0100}', Some("ISO-8859-1")), None);
    }

    /// The user-defined characters (gaiji) of Shift_JIS, X'F040' to X'F9FC', which the decoder reads as
    /// U+E000 to U+E757, go back to their one code (CP932), which the encoder of encoding_rs does not
    /// write; in EUC-JP, which does not read them so, they stay refused.
    #[test]
    fn user_defined_characters_of_shift_jis_go_back_to_their_code() {
        for code in [[0xF0, 0x40], [0xF0, 0x7E], [0xF0, 0x80], [0xF0, 0xFC], [0xF5, 0x9F], [0xF9, 0xFC]] {
            let text = decode_strict_with(&code, Some("Shift_JIS")).unwrap();
            assert!(('\u{E000}'..='\u{E757}').contains(&text.chars().next().unwrap()), "{code:02X?}");
            assert_eq!(encode_with(&text, Some("Shift_JIS")).unwrap(), code);
            assert_eq!(encode_with(&format!("a{text}口"), Some("Shift_JIS")).unwrap(), [&[b'a'][..], &code, &[0x8C, 0xFB]].concat());
            assert_eq!(encoder_bytes(text.chars().next().unwrap(), Some("Shift_JIS")), Some(code.to_vec()));
            assert_eq!(encoded_length(text.chars().next().unwrap(), Some("Shift_JIS")), Some(2));
        }
        assert_eq!(encode_with("\u{E000}", Some("Shift_JIS")).unwrap(), [0xF0, 0x40]);
        assert_eq!(encode_with("\u{E757}", Some("Shift_JIS")).unwrap(), [0xF9, 0xFC]);
        assert_eq!(encode_with("\u{E758}", Some("Shift_JIS")), Err('\u{E758}'));
        assert_eq!(encode_with("\u{E000}", Some("EUC-JP")), Err('\u{E000}'));
    }

    /// ¥ (U+00A5), ‾ (U+203E) and − (U+2212), which the encoders of Shift_JIS and EUC-JP of the WHATWG
    /// Encoding Standard write as X'5C', X'7E' and the code of － (U+FF0D) (12.1.2 "EUC-JP encoder",
    /// 12.3.2 "Shift_JIS encoder"), whose decoders read those codes as U+005C, U+007E and U+FF0D, as the
    /// mapping of CP932 (unicode.org MICSFT/WINDOWS/CP932.TXT) has them: no code comes back as the
    /// character, so none is written for it, by `encode_with`, `encoder_bytes` and `encoded_length`
    /// alike, as the Java runtime's encoders (`Cobol.bytesIn`, `bytesForPeople`) refuse them (T0313).
    #[test]
    fn characters_written_as_another_are_not_encoded_whatwg_12_3_2_and_12_2_2() {
        for encoding in ["Shift_JIS", "sjis", "windows-31j", "EUC-JP"] {
            for c in ['\u{00A5}', '\u{203E}', '\u{2212}'] {
                assert_eq!(encode_with(&c.to_string(), Some(encoding)), Err(c), "{encoding} {c}");
                assert_eq!(encode_with(&format!("a\u{3042}{c}b"), Some(encoding)), Err(c), "{encoding} {c}");
                assert_eq!(encoder_bytes(c, Some(encoding)), None, "{encoding} {c}");
                assert_eq!(encoded_length(c, Some(encoding)), None, "{encoding} {c}");
            }
            // The characters which those codes are stay as they were.
            let back = encode_with("\\~\u{FF0D}", Some(encoding)).unwrap();
            assert_eq!(decode_strict_with(&back, Some(encoding)).unwrap(), "\\~\u{FF0D}", "{encoding}");
        }
        assert_eq!(encode_with("\\~\u{FF0D}", Some("Shift_JIS")).unwrap(), [0x5C, 0x7E, 0x81, 0x7C]);
        assert_eq!(encode_with("\\~\u{FF0D}", Some("EUC-JP")).unwrap(), [0x5C, 0x7E, 0xA1, 0xDD]);
        assert_eq!(decode_strict_with(&[0x5C, 0x7E, 0x81, 0x7C], Some("Shift_JIS")).unwrap(), "\\~\u{FF0D}");
        assert_eq!(decode_strict_with(&[0x5C, 0x7E, 0xA1, 0xDD], Some("EUC-JP")).unwrap(), "\\~\u{FF0D}");
        // In ISO-2022-JP ¥ and ‾ have codes of their own (JIS X 0201 Roman), which decode back to them; − not.
        assert_eq!(encode_with("\u{00A5}", Some("ISO-2022-JP")).unwrap(), [0x1B, 0x28, 0x4A, 0x5C, 0x1B, 0x28, 0x42]);
        assert_eq!(encode_with("\u{2212}", Some("ISO-2022-JP")), Err('\u{2212}'));
        // Its encoder writes the katakana of half width as those of full width of JIS X 0208 (12.2.2, index
        // ISO-2022-JP katakana), which decode to U+30xx: none of the 63 gets a code there; ｱ stays X'B1' of Shift_JIS.
        for c in '\u{FF61}'..='\u{FF9F}' {
            assert_eq!(encode_with(&format!("a{c}"), Some("ISO-2022-JP")), Err(c), "{c}");
            assert_eq!(encoder_bytes(c, Some("ISO-2022-JP")), None, "{c}");
            assert_eq!(encoded_length(c, Some("ISO-2022-JP")), None, "{c}");
        }
        assert_eq!(encode_with("\u{30A2}", Some("ISO-2022-JP")).unwrap(), [0x1B, 0x24, 0x42, 0x25, 0x22, 0x1B, 0x28, 0x42]);
        assert_eq!(encode_with("\u{FF71}", Some("Shift_JIS")).unwrap(), [0xB1]);
        // Elsewhere nothing changes: ¥ of ISO-8859-1 and of UTF-8.
        assert_eq!(encode_with("\u{00A5}", Some("ISO-8859-1")).unwrap(), [0xA5]);
        assert_eq!(encode_with("\u{00A5}", None).unwrap(), "\u{00A5}".as_bytes());
    }

    /// The number of bytes of a character, also of one which several sequences of bytes stand for:
    /// ㈱ and Ⅰ of Shift_JIS have an NEC and an IBM sequence, two bytes each.
    #[test]
    fn encoded_lengths() {
        assert_eq!(encoded_length('a', None), Some(1));
        assert_eq!(encoded_length('\u{30C6}', None), Some(3));
        assert_eq!(encoded_length('\u{30C6}', Some("Shift_JIS")), Some(2));
        assert_eq!(encode_with("\u{3231}", Some("Shift_JIS")), Err('\u{3231}'));
        for duplicate in ['\u{3231}', '\u{2160}', '\u{FFE2}'] {
            assert_eq!(encoded_length(duplicate, Some("Shift_JIS")), Some(2), "{duplicate}");
            assert_eq!(encoded_length(duplicate, Some("windows-31j")), Some(2), "{duplicate}");
        }
        assert_eq!(encoded_length('\u{FF71}', Some("EUC-JP")), Some(2));
        assert_eq!(encoded_length('\u{FF71}', Some("Shift_JIS")), Some(1));
        assert_eq!(encoded_length('\u{00E9}', Some("ISO-8859-1")), Some(1));
        assert_eq!(encoded_length('\u{FFFD}', None), None);
        assert_eq!(encoded_length('\u{FFE8}', Some("Shift_JIS")), None);
        // Where the sequences differ in length, as JIS X 0208 and 0212 of EUC-JP may, it is not known.
        for (c, (least, most)) in lengths_of_duplicates(encoding_rs::EUC_JP).iter() {
            assert_eq!(encoded_length(*c, Some("EUC-JP")), (least == most).then_some(*least), "{c}");
        }
    }

    /// A label which is no encoding has no lengths: they are not counted in UTF-8 (T0305), not even those of
    /// ASCII. No encoding and an empty one are UTF-8, as for `check_encoding`.
    #[test]
    fn encoded_length_of_an_unknown_encoding_is_not_known() {
        for label in ["no-such-code-set", "Shift-JIZ", "UTF-9"] {
            assert!(check_encoding(label).is_err(), "{label}");
            for c in ['a', '\u{30C6}', '\u{00E9}'] {
                assert_eq!(encoded_length(c, Some(label)), None, "{label} {c}");
            }
        }
        for label in [None, Some(""), Some("  "), Some("UTF-8"), Some("utf8")] {
            assert_eq!(encoded_length('\u{30C6}', label), Some(3), "{label:?}");
        }
        assert_eq!(encoded_length('a', Some("cp932")), Some(1));
    }

    /// A label which is no encoding has no characters for `encode_with` and `encoder_bytes`: never the bytes of
    /// UTF-8 (T0308), not even for ASCII. No encoding and an empty one are UTF-8, as for `check_encoding`.
    #[test]
    fn encoding_with_an_unknown_label_is_refused_not_utf8() {
        for label in ["no-such-code-set", "Shift-JIZ", "UTF-9", "bogus"] {
            assert_eq!(encode_with("ABC", Some(label)), Err('A'), "{label}");
            assert_eq!(encode_with("\u{30C6}x", Some(label)), Err('\u{30C6}'), "{label}");
            assert_eq!(encode_with("", Some(label)), Ok(Vec::new()), "{label}");
            for c in ['a', '\u{30C6}', '\u{00E9}'] {
                assert_eq!(encoder_bytes(c, Some(label)), None, "{label} {c}");
            }
            assert!(!is_utf8(Some(label)), "{label}");
        }
        for label in [None, Some(""), Some("  "), Some("UTF-8"), Some("utf8")] {
            assert_eq!(encode_with("\u{30C6}", label), Ok("\u{30C6}".as_bytes().to_vec()), "{label:?}");
            assert_eq!(encoder_bytes('\u{30C6}', label), Some("\u{30C6}".as_bytes().to_vec()), "{label:?}");
            assert!(is_utf8(label), "{label:?}");
        }
    }

    /// A label which is no encoding reads no byte as a character: each is one U+FFFD and bad, so that the strict
    /// decoder refuses and names the label, never decoded as UTF-8 (T0308).
    #[test]
    fn decoding_with_an_unknown_label_is_refused_not_utf8() {
        for label in ["no-such-code-set", "Shift-JIZ", "bogus"] {
            assert_eq!(decode_bytes_with(b"AB", Some(label)), "\u{FFFD}\u{FFFD}", "{label}");
            assert_eq!(decode_bytes_with("\u{30C6}".as_bytes(), Some(label)), "\u{FFFD}".repeat(3), "{label}");
            assert_eq!(decode_bytes_with(b"", Some(label)), "", "{label}");
            let (text, bad) = decode_checked_with(b"AB", Some(label));
            assert_eq!(text, "\u{FFFD}\u{FFFD}", "{label}");
            assert_eq!(bad, vec![BadBytes { offset: 0, bytes: vec![b'A'] }, BadBytes { offset: 1, bytes: vec![b'B'] }], "{label}");
            assert_eq!(decode_strict_with(b"AB", Some(label)), Err(format!("bytes X'41' at offset 0 are no character of {label}")));
            assert!(characters_with(b"AB", Some(label)).iter().all(|(_, c)| c.is_none()), "{label}");
        }
        for label in [None, Some(""), Some("UTF-8")] {
            assert_eq!(decode_bytes_with("\u{30C6}".as_bytes(), label), "\u{30C6}", "{label:?}");
            assert_eq!(decode_strict_with(b"AB", label), Ok("AB".to_string()), "{label:?}");
        }
    }

    /// COBALTITE_ENCODING with a label which is no encoding is refused, naming the variable, as `--encoding` is;
    /// unset or empty, it names none (T0308).
    #[test]
    fn an_unknown_encoding_of_the_environment_is_refused() {
        use std::ffi::OsStr;
        assert_eq!(named_by_environment(None), Ok(None));
        assert_eq!(named_by_environment(Some(OsStr::new(""))), Ok(None));
        assert_eq!(named_by_environment(Some(OsStr::new("  "))), Ok(None));
        assert_eq!(named_by_environment(Some(OsStr::new(" Shift_JIS "))), Ok(Some("Shift_JIS".to_string())));
        assert_eq!(named_by_environment(Some(OsStr::new("bogus"))), Err("Unknown encoding in COBALTITE_ENCODING: bogus".to_string()));
    }

    #[test]
    fn marks_around_the_text() {
        let path = std::env::temp_dir().join(format!("cobaltite-marks-{}", std::process::id()));
        for (end, read) in [("\x1A\x1A", "\r\n"), ("\x1A\x1A\r\n", "\r\n"), ("\r\n\x1A\r\n\x1A", "\r\n\r\n"), ("\r\n", "\r\n\r\n")] {
            std::fs::write(&path, format!("\u{FEFF}A\x1AB\r\n{end}")).unwrap();
            let text = read_source_file(&path);
            std::fs::remove_file(&path).unwrap();
            assert_eq!(text.unwrap(), format!("A\u{1A}B{read}"), "{end:?}");
        }
        // For Micro Focus the Ctrl-Z is left, for EOF-1A and NULL-ESCAPE to tell what it is.
        std::fs::write(&path, "A\r\n\0\x1A").unwrap();
        let text = read_source_file_with(&path, false);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(text.unwrap(), "A\r\n\0\u{1A}");
    }

    #[test]
    fn decoding() {
        assert_eq!(decode_bytes_with(b"a\xffb", None), "a\u{FFFD}b");
        assert_eq!(decode_bytes_with(b"a\xe9", Some("ISO-8859-1")), "a\u{e9}");
        assert_eq!(decode_bytes_with(b"a\xe9", Some("US-ASCII")), "a\u{FFFD}");
        assert_eq!(decode_bytes_with(b"\x93\xfa\x96{\x81@", Some("Shift_JIS")), "日本\u{3000}");
        assert_eq!(decode_bytes_with(b"\x93\xfa", Some("MS932")), "日");
        assert_eq!(decode_bytes_with(b"\xd6\xd0\xce\xc4", Some("gbk")), "中文");
        assert!(set_source_encoding(Some("no-such-thing")).is_err());
        assert!(set_thread_source_encoding(Some("no-such-thing")).is_err());
        set_thread_source_encoding(Some("GBK")).unwrap();
        assert_eq!(thread_source_encoding().as_deref(), Some("GBK"));
        assert_eq!(decode_bytes(b"\xd6\xd0"), "中");
        assert_ne!(std::thread::spawn(|| decode_bytes(b"\xd6\xd0")).join().unwrap(), "中");
        set_thread_source_encoding(None).unwrap();
        assert_eq!(thread_source_encoding(), None);
        assert_eq!(decode_bytes_with("\u{FEFF}全".as_bytes(), Some("UTF-8")), "\u{FEFF}全");
    }

    fn bad(offset: usize, bytes: &[u8]) -> BadBytes {
        BadBytes { offset, bytes: bytes.to_vec() }
    }

    /// Checked decoding gives the bad sequences, one for each U+FFFD of the lossy text: the
    /// decoders of the WHATWG Encoding Standard with error mode "fatal" (encoding_rs without
    /// replacement), and for UTF-8 the maximal subparts of `String::from_utf8_lossy`.
    #[test]
    fn checked_decoding() {
        let cases: [(&[u8], Option<&str>, &str, Vec<BadBytes>); 12] = [
            (b"a\xffb", None, "a\u{FFFD}b", vec![bad(1, b"\xff")]),
            // A truncated sequence of three bytes is one sequence; the BOM is kept.
            (b"\xef\xbb\xbfa\xe6\x97b\xe6", Some("UTF-8"), "\u{FEFF}a\u{FFFD}b\u{FFFD}", vec![bad(4, b"\xe6\x97"), bad(7, b"\xe6")]),
            (b"a\xe9", Some("ISO-8859-1"), "a\u{e9}", vec![]),
            (b"a\xe9\x80", Some("US-ASCII"), "a\u{FFFD}\u{FFFD}", vec![bad(1, b"\xe9"), bad(2, b"\x80")]),
            (b"\x93\xfa\x96{\x81@", Some("Shift_JIS"), "日本\u{3000}", vec![]),
            // A lead byte and a trail byte which is none: both; one which is ASCII comes again.
            (b"A\x81\xffB", Some("Shift_JIS"), "A\u{FFFD}B", vec![bad(1, b"\x81\xff")]),
            (b"A\x81 C\xa0", Some("cp932"), "A\u{FFFD} C\u{FFFD}", vec![bad(1, b"\x81"), bad(4, b"\xa0")]),
            (b"\xa4\xa2\xff\xa4", Some("EUC-JP"), "あ\u{FFFD}\u{FFFD}", vec![bad(2, b"\xff"), bad(3, b"\xa4")]),
            (b"\xa4\xa2", Some("EUC-JP"), "あ", vec![]),
            (b"\xd6\xd0\xce\xc4\xff", Some("GBK"), "中文\u{FFFD}", vec![bad(4, b"\xff")]),
            (b"\xd6\xd0", Some("cp936"), "中", vec![]),
            // A U+FFFD which the input holds is a character.
            ("\u{FFFD}".as_bytes(), None, "\u{FFFD}", vec![]),
        ];
        for (bytes, encoding, text, bad) in cases {
            assert_eq!(decode_bytes_with(bytes, encoding), text, "{bytes:02X?} {encoding:?}");
            assert_eq!(decode_checked_with(bytes, encoding), (text.to_string(), bad.clone()), "{bytes:02X?} {encoding:?}");
            let strict = decode_strict_with(bytes, encoding);
            match bad.first() {
                None => assert_eq!(strict.as_deref(), Ok(text)),
                Some(b) => assert_eq!(strict, Err(format!("bytes X'{}' at offset {} are no character of {}", b.hex(), b.offset, encoding.unwrap_or("UTF-8")))),
            }
        }
        assert_eq!(decode_strict_with(b"\x81\xff", Some("Shift_JIS")), Err("bytes X'81FF' at offset 0 are no character of Shift_JIS".to_string()));
    }

    /// The text of checked decoding is that of lossy decoding, byte for byte, for any bytes.
    #[test]
    fn checked_decoding_gives_the_lossy_text() {
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        for encoding in [None, Some("UTF-8"), Some("Shift_JIS"), Some("EUC-JP"), Some("GBK"), Some("US-ASCII"), Some("ISO-8859-1"), Some("Big5")] {
            for length in 0..400 {
                let bytes: Vec<u8> = (0..length % 37)
                    .map(|_| {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        (seed >> 24) as u8
                    })
                    .collect();
                let (text, bad) = decode_checked_with(&bytes, encoding);
                assert_eq!(text, decode_bytes_with(&bytes, encoding), "{bytes:02X?} {encoding:?}");
                for b in &bad {
                    assert_eq!(bytes[b.offset..b.offset + b.bytes.len()], b.bytes[..], "{bytes:02X?} {encoding:?}");
                }
                assert!(bad.len() <= text.matches('\u{FFFD}').count(), "{bytes:02X?} {encoding:?}");
                assert_eq!(decode_strict_with(&bytes, encoding).is_ok(), bad.is_empty());
            }
        }
    }

    /// Reading a source file checked: the text of `read_source_file_with`, and the bad bytes by
    /// line and column, after `\r\n` and `\n` (a lone `\r` is a character), with the offset in the file.
    #[test]
    fn reading_checked() {
        let path = std::env::temp_dir().join(format!("cobaltite-checked-{}", std::process::id()));
        let read = |content: &[u8], encoding: Option<&str>, cuts: bool| {
            std::fs::write(&path, content).unwrap();
            set_thread_source_encoding(encoding).unwrap();
            let checked = read_source_file_checked(&path, cuts).unwrap();
            assert_eq!(checked.0, read_source_file_with(&path, cuts).unwrap());
            set_thread_source_encoding(None).unwrap();
            std::fs::remove_file(&path).unwrap();
            checked.1.bad.into_iter().map(|b| (b.to_string(), b.bad.offset)).collect::<Vec<_>>()
        };
        let place = |s: &str, offset: usize| (s.to_string(), offset);
        assert_eq!(read(b"\xef\xbb\xbfAB\xff\r\n\xef\xbf\xbdC\xfe\rD\n\xc3", None, true), [place("1:3: bytes X'FF'", 5), place("2:3: bytes X'FE'", 12), place("3:1: bytes X'C3'", 16)]);
        // A lone CR is a character of its line, as in the LineSplitter (T0411).
        assert_eq!(read(b"A\rB\xff\nC\r\n\xfe", None, true), [place("1:4: bytes X'FF'", 3), place("3:1: bytes X'FE'", 8)]);
        assert_eq!(read(b"\x93\xfa\x81\xfd\r\n  \x82\xa0\xa0\x1a", Some("Shift_JIS"), true), [place("1:2: bytes X'81FD'", 2), place("2:4: bytes X'A0'", 10)]);
        assert_eq!(read(b"\x93\xfa\x81\xfd\r\n  \x82\xa0\xa0\x1a\xff", Some("Shift_JIS"), false), [place("1:2: bytes X'81FD'", 2), place("2:4: bytes X'A0'", 10), place("2:6: bytes X'FF'", 12)]);
        assert_eq!(read(b"\xa4\xa2\n\xa4\xa2\xa4", Some("EUC-JP"), true), [place("2:2: bytes X'A4'", 5)]);
        assert_eq!(read(b"\xd6\xd0\n\x80\xff", Some("GBK"), true), [place("2:2: bytes X'FF'", 4)]);
        assert_eq!(read(b"A\xe9\n", Some("ISO-8859-1"), true), Vec::<(String, usize)>::new());
    }

    /// A file which begins with the byte order mark of UTF-8 is read in UTF-8, whatever the encoding of the sources:
    /// SOURCE-ENCODING "can be overridden if the source file includes a Unicode byte order mark (BOM) for UTF-8"
    /// (GUID-8D8BB85B of Visual COBOL 11.0, eY4vVVGe4sV0CftO_viVtA of 12.0). Each file by its own mark, which the
    /// thread remembers by the path it read and by its canonical name, until it reads the file again.
    #[test]
    fn byte_order_mark_makes_a_file_utf8_guid_8d8bb85b() {
        let path = std::env::temp_dir().join(format!("cobaltite-bom-{}.cpy", std::process::id()));
        let kanji = "\u{6F22}\u{5B57}";
        std::fs::write(&path, format!("\u{FEFF}{kanji}\n")).unwrap();
        set_thread_source_encoding(Some("Shift_JIS")).unwrap();
        let (text, read) = read_source_file_checked(&path, true).unwrap();
        assert_eq!(text, format!("{kanji}\n"));
        assert!(read.bad.is_empty(), "{:?}", read.bad);
        assert_eq!(read.codes.encoding(), Some("UTF-8"));
        assert_eq!(read_source_file_with(&path, true).unwrap(), text);
        assert!(was_read_with_byte_order_mark(&path) && any_read_with_byte_order_mark());
        assert!(was_read_with_byte_order_mark(std::path::Path::new(&*crate::sources::canonical_name(&path))));
        // Without the mark, the same bytes are Shift_JIS, where the last byte before the line end is none.
        std::fs::write(&path, format!("{kanji}\n")).unwrap();
        let (text, read) = read_source_file_checked(&path, true).unwrap();
        assert_ne!(text, format!("{kanji}\n"));
        assert_eq!(read.bad.len(), 1, "{:?}", read.bad);
        assert_eq!(read.codes.encoding(), Some("Shift_JIS"));
        assert!(!was_read_with_byte_order_mark(&path) && !any_read_with_byte_order_mark());
        // Under UTF-8 the mark changes nothing: the encoding stays as it was named.
        std::fs::write(&path, format!("\u{FEFF}{kanji}\n")).unwrap();
        set_thread_source_encoding(None).unwrap();
        let (text, read) = read_source_file_checked(&path, true).unwrap();
        assert_eq!((text.as_str(), read.codes.encoding()), (format!("{kanji}\n").as_str(), None));
        // Noted by the canonical name: read with the mark by one spelling of the path and without by another, it is
        // noted without by both.
        let other = path.parent().unwrap().join(".").join(path.file_name().unwrap());
        read_source_file_checked(&other, true).unwrap();
        assert!(was_read_with_byte_order_mark(&path) && was_read_with_byte_order_mark(&other));
        std::fs::write(&path, format!("{kanji}\n")).unwrap();
        read_source_file_checked(&path, true).unwrap();
        assert!(!was_read_with_byte_order_mark(&other) && !was_read_with_byte_order_mark(&path) && !any_read_with_byte_order_mark());
        std::fs::remove_file(&path).unwrap();
    }

    /// A file which begins with the byte order mark of UTF-16 would be UTF-16 (GUID-8D8BB85B): read in another
    /// encoding it is refused, naming the mark; read in that UTF-16, the mark is left out of the text.
    #[test]
    fn byte_order_mark_of_utf16_guid_8d8bb85b() {
        let path = std::env::temp_dir().join(format!("cobaltite-bom16-{}.cbl", std::process::id()));
        for (mark, name, other) in [(&b"\xFF\xFE"[..], "UTF-16LE", "UTF-16BE"), (&b"\xFE\xFF"[..], "UTF-16BE", "UTF-16LE")] {
            let units: Vec<u8> = "A\n".encode_utf16().flat_map(|u| if name == "UTF-16LE" { u.to_le_bytes() } else { u.to_be_bytes() }).collect();
            std::fs::write(&path, [mark, &units[..]].concat()).unwrap();
            for encoding in [None, Some("Shift_JIS"), Some("windows-1252"), Some(other)] {
                set_thread_source_encoding(encoding).unwrap();
                let refused = read_source_file_checked(&path, true).unwrap_err().to_string();
                assert!(refused.contains(&format!("the byte order mark of {name}")) && refused.contains(encoding_label(encoding)), "{refused}");
                assert!(read_source_file_with(&path, true).is_err());
                assert!(byte_order_mark_refused(&[mark, &units[..]].concat(), encoding).is_some());
            }
            set_thread_source_encoding(Some(name)).unwrap();
            assert_eq!(read_source_file_checked(&path, true).unwrap().0, "A\n");
            assert_eq!(read_source_file_with(&path, true).unwrap(), "A\n");
            assert!(byte_order_mark_refused(&[mark, &units[..]].concat(), Some(name)).is_none());
            set_thread_source_encoding(None).unwrap();
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn encoding_back() {
        // The bytes of the source again, with characters of one and two bytes.
        let source = b"A\x82\xa0\xb1\x93\xfa\x81\x40";
        let text = decode_bytes_with(source, Some("Shift_JIS"));
        assert_eq!(encode_with(&text, Some("Shift_JIS")), Ok(source.to_vec()));
        assert_eq!(encode_with(&text, Some("cp932")), Ok(source.to_vec()));
        assert_eq!(encode_with("\u{4E2D}", Some("GBK")), Ok(b"\xd6\xd0".to_vec()));
        assert_eq!(encode_with("a\u{e9}", Some("ISO-8859-1")), Ok(b"a\xe9".to_vec()));
        assert_eq!(encode_with("a\u{e9}", Some("US-ASCII")), Err('\u{e9}'));
        assert_eq!(encode_with("\u{3042}", None), Ok("\u{3042}".as_bytes().to_vec()));
        // X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension) are both U+7E8A: which
        // the source had is not known.
        let twice = decode_bytes_with(b"\xed\x40", Some("Shift_JIS"));
        assert_eq!(twice, decode_bytes_with(b"\xfa\x5c", Some("Shift_JIS")));
        assert_eq!(encode_with(&twice, Some("Shift_JIS")), Err('\u{7E8A}'));
        // Bytes which are no character.
        assert_eq!(encode_with(&decode_bytes_with(b"\x82", Some("Shift_JIS")), Some("Shift_JIS")), Err('\u{FFFD}'));
        // A character which the encoding does not have.
        assert_eq!(encode_with("\u{4E2D}\u{0E01}", Some("Shift_JIS")), Err('\u{0E01}'));
        assert!(is_utf8(None) && is_utf8(Some("utf8")) && is_utf8(Some("UTF-8")));
        assert!(!is_utf8(Some("Shift_JIS")) && !is_utf8(Some("latin1")) && !is_utf8(Some("ascii")));
    }

    /// The characters of names in Shift_JIS, EUC-JP and UTF-8, whose second bytes are not those of ASCII: 表 X'955C'
    /// (`\`), データ with タ X'835E' (`^`), ポ X'837C' (`|`), ア X'8341' and ヂ X'8361' (`A`, `a`).
    #[test]
    fn characters_of_names() {
        let of = |bytes: &[u8], encoding| characters_with(bytes, encoding).into_iter().map(|(r, c)| (r.len(), c)).collect::<Vec<_>>();
        let sjis = Some("Shift_JIS");
        assert_eq!(of(b"\x95\x5C.dat", sjis), [(2, Some('表')), (1, Some('.')), (1, Some('d')), (1, Some('a')), (1, Some('t'))]);
        assert_eq!(of(b"\x83\x66\x81\x5B\x83\x5E", sjis), [(2, Some('デ')), (2, Some('ー')), (2, Some('タ'))]);
        assert_eq!(of(b"\x83\x7C|", sjis), [(2, Some('ポ')), (1, Some('|'))]);
        assert_eq!(of(b"\x83\x41\x83\x61", sjis), [(2, Some('ア')), (2, Some('ヂ'))]);
        // A first byte without its second, and a byte of no character.
        assert_eq!(of(b"\x83/\xA0", sjis), [(1, None), (1, Some('/')), (1, None)]);
        assert_eq!(character_starts_with(b"\x95\x5C\\", sjis), [true, false, true]);
        let euc = Some("EUC-JP");
        let three = of(b"\xC9\xBD/\x8F\xB0\xA1", euc);
        assert_eq!(three[..2], [(2, Some('表')), (1, Some('/'))]);
        assert!(three.len() == 3 && three[2].0 == 3 && three[2].1.is_some(), "{three:?}");
        assert_eq!(of("表/x".as_bytes(), None), [(3, Some('表')), (1, Some('/')), (1, Some('x'))]);
        assert_eq!(of(b"\xE8\xA1", None), [(1, None), (1, None)]);
    }

    /// In ISO-2022-JP the escape sequence before a byte chooses the set it is read in (WHATWG Encoding Standard
    /// 12.2.1 "ISO-2022-JP decoder"): after ESC $ B the two bytes F| are 日 (JIS X 0208 X'467C'), after ESC ( B they
    /// are two letters of ASCII, after ESC ( J X'5C' is ¥. An escape sequence starts no character but is one unit, so
    /// that the second byte of a kanji is no start.
    #[test]
    fn characters_of_iso_2022_jp_follow_escape_sequences() {
        let iso = Some("ISO-2022-JP");
        assert_eq!(encode_with("A日本B", iso).unwrap(), b"A\x1B$BF|K\\\x1B(BB");
        let of = |bytes: &[u8]| characters_with(bytes, iso).into_iter().map(|(r, c)| (r.len(), c)).collect::<Vec<_>>();
        assert_eq!(of(b"A\x1B$BF|K\\\x1B(BB"), [(1, Some('A')), (3, None), (2, Some('日')), (2, Some('本')), (3, None), (1, Some('B'))]);
        assert_eq!(character_starts_with(b"A\x1B$BF|K\\\x1B(BB", iso), [true, true, false, false, true, false, true, false, true, false, false, true]);
        assert_eq!(of(b"F|"), [(1, Some('F')), (1, Some('|'))]);
        assert_eq!(of(b"\x1B(J\\a"), [(3, None), (1, Some('\u{00A5}')), (1, Some('a'))]);
        // ESC $ @ chooses JIS X 0208 as ESC $ B does, ESC ( I the katakana of JIS X 0201 (WHATWG 12.2.1).
        assert_eq!(of(b"\x1B$@F|\x1B(B"), [(3, None), (2, Some('日')), (3, None)]);
        assert_eq!(of(b"\x1B(I1\x1B(B"), [(3, None), (1, Some('\u{FF71}')), (3, None)]);
        // A lead byte of JIS X 0208 without its trail byte, and ESC which begins no escape sequence.
        assert_eq!(of(b"\x1B$BF"), [(3, None), (1, None)]);
        assert_eq!(of(b"\x1BxA"), [(1, None), (1, Some('x')), (1, Some('A'))]);
        // Other encodings have no escape sequences: ESC is a character of its own in Shift_JIS.
        assert_eq!(characters_with(b"\x1B$BF|", Some("Shift_JIS")).len(), 5);
    }

    /// Reads bytes as a file in an encoding: its text and what reading found.
    fn read_as(name: &str, content: &[u8], encoding: Option<&str>) -> (String, ReadBytes) {
        let path = std::env::temp_dir().join(format!("cobaltite-codes-{name}-{}", std::process::id()));
        std::fs::write(&path, content).unwrap();
        set_thread_source_encoding(encoding).unwrap();
        let read = read_source_file_checked(&path, true).unwrap();
        assert_eq!(read.0, read_source_file_with(&path, true).unwrap());
        set_thread_source_encoding(None).unwrap();
        std::fs::remove_file(&path).unwrap();
        read
    }

    fn codes(read: &ReadBytes) -> Vec<(i32, Vec<u8>)> {
        read.codes.iter().map(|(at, b)| (at, b.to_vec())).collect()
    }

    /// Shift_JIS (CP932) has two codes for ≒, X'8790' (NEC row 13) and X'81E0' (JIS X 0208); two for
    /// 纊, X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension); three for ￢, X'81CA',
    /// X'EEF9' and X'FA54'. The reader records the code of each by its place, the one which encoding
    /// back gives too, and no other character (T0273, T0281: two codes are two characters).
    #[test]
    fn two_codes_of_shift_jis_are_recorded() {
        let (text, read) = read_as("sjis", b"A\x87\x90B\x81\xE0\r\n\xED\x40\xFA\x5C\x81\xCA\xEE\xF9\xFA\x54\x82\xA0", Some("Shift_JIS"));
        assert_eq!(text, "A\u{2252}B\u{2252}\r\n\u{7E8A}\u{7E8A}\u{FFE2}\u{FFE2}\u{FFE2}\u{3042}");
        let want: Vec<(i32, Vec<u8>)> = vec![
            (2, vec![0x87, 0x90]),
            (4, vec![0x81, 0xE0]),
            (7, vec![0xED, 0x40]),
            (8, vec![0xFA, 0x5C]),
            (9, vec![0x81, 0xCA]),
            (10, vec![0xEE, 0xF9]),
            (11, vec![0xFA, 0x54]),
        ];
        assert_eq!(codes(&read), want);
        assert_eq!(read.codes.encoding(), Some("Shift_JIS"));
        assert_eq!(read.codes.bytes_at(2), Some(&[0x87, 0x90][..]));
        assert_eq!(read.codes.bytes_at(3), None);
        assert!(!read.codes.is_recorded(12));
        assert_eq!(read.codes.within(4, 8).map(|(at, _)| at).collect::<Vec<_>>(), [4, 7, 8]);
        // CP932 is the same encoding.
        assert_eq!(codes(&read_as("cp932", b"\x87\x90\x81\xE0", Some("cp932")).1), [(1, vec![0x87, 0x90]), (2, vec![0x81, 0xE0])]);
    }

    /// Bytes which are no character keep their places: each is one U+FFFD, a first byte before
    /// ASCII is one by itself and the ASCII is read again, and a first byte at the end is one.
    #[test]
    fn two_codes_after_bad_bytes() {
        let (text, read) = read_as("sjis-bad", b"\xA0\x87\x90\x81\xFD\x81\xE0\x87 \xED\x40\xFA", Some("Shift_JIS"));
        assert_eq!(text, "\u{FFFD}\u{2252}\u{FFFD}\u{2252}\u{FFFD} \u{7E8A}\u{FFFD}");
        assert_eq!(codes(&read), [(2, vec![0x87, 0x90]), (4, vec![0x81, 0xE0]), (7, vec![0xED, 0x40])]);
        let bad: Vec<_> = read.bad.iter().map(|b| (b.column, b.bad.hex())).collect();
        assert_eq!(bad, [(1, "A0".to_string()), (3, "81FD".to_string()), (5, "87".to_string()), (8, "FA".to_string())]);
    }

    /// EUC-JP has characters in JIS X 0208 (two bytes) which JIS X 0212 (three bytes, X'8F' first)
    /// has too; encoding_rs reads both. Both codes are recorded.
    #[test]
    fn two_codes_of_euc_jp_are_recorded() {
        let e = encoding_rs::EUC_JP;
        let (&c, _) = lengths_of_duplicates(e).iter().find(|(_, lengths)| **lengths == (2, 3)).expect("a character of JIS X 0208 and JIS X 0212");
        let decodes_to = |bytes: &[u8]| e.decode_without_bom_handling_and_without_replacement(bytes).is_some_and(|t| t.chars().eq([c]));
        let two = (0xA1..=0xFEu8).flat_map(|a| (0xA1..=0xFEu8).map(move |b| vec![a, b])).find(|b| decodes_to(b)).unwrap();
        let three = (0xA1..=0xFEu8).flat_map(|a| (0xA1..=0xFEu8).map(move |b| vec![0x8F, a, b])).find(|b| decodes_to(b)).unwrap();
        let content = [&b"X"[..], &three, &two, b"\n"].concat();
        let (text, read) = read_as("euc", &content, Some("EUC-JP"));
        assert_eq!(text, format!("X{c}{c}\n"));
        assert_eq!(codes(&read), [(2, three), (3, two)]);
    }

    /// Nothing is recorded where an encoding has one code for each character, or the text has none
    /// with two.
    #[test]
    fn no_codes_without_two_codes() {
        assert!(read_as("utf8", "\u{2252}\u{7E8A}".as_bytes(), None).1.codes.is_empty());
        assert!(read_as("latin1", b"A\xE9", Some("ISO-8859-1")).1.codes.is_empty());
        let (_, read) = read_as("sjis-plain", b"\x82\xA0\x8A\xBF", Some("Shift_JIS"));
        assert!(read.codes.is_empty() && read.codes.encoding() == Some("Shift_JIS"));
    }

    /// Read a byte at a time, the decoder gives the text and the bad bytes which it gives for the
    /// whole input, and each code recorded is that of the character at its place; for the
    /// encodings of the standard with characters of more than one byte.
    #[test]
    fn codes_read_a_byte_at_a_time() {
        for name in ["Shift_JIS", "EUC-JP", "GBK", "gb18030", "Big5", "EUC-KR"] {
            let e = for_label(name).unwrap();
            let twice = ambiguous(e);
            for a in 0x80..=0xFFu8 {
                for b in 0..=0xFFu8 {
                    let input = [a, b, b'A', a, b, 0x8F, a, b, a];
                    let (text, bad) = decode_placed(&input, Some(name));
                    let (again, bad_again, codes) = decode_codes_whatwg(&input, e, &twice);
                    assert_eq!((&again, &bad_again), (&text, &bad), "{name} {input:02X?}");
                    let chars: Vec<char> = text.chars().collect();
                    let recorded = codes.iter().map(|(at, _)| *at).collect::<Vec<_>>();
                    let wanted = (1..=chars.len()).filter(|i| twice.contains(&chars[i - 1])).map(|i| i as i32).collect::<Vec<_>>();
                    assert_eq!(recorded, wanted, "{name} {input:02X?}");
                    for (at, code) in codes.iter().filter(|(_, code)| !code.is_empty()) {
                        let one = e.decode_without_bom_handling_and_without_replacement(code).map(|t| t.into_owned());
                        assert_eq!(one, Some(chars[*at as usize - 1].to_string()), "{name} {input:02X?}");
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Hashing
// ---------------------------------------------------------------------------

/// A hasher for small keys which the parser looks up all the time. Nobody
/// gets to pick these in order to slow us down, so it need not be a good one.
#[derive(Clone, Copy, Default)]
pub struct FastHasher(u64);

pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;
pub type FastSet<K> = HashSet<K, BuildHasherDefault<FastHasher>>;

impl Hasher for FastHasher {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u8(&mut self, n: u8) {
        self.write_u64(n.into())
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64)
    }

    fn finish(&self) -> u64 {
        // The map picks a bucket by the lowest bits, and the best ones are the
        // highest.
        self.0.rotate_left(26)
    }
}
