//! The codes of characters which the encoding of the sources has more than one code for, as the
//! reader found them: in Shift_JIS (CP932) ≒ is X'8790' (NEC row 13) and X'81E0' (JIS X 0208), 纊
//! X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension). Decoding makes one character
//! of each pair, so the parse keeps the code of each by its place (`ParseResults::source_bytes`), and
//! the tokens find theirs by their ranges, through continued literals, copybooks and COPY REPLACING
//! (T0273 S1; two codes are two characters for Micro Focus and IBM, T0281, docs/evidence/micro-focus.md
//! "two-code-characters": HRLHLHDBCS01S007 of Visual COBOL, SOURCE-ENCODING GUID-8D8BB85B).

use std::path::PathBuf;

use cobaltite_parser::{CobolParser, ParseResults, ParserConfig};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, Vec<u8>)]) -> Folder {
        let dir = std::env::temp_dir().join(format!("cobaltite-source-bytes-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, bytes) in files {
            std::fs::write(dir.join(file), bytes).unwrap();
        }
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const NEAR_NEC: &[u8] = b"\x87\x90";
const NEAR_JIS: &[u8] = b"\x81\xE0";
const KOU_NEC: &[u8] = b"\xED\x40";
const KOU_IBM: &[u8] = b"\xFA\x5C";

fn concat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// A program in fixed format: C has a literal continued from column 72 of its line, with ≒ of NEC
/// row 13 on the first line and ≒ of JIS X 0208 on the next; BOOK has 纊 in both codes; BK2 gets
/// a literal of ≒ of JIS X 0208 from the REPLACING of the program.
fn files() -> Vec<(&'static str, Vec<u8>)> {
    let first = concat(&[b"       01 C PIC X(50) VALUE 'A", NEAR_NEC]);
    let pad = vec![b'B'; 72 - 31];
    let program = concat(&[
        b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n",
        &first,
        &pad,
        b"\n      -    '",
        NEAR_JIS,
        b"C'.\n           COPY BOOK.\n           COPY BK2 REPLACING ==:V:== BY =='",
        NEAR_JIS,
        b"'==.\n       PROCEDURE DIVISION.\n           DISPLAY C.\n           STOP RUN.\n",
    ]);
    let book = concat(&[b"       01 D PIC X(4) VALUE '", KOU_NEC, KOU_IBM, b"'.\n"]);
    vec![("P.cbl", program), ("BOOK.cpy", book), ("BK2.cpy", b"       01 E PIC X(2) VALUE :V:.\n".to_vec())]
}

fn parse_shift_jis(f: &Folder) -> ParseResults {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let config = ParserConfig { preprocessing: true, copybook_paths: vec![f.0.clone()], ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_file(f.0.join("P.cbl")).unwrap();
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    r
}

/// The codes of the characters of each token of the tree whose text has `c`, by its text. A
/// continued literal is one token there, with the ranges of its pieces on their lines.
fn codes_of(r: &ParseResults, c: char) -> Vec<(String, Vec<Vec<u8>>)> {
    r.tree
        .as_ref()
        .map(|t| t.tokens())
        .unwrap_or_default()
        .iter()
        .filter(|t| t.text().contains(c))
        .map(|t| (t.text().to_string(), r.source_bytes.codes_in(t).into_iter().map(|(_, b)| b.to_vec()).collect()))
        .collect()
}

/// Every code is found by the token which has the character: the pieces of the continued literal
/// (leaves of the tree, one on each line) each the code of its line, and so does the token which
/// joins them; the literal of the copybook both codes of 纊; the literal which REPLACING puts into
/// BK2 that of the program, where its text is.
#[test]
fn codes_by_place_through_continuation_copy_and_replacing() {
    let f = Folder::new("sjis", &files());
    let r = parse_shift_jis(&f);
    assert!(r.valid, "{:?}", r.errors);

    let near = codes_of(&r, '\u{2252}');
    let first = near.iter().position(|(text, _)| text.starts_with("'A\u{2252}B")).expect("the first piece");
    assert_eq!(near[first].1, [NEAR_NEC.to_vec()], "{near:?}");
    assert_eq!(near[first + 1], ("\u{2252}C'".to_string(), vec![NEAR_JIS.to_vec()]), "{near:?}");
    let tokens = r.tree.as_ref().unwrap().tokens();
    let at = tokens.iter().position(|t| t.text().starts_with("'A\u{2252}B")).unwrap();
    let next = tokens.iter().position(|t| t.text() == "\u{2252}C'").unwrap();
    let joined = cobaltite_core::data::tokens::join(&[tokens[at].clone(), tokens[next].clone()], &[]);
    let codes: Vec<_> = r.source_bytes.codes_in(&joined).into_iter().map(|(at, b)| (at.linenumber, b.to_vec())).collect();
    assert_eq!(codes, [(5, NEAR_NEC.to_vec()), (6, NEAR_JIS.to_vec())]);
    let replaced: Vec<_> = near.iter().filter(|(text, _)| text == "'\u{2252}'").collect();
    assert!(!replaced.is_empty(), "{near:?}");
    for (_, codes) in replaced {
        assert_eq!(codes, &[NEAR_JIS.to_vec()], "{near:?}");
    }

    let kou = codes_of(&r, '\u{7E8A}');
    assert!(!kou.is_empty(), "{near:?}");
    for (text, codes) in &kou {
        assert_eq!(text, "'\u{7E8A}\u{7E8A}'");
        assert_eq!(codes, &[KOU_NEC.to_vec(), KOU_IBM.to_vec()]);
    }

    // Each file in the encoding it was read in.
    let files: Vec<_> = r.source_bytes.files().map(|(name, codes)| (name.map(|n| n.rsplit(['/', '\\']).next().unwrap_or(n).to_string()), codes.encoding().map(str::to_string))).collect();
    for name in ["P.cbl", "BOOK.cpy", "BK2.cpy"] {
        assert!(files.contains(&(Some(name.to_string()), Some("Shift_JIS".to_string()))), "{files:?}");
    }
}

/// Text which was not read from a file, as from an editor, has no codes: they are not known.
#[test]
fn text_not_read_has_no_codes() {
    let f = Folder::new("text", &files());
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let text = cobaltite_core::util::read_source_file(f.0.join("P.cbl")).unwrap();
    let parser = CobolParser::new(ParserConfig::default()).unwrap();
    let r = parser.parse_text(Some(&f.0.join("P.cbl")), &text);
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert!(r.source_bytes.is_empty() && r.source_bytes.files().next().is_none());
    assert!(codes_of(&r, '\u{2252}').iter().all(|(_, codes)| codes.is_empty()));
}

/// A copybook which begins with the byte order mark of UTF-8 is read in UTF-8 under a program in Shift_JIS: the mark
/// overrides SOURCE-ENCODING for its file (GUID-8D8BB85B of Visual COBOL 11.0, eY4vVVGe4sV0CftO_viVtA of 12.0). Its
/// text is that of its UTF-8, its codes are recorded as UTF-8, and its characters other than ASCII in program text are
/// told (executing refuses them, as for a copybook with an encoding of its own). Bytes of UTF-8 which are no characters
/// of Shift_JIS are no bad bytes then; without the mark they are.
#[test]
fn copybook_with_a_byte_order_mark_is_utf8_guid_8d8bb85b() {
    let program = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY BOOK.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let book = |mark: &[u8]| concat(&[mark, "       01 D PIC X(6) VALUE '漢字'.\n".as_bytes()]);
    let f = Folder::new("bom", &[("P.cbl", program.to_vec()), ("BOOK.cpy", book(b"\xEF\xBB\xBF"))]);
    let r = parse_shift_jis(&f);
    assert!(r.valid, "{:?}", r.errors);
    let texts: Vec<String> = r.tree.as_ref().unwrap().tokens().iter().map(|t| t.text().to_string()).collect();
    assert!(texts.iter().any(|t| t == "'漢字'"), "{texts:?}");
    let files: Vec<_> = r.source_bytes.files().map(|(name, codes)| (name.map(|n| n.rsplit(['/', '\\']).next().unwrap_or(n).to_string()), codes.encoding().map(str::to_string))).collect();
    assert!(files.contains(&(Some("BOOK.cpy".to_string()), Some("UTF-8".to_string()))), "{files:?}");
    assert!(files.contains(&(Some("P.cbl".to_string()), Some("Shift_JIS".to_string()))), "{files:?}");
    let said: Vec<String> = r.warnings.iter().map(|w| w.to_string()).collect();
    assert!(!said.iter().any(|w| w.contains("are no character of")), "{said:?}");
    let own: Vec<_> = said.iter().filter(|w| w.contains("characters other than ASCII in a file which is read in UTF-8, by its byte order mark, while the program is read in Shift_JIS")).collect();
    assert_eq!(own.len(), 1, "{said:?}");
    // Without the mark the copybook is read in Shift_JIS, where its UTF-8 has bytes which are no characters: also on
    // this thread, which read it with the mark before (as a language server reads a copybook again after an edit).
    std::fs::write(f.0.join("BOOK.cpy"), book(b"")).unwrap();
    let r = parse_shift_jis(&f);
    let said: Vec<String> = r.warnings.iter().map(|w| w.to_string()).collect();
    assert!(said.iter().any(|w| w.contains("are no character of Shift_JIS")), "{said:?}");
    assert!(!said.iter().any(|w| w.contains("byte order mark")), "{said:?}");
}

/// Bytes of a copybook with the byte order mark of UTF-8 which are no character of UTF-8 are told as such, not as
/// bytes of the encoding of the program (GUID-8D8BB85B).
#[test]
fn bad_bytes_of_a_copybook_with_a_byte_order_mark_guid_8d8bb85b() {
    let program = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY BOOK.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let f = Folder::new("bom-bad", &[("P.cbl", program.to_vec()), ("BOOK.cpy", b"\xEF\xBB\xBF       01 D PIC X(2) VALUE '\xFF'.\n".to_vec())]);
    let r = parse_shift_jis(&f);
    let said: Vec<String> = r.warnings.iter().map(|w| w.to_string()).collect();
    assert!(said.iter().any(|w| w.contains("bytes X'FF' are no character of UTF-8")), "{said:?}");
}

/// A program file with the byte order mark of UTF-8 under sources in Shift_JIS is a program in UTF-8 (GUID-8D8BB85B):
/// its codes are UTF-8, while its copybook without the mark is read in Shift_JIS, the encoding of the sources, with the
/// codes of Shift_JIS, and told as a file of another encoding than the program for its literal.
#[test]
fn program_with_a_byte_order_mark_is_utf8_guid_8d8bb85b() {
    let program = concat(&[b"\xEF\xBB\xBF", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X(6) VALUE '漢字'.\n           COPY BOOK.\n       PROCEDURE DIVISION.\n           STOP RUN.\n".as_bytes()]);
    let book = concat(&[b"       01 D PIC X(4) VALUE '", KOU_NEC, KOU_IBM, b"'.\n"]);
    let f = Folder::new("bom-program", &[("P.cbl", program), ("BOOK.cpy", book)]);
    let r = parse_shift_jis(&f);
    assert!(r.valid, "{:?}", r.errors);
    let texts: Vec<String> = r.tree.as_ref().unwrap().tokens().iter().map(|t| t.text().to_string()).collect();
    assert!(texts.iter().any(|t| t == "'漢字'") && texts.iter().any(|t| t == "'\u{7E8A}\u{7E8A}'"), "{texts:?}");
    let files: Vec<_> = r.source_bytes.files().map(|(name, codes)| (name.map(|n| n.rsplit(['/', '\\']).next().unwrap_or(n).to_string()), codes.encoding().map(str::to_string))).collect();
    assert!(files.contains(&(Some("P.cbl".to_string()), Some("UTF-8".to_string()))), "{files:?}");
    assert!(files.contains(&(Some("BOOK.cpy".to_string()), Some("Shift_JIS".to_string()))), "{files:?}");
    let kou = codes_of(&r, '\u{7E8A}');
    assert_eq!(kou.first().map(|(_, c)| c.clone()), Some(vec![KOU_NEC.to_vec(), KOU_IBM.to_vec()]), "{kou:?}");
    let said: Vec<String> = r.warnings.iter().map(|w| w.to_string()).collect();
    assert!(!said.iter().any(|w| w.contains("are no character of")), "{said:?}");
    let sources = "characters other than ASCII in a copybook which is read in Shift_JIS, the encoding of the sources, as it has no byte order mark, while the program is read in UTF-8";
    assert_eq!(said.iter().filter(|w| w.contains(sources)).count(), 1, "{said:?}");
    // The program file itself is no file of another encoding.
    assert!(!said.iter().any(|w| w.contains("P.cbl") && w.contains("not supported when executing")), "{said:?}");
}
