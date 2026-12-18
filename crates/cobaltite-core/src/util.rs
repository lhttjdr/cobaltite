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

    /// The bytes of the text, if each character has two.
    pub fn encode(self, text: &str) -> Option<Vec<u8>> {
        let e = match self {
            DoubleByteCode::ShiftJis => encoding_rs::SHIFT_JIS,
            DoubleByteCode::Euc => encoding_rs::EUC_JP,
        };
        let mut bytes = Vec::new();
        let mut buffer = [0; 4];
        for c in text.chars() {
            let (one, _, wrong) = e.encode(c.encode_utf8(&mut buffer));
            if wrong || one.len() != 2 {
                return None;
            }
            bytes.extend_from_slice(&one);
        }
        Some(bytes)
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

/// Whether a file which is named like a program is one, and not a copybook.
/// One which cannot be read is no copybook.
pub fn is_program(path: impl AsRef<std::path::Path>) -> bool {
    std::fs::read(path).map_or(true, |text| text.windows(10).any(|w| w.eq_ignore_ascii_case(b"PROGRAM-ID")))
}

/// Reads a source file with the configured [`source_encoding`]
/// (`Files.getReader`). Without the mark which some editors put in front of UTF-8, as it
/// would move the first line by a column, and without the Ctrl-Z with which files of DOS end.
pub fn read_source_file(path: impl AsRef<std::path::Path>) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    Ok(decode_bytes(&text[..end_of_text(text)]))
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

/// Some editors put the Ctrl-Z on lines of their own.
fn end_of_text(text: &[u8]) -> usize {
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
        assert_eq!(DoubleByteCode::ShiftJis.encode("\u{3042}\u{3000}"), Some(vec![0x82, 0xA0, 0x81, 0x40]));
        assert_eq!(DoubleByteCode::Euc.encode("\u{3042}"), Some(vec![0xA4, 0xA2]));
        // Characters of one byte are no DBCS characters.
        assert_eq!(DoubleByteCode::ShiftJis.encode("A"), None);
        assert_eq!(DoubleByteCode::ShiftJis.encode("\u{FF71}"), None);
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
        assert_eq!(decode_bytes(b"\xd6\xd0"), "中");
        assert_ne!(std::thread::spawn(|| decode_bytes(b"\xd6\xd0")).join().unwrap(), "中");
        set_thread_source_encoding(None).unwrap();
        assert_eq!(decode_bytes_with("\u{FEFF}全".as_bytes(), Some("UTF-8")), "\u{FEFF}全");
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
