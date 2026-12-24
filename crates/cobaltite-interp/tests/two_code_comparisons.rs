//! Two codes of one character are two characters (T0281, docs/evidence/micro-focus.md "two-code-characters"):
//! in Shift_JIS (CP932) ≒ is X'8790' (NEC row 13) and X'81E0' (JIS X 0208), 纊 X'ED40'
//! (NEC-selected IBM extension) and X'FA5C' (IBM extension). Decoding makes one character of Unicode
//! of each pair; the reader keeps the code of the source (T0275), literals take it (T0276,
//! `two_code_literals.rs`, which also has the refusal of national literals with such characters,
//! `national_literals_with_two_code_characters_refused_hrlhlhclanu014f003`), and here names and
//! the comparisons of literals tell the two codes apart.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Model, Options};

const NEAR_NEC: &[u8] = b"\x87\x90";
const NEAR_JIS: &[u8] = b"\x81\xE0";
const KOU_NEC: &[u8] = b"\xED\x40";
const KOU_IBM: &[u8] = b"\xFA\x5C";
/// 名 in Shift_JIS.
const NA: &[u8] = b"\x96\xBC";

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, program: Vec<u8>) -> Folder {
        let dir = std::env::temp_dir().join(format!("cobaltite-two-code-comparisons-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("P.cbl"), program).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The model of `P.cbl` of `folder`, read in Shift_JIS as `cobaltite run --encoding Shift_JIS`
/// does, with the codes the reader recorded; Micro Focus, free format.
fn model(folder: &Path) -> Model {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let config = ParserConfig { format: SourceFormat::FREE, preprocessing: true, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_file(folder.join("P.cbl")).unwrap();
    assert!(results.valid, "{:?}", results.errors);
    let dialect = Dialect::MicroFocus;
    let mut rules = (*cobaltite_semantics::Rules::of(dialect)).clone();
    // Lines end with x"0A" on UNIX (BKFHFHORGSS005).
    rules.platform = Some(cobaltite_rules::Platform::Unix);
    let options = Options { rules: Arc::new(rules), source_bytes: Arc::new(results.source_bytes.clone()), ..Options::of(dialect) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    model
}

/// What the program shows, one line for each DISPLAY.
#[track_caller]
fn shown(program: Vec<u8>, name: &str) -> Vec<Vec<u8>> {
    let f = Folder::new(name, program);
    let model = model(&f.0);
    // The code page of DBCS characters is that of the encoding of the source.
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false });
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let programs = programs.unwrap_or_else(|e| panic!("{:?}", e.into_iter().map(|e| e.text).collect::<Vec<_>>()));
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => panic!("{text}"),
        other => other.map(|_| ()).unwrap(),
    }
    out.split(|&b| b == b'\n').filter(|l| !l.is_empty()).map(<[u8]>::to_vec).collect()
}

fn program(lines: &[&[&[u8]]]) -> Vec<u8> {
    lines.iter().flat_map(|l| l.concat().into_iter().chain([b'\n'])).collect()
}

/// HRLHLHDBCS01S007 of Visual COBOL ("Where a character exists in both the DBCS and SBCS character
/// sets, its DBCS and SBCS representations will not be regarded as equivalent"): names are their
/// representations, so 纊名 with 纊 of NEC and 纊名 with 纊 of IBM are two data-names and two
/// paragraph-names, each found by the name written alike; a name written in a code no definition
/// has is not defined.
#[test]
fn names_two_codes_are_two_names_hrlhlhdbcs01s007() {
    let p = program(&[
        &[b"$SET DBCS\"3\"".as_slice()],
        &[b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.".as_slice()],
        &[b"01 ", KOU_NEC, NA, b" PIC X(3) VALUE 'NEC'."],
        &[b"01 ", KOU_IBM, NA, b" PIC X(3) VALUE 'IBM'."],
        &[b"PROCEDURE DIVISION."],
        &[b"    DISPLAY ", KOU_IBM, NA],
        &[b"    DISPLAY ", KOU_NEC, NA],
        &[b"    PERFORM ", KOU_IBM, NA, NA],
        &[b"    PERFORM ", KOU_NEC, NA, NA],
        &[b"    STOP RUN."],
        &[KOU_NEC, NA, NA, b"."],
        &[b"    DISPLAY 'P-NEC'."],
        &[KOU_IBM, NA, NA, b"."],
        &[b"    DISPLAY 'P-IBM'."],
    ]);
    let lines = shown(p, "names");
    assert_eq!(lines, [b"IBM".to_vec(), b"NEC".to_vec(), b"P-IBM".to_vec(), b"P-NEC".to_vec()], "{lines:?}");

    // Only the NEC code is defined: the IBM one is not, and the message says why.
    let p = program(&[
        &[b"$SET DBCS\"3\"".as_slice()],
        &[b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.".as_slice()],
        &[b"01 ", KOU_NEC, NA, b" PIC X(3) VALUE 'NEC'."],
        &[b"PROCEDURE DIVISION."],
        &[b"    DISPLAY ", KOU_IBM, NA],
        &[b"    PERFORM ", KOU_IBM, NA, NA],
        &[b"    STOP RUN."],
        &[KOU_NEC, NA, NA, b"."],
        &[b"    DISPLAY 'P-NEC'."],
    ]);
    let f = Folder::new("undefined", p);
    let m = model(&f.0);
    let texts: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
    let other = |what: &str| texts.iter().any(|t| t.starts_with(what) && t.contains("in other codes") && t.contains("HRLHLHDBCS01S007"));
    assert!(other("\u{7E8A}\u{540D} is not defined"), "{texts:?}");
    assert!(other("the section or paragraph \u{7E8A}\u{540D}\u{540D} is not defined"), "{texts:?}");
}

/// HRLHLHDBCS0ZU902 of Visual COBOL: DBCS characters are compared "based on the numeric values of
/// the bit patterns ... as if they were binary numbers", with no conversion: G"≒" of NEC (X'8790')
/// is not G"≒" of JIS X 0208 (X'81E0'), in a relation condition, 88 VALUE THRU and EVALUATE, and
/// it is the greater.
#[test]
fn dbcs_literals_two_codes_unequal_hrlhlhdbcs0zu902() {
    let p = program(&[
        &[b"$SET DBCS\"3\"".as_slice()],
        &[b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.".as_slice()],
        &[b"01 D PIC G(1).".as_slice()],
        &[b"    88 IS-JIS VALUE G\"", NEAR_JIS, b"\" THRU G\"", NEAR_JIS, b"\"."],
        &[b"    88 IS-NEC VALUE G\"", NEAR_NEC, b"\" THRU G\"", NEAR_NEC, b"\"."],
        &[b"PROCEDURE DIVISION."],
        &[b"    MOVE G\"", NEAR_NEC, b"\" TO D"],
        &[b"    IF D = G\"", NEAR_JIS, b"\" DISPLAY 'SAME' ELSE DISPLAY 'DIFFERENT' END-IF"],
        &[b"    IF D > G\"", NEAR_JIS, b"\" DISPLAY 'GREATER' ELSE DISPLAY 'NOT GREATER' END-IF"],
        &[b"    IF IS-JIS DISPLAY 'JIS' END-IF"],
        &[b"    IF IS-NEC DISPLAY 'NEC' END-IF"],
        &[b"    EVALUATE D WHEN G\"", NEAR_JIS, b"\" DISPLAY 'W-JIS' WHEN G\"", NEAR_NEC, b"\" DISPLAY 'W-NEC' END-EVALUATE"],
        &[b"    STOP RUN."],
    ]);
    let lines = shown(p, "dbcs");
    let expected: Vec<Vec<u8>> = ["DIFFERENT", "GREATER", "NEC", "W-NEC"].iter().map(|s| s.as_bytes().to_vec()).collect();
    assert_eq!(lines, expected, "{lines:?}");
}

/// HRLHLHPDF60C of Visual COBOL: alphanumeric operands are compared by the collating sequence, the
/// native one without PROGRAM COLLATING SEQUENCE, byte by byte: '纊' of NEC (X'ED40') is not '纊'
/// of IBM (X'FA5C'), in VALUE THRU of 88 and EVALUATE, and is the smaller.
#[test]
fn alphanumeric_literals_two_codes_unequal_hrlhlhpdf60c() {
    let p = program(&[
        &[b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.".as_slice()],
        &[b"01 W PIC X(2).".as_slice()],
        &[b"    88 IS-IBM VALUE '", KOU_IBM, b"' THRU '", KOU_IBM, b"'."],
        &[b"    88 IS-NEC VALUE '", KOU_NEC, b"' THRU '", KOU_NEC, b"'."],
        &[b"PROCEDURE DIVISION."],
        &[b"    MOVE '", KOU_NEC, b"' TO W"],
        &[b"    IF W = '", KOU_IBM, b"' DISPLAY 'SAME' ELSE DISPLAY 'DIFFERENT' END-IF"],
        &[b"    IF W < '", KOU_IBM, b"' DISPLAY 'LESS' ELSE DISPLAY 'NOT LESS' END-IF"],
        &[b"    IF IS-IBM DISPLAY 'IBM' END-IF"],
        &[b"    IF IS-NEC DISPLAY 'NEC' END-IF"],
        &[b"    EVALUATE W WHEN '", KOU_IBM, b"' DISPLAY 'W-IBM' WHEN '", KOU_NEC, b"' DISPLAY 'W-NEC' END-EVALUATE"],
        &[b"    STOP RUN."],
    ]);
    let lines = shown(p, "alphanumeric");
    let expected: Vec<Vec<u8>> = ["DIFFERENT", "LESS", "NEC", "W-NEC"].iter().map(|s| s.as_bytes().to_vec()).collect();
    assert_eq!(lines, expected, "{lines:?}");
}

/// HRLHLHDBCS01S007: a qualifier is a name too, so ITEM OF 纊名 (纊 of IBM) is the ITEM of the group
/// written with 纊 of IBM, not of that with 纊 of NEC; with no group written so, it is not defined.
#[test]
fn qualifiers_two_codes_are_two_names_hrlhlhdbcs01s007() {
    let p = program(&[
        &[b"$SET DBCS\"3\"".as_slice()],
        &[b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.".as_slice()],
        &[b"01 ", KOU_NEC, NA, b"."],
        &[b"    05 ITEM PIC X(3) VALUE 'NEC'."],
        &[b"01 ", KOU_IBM, NA, b"."],
        &[b"    05 ITEM PIC X(3) VALUE 'IBM'."],
        &[b"PROCEDURE DIVISION."],
        &[b"    DISPLAY ITEM OF ", KOU_IBM, NA],
        &[b"    DISPLAY ITEM OF ", KOU_NEC, NA],
        &[b"    STOP RUN."],
    ]);
    let lines = shown(p, "qualifiers");
    assert_eq!(lines, [b"IBM".to_vec(), b"NEC".to_vec()], "{lines:?}");

    let p = program(&[
        &[b"$SET DBCS\"3\"".as_slice()],
        &[b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.".as_slice()],
        &[b"01 ", KOU_NEC, NA, b"."],
        &[b"    05 ITEM PIC X(3) VALUE 'NEC'."],
        &[b"PROCEDURE DIVISION."],
        &[b"    DISPLAY ITEM OF ", KOU_IBM, NA],
        &[b"    STOP RUN."],
    ]);
    let f = Folder::new("qualifier-undefined", p);
    let m = model(&f.0);
    let texts: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
    assert!(texts.iter().any(|t| t.starts_with("ITEM OF \u{7E8A}\u{540D} is not defined") && t.contains("in other codes")), "{texts:?}");
}
