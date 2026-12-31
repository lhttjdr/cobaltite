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

const NEVER_SET: &str = "lint.data.never-set";
const NEVER_USED: &str = "lint.data.never-used";
const LITERAL: &str = "DAT005";
const DIGITS: &str = "DAT006";

/// The ID of the rule with a code.
fn of(code: &str) -> &'static str {
    RULES.iter().find(|r| r.code == code).unwrap().id
}

/// A program with one item a line from line 5 on, and then its statements.
fn data_program(items: &[&str], body: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{}\nPROCEDURE DIVISION.\n    {body}\n    STOP RUN.\n", items.join("\n"))
}

/// FML-048: START of a thread gives its STATUS item the return code and its RETURNING item the handle; what USING names
/// is read (fku0q6E4gsbdnxs7LoAIHg, VC 11.0 en).
#[test]
fn start_of_a_thread_sets_its_status_fku0q6e4gsbdnxs7loaihg() {
    let source = data_program(&["01 A PIC X.", "01 H USAGE POINTER.", "01 S PIC S9(9) COMP-5."], "START \"SUB\" USING A RETURNING H STATUS S. DISPLAY S. IF H = NULL DISPLAY 'N' END-IF.");
    assert_eq!(lines_as("MF", &source, NEVER_SET), [9]);
    // THR-007 (defect): WAIT has no role in uses today, so T is reported as never referenced; HRLHLHPDFC0D has WAIT
    // read and invalidate the thread handle (no DAT010 once corrected).
    let wait = data_program(&["01 T USAGE THREAD-POINTER."], "WAIT T.");
    assert_eq!(lines_as("MF", &wait, UNREFERENCED), [5], "THR-007: WAIT has no role yet, and HRLHLHPDFC0D reads T");
}

/// FML-049: MAX-VALUE OF and COUNT OF tell of the description of an item, not of its value (RM/COBOL Language Reference
/// Manual, second edition, pp. 14-21).
#[test]
fn registers_of_rm_do_not_read_the_item_pp_14_21() {
    let source = data_program(&["01 A PIC 9(3).", "01 G.", "   05 T PIC X OCCURS 5.", "01 B PIC 9(3)."], "DISPLAY MAX-VALUE OF A.\n    DISPLAY COUNT OF T.\n    DISPLAY B.");
    assert_eq!(lines_as("RM", &source, NEVER_SET), [12]);
}

/// FML-046: the run-time library of Pro*COBOL reads the flags of the ORACA at SQL statements (Programmer's Guide 10.2, 8-18,
/// 8-19). In a program without SQL statements nothing reads them.
#[test]
fn flags_of_the_oraca_are_used_8_18_8_19() {
    let flags = ["01 ORACA.", "   05 ORACCHF PIC S9(9) COMP.", "   05 ORADBGF PIC S9(9) COMP.", "   05 ORAHCHF PIC S9(9) COMP.", "   05 ORASTXTF PIC S9(9) COMP."];
    let set = "MOVE 1 TO ORACCHF ORADBGF ORAHCHF ORASTXTF.";
    let with_sql = data_program(&flags, &format!("{set} EXEC SQL COMMIT END-EXEC."));
    assert_eq!(lines(&with_sql, NEVER_USED), [0; 0]);
    assert_eq!(lines(&data_program(&flags, set), NEVER_USED).len(), 4);
}

/// `lint.data.never-used`: items which a clause of a file, a table or CURSOR names, and one which another shares storage
/// with, are used; one which nothing reads is reported.
#[test]
fn never_used_and_items_of_clauses() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES. CURSOR IS CUR.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO F-NAME ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY RK. SELECT G ASSIGN TO 'g'.\nDATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 9 DEPENDING ON RL.\n01 REC PIC X(9). FD G LINAGE IS LN LINES. 01 GR PIC X.\nWORKING-STORAGE SECTION.\n01 F-NAME PIC X(9).\n01 RK PIC 9(4).\n01 RL PIC 9(4).\n01 CUR PIC 9(4). 01 LN PIC 99.\n01 N PIC 9.\n01 T1. 05 T PIC X OCCURS 1 TO 5 DEPENDING ON N.\n01 P1 PIC X(4).\n01 P2 REDEFINES P1 PIC 9(4).\n01 LOST PIC 9.\nPROCEDURE DIVISION.\n    MOVE 'f' TO F-NAME.\n    MOVE 1 TO RK RL CUR LN LOST.\n    MOVE 5 TO N.\n    MOVE 'abcd' TO P1.\n    MOVE SPACES TO T1.\n    DISPLAY T1 P2.\n    OPEN I-O F.\n    MOVE 'x' TO REC.\n    WRITE REC.\n    ACCEPT P1.\n    CLOSE F.\n    OPEN OUTPUT G.\n    CLOSE G.\n    STOP RUN.\n";
    // Only an ACCEPT from the screen reads the item of CURSOR, for Micro Focus one with a phrase of the screen (HRLHLHPDF801).
    assert_eq!(lines_as("MF", source, NEVER_USED), [25, 25]);
    assert_eq!(lines_as("MF", &source.replace("ACCEPT P1.", "ACCEPT P1 AT 0101."), NEVER_USED), [25]);
    // Behind DYNAMIC it is an item in every dialect (HRLHLHPDF209), also when none is told; without the word it is an external
    // name for IBM.
    assert_eq!(lines(&source.replace("ASSIGN TO F-NAME", "ASSIGN TO DYNAMIC F-NAME"), NEVER_USED), [25]);
}

/// `lint.data.never-set`: SQL INTO, ACCEPT, INITIALIZE, STRING and a group give an item its value.
#[test]
fn never_set_and_what_gives_a_value() {
    let source = data_program(
        &["01 A PIC X.", "01 B PIC X.", "01 C PIC X.", "01 D PIC X(4).", "01 G.", "   05 E PIC X.", "01 F PIC X."],
        "EXEC SQL SELECT N INTO :A FROM T END-EXEC. ACCEPT B. INITIALIZE C. STRING 'a' DELIMITED BY SIZE INTO D. MOVE SPACES TO G. DISPLAY A B C D E.\n    DISPLAY F.",
    );
    assert_eq!(lines(&source, NEVER_SET), [14]);
}

/// `lint.data` DAT005: no finding for a literal which the item can have; one for a literal which it cannot.
#[test]
fn compared_with_a_literal_which_it_can_have() {
    let items = ["01 E1 PIC $$,$$9.99.", "01 E2 PIC XX/XX.", "01 J PIC X(5) JUSTIFIED RIGHT.", "01 P PIC 9(3)PP.", "01 X PIC X(5)."];
    let set = "MOVE 1234.5 TO E1. MOVE 'abcd' TO E2. MOVE 'abc' TO J. MOVE 12300 TO P. MOVE 'a' TO X.\n    ";
    let can = data_program(&items, &format!("{set}IF E1 = '$1,234.50' OR E2 = 'ab/cd' OR J = '  abc' OR P = 12300 OR X = 'a' DISPLAY 'Y' END-IF."));
    assert_eq!(lines(&can, of(LITERAL)), [0; 0]);
    let cannot = data_program(&items, &format!("{set}IF X = 'abcdef' DISPLAY 'Y' END-IF."));
    assert_eq!(lines(&cannot, of(LITERAL)), [12]);
}

/// DAT006: a literal with more digits before or behind the point than the item keeps.
#[test]
fn digits_lost_in_a_move() {
    let source = data_program(&["01 A PIC 9(4) COMP-5.", "01 B PIC 9(3).", "01 C PIC 9(3)."], "MOVE 70000 TO A.\n    MOVE 1000 TO B.\n    MOVE 12.5 TO C.\n    MOVE 999 TO B.\n    DISPLAY A B C.");
    assert_eq!(lines(&source, of(DIGITS)), [9, 10, 11]);
}
