//! Tests of the data rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;

/// `lint.data.unreferenced`: a data item which no statement and no other item refers to. What shares
/// storage (REDEFINES) with a used item is used; an unused group is reported, not each item in it;
/// an item referred to only by OCCURS DEPENDING ON is referred to. FILLER is not.
#[test]
fn unreferenced() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 USED-GROUP.\n   05 ITEM-A PIC X.\n   05 ITEM-B PIC X.\n01 NEVER-USED PIC X(4).\n01 REDEF-ROOT.\n   05 ORIGINAL PIC X(4).\n   05 VIEW REDEFINES ORIGINAL PIC 9(4).\n01 COND-ROOT PIC 9.\n   88 COND-VAL VALUE 1.\n01 UNUSED-COND-ROOT PIC 9.\n   88 COND-UNUSED VALUE 2.\n01 TABLE-ARG.\n   05 T-ITEM PIC X(2) OCCURS 3.\n01 FILLER-GROUP.\n   05 FILLER PIC X.\n01 N PIC 9(2).\n01 ARR PIC X OCCURS 1 TO 5 DEPENDING ON N.\nLINKAGE SECTION.\n01 PARM PIC X.\nPROCEDURE DIVISION USING PARM.\n    MOVE 'X' TO ITEM-A.\n    MOVE 1234 TO VIEW.\n    IF COND-VAL DISPLAY 'YES' END-IF.\n    DISPLAY PARM.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == UNREFERENCED).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(7, Severity::Info), (8, Severity::Info), (14, Severity::Info), (16, Severity::Info), (18, Severity::Info), (21, Severity::Info)]);
    assert_eq!(ours(lint_with(source, &[(UNREFERENCED, "error")])).iter().all(|f| f.1 == Severity::Error), true);
}

/// A READ gives the records of its file a value (HRLHLHPDFB02) and refers to none of them: a record which nothing names is reported.
#[test]
fn unreferenced_record_of_a_file_read_hrlhlhpdfb02() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'F'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 REC PIC X.\nPROCEDURE DIVISION.\n    OPEN INPUT F.\n    READ F.\n    CLOSE F.\n    STOP RUN.\n";
    let lines = |source: &str| lint(source).into_iter().filter(|f| f.1 == UNREFERENCED).map(|f| f.0).collect::<Vec<_>>();
    assert_eq!(lines(source), [10]);
    assert_eq!(lines(&source.replace("CLOSE F", "DISPLAY REC. CLOSE F")), [0; 0]);
}

/// The records of a file share their storage (HRLHLHPDFB02): one which nothing names is not reported when another one is used, as with REDEFINES.
#[test]
fn unreferenced_beside_a_used_record_hrlhlhpdfb02() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'F'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 REC PIC X.\n01 REC2 PIC X.\nPROCEDURE DIVISION.\n    OPEN INPUT F.\n    READ F.\n    CLOSE F.\n    STOP RUN.\n";
    let lines = |source: &str| lint(source).into_iter().filter(|f| f.1 == UNREFERENCED).map(|f| f.0).collect::<Vec<_>>();
    assert_eq!(lines(source), [10, 11]);
    assert_eq!(lines(&source.replace("CLOSE F", "DISPLAY REC. CLOSE F")), [0; 0]);
}
