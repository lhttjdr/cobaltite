//! Literals with characters which the encoding of the source has more than one code for keep the
//! code which the source has (T0273, T0276). In Shift_JIS (CP932) ≒ is X'8790' (NEC row 13) and
//! X'81E0' (JIS X 0208), 纊 X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension):
//! decoding makes one character of Unicode of each pair, and encoding it back gives one of them.
//! For Micro Focus the two codes are two characters: DBCS characters are compared by their bytes
//! (HRLHLHDBCS0ZU902, HRLHLHDBCS01S007), and a literal is not converted while RUNTIME-ENCODING is
//! the encoding of the source (SOURCE-ENCODING GUID-8D8BB85B, RUNTIME-ENCODING GUID-12D27CD2). So
//! the reader records the code of each such character by its place
//! (`cobaltite_parser::ParseResults::source_bytes`), the model hands them over
//! (`cobaltite_semantics::Options::source_bytes`), and the lowering takes each literal's own.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options};

const NEAR_NEC: &[u8] = b"\x87\x90";
const NEAR_JIS: &[u8] = b"\x81\xE0";
const KOU_NEC: &[u8] = b"\xED\x40";
const KOU_IBM: &[u8] = b"\xFA\x5C";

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

/// `P.cbl` of `folder` read in Shift_JIS, with its copybooks there, and lowered as `cobaltite run
/// --encoding Shift_JIS` does, with the codes the reader recorded; or its text, as an editor gives
/// it, with none.
fn lowered(folder: &Path, dialect: Dialect, format: SourceFormat, as_text: bool) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let config = ParserConfig { format, preprocessing: true, copybook_paths: vec![folder.to_path_buf()], ..Default::default() };
    let parser = CobolParser::new(config).unwrap();
    let file = folder.join("P.cbl");
    let results = match as_text {
        false => parser.parse_file(&file).unwrap(),
        true => parser.parse_text(Some(&file), &cobaltite_core::util::read_source_file(&file).unwrap()),
    };
    assert!(results.valid, "{:?}", results.errors);
    // Lines end with x"0A" on UNIX (BKFHFHORGSS005).
    let mut rules = (*cobaltite_semantics::Rules::of(dialect)).clone();
    rules.platform = Some(cobaltite_rules::Platform::Unix);
    let options = Options { rules: Arc::new(rules), source_bytes: Arc::new(results.source_bytes.clone()), ..Options::of(dialect) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    lowered
}

/// The bytes which the program shows.
#[track_caller]
fn shown(folder: &Path, format: SourceFormat) -> Vec<u8> {
    let programs = lowered(folder, Dialect::MicroFocus, format, false).unwrap();
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => panic!("{text}"),
        other => other.map(|_| ()).unwrap(),
    }
    out
}

/// A program in free format which shows and writes literals with both codes of ≒ and of 纊: VALUE
/// (also both codes in one literal, two characters), DISPLAY, MOVE and ALL, 88 values and a
/// comparison, a 78 constant, and WRITE to a LINE SEQUENTIAL file named `file`.
fn program(file: &Path) -> Vec<u8> {
    let parts: Vec<&[u8]> = vec![
        b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"",
        file.to_str().unwrap().as_bytes(),
        b"\" ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n78 K VALUE '",
        NEAR_JIS,
        b"'.\n01 V PIC X(4) VALUE '",
        NEAR_NEC,
        NEAR_JIS,
        b"'.\n01 W PIC X(2).\n    88 IS-NEC VALUE '",
        NEAR_NEC,
        b"'.\n    88 IS-JIS VALUE '",
        NEAR_JIS,
        b"'.\n01 A PIC X(4).\n01 G PIC X(4) VALUE '",
        KOU_NEC,
        KOU_IBM,
        b"'.\nPROCEDURE DIVISION.\n    DISPLAY V\n    DISPLAY '",
        NEAR_JIS,
        b"'\n    MOVE '",
        NEAR_NEC,
        b"' TO W\n    IF IS-NEC DISPLAY 'NEC' END-IF\n    IF IS-JIS DISPLAY 'JIS' END-IF\n    IF W = '",
        NEAR_JIS,
        b"' DISPLAY 'SAME' ELSE DISPLAY 'DIFFERENT' END-IF\n    MOVE ALL '",
        NEAR_JIS,
        b"' TO A\n    DISPLAY A\n    DISPLAY K\n    DISPLAY G\n    OPEN OUTPUT F\n    WRITE R FROM '",
        NEAR_NEC,
        KOU_IBM,
        KOU_NEC,
        b"'\n    CLOSE F\n    STOP RUN.\n",
    ];
    parts.concat()
}

fn cat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

fn lines(lines: &[&[&[u8]]]) -> Vec<u8> {
    lines.iter().flat_map(|l| l.concat().into_iter().chain([b'\n'])).collect()
}

/// SOURCE-ENCODING GUID-8D8BB85B, HRLHLHDBCS0ZU902: each literal has the bytes of the source; ≒ of
/// NEC and ≒ of JIS X 0208 are two characters, in VALUE, MOVE, ALL, DISPLAY, WRITE, 88 values and
/// comparisons, and so are the two codes of 纊.
#[test]
fn literals_keep_the_codes_of_the_source_guid_8d8bb85b_hrlhlhdbcs0zu902() {
    let f = Folder::new("free", &[]);
    let written = f.0.join("OUT.TXT");
    std::fs::write(f.0.join("P.cbl"), program(&written)).unwrap();
    let expected = lines(&[
        &[NEAR_NEC, NEAR_JIS],
        &[NEAR_JIS],
        &[b"NEC".as_slice()],
        &[b"DIFFERENT".as_slice()],
        &[NEAR_JIS, NEAR_JIS],
        &[NEAR_JIS],
        &[KOU_NEC, KOU_IBM],
    ]);
    assert_eq!(shown(&f.0, SourceFormat::FREE), expected);
    let file = std::fs::read(&written).unwrap();
    let record = [NEAR_NEC, KOU_IBM, KOU_NEC].concat();
    assert!(file.starts_with(&record) && &file[record.len()..] == b"\n", "{file:02X?}");
}

/// A program in fixed format: C has a literal continued from column 72 of its line, with ≒ of NEC
/// on the first line and ≒ of JIS X 0208 on the next; BOOK has 纊 in both codes; BK2 gets a literal
/// of ≒ of JIS X 0208 from the REPLACING of the program (as `crates/cobaltite-parser/tests/source_bytes.rs`).
fn fixed() -> Vec<(&'static str, Vec<u8>)> {
    let first = cat(&[b"       01 C PIC X(50) VALUE 'A", NEAR_NEC]);
    let pad = vec![b'B'; 72 - 31];
    let program = cat(&[
        b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n",
        &first,
        &pad,
        b"\n      -    '",
        NEAR_JIS,
        b"C'.\n           COPY BOOK.\n           COPY BK2 REPLACING ==:V:== BY =='",
        NEAR_JIS,
        b"'==.\n       PROCEDURE DIVISION.\n           DISPLAY C.\n           DISPLAY D.\n           DISPLAY E.\n           STOP RUN.\n",
    ]);
    let book = cat(&[b"       01 D PIC X(4) VALUE '", KOU_NEC, KOU_IBM, b"'.\n"]);
    vec![("P.cbl", program), ("BOOK.cpy", book), ("BK2.cpy", b"       01 E PIC X(2) VALUE :V:.\n".to_vec())]
}

/// GUID-8D8BB85B, HRLHLHDBCS0ZU902: the codes hold through a continued literal (each piece its
/// own), a copybook, and a literal which COPY REPLACING puts into a copybook (that of the program).
#[test]
fn codes_through_continuation_copy_and_replacing_guid_8d8bb85b() {
    let f = Folder::new("fixed", &fixed());
    let c = cat(&[b"A", NEAR_NEC, &[b'B'; 40], NEAR_JIS, b"C", b"    "]);
    assert_eq!(shown(&f.0, SourceFormat::FIXED), lines(&[&[&c[..]], &[KOU_NEC, KOU_IBM], &[NEAR_JIS]]));
}

/// Text which was not read from a file, as an editor gives it, has no codes: a literal with such a
/// character is refused, as which code the source has is not known, and nothing runs.
#[test]
fn without_the_codes_of_the_source_refused_guid_8d8bb85b() {
    let f = Folder::new("text", &fixed());
    let errors = lowered(&f.0, Dialect::MicroFocus, SourceFormat::FIXED, true).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: the character \u{2252} (U+2252) in a literal") && e.contains("not read from a file in Shift_JIS")), "{errors:?}");
}

/// HRLHLHCLANU014F003: the value of a national literal at run time "results from converting the
/// compile-time value ... to its runtime equivalent", by a table no page names, so whether the two
/// codes of ≒ become one character or two is not known (T0281): refused, also where the code is known.
#[test]
fn national_literals_with_two_code_characters_refused_hrlhlhclanu014f003() {
    let program = cat(&[
        b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC N(2) USAGE NATIONAL.\n       PROCEDURE DIVISION.\n           MOVE N'",
        NEAR_NEC,
        b"' TO N.\n           GOBACK.\n",
    ]);
    let f = Folder::new("national", &[("P.cbl", program)]);
    let errors = lowered(&f.0, Dialect::Ibm, SourceFormat::FIXED, false).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the national literal") && e.contains("(U+2252)") && e.contains("HRLHLHCLANU014F003")), "{errors:?}");
}

/// HRLHLHDBCS0ZU902: where the node of a literal has a character in more places than the literal,
/// with different codes, which of them the literal has is not known: refused, naming both. Here the
/// literal of a 78 constant whose name has 纊 of NEC (X'ED40'), and the literal 纊 of IBM (X'FA5C').
#[test]
fn two_codes_of_one_character_in_one_node_refused_hrlhlhdbcs0zu902() {
    let program = cat(&[
        b"$SET DBCS\"3\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n78 ",
        KOU_NEC,
        b"\x96\xBC VALUE '",
        KOU_IBM,
        b"'.\nPROCEDURE DIVISION.\n    DISPLAY ",
        KOU_NEC,
        b"\x96\xBC\n    STOP RUN.\n",
    ]);
    let f = Folder::new("one-node", &[("P.cbl", program)]);
    let errors = lowered(&f.0, Dialect::MicroFocus, SourceFormat::FREE, false).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("(U+7E8A) in a literal, which the source has here as X'ED40' and X'FA5C'")), "{errors:?}");
}
