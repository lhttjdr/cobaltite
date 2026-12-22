//! Names which literals give, of entry points (ENTRY, HRLHLHPDF902), EXTERNAL data, methods
//! (METHOD-ID, HRLHLHOOXT07) and the files of classes (CLASS-CONTROL, "OO Programming with Object
//! COBOL" 11.2), in a source read in Shift_JIS or EUC-JP. A literal has the bytes of its characters
//! in the encoding of the source, so the name is those bytes read in it: the same characters as
//! the program names, which the source has as text. Bytes which are no character of the encoding
//! are refused when the program is compiled, naming them, instead of becoming U+FFFD and another
//! name. The encoding is in `Program::source_encoding` for the back ends.

use cobaltite_ir::{Program, Unit};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

/// Lowered with the source read in `encoding`, as `cobaltite run --encoding` has it.
fn lowered(source: &str, dialect: Dialect, format: SourceFormat, encoding: Option<&str>) -> Result<Vec<Program>, Vec<String>> {
    cobaltite_core::util::set_thread_source_encoding(encoding).unwrap();
    let parser = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Rules::of(dialect), ..Options::of(dialect) });
    let utf8 = encoding.is_none();
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    lowered
}

#[track_caller]
fn refused(source: &str, dialect: Dialect, encoding: &str, expected: &[&str]) {
    let errors = lowered(source, dialect, SourceFormat::FREE, Some(encoding)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| expected.iter().all(|x| e.contains(x))), "{expected:?}: {errors:?}");
}

fn with_entry(name: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    GOBACK.\nENTRY {name}.\n    GOBACK.\nEND PROGRAM P.\n")
}

/// HRLHLHPDF902: a CALL of the name of literal-1 goes on after ENTRY; that name is the characters of
/// the literal in Shift_JIS or EUC-JP, as written, and the encoding is that of the program.
#[test]
fn entry_names_in_shift_jis_and_euc_jp_hrlhlhpdf902() {
    for encoding in ["Shift_JIS", "EUC-JP"] {
        let programs = lowered(&with_entry("\"日本語\""), Dialect::MicroFocus, SourceFormat::FREE, Some(encoding)).unwrap();
        assert_eq!(programs[0].entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["日本語"], "{encoding}");
        assert_eq!(programs[0].source_encoding.as_deref(), Some(encoding));
        assert_eq!(programs[0].name_of_bytes(&cobaltite_core::util::encode_with("日本語", Some(encoding)).unwrap()).unwrap(), "日本語");
    }
    // UTF-8 is None.
    let programs = lowered(&with_entry("\"日本語\""), Dialect::MicroFocus, SourceFormat::FREE, None).unwrap();
    assert_eq!((programs[0].entries[0].name.as_str(), programs[0].source_encoding.as_deref()), ("日本語", None));
}

/// HRPGRHPROG03: the names of entry points are cut to 127 bytes; they are counted in the encoding of
/// the source, where a character of Japanese has 2 bytes in Shift_JIS and 3 in UTF-8.
#[test]
fn entry_names_are_counted_in_bytes_of_the_source_hrpgrhprog03() {
    let name = format!("\"{}\"", "名".repeat(60));
    assert!(lowered(&with_entry(&name), Dialect::MicroFocus, SourceFormat::FREE, Some("Shift_JIS")).is_ok());
    let errors = lowered(&with_entry(&name), Dialect::MicroFocus, SourceFormat::FREE, None).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("a name of more than 127 bytes")), "{errors:?}");
}

/// Bytes of a hexadecimal literal which are no character of Shift_JIS are refused as the name of
/// an entry point (HRLHLHPDF902) and of EXTERNAL data, with the bytes and the encoding.
#[test]
fn names_with_bytes_of_no_character_are_refused_hrlhlhpdf902() {
    refused(&with_entry("X\"81FD\""), Dialect::MicroFocus, "Shift_JIS", &["ENTRY X\"81FD\"", "X'81FD'", "Shift_JIS"]);
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4) EXTERNAL AS X\"8EFF\".\nPROCEDURE DIVISION.\n    GOBACK.\n";
    refused(source, Dialect::GnuCobol, "EUC-JP", &["EXTERNAL", "X'8EFF'", "EUC-JP"]);
}

/// EXTERNAL AS of GnuCOBOL: the name which the record is shared by is the characters of the literal.
#[test]
fn external_names_in_shift_jis() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4) EXTERNAL AS \"共有領域\".\nPROCEDURE DIVISION.\n    MOVE \"A\" TO R\n    GOBACK.\n";
    let programs = lowered(source, Dialect::GnuCobol, SourceFormat::FREE, Some("Shift_JIS")).unwrap();
    assert_eq!(programs[0].externals.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["共有領域"]);
}

/// [MF] METHOD-ID with a literal (HRLHLHOOXT07) and the file of a class in CLASS-CONTROL ("OO
/// Programming with Object COBOL" 11.2) in Shift_JIS: their characters.
#[test]
fn method_and_class_names_in_shift_jis_hrlhlhooxt07() {
    let method = |name: &str| format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let source = format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"口座\"\n    Base IS CLASS \"base\".\n\
         WORKING-STORAGE SECTION.\n01 Calls PIC 9(4) VALUE 0.\nCLASS-OBJECT.\nOBJECT-STORAGE SECTION.\n01 Made PIC 9(4) VALUE 0.\n{}END CLASS-OBJECT.\n\
         OBJECT.\nOBJECT-STORAGE SECTION.\n01 Balance PIC 9(4) VALUE 0.\n{}END OBJECT.\nEND CLASS Account.\n",
        method("作成"),
        method("入金")
    );
    let programs = lowered(&source, Dialect::MicroFocus, SourceFormat::FREE, Some("Shift_JIS")).unwrap();
    let class = programs.iter().find_map(|p| match &p.unit {
        Unit::Class { name, .. } => Some(name.as_str()),
        _ => None,
    });
    assert_eq!(class, Some("口座"));
    let mut methods = programs.iter().filter_map(|p| match &p.unit {
        Unit::Method(m) => Some(m.name.as_str()),
        _ => None,
    });
    assert_eq!((methods.next(), methods.next()), (Some("作成"), Some("入金")));
    refused(&source.replace("\"口座\"", "X\"82FF\""), Dialect::MicroFocus, "Shift_JIS", &["the file of the class", "X'82FF'", "Shift_JIS"]);
}

/// CHARSET"EBCDIC" (HRCDRHCDIR1T): the literal of ENTRY is EBCDIC, and the name is its ASCII
/// characters, as CALL with a literal has them (prnals 8.11 of Server Express 2.0), so that the CALL
/// finds it.
#[test]
fn entry_names_with_ebcdic_hrcdrhcdir1t() {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let source = "      $SET CHARSET\"EBCDIC\"\n".to_string()
        + &lines("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL \"P\"\n    CALL \"E1\"\n    STOP RUN.\nEND PROGRAM T.\n")
        + &lines(&with_entry("\"E1\"").replace("    GOBACK.\nEND", "    DISPLAY \"IN E1\"\n    GOBACK.\nEND"));
    let programs = lowered(&source, Dialect::MicroFocus, SourceFormat::FIXED, None).unwrap();
    assert_eq!(programs[1].entries[0].name, "E1");
    let mut out = Vec::new();
    cobaltite_interp::run(&programs, &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "IN E1\n");
}
