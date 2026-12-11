//! Small helpers (`koopa.core.util`).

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

/// The source encoding: the `KOOPA_ENCODING` environment variable (the
/// counterpart of Java's `koopa.encoding` system property), read on every
/// call. `None` means the default, UTF-8.
///
/// Java falls back to `Charset.defaultCharset()` when the property is unset
/// or names an unsupported charset; on Java 17 that is the platform charset
/// (e.g. windows-1252 or GBK on Windows, usually UTF-8 on Linux/macOS). This
/// port uses UTF-8 as the default instead (as Java 18+ does).
pub fn source_encoding() -> Option<String> {
    std::env::var("KOOPA_ENCODING").ok()
}

/// Decodes bytes with the given encoding. Supported: UTF-8 (default, also
/// for unknown names, mirroring Java's fallback for unsupported charsets),
/// ISO-8859-1 / Latin-1, and US-ASCII. Malformed input is replaced with
/// U+FFFD, as Java's `InputStreamReader` does. A UTF-8 byte order mark is
/// kept (Java does not strip it either).
pub fn decode_bytes_with(bytes: &[u8], encoding: Option<&str>) -> String {
    let name = encoding.map(|e| e.trim().to_ascii_lowercase().replace('_', "-")).unwrap_or_default();
    match name.as_str() {
        "iso-8859-1" | "iso8859-1" | "latin1" | "l1" | "8859-1" | "iso-latin-1" | "cp819" => {
            bytes.iter().map(|&b| b as char).collect()
        }
        "us-ascii" | "ascii" | "646" | "iso646-us" => {
            bytes.iter().map(|&b| if b < 0x80 { b as char } else { '\u{FFFD}' }).collect()
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Decodes bytes with the configured [`source_encoding`]
/// (`Encoding.getString`).
pub fn decode_bytes(bytes: &[u8]) -> String {
    decode_bytes_with(bytes, source_encoding().as_deref())
}

/// Reads a source file with the configured [`source_encoding`]
/// (`Files.getReader`).
pub fn read_source_file(path: impl AsRef<std::path::Path>) -> std::io::Result<String> {
    Ok(decode_bytes(&std::fs::read(path)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoding() {
        assert_eq!(decode_bytes_with(b"a\xffb", None), "a\u{FFFD}b");
        assert_eq!(decode_bytes_with(b"a\xe9", Some("ISO-8859-1")), "a\u{e9}");
        assert_eq!(decode_bytes_with(b"a\xe9", Some("US-ASCII")), "a\u{FFFD}");
        assert_eq!(decode_bytes_with("\u{FEFF}全".as_bytes(), Some("UTF-8")), "\u{FEFF}全");
    }
}
