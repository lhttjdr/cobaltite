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
/// [`set_thread_source_encoding`].
pub fn source_encoding() -> Option<String> {
    if let Some(e) = THREAD_ENCODING.with_borrow(|e| e.clone()) {
        return Some(e);
    }
    let set = ENCODING.read().unwrap_or_else(|e| e.into_inner()).clone();
    set.or_else(|| std::env::var("COBALTITE_ENCODING").ok())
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

/// Decodes bytes with the given encoding: UTF-8 (default, also for unknown
/// names, mirroring Java's fallback for unsupported charsets), or anything
/// in the WHATWG encoding standard, such as Shift_JIS, GBK, GB18030, Big5,
/// EUC-JP, EUC-KR and windows-125x. Malformed input is replaced with
/// U+FFFD, as Java's `InputStreamReader` does. A UTF-8 byte order mark is
/// kept (Java does not strip it either).
pub fn decode_bytes_with(bytes: &[u8], encoding: Option<&str>) -> String {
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

/// Whether an encoding is UTF-8, which is also what no encoding means.
pub fn is_utf8(encoding: Option<&str>) -> bool {
    let name = encoding.map(normalized).unwrap_or_default();
    name.is_empty() || (!is_latin_1(&name) && !is_ascii(&name) && encoding.and_then(for_label).is_none_or(|e| e == encoding_rs::UTF_8))
}

/// Encodes a text which [`decode_bytes_with`] gave with the same encoding back into the bytes it
/// had, such as those of a literal in the source. `Err` has the first character for which these
/// bytes are not known: U+FFFD, which stands for bytes which were no character; one which more
/// than one sequence of bytes of the encoding stands for, such as the NEC-selected IBM extensions
/// of Shift_JIS (X'ED40' and X'FA5C' are both U+7E8A); and one which the encoding does not have.
/// Four bytes of GB18030 are for characters which two bytes do not have (the WHATWG encoding
/// standard), so that only those of two bytes are looked at.
pub fn encode_with(text: &str, encoding: Option<&str>) -> Result<Vec<u8>, char> {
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
    let (bytes, _, unmappable) = e.encode(text);
    if unmappable {
        let mut buffer = [0; 4];
        let c = text.chars().find(|c| e.encode(c.encode_utf8(&mut buffer)).2).unwrap_or('\u{FFFD}');
        return Err(c);
    }
    Ok(bytes.into_owned())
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
/// encoding does not have; and for one whose sequences differ in length, as in EUC-JP one of JIS X
/// 0208 (two bytes) and of JIS X 0212 (three).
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
        _ => return Some(c.len_utf8()),
    };
    if e.output_encoding() != e {
        return c.is_ascii().then_some(1);
    }
    if ambiguous(e).contains(&c) {
        return lengths_of_duplicates(e).get(&c).and_then(|&(least, most)| (least == most).then_some(least));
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
    let bytes = std::fs::read(path)?;
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let end = if cuts_ctrl_z { end_of_text(text) } else { text.len() };
    Ok(decode_bytes(&text[..end]))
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
