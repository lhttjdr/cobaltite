//! Bytes of a source, a copybook, a -INC member or an EXEC SQL INCLUDE member which are no character
//! of the encoding it is read in (`--encoding`, or `encoding` of the project). The text the parser
//! reads keeps one U+FFFD for each, as Koopa's `InputStreamReader` has it, so the tree does not
//! change; the parser tells the bytes, where it has their U+FFFD: a warning when parsing and
//! checking, an error which executes nothing when executing, in every dialect. No manual of a
//! compiler tells what such bytes are; Cobaltite refuses to guess (docs/using/input/README.md, "Encodings").

use std::path::{Path, PathBuf};

use cobaltite_parser::{CobolParser, Dialect, Message, ParseResults, ParserConfig};

/// "漢字" in Shift_JIS.
const KANJI_SJIS: &[u8] = b"\x8A\xBF\x8E\x9A";
/// "漢字" in EUC-JP.
const KANJI_EUC: &[u8] = b"\xB4\xC1\xBB\xFA";

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, Vec<u8>)]) -> Folder {
        let dir = std::env::temp_dir().join(format!("cobaltite-bad-bytes-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, bytes) in files {
            std::fs::write(dir.join(file), bytes).unwrap();
        }
        Folder(dir)
    }

    fn path(&self, file: &str) -> PathBuf {
        self.0.join(file)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A program in fixed format whose item A has the value `'<value>'`, from column 28 on, with `data`
/// after it in the working-storage section.
fn program(value: &[u8], data: &str) -> Vec<u8> {
    let mut bytes = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X(4) VALUE '".to_vec();
    bytes.extend_from_slice(value);
    bytes.extend_from_slice(format!("'.\n{data}       PROCEDURE DIVISION.\n           DISPLAY A.\n           STOP RUN.\n").as_bytes());
    bytes
}

fn bad_bytes(messages: &[Message]) -> Vec<&Message> {
    messages.iter().filter(|m| cobaltite_parser::bad_bytes::is_message(&m.text)).collect()
}

/// The file, line and character in the line of a message, and the hex of its bytes.
fn place(m: &Message) -> (String, i32, i32, String) {
    let t = m.token.as_ref().expect("a token");
    let file = Path::new(t.start().resource_name().unwrap_or_default()).file_name().unwrap().to_string_lossy().into_owned();
    let hex = m.text.split('\'').nth(1).unwrap_or_default().to_string();
    (file, t.start().linenumber, t.start().position_in_line, hex)
}

fn parse_file(config: ParserConfig, file: &Path) -> ParseResults {
    CobolParser::new(config).unwrap().parse_file(file).unwrap()
}

/// Shift_JIS read as UTF-8, the default: each byte is no character, and is told where the parser has
/// its U+FFFD; the parse goes on as Koopa's, and nothing else changes.
#[test]
fn shift_jis_read_as_utf8() {
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let f = Folder::new("sjis-as-utf8", &[("P.cbl", program(KANJI_SJIS, ""))]);
    let r = parse_file(ParserConfig::default(), &f.path("P.cbl"));
    assert!(r.valid && r.errors.is_empty(), "{:?}", r.errors);
    let found: Vec<_> = bad_bytes(&r.warnings).into_iter().map(place).collect();
    let at = |column, hex: &str| ("P.cbl".to_string(), 5, column, hex.to_string());
    assert_eq!(found, [at(29, "8A"), at(30, "BF"), at(31, "8E"), at(32, "9A")]);
    let text = &bad_bytes(&r.warnings)[0].text;
    assert_eq!(text, "bytes X'8A' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project)");
    // The text as before: U+FFFD for each.
    let tree = r.tree.as_ref().unwrap().all_text();
    assert!(tree.contains("'\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}'"), "{tree}");
    // The same text, not read with the bad bytes (as from an editor): nothing told.
    let text = cobaltite_core::util::read_source_file(f.path("P.cbl")).unwrap();
    let again = CobolParser::new(ParserConfig::default()).unwrap().parse_text(Some(&f.path("P.cbl")), &text);
    assert!(again.valid);
    assert!(bad_bytes(&again.warnings).is_empty());
}

/// Executing: the same bytes are errors, and the program is not taken.
#[test]
fn bad_bytes_are_errors_when_executing() {
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let f = Folder::new("executing", &[("P.cbl", program(KANJI_SJIS, ""))]);
    let r = parse_file(ParserConfig { executing: true, ..Default::default() }, &f.path("P.cbl"));
    assert!(!r.valid);
    assert_eq!(bad_bytes(&r.errors).len(), 4, "{:?}", r.errors);
    assert!(bad_bytes(&r.warnings).is_empty());
}

/// EUC-JP read as Shift_JIS: B4, C1 and BB are half-width katakana there, FA begins a character
/// which the quote after it cannot end, so FA alone is no character, and the quote is read again.
/// In every dialect; in Micro Focus, whose columns are bytes, the column of the token is that of
/// its bytes, as for every other token on the line.
#[test]
fn euc_jp_read_as_shift_jis() {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let f = Folder::new("euc-as-sjis", &[("P.cbl", program(KANJI_EUC, "")), ("Q.cbl", program(b"\xC3\xA9\xFF", ""))]);
    for dialect in [None, Some("MF"), Some("IBM"), Some("GC")] {
        let dialect = dialect.map(|d| Dialect::from_name(d).unwrap());
        let r = parse_file(ParserConfig { dialect, ..Default::default() }, &f.path("P.cbl"));
        let found: Vec<_> = bad_bytes(&r.warnings).into_iter().map(place).collect();
        assert_eq!(found, [("P.cbl".to_string(), 5, 32, "FA".to_string())], "{dialect:?}");
        assert!(bad_bytes(&r.warnings)[0].text.contains("no character of Shift_JIS,"), "{:?}", r.warnings);
    }
    // Where the columns are bytes, the column of the U+FFFD is that of the bytes before it, as for
    // every other token on the line: in UTF-8, é (two bytes, one column in Koopa's count), then FF.
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let mf = Some(Dialect::from_name("MF").unwrap());
    let r = parse_file(ParserConfig { dialect: mf, ..Default::default() }, &f.path("Q.cbl"));
    let found = bad_bytes(&r.warnings);
    let token = found[0].token.as_ref().unwrap();
    assert_eq!((token.start().position_in_line, token.start().column()), (30, 31));
    let r = parse_file(ParserConfig::default(), &f.path("Q.cbl"));
    let token = bad_bytes(&r.warnings)[0].token.clone().unwrap();
    assert_eq!((token.start().position_in_line, token.start().column()), (30, 30));
}

/// The same bytes in a copybook: told in the copybook, at its line and column, once however often
/// it is copied; and so for an EXEC SQL INCLUDE member and a -INC member of Micro Focus (LIBRARIAN,
/// HRLHLHCOMP0H).
#[test]
fn bad_bytes_of_copybooks_and_members() {
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let member = |name: &str| {
        let mut b = format!("       01 {name} PIC X(2) VALUE '").into_bytes();
        b.extend_from_slice(&KANJI_SJIS[..2]);
        b.extend_from_slice(b"'.\n");
        b
    };
    let data = "           COPY BOOK.\n           COPY BOOK.\n           EXEC SQL INCLUDE MEMB END-EXEC.\n";
    let f = Folder::new("members", &[("P.cbl", program(b"ABCD", data)), ("BOOK.cpy", member("B")), ("MEMB.cpy", member("C")), ("INC.cpy", member("D"))]);
    let config = ParserConfig { preprocessing: true, copybook_paths: vec![f.0.clone()], ..Default::default() };
    let r = parse_file(config.clone(), &f.path("P.cbl"));
    assert!(r.valid, "{:?}", r.errors);
    let found: Vec<_> = bad_bytes(&r.warnings).into_iter().map(place).collect();
    let at = |file: &str, column, hex: &str| (file.to_string(), 1, column, hex.to_string());
    assert_eq!(found, [at("BOOK.cpy", 29, "8A"), at("BOOK.cpy", 30, "BF"), at("MEMB.cpy", 29, "8A"), at("MEMB.cpy", 30, "BF")]);
    let r = parse_file(ParserConfig { executing: true, ..config }, &f.path("P.cbl"));
    assert!(!r.valid && bad_bytes(&r.errors).len() == 4, "{:?}", r.errors);

    let mut source = b"      $SET LIBRARIAN\n".to_vec();
    source.extend_from_slice(&program(b"ABCD", "-INC INC\n"));
    std::fs::write(f.path("L.cbl"), source).unwrap();
    let mf = Some(Dialect::from_name("MF").unwrap());
    let r = parse_file(ParserConfig { preprocessing: true, copybook_paths: vec![f.0.clone()], dialect: mf, ..Default::default() }, &f.path("L.cbl"));
    let found: Vec<_> = bad_bytes(&r.warnings).into_iter().map(place).collect();
    assert_eq!(found, [at("INC.cpy", 29, "8A"), at("INC.cpy", 30, "BF")], "{:?}", r.warnings);
}

/// In a comment line, an inline comment, a comment entry, and the sequence number and identification
/// areas, bad bytes cannot change what runs: a warning which says so, also when executing (the PM's
/// decision of 2026-12-23: old code often has garbled comments). In program text they stay an error.
#[test]
fn bad_bytes_in_comments_are_warnings_also_when_executing() {
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let identification = format!("{:<72}", "           DISPLAY 'C'.");
    let lines: Vec<Vec<u8>> = vec![
        b"       IDENTIFICATION DIVISION.".to_vec(),
        b"       PROGRAM-ID. P.".to_vec(),
        b"       AUTHOR. A \xFF B.".to_vec(),
        b"      *\xFF A COMMENT LINE".to_vec(),
        b"       PROCEDURE DIVISION.".to_vec(),
        b"           DISPLAY 'A'. *> \xFF".to_vec(),
        b"\xFF          DISPLAY 'B'.".to_vec(),
        [identification.as_bytes(), b"\xFF"].concat(),
        b"           STOP RUN.".to_vec(),
    ];
    let source: Vec<u8> = lines.iter().flat_map(|l| [&l[..], b"\n"].concat()).collect();
    let f = Folder::new("comments", &[("P.cbl", source)]);
    for executing in [false, true] {
        let r = parse_file(ParserConfig { executing, ..Default::default() }, &f.path("P.cbl"));
        assert!(r.valid && bad_bytes(&r.errors).is_empty(), "{executing}: {:?}", r.errors);
        let found = bad_bytes(&r.warnings);
        let lines: Vec<i32> = found.iter().map(|m| m.token.as_ref().unwrap().start().linenumber).collect();
        assert_eq!(lines, [3, 4, 6, 7, 8], "{executing}: {:?}", r.warnings);
        assert!(found.iter().all(|m| cobaltite_parser::bad_bytes::is_in_comment(&m.text)), "{executing}: {:?}", r.warnings);
    }
    // In program text: an error when executing, and not told as in a comment.
    let f = Folder::new("program-text", &[("P.cbl", program(b"\xFF", ""))]);
    let r = parse_file(ParserConfig { executing: true, ..Default::default() }, &f.path("P.cbl"));
    assert!(!r.valid && bad_bytes(&r.errors).len() == 1 && !cobaltite_parser::bad_bytes::is_in_comment(&bad_bytes(&r.errors)[0].text), "{:?}", r.errors);
}

/// A copybook, an EXEC SQL INCLUDE member and a -INC member which begin with the byte order mark of UTF-16 would be
/// UTF-16 for Micro Focus (SOURCE-ENCODING, GUID-8D8BB85B of Visual COBOL 11.0); read in Shift_JIS they are refused,
/// and the problem gives the reason of the reader, naming the mark and the member, as a refusal ("not supported").
#[test]
fn members_with_a_utf16_mark_are_refused_with_the_reason_guid_8d8bb85b() {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let member = |name: &str| [&b"\xFF\xFE"[..], format!("       01 {name} PIC X.\n").as_bytes()].concat();
    let refused = |what: &str, file: &str, r: &ParseResults| {
        let all: Vec<&str> = r.preprocessing_problems.iter().map(String::as_str).collect();
        let told = all.iter().find(|t| t.starts_with(&format!("not supported: {what} ")) && t.contains(file));
        let told = told.unwrap_or_else(|| panic!("{what} {file}: {all:?}"));
        assert!(told.contains(": the file begins with X'FFFE', the byte order mark of UTF-16LE, which makes it UTF-16LE for Micro Focus (SOURCE-ENCODING, GUID-8D8BB85B)"), "{told}");
        assert!(!all.iter().any(|t| t.starts_with("IOException")), "{all:?}");
    };
    let f = Folder::new("utf16-members", &[
        ("P.cbl", program(b"ABCD", "           COPY BOOK.\n")),
        ("Q.cbl", program(b"ABCD", "           EXEC SQL INCLUDE MEMB END-EXEC.\n")),
        ("BOOK.cpy", member("B")),
        ("MEMB.cpy", member("C")),
        ("INC.cpy", member("D")),
    ]);
    let config = ParserConfig { preprocessing: true, copybook_paths: vec![f.0.clone()], ..Default::default() };
    refused("copybook", "BOOK.cpy", &parse_file(config.clone(), &f.path("P.cbl")));
    refused("SQL include file", "MEMB.cpy", &parse_file(config, &f.path("Q.cbl")));
    let mut source = b"      $SET LIBRARIAN\n".to_vec();
    source.extend_from_slice(&program(b"ABCD", "-INC INC\n"));
    std::fs::write(f.path("L.cbl"), source).unwrap();
    let mf = Some(Dialect::from_name("MF").unwrap());
    refused("copybook", "INC.cpy", &parse_file(ParserConfig { preprocessing: true, copybook_paths: vec![f.0.clone()], dialect: mf, ..Default::default() }, &f.path("L.cbl")));
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
}
