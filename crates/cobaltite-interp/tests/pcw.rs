//! What the class library of Micro Focus Personal COBOL for Windows 1.1 (1996) needs of the rules of
//! Micro Focus, each rule from its page, in programs of its own. The sources of the class library are
//! the vendor's and stay outside the repository (`reference/micro-focus/personal-cobol-1.1`).

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_source(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"))
}

fn lowered_source(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Rules::of(Dialect::MicroFocus), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

#[track_caller]
fn check(data: &str, procedure: &str, expected: &str) {
    assert_eq!(shown(lowered(data, procedure)), expected, "{procedure}");
}

/// What the programs show, or how they fail.
#[track_caller]
fn shown(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap_or_else(|e| panic!("{e:?}")), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    let errors = lowered(data, procedure).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

/// HRLHLHPDF40R of Visual COBOL 11.0 (lrpdf4 of Object COBOL 4.1): NEXT and START OF count from the
/// start of the DATA DIVISION outside the LINKAGE SECTION and EXTERNAL records, and no page tells
/// where a record is placed there. A record is laid out all the same, so two such offsets in one
/// record differ by a number: widget.cbl of Personal COBOL 1.1 has `78 p2widget-length value next -
/// p2widget-start-marker` in its Object-Storage Section, and gadget.cbl `78 gadget-start value
/// p2widget-length + 1`. The offsets themselves, and differences between records, stay unknown.
#[test]
fn constants_with_offsets_in_one_record_hrlhlhpdf40r() {
    let data = "01 W VALUE LOW-VALUES.\n78 W-START VALUE NEXT.\n 05 A PIC S9(9) COMP-5.\n 05 B PIC 9(4) COMP-5.\n\
                78 W-LENGTH VALUE NEXT - W-START.\n78 B-AT VALUE START OF B - START OF W.\n78 G-START VALUE W-LENGTH + 1.\n\
                01 V PIC X(8).\n78 OTHER VALUE NEXT - W-START.\n78 PLACE VALUE W-START + 2.";
    check(data, "DISPLAY W-LENGTH ' ' B-AT ' ' G-START.", "6 4 7\n");
    for name in ["W-START", "OTHER", "PLACE"] {
        refused(data, &format!("DISPLAY {name}."), &format!("not supported: {name}"));
    }
}

/// HRLHLHPDF40Q of Visual COBOL 11.0 (8.1.1.23 of lrpdf4 of Object COBOL 4.1): the typedef which
/// USAGE names is previously defined in the same source file. Typedef-names are data-names, unique
/// within a program "but excluding any contained program" (2.2.4 of lrclan of Object COBOL 4.1), so a
/// contained program may have its own of the same name, which it means, as guibase.cbl of Personal
/// COBOL 1.1 copies `c2.cpy` into the class and into methods; without one, that of the program
/// around it. Two of one name in one program are still ambiguous.
#[test]
fn types_of_a_contained_program_lrclan() {
    let source = |inner: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 INT IS TYPEDEF PIC S9(4) COMP-5.\n01 HDC IS TYPEDEF INT.\n\
             PROCEDURE DIVISION.\nCALL 'N'\nSTOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{inner}\n\
             PROCEDURE DIVISION.\nDISPLAY LENGTH OF X ' ' LENGTH OF Y.\nEND PROGRAM N.\nEND PROGRAM M.\n"
        )
    };
    let own = "01 INT IS TYPEDEF PIC S9(9) COMP-5.\n01 HDC IS TYPEDEF INT.\n01 X USAGE HDC.\n01 Y USAGE INT.";
    assert_eq!(shown(lowered_source(&source(own))), "000000004 000000004\n");
    assert_eq!(shown(lowered_source(&source("01 X USAGE HDC.\n01 Y USAGE INT."))), "000000002 000000002\n");
    let twice = "01 INT IS TYPEDEF PIC S9(9) COMP-5.\n01 INT IS TYPEDEF PIC S9(9) COMP-5.\n01 X USAGE INT.\n01 Y PIC X.";
    let errors = lowered_source(&source(twice)).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("length of X is not known")), "{errors:?}");
}
