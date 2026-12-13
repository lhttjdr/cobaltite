//! What is different when the output goes to a terminal.

use std::io::{self, Write};

use anstyle::{AnsiColor, Style};

/// Reports what went wrong; in red on a terminal.
pub fn complain(text: &str) {
    const RED: Style = AnsiColor::Red.on_default();
    anstream::eprintln!("{RED}{text}{RED:#}");
}

/// Makes characters of all bytes. Windows refuses to show others in a terminal,
/// but a program can display any bytes.
pub struct Characters<W: Write> {
    to: W,
    /// The start of a character.
    rest: Vec<u8>,
}

impl<W: Write> Characters<W> {
    pub fn new(to: W) -> Self {
        Characters { to, rest: Vec::new() }
    }
}

impl<W: Write> Write for Characters<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.rest.extend_from_slice(bytes);
        let chunks = self.rest.utf8_chunks();
        let mut text = String::new();
        let mut start = Vec::new();
        for chunk in chunks {
            text.push_str(chunk.valid());
            let invalid = chunk.invalid();
            let is_last = invalid.as_ptr_range().end == self.rest.as_ptr_range().end;
            if is_last && !invalid.is_empty() && is_start(invalid) {
                start = invalid.to_vec();
            } else if !invalid.is_empty() {
                text.push(char::REPLACEMENT_CHARACTER);
            }
        }
        self.rest = start;
        self.to.write_all(text.as_bytes())?;
        Ok(bytes.len())
    }

    /// What is only the start of a character by now stays that.
    fn flush(&mut self) -> io::Result<()> {
        if !std::mem::take(&mut self.rest).is_empty() {
            self.to.write_all("\u{FFFD}".as_bytes())?;
        }
        self.to.flush()
    }
}

/// Whether more bytes can make it a character.
fn is_start(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_err_and(|e| e.error_len().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters() {
        let shown = |parts: &[&[u8]]| {
            let mut out = Vec::new();
            let mut c = Characters::new(&mut out);
            parts.iter().for_each(|p| c.write_all(p).unwrap());
            c.flush().unwrap();
            String::from_utf8(out).unwrap()
        };
        assert_eq!(shown(&["日本".as_bytes()]), "日本");
        assert_eq!(shown(&[b"\xE6", b"\x97\xA5!"]), "日!");
        assert_eq!(shown(&[b"a\xFFb", b"\xE6\x97"]), "a\u{FFFD}b\u{FFFD}");
        assert_eq!(shown(&[b"\xE6", b"a"]), "\u{FFFD}a");
    }
}
