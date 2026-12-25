//! Two codes of one character are two characters (T0281, docs/evidence/micro-focus.md "two-code-characters"):
//! in Shift_JIS (CP932) 纊 is X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension), ≒
//! X'8790' (NEC row 13) and X'81E0' (JIS X 0208); decoding makes one character of Unicode of each
//! pair, but COPY REPLACING and REPLACE match text "character for character", and Micro Focus does
//! not take two representations of a character for the same (HRLHLHDBCS01S007). So text-words
//! which have such a character in different codes do not match, by the codes the reader kept
//! (`ParseResults::source_bytes`, T0275).

use std::path::PathBuf;

use cobaltite_parser::{CobolParser, ParseResults, ParserConfig};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, Vec<u8>)]) -> Folder {
        let dir = std::env::temp_dir().join(format!("cobaltite-two-codes-{name}-{}", std::process::id()));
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
const KOU: char = '\u{7E8A}';

fn program(lines: &[&[u8]]) -> Vec<u8> {
    let mut text = b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n".to_vec();
    for line in lines {
        text.extend_from_slice(line);
        text.push(b'\n');
    }
    text.extend_from_slice(b"       PROCEDURE DIVISION.\n           STOP RUN.\n");
    text
}

fn parse_shift_jis(f: &Folder) -> ParseResults {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let config = ParserConfig { preprocessing: true, copybook_paths: vec![f.0.clone()], ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_file(f.0.join("P.cbl")).unwrap();
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert!(r.valid, "{:?}", r.errors);
    r
}

/// The names of the entries of level 01 and their VALUE literals, as the tree has them (not the
/// words of the COPY and REPLACE statements).
fn words(r: &ParseResults) -> Vec<String> {
    let tokens = r.tree.as_ref().map(|t| t.tokens()).unwrap_or_default();
    let texts: Vec<String> = tokens.iter().map(|t| t.text().trim().to_string()).filter(|t| !t.is_empty()).collect();
    texts.windows(2).filter(|w| w[0] == "01" || w[0] == "VALUE").map(|w| w[1].clone()).collect()
}

/// COPY REPLACING (HRLHLHCOMP02 of Visual COBOL 11.0): `A纊B` of the copybook in the NEC code is
/// replaced by pseudo-text of `A纊B` in the same code, not by one in the IBM code; LEADING of `A纊`
/// as well; a literal with ≒ only in the same code.
#[test]
fn replacing_two_codes_do_not_match_hrlhlhcomp02() {
    let book = [b"       01 A".as_slice(), KOU_NEC, b"B PIC X.\n       01 F PIC X(2) VALUE '", NEAR_NEC, b"'.\n"].concat();
    let copy = |kou: &[u8], near: &[u8]| [b"           COPY BOOK REPLACING ==A".as_slice(), kou, b"B== BY ==CX== =='", near, b"'== BY =='X'==."].concat();
    let leading = |kou: &[u8]| [b"           COPY BOOK REPLACING LEADING ==A".as_slice(), kou, b"== BY ==LQ==."].concat();

    for (kou, near, same) in [(KOU_NEC, NEAR_NEC, true), (KOU_IBM, NEAR_JIS, false)] {
        let p = program(&[&copy(kou, near), &leading(kou)]);
        let f = Folder::new(if same { "same" } else { "other" }, &[("P.cbl", p), ("BOOK.cpy", book.clone())]);
        let w = words(&parse_shift_jis(&f));
        let original = format!("A{KOU}B");
        if same {
            assert!(w.contains(&"CX".to_string()) && w.contains(&"'X'".to_string()), "{w:?}");
            assert!(w.contains(&"LQB".to_string()), "{w:?}");
            assert!(!w.contains(&original), "{w:?}");
        } else {
            assert!(!w.contains(&"CX".to_string()) && !w.contains(&"'X'".to_string()), "{w:?}");
            assert!(!w.contains(&"LQB".to_string()), "{w:?}");
            assert_eq!(w.iter().filter(|t| **t == original).count(), 2, "{w:?}");
            assert_eq!(w.iter().filter(|t| **t == "'\u{2252}'").count(), 2, "{w:?}");
        }
    }
}

/// REPLACE (HRLHLHCOMP03 of Visual COBOL 11.0): `A纊B` in the NEC code replaces only the name in
/// that code, and TRAILING `纊D` only the end in that code.
#[test]
fn replace_two_codes_do_not_match_hrlhlhcomp03() {
    let p = program(&[
        &[b"       REPLACE ==A".as_slice(), KOU_NEC, b"B== BY ==CX== TRAILING ==", KOU_NEC, b"D== BY ==TD==."].concat(),
        &[b"       01 A".as_slice(), KOU_NEC, b"B PIC X."].concat(),
        &[b"       01 A".as_slice(), KOU_IBM, b"B PIC X."].concat(),
        &[b"       01 E".as_slice(), KOU_NEC, b"D PIC X."].concat(),
        &[b"       01 G".as_slice(), KOU_IBM, b"D PIC X."].concat(),
    ]);
    let f = Folder::new("replace", &[("P.cbl", p)]);
    let w = words(&parse_shift_jis(&f));
    assert!(w.contains(&"CX".to_string()), "{w:?}");
    assert_eq!(w.iter().filter(|t| **t == format!("A{KOU}B")).count(), 1, "{w:?}");
    assert!(w.contains(&"ETD".to_string()), "{w:?}");
    assert!(w.contains(&format!("G{KOU}D")), "{w:?}");
}

/// Text which is not read from a file, as from an editor, has the one character of Unicode: it is
/// compared as text (HRLHLHCOMP03).
#[test]
fn text_not_read_matches_as_text_hrlhlhcomp03() {
    let text = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       REPLACE ==A{KOU}B== BY ==CX==.\n       01 A{KOU}B PIC X.\n       PROCEDURE DIVISION.\n           STOP RUN.\n"
    );
    let config = ParserConfig { preprocessing: true, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_text(None, &text);
    assert!(r.valid, "{:?}", r.errors);
    assert!(words(&r).contains(&"CX".to_string()), "{:?}", words(&r));
}
