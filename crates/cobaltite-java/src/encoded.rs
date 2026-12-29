//! Names in the encoding of the source: of programs, entry points, methods and files.
//!
//! A literal has the bytes of its characters in the encoding in which the source is read
//! (`ir::Program::source_encoding`), and so has an item to which one was moved. The name is those
//! bytes read in that encoding, strictly: bytes which are no character of it are an error, never
//! U+FFFD, which would be another name. A literal is read here, when the program is translated;
//! an item when the program runs, by `Cobol.nameOf`, which reads as `decode_strict_with` of
//! cobaltite-core does. The test `names_in_source_encoding` of cobaltite-java checks the two
//! against each other for every sequence of one and two bytes, and of three in EUC-JP.

use cobaltite_ir as ir;

use crate::texts::quoted;
use crate::{Error, Translator};

/// The name which a literal gives, read in the encoding of the source of `program`, without the
/// spaces and NULs at its ends, or the number of a routine of the library, as the interpreter takes it.
pub(crate) fn literal_name(program: &ir::Program, bytes: &[u8]) -> std::result::Result<String, String> {
    program.called_name(trimmed(bytes))
}

/// Without spaces and NULs at its ends.
fn trimmed(bytes: &[u8]) -> &[u8] {
    let is_blank = |b: &u8| *b == b' ' || *b == 0;
    let from = bytes.iter().position(|b| !is_blank(b)).unwrap_or(bytes.len());
    let to = bytes.iter().rposition(|b| !is_blank(b)).map_or(from, |i| i + 1);
    &bytes[from..to]
}

/// A Java string of these characters: those of ASCII as they are, others as `\uXXXX`, so that the
/// characters of the name are what Java has, not its bytes, and the
/// source does not depend on the encoding in which javac reads it.
pub(crate) fn quoted_text(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ' '..='~' => out.push(c),
            // As `\u000A` would end the line before javac reads the string.
            _ if c.is_ascii() => out.push_str(&format!("\\{:03o}", u32::from(c))),
            _ => c.encode_utf16(&mut [0; 2]).iter().for_each(|u| out.push_str(&format!("\\u{u:04X}"))),
        }
    }
    out + "\""
}

/// The decoder of `Cobol.nameOf` for an encoding, as cobaltite-core names it
/// (`normalized`: in small letters, `_` as `-`): those of Shift_JIS and EUC-JP of the WHATWG
/// encoding standard, which encoding_rs has, with the names of Windows which cobaltite-core takes
/// for them, ISO-8859-1 and US-ASCII as cobaltite-core has them. `None` for another one, which
/// `Cobol.nameOf` has no decoder for.
pub(crate) fn decoder(encoding: Option<&str>) -> Option<&'static str> {
    let Some(name) = encoding.map(|e| e.trim().to_ascii_lowercase().replace('_', "-")).filter(|e| !e.is_empty()) else {
        return Some("UTF-8");
    };
    Some(match name.as_str() {
        "csshiftjis" | "ms932" | "ms-kanji" | "shift-jis" | "sjis" | "windows-31j" | "x-sjis" | "cp932" | "windows-932" => "Shift_JIS",
        "cseucpkdfmtjapanese" | "euc-jp" | "x-euc-jp" => "EUC-JP",
        "unicode-1-1-utf-8" | "unicode11utf8" | "unicode20utf8" | "utf-8" | "utf8" | "x-unicode20utf8" => "UTF-8",
        "iso-8859-1" | "iso8859-1" | "latin1" | "l1" | "8859-1" | "iso-latin-1" | "cp819" => "ISO-8859-1",
        "us-ascii" | "ascii" | "646" | "iso646-us" => "US-ASCII",
        _ => return None,
    })
}

/// The name under which an error tells the encoding: as it was given, or UTF-8.
fn label(encoding: Option<&str>) -> &str {
    encoding.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("UTF-8")
}

/// What a name in an item is of: the function of `Cobol` which reads it.
#[derive(Clone, Copy)]
pub(crate) enum Named {
    /// A program, without spaces and NULs at both ends, as `name_of_program` of the interpreter.
    Program,
    /// A file, without those at its end; the name of the file is given in place of that of the item.
    /// On UNIX the name goes to the file system as the bytes of the program (`Cobol.toSystem`).
    File,
    /// A method, without those at its end; `Cobol.Objects` has the characters of its UTF-8.
    Method,
    /// An environment variable, without those at its end, as `name_of_variable` of the interpreter.
    Variable,
}

impl Translator<'_> {
    /// The name which a literal gives, for `what` (as "CALL"): an error which names the bytes if
    /// they are no characters of the encoding of the source, as the interpreter has it when it
    /// executes the statement.
    pub(crate) fn name_of_literal(&self, bytes: &[u8], what: &str) -> crate::syntax::Result<String> {
        literal_name(self.ir, bytes).map_err(|e| Error {
            position: self.position.clone(),
            text: format!("{what} X'{}': {e}, the encoding in which the source is read", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>()),
        })
    }

    /// The Java expression of the name in the item `item`, whose characters `chars` has, read when
    /// the program runs in the encoding of the source: see [`run_time_name`]. Refused if
    /// `Cobol.nameOf` has no decoder for the encoding.
    pub(crate) fn name_in_item(&self, chars: &str, named: Named, item: &str) -> crate::syntax::Result<String> {
        match run_time_name(self.ir, chars, named, item) {
            Some(code) => Ok(code),
            None => self.no(no_decoder(self.ir, named, item)),
        }
    }
}

/// Why a name is not read when the program runs: `Cobol.nameOf` has no decoder for the encoding.
pub(crate) fn no_decoder(program: &ir::Program, named: Named, item: &str) -> String {
    let what = match named {
        Named::Program => "the name of the program in",
        Named::File => "the name to which is assigned the file",
        Named::Method => "the name of the method in",
        Named::Variable => "the name of the environment variable in",
    };
    let encoding = label(program.source_encoding.as_deref());
    format!("{what} {item}, read in {encoding} when the program runs: Cobol.nameOf reads only UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII, as the interpreter does")
}

/// The Java expression of the name which the characters `chars` have, of the item `item` (of the
/// file, for a file), read when the program runs in the encoding of the source:
/// `Cobol.programName(choice, "WS-CHOICE")`, with the encoding after them if it is not UTF-8, and
/// the name under which it was given if that is another one. `None` if `Cobol.nameOf` has no
/// decoder for the encoding.
pub(crate) fn run_time_name(program: &ir::Program, chars: &str, named: Named, item: &str) -> Option<String> {
    decoder(program.source_encoding.as_deref())?;
    let function = match named {
        Named::Program => "programName",
        Named::File => "fileName",
        Named::Method => "methodName",
        Named::Variable => "variableName",
    };
    let mut arguments = vec![chars.to_string(), quoted(item.as_bytes())];
    arguments.extend(encoding_arguments(program));
    // The number of a routine of the library is told from a character.
    if let (Named::Program, Some(library)) = (named, program.library.filter(|l| l.has_numbers())) {
        return Some(format!("CobolLibrary.programName(\"{}\", {})", library.kind(), arguments.join(", ")));
    }
    Some(format!("Cobol.{function}({})", arguments.join(", ")))
}

/// The encoding of the source of `program` as the functions of `Cobol` which read names take it:
/// none for UTF-8, else the decoder of `Cobol.nameOf`, and the name under which the encoding was
/// given if that is another one. An empty decoder for an encoding which `Cobol.nameOf` does not
/// read, which the runtime refuses where a name is read.
pub(crate) fn encoding_arguments(program: &ir::Program) -> Vec<String> {
    let encoding = program.source_encoding.as_deref();
    let decoder = decoder(encoding).unwrap_or_default();
    let mut arguments = Vec::new();
    if decoder != "UTF-8" || label(encoding) != "UTF-8" {
        arguments.push(format!("\"{decoder}\""));
    }
    if label(encoding) != decoder {
        arguments.push(quoted(label(encoding).as_bytes()));
    }
    arguments
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each name of [`decoder`] is that encoding in cobaltite-core, whose strict decoding
    /// `Cobol.nameOf` repeats: あ is X'82A0' in Shift_JIS and X'A4A2' in EUC-JP.
    #[test]
    fn decoders_are_those_of_cobaltite_core() {
        let names = [
            "csshiftjis", "MS932", "ms_kanji", "Shift_JIS", "shift-jis", "sjis", "Windows-31J", "x-sjis", "cp932", "windows-932", "cseucpkdfmtjapanese",
            "EUC-JP", "x-euc-jp", "utf-8", "utf8", "ISO-8859-1", "latin1", "US-ASCII", "ascii",
        ];
        for name in names {
            if cobaltite_core::util::check_encoding(name).is_err() {
                continue;
            }
            let probe: &[u8] = match decoder(Some(name)) {
                Some("Shift_JIS") => &[0x82, 0xA0],
                Some("EUC-JP") => &[0xA4, 0xA2],
                Some("UTF-8") => "あ".as_bytes(),
                Some("ISO-8859-1") => {
                    assert_eq!(cobaltite_core::util::decode_strict_with(&[0xE9], Some(name)).as_deref(), Ok("é"), "{name}");
                    continue;
                }
                Some("US-ASCII") => {
                    assert!(cobaltite_core::util::decode_strict_with(&[0xE9], Some(name)).is_err(), "{name}");
                    continue;
                }
                other => panic!("{name}: {other:?}"),
            };
            assert_eq!(cobaltite_core::util::decode_strict_with(probe, Some(name)).as_deref(), Ok("あ"), "{name}");
        }
        // Others have no decoder in Java.
        for name in ["GBK", "Big5", "EUC-KR", "windows-1252"] {
            assert!(cobaltite_core::util::check_encoding(name).is_ok() && decoder(Some(name)).is_none(), "{name}");
        }
    }
}
