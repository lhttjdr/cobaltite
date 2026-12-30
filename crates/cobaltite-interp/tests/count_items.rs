//! [MF] Where the item of OCCURS DEPENDING ON may stand (HRLHLHPDF40F of Enterprise Developer 2.1, umc1742952254256 of Visual COBOL
//! 12.0). With NOODOSLIDE check warns and the program runs; with ODOSLIDE it is refused. Cases: TLK-030 to 042 of
//! design/cases/tables-and-linkage.tsv.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{ids, Certainty, Dialect, Options};

const FOLLOWS: &str = "C, a number of occurrences, must not follow T1, which has an OCCURS DEPENDING ON itself (HRLHLHPDF40F, general rule 3)";
const WITHIN: &str = "C, the number of occurrences of T1, must not be between the start of T1 and the end of its record (HRLHLHPDF40F, data-name-1 of OCCURS)";

/// The messages on the place of a count item, and what the program shows or why it does not run.
fn told(dialect: Dialect, source: &str) -> (Vec<(Certainty, String)>, String) {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(dialect));
    let issues = model.programs.iter().flat_map(|p| &p.issues).filter(|i| i.id == ids::LAYOUT_COUNT_ITEM);
    let issues = issues.map(|i| (i.certainty, i.text.clone())).collect();
    let programs = match cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }) {
        Ok(programs) => programs,
        Err(why) => return (issues, format!("refused: {}", why.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n"))),
    };
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    (issues, String::from_utf8(out).unwrap())
}

fn program(set: &str, data: &str, procedure: &str) -> String {
    let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
    format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n")
}

/// Two variable tables, and the count of the second one behind the first.
const TWO: &str = "01 N PIC 9 VALUE 2.\n01 G.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON N.\n    05 C PIC 9 VALUE 3.\n    05 T2 PIC X OCCURS 1 TO 4 DEPENDING ON C.";
const USES: &str = "MOVE 'A' TO T1(2)\nMOVE 'B' TO T2(3)\nDISPLAY T1(2) C T2(3)";

fn warned(texts: &[&str]) -> Vec<(Certainty, String)> {
    texts.iter().map(|t| (Certainty::Unsure, t.to_string())).collect()
}

#[test]
fn behind_a_variable_table_hrlhlhpdf40f_umc1742952254256() {
    assert_eq!(told(Dialect::MicroFocus, &program("", TWO, USES)), (warned(&[FOLLOWS]), "A3B\n".into()));
}

/// The item behind its own table, in what redefines the table, and in the table itself.
#[test]
fn behind_its_own_table_hrlhlhpdf40f_umc1742952254256() {
    let behind = "01 G.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON C.\n    05 C PIC 9 VALUE 3.";
    assert_eq!(told(Dialect::MicroFocus, &program("", behind, "MOVE 'A' TO T1(3)\nDISPLAY T1(3) C")), (warned(&[WITHIN]), "A3\n".into()));
    let redefining = "01 G.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON C.\n01 R REDEFINES G.\n    05 FILLER PIC X.\n    05 C PIC 9.";
    assert_eq!(told(Dialect::MicroFocus, &program("", redefining, "DISPLAY 'RAN'")).0, warned(&[WITHIN]));
    let inside = "01 G.\n    05 T1 OCCURS 1 TO 3 DEPENDING ON C.\n        10 C PIC 9.";
    assert_eq!(told(Dialect::MicroFocus, &program("", inside, "DISPLAY 'RAN'")).0, warned(&[WITHIN]));
}

/// ODOSLIDE moves what follows a table (HRCDRHCDIR8Z for ODOOSVS, which sets it): nothing runs.
#[test]
fn with_odoslide_refused_hrlhlhpdf40f_hrcdrhcdir8z() {
    for set in ["ODOSLIDE", "ODOOSVS"] {
        let (issues, out) = told(Dialect::MicroFocus, &program(set, TWO, &format!("DISPLAY 'BEFORE'\n{USES}")));
        assert_eq!(issues, [(Certainty::Sure, FOLLOWS.to_string())], "{set}");
        assert!(out.starts_with("refused: ") && out.contains(FOLLOWS), "{set}: {out}");
    }
}

/// The item behind its own table with ODOSLIDE (HRLHLHPDF40F, HRCDRHCDIR8Z): refused, also if nothing uses the table.
#[test]
fn behind_its_own_table_with_odoslide_refused_hrlhlhpdf40f_hrcdrhcdir8z() {
    let behind = "01 G.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON C.\n    05 C PIC 9 VALUE 3.";
    for set in ["ODOSLIDE", "ODOOSVS"] {
        for uses in ["", "\nDISPLAY C"] {
            let (issues, out) = told(Dialect::MicroFocus, &program(set, behind, &format!("DISPLAY 'BEFORE'{uses}")));
            assert_eq!(issues, [(Certainty::Sure, WITHIN.to_string())], "{set}{uses}");
            assert!(out.starts_with("refused: ") && out.contains(WITHIN), "{set}{uses}: {out}");
        }
    }
}

#[test]
fn valid_places_hrlhlhpdf40f() {
    let before = "01 G.\n    05 C PIC 9 VALUE 2.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON C.\n    05 T2 PIC X OCCURS 1 TO 3 DEPENDING ON C.";
    let other = "01 C PIC 9 VALUE 2.\n01 G.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON C.";
    for data in [before, other] {
        assert_eq!(told(Dialect::MicroFocus, &program("", data, "MOVE 'A' TO T1(2)\nDISPLAY T1(2) C")), (Vec::new(), "A2\n".into()), "{data}");
    }
    // In another record, behind a variable table there.
    let behind = "01 N PIC 9 VALUE 1.\n01 H.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON N.\n    05 C PIC 9 VALUE 2.\n01 G.\n    05 T2 PIC X OCCURS 1 TO 3 DEPENDING ON C.";
    assert_eq!(told(Dialect::MicroFocus, &program("", behind, "MOVE 'A' TO T2(2)\nDISPLAY T2(2) C")), (warned(&[FOLLOWS]), "A2\n".into()));
}

#[test]
fn in_linkage_and_in_a_file_hrlhlhpdf40f() {
    let linkage = format!("01 X PIC X.\nLINKAGE SECTION.\n{}", TWO.replace(" VALUE 2", "").replace(" VALUE 3", ""));
    assert_eq!(told(Dialect::MicroFocus, &program("", &linkage, "DISPLAY 'RAN'")), (warned(&[FOLLOWS]), "RAN\n".into()));
    let group = TWO.split_once('\n').unwrap().1.replace(" VALUE 3", "");
    let file = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN 'count-items.dat'.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n{group}\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 2.\nPROCEDURE DIVISION.\n    DISPLAY 'RAN'\n    STOP RUN.\n"
    );
    assert_eq!(told(Dialect::MicroFocus, &file).0, warned(&[FOLLOWS]));
}

#[test]
fn other_dialects_have_no_such_rule() {
    for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
        assert_eq!(told(dialect, &program("", TWO, "DISPLAY 'RAN'")).0, Vec::new(), "{dialect:?}");
    }
}

/// TLK-043 to 045: the item is the one which the name means, not a group which qualifies it: OF and IN, one and two levels, `::`
/// (format 5 of HRLHLHCLANU045F001 of 9.0), a name which another record has too. With ODOSLIDE the program runs as well.
#[test]
fn a_qualified_item_before_its_table_hrlhlhpdf40f_hrlhlhclanu045f001() {
    let data = "01 OTHER.\n    05 T0 PIC X OCCURS 1 TO 3 DEPENDING ON M.\n    05 N PIC 9.\n01 M PIC 9 VALUE 1.\n01 G.\n    05 H.\n        10 N PIC 9 VALUE 2.\n    05 T PIC X OCCURS 1 TO 3 DEPENDING ON @.";
    for name in ["N OF G", "N IN G", "N OF H", "N OF H OF G", "N IN H IN G", "G::N", "G::H::N"] {
        for set in ["", "ODOSLIDE"] {
            let source = program(set, &data.replace('@', name), "MOVE 'A' TO T(2)\nDISPLAY T(2) N OF G");
            assert_eq!(told(Dialect::MicroFocus, &source), (Vec::new(), "A2\n".into()), "{name} {set}");
        }
    }
    // With ODOSLIDE what is behind the table comes right after its two occurrences (HRCDRHCDIR8Z).
    for name in ["N", "N OF G", "G::N"] {
        let behind = format!("01 G.\n    05 N PIC 9 VALUE 2.\n    05 T PIC X OCCURS 1 TO 3 DEPENDING ON {name}.\n    05 Z PIC X.");
        let source = program("ODOSLIDE", &behind, "MOVE 'A' TO T(1)\nMOVE 'B' TO T(2)\nMOVE 'Z' TO Z\nDISPLAY G");
        assert_eq!(told(Dialect::MicroFocus, &source), (Vec::new(), "2ABZ\n".into()), "{name}");
    }
    // GnuCOBOL takes no item behind a variable table, as OTHER has.
    let data = data.replace("    05 T0 PIC X OCCURS 1 TO 3 DEPENDING ON M.\n", "");
    for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
        assert_eq!(told(dialect, &program("", &data.replace('@', "N OF G"), "DISPLAY N OF G")), (Vec::new(), "2\n".into()), "{dialect:?}");
    }
}

/// TLK-046, 047: a qualified item at a wrong place is told by its own name, also with the name of the file as the last qualifier.
#[test]
fn a_qualified_item_at_a_wrong_place_hrlhlhpdf40f() {
    for name in ["C OF G", "C IN G", "G::C"] {
        let data = TWO.replace("DEPENDING ON C", &format!("DEPENDING ON {name}"));
        assert_eq!(told(Dialect::MicroFocus, &program("", &data, USES)), (warned(&[FOLLOWS]), "A3B\n".into()), "{name}");
        let behind = format!("01 G.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON {name}.\n    05 C PIC 9 VALUE 3.");
        assert_eq!(told(Dialect::MicroFocus, &program("", &behind, "DISPLAY 'RAN'")).0, warned(&[WITHIN]), "{name}");
    }
    let file = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN 'count-items-2.dat'.\n\
                DATA DIVISION.\nFILE SECTION.\nFD F.\n01 G.\n    05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON C OF G OF F.\n    05 C PIC 9.\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    assert_eq!(told(Dialect::MicroFocus, file).0, warned(&[WITHIN]));
}
