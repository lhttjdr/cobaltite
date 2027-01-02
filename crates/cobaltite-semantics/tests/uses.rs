//! Values which are never used, and items which are used without one.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

fn analyzed(data: &str, procedure: &str, options: Options) -> Model {
    analyzed_with("ASSIGN TO WS-PATH", data, procedure, options)
}

fn analyzed_with(assign: &str, data: &str, procedure: &str, options: Options) -> Model {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F {assign} FILE STATUS IS WS-FS.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 F-REC PIC X(9).\n\
         WORKING-STORAGE SECTION.\n01 WS-PATH PIC X(9).\n01 WS-FS PIC XX.\n{data}\n\
         LINKAGE SECTION.\n01 LK PIC 9.\nPROCEDURE DIVISION.\n{procedure}\n"
    );
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    analyze(&results.tree.unwrap(), options)
}

const ITEMS: &str = "01 A PIC 9.\n01 B PIC 9.\n01 V PIC 9 VALUE 1.";

#[track_caller]
fn check_with(data: &str, procedure: &str, expected: &[&str]) {
    let m = analyzed(data, procedure, Options::default());
    let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(found, expected, "{procedure}");
}

#[track_caller]
fn check(procedure: &str, expected: &[&str]) {
    check_with(ITEMS, procedure, expected);
}

const UNUSED: &str = "A is given a value, but it is never used";
const NEVER: &str = "A is used, but never given a value";
const EARLY: &str = "A is used before it is given a value";

#[test]
fn values_never_used() {
    check("MOVE 1 TO A.", &[UNUSED]);
    check("MOVE 1 TO A. DISPLAY A.", &[]);
    check("MOVE 1 TO V.", &["V is given a value, but it is never used"]);
    // To count is not to use.
    check("MOVE 0 TO A. ADD 1 TO A.", &[UNUSED]);
    check("MOVE 0 TO A. COMPUTE A = A + 1.", &[UNUSED]);
    check("MOVE 0 TO A. COMPUTE A LK = A + 1.", &[]);
    check("ACCEPT A FROM DATE.", &[UNUSED]);
    // Others can see these.
    check("MOVE 1 TO LK. MOVE 'X' TO F-REC.", &[]);
    check("MOVE 1 TO A. CALL 'X' USING A.", &[]);
    // GIVING of these statements uses the item (HRLHLHPDF907, HRLHLHPDF908, HRLHLHPDFC06).
    for statement in ["STOP RUN GIVING", "GOBACK GIVING", "EXIT PROGRAM GIVING", "STOP RUN RETURNING"] {
        check(&format!("MOVE 1 TO A. {statement} A."), &[]);
        check(&format!("{statement} A."), &[NEVER]);
        check(&format!("{statement} V(1:A)."), &[NEVER]);
    }
}

/// The item in VALUE OF FILE-ID is used by OPEN and that in ASSIGN is not, as FILE-ID names the file of Micro Focus
/// (HRLHLHPDF40S); for GnuCOBOL it is the other way round (cobc 3.2).
#[test]
fn the_name_of_a_file_by_file_id_hrlhlhpdf40s() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT F ASSIGN TO A.\nDATA DIVISION.\nFILE SECTION.\nFD F VALUE OF FILE-ID B OF G.\n01 F-REC PIC X(9).\n\
        WORKING-STORAGE SECTION.\n01 A PIC X(9).\n01 G.\n03 B PIC X(9).\nPROCEDURE DIVISION.\n\
        MOVE 'X' TO A. MOVE 'Y' TO B. OPEN INPUT F. CLOSE F. STOP RUN.\n";
    // That the name in ASSIGN counts for nothing is told (COBCH1658).
    let told = "the file F has the name in its VALUE OF FILE-ID, B, and not the one in ASSIGN, A (HRLHLHPDF40S, COBCH1658; docs/using/file-id.md)";
    for (dialect, told, unused) in [(Dialect::MicroFocus, Some(told), "A"), (Dialect::GnuCobol, None, "B")] {
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(source);
        assert!(results.valid, "{:?}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(dialect));
        let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
        let expected: Vec<String> = told.map(String::from).into_iter().chain([format!("{unused} is given a value, but it is never used")]).collect();
        assert_eq!(found, expected, "{dialect:?}");
    }
}

#[test]
fn items_never_given_a_value() {
    check("DISPLAY A.", &[NEVER]);
    // [MF] EXHIBIT shows its items as DISPLAY does (HRLHLHPDF906).
    check("EXHIBIT NAMED A.", &[NEVER]);
    check("MOVE 1 TO A. EXHIBIT CHANGED A.", &[]);
    check("DISPLAY V.", &[]);
    check("ADD 1 TO A. DISPLAY A.", &[NEVER]);
    check("IF A = 1 DISPLAY 'X'.", &[NEVER]);
    check("CALL 'X' USING A. DISPLAY A.", &[]);
    check("READ F INTO A. DISPLAY A.", &[]);
    check("SET ADDRESS OF LK TO ADDRESS OF A. DISPLAY A.", &[]);
    check("INSPECT V TALLYING A FOR ALL '1'. DISPLAY A.", &[NEVER]);
    check("SET V TO A.", &["V is given a value, but it is never used", NEVER]);
    // Nobody gets there.
    check("STOP RUN.\nP. DISPLAY A.", &["paragraph P is never executed"]);
}

#[test]
fn items_used_too_early() {
    check("DISPLAY A. MOVE 1 TO A. STOP RUN.", &[EARLY]);
    // In the next call it has the value from the one before.
    check("DISPLAY A. MOVE 1 TO A.", &[]);
    check("DISPLAY A. MOVE 1 TO A. GOBACK.", &[]);
    check("IF V = 2 DISPLAY A GOBACK. ENTRY 'E'. MOVE 1 TO A. GOBACK.", &[]);
    check("COMPUTE A = A + 1. DISPLAY A.", &[NEVER]);
    check("IF V = 1 MOVE 1 TO A. DISPLAY A.", &[]);
    check("PERFORM 2 TIMES DISPLAY A MOVE 1 TO A END-PERFORM.", &[]);
    check("M. PERFORM P. MOVE 1 TO A. STOP RUN.\nP. DISPLAY A.", &[EARLY]);
    check("M. PERFORM Q. PERFORM P. STOP RUN.\nP. DISPLAY A.\nQ. MOVE 1 TO A.", &[]);
    check("M. PERFORM P. PERFORM Q. PERFORM P. STOP RUN.\nP. DISPLAY A.\nQ. MOVE 1 TO A.", &[]);
    check("PERFORM VARYING A FROM 1 BY 1 UNTIL A > 5 CONTINUE END-PERFORM.", &[]);
    check("PERFORM UNTIL A = 5 MOVE 5 TO A END-PERFORM.", &[]);
    check("PERFORM P WITH TEST AFTER UNTIL A = 5. STOP RUN.\nP. MOVE 5 TO A.", &[]);
    // A holds 1 more than the size of WS-PATH (SC27-8713-03, p. 458).
    check_with(&ITEMS.replace("A PIC 9.", "A PIC 99."), "STRING V DELIMITED BY SIZE INTO WS-PATH WITH POINTER A.", &["WS-PATH is given a value, but it is never used", NEVER]);
    check("UNSTRING WS-PATH DELIMITED BY ',' INTO A B. DISPLAY A B.", &["WS-PATH is used, but never given a value"]);
}

#[test]
fn groups() {
    let data = "01 G.\n  05 A PIC 9.\n  05 B PIC 9.\n01 R REDEFINES G PIC XX.\n01 T.\n  05 E PIC 9 OCCURS 3.\n  05 N PIC 9.";
    check_with(data, "MOVE 1 TO A. DISPLAY G.", &[]);
    check_with(data, "MOVE 1 TO A. DISPLAY R.", &[]);
    check_with(data, "MOVE 1 TO A. DISPLAY B.", &[UNUSED, "B is used, but never given a value"]);
    // Once for the group.
    check_with(data, "MOVE '11' TO G. MOVE 1 TO A.", &["G is given a value, but it is never used"]);
    check_with(data, "INITIALIZE G. DISPLAY A.", &[]);
    check_with(data, "MOVE 1 TO E (2). DISPLAY E (1). DISPLAY N.", &["N is used, but never given a value"]);
    // The qualifier does not use the group.
    check_with(data, "MOVE 1 TO A OF G.", &[UNUSED]);
}

/// INITIALIZE with REPLACING gives a value only to the items of the categories (HRLHLHPDF90B; docs/using/unused-values.md).
#[test]
fn initialize_replacing_by_category_hrlhlhpdf90b() {
    let data = "01 G.\n  05 A PIC 9.\n  05 B PIC X.\n  05 FILLER PIC 9.";
    check_with(data, "INITIALIZE G REPLACING NUMERIC DATA BY 5. DISPLAY A.", &[]);
    check_with(data, "INITIALIZE G REPLACING NUMERIC DATA BY 5. DISPLAY A B.", &["B is used, but never given a value"]);
    check_with(data, "INITIALIZE B REPLACING NUMERIC DATA BY 5. DISPLAY B.", &["B is used, but never given a value"]);
}

#[test]
fn condition_names() {
    let data = "01 A PIC 9.\n  88 C VALUE 1.";
    check_with(data, "SET C TO TRUE.", &[UNUSED]);
    check_with(data, "SET C TO TRUE. IF C DISPLAY 'X'.", &[]);
    check_with(data, "IF C DISPLAY 'X'.", &[NEVER]);
}

#[test]
fn embedded() {
    check("EXEC SQL SELECT X INTO :A FROM T WHERE Y = :B END-EXEC. DISPLAY A. MOVE 1 TO B. STOP RUN.", &["B is used before it is given a value"]);
    check("EXEC SQL SELECT X INTO :A FROM T WHERE Y = :B END-EXEC. DISPLAY A.", &["B is used, but never given a value"]);
    check("EXEC SQL SELECT X INTO :A FROM T END-EXEC.", &[UNUSED]);
    check("EXEC SQL UPDATE T SET X = :A END-EXEC.", &[NEVER]);
    check("EXEC SQL SET :A = :B END-EXEC. DISPLAY A.", &["B is used, but never given a value"]);
    check("EXEC CICS SEND TEXT FROM(A) LENGTH(LENGTH OF B) END-EXEC.", &[NEVER]);
    check("EXEC CICS RECEIVE INTO(A) RESP(B) END-EXEC. DISPLAY B.", &[UNUSED]);
    check("EXEC CICS RECEIVE INTO(A) LENGTH(B) END-EXEC. DISPLAY A.", &["B is used, but never given a value"]);
    check("EXEC DLI GU USING PCB(V) SEGMENT (SEG) INTO (A) WHERE (K = B) END-EXEC.", &[UNUSED, "B is used, but never given a value"]);
    check("EXEC HTML <b>:A</b> END-EXEC.", &[NEVER]);
    check("MOVE 1 TO A B. EXEC HTML <input name=x value=\":A,:B\" style=\"color:red\"> END-EXEC.", &[]);
    check("EXEC CICS LINK PROGRAM('X') COMMAREA(A) END-EXEC. DISPLAY A.", &[]);
    check_with("01 MAP1O.\n  05 A PIC 9.", "MOVE 1 TO A. EXEC CICS SEND MAP('MAP1') END-EXEC.", &[]);
    check_with("01 MAP1O.\n  05 A PIC 9.", "MOVE 1 TO A. EXEC CICS SEND MAP('MAP1') MAPONLY END-EXEC.", &[UNUSED]);
    // It may go to P from any later command.
    check("M. EXEC CICS HANDLE CONDITION ERROR(P) END-EXEC. MOVE 1 TO A. EXEC CICS SYNCPOINT END-EXEC. GOBACK.\nP. DISPLAY A.", &[]);
}

/// Pro*COBOL takes a host variable without its colon in the INTO clause; other precompilers
/// do not, and there it is no name.
#[test]
fn host_variables_without_a_colon() {
    let issues = |procedure: &str, pro_cobol: bool| {
        let m = analyzed(ITEMS, procedure, Options { pro_cobol, ..Options::default() });
        m.programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
    };
    let select = "EXEC SQL SELECT X, Y INTO A, B:V FROM T END-EXEC. DISPLAY A.";
    assert_eq!(issues(select, true), ["B is given a value, but it is never used", "V is given a value, but it is never used"]);
    assert!(issues(select, false).contains(&NEVER.to_string()));
    assert_eq!(issues("EXEC SQL FETCH C1 INTO A END-EXEC.", true), [UNUSED]);
    assert_eq!(issues("EXEC SQL SELECT X INTO NOPE FROM T END-EXEC.", true), ["NOPE is not defined"]);
}

/// The variables in the declaration of a cursor are used by OPEN.
#[test]
fn cursors() {
    let declare = "EXEC SQL DECLARE C CURSOR FOR SELECT X FROM T WHERE Y = :A END-EXEC.";
    check(&format!("{declare} MOVE 1 TO A. EXEC SQL OPEN C END-EXEC."), &[]);
    check(&format!("{declare} EXEC SQL OPEN C END-EXEC. MOVE 1 TO A. STOP RUN."), &[EARLY]);
    check(&format!("{declare} MOVE 1 TO A."), &[UNUSED]);
}

/// What the statements for a file set and use.
#[test]
fn files() {
    check("OPEN INPUT F. DISPLAY WS-FS.", &[]);
    check("DISPLAY WS-FS. OPEN INPUT F. STOP RUN.", &["WS-FS is used before it is given a value"]);
    check("DISPLAY WS-FS.", &["WS-FS is used, but never given a value"]);
    // For IBM the name in ASSIGN is not one of data.
    let unused = "WS-PATH is given a value, but it is never used";
    for (dialect, expected) in [(Dialect::Ibm, vec![unused]), (Dialect::MicroFocus, vec![])] {
        let m = analyzed(ITEMS, "MOVE 'X' TO WS-PATH. OPEN INPUT F.", Options::of(dialect));
        let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(found, expected);
    }
}

/// [MF] The item after DISK FROM has the name of the file at OPEN (HRLHLHPDF209), so that its value is used, also behind a qualifier.
#[test]
fn item_of_disk_from_is_used_hrlhlhpdf209() {
    for (assign, item) in [("ASSIGN TO DISK FROM WS-PATH", "WS-PATH"), ("ASSIGN TO DISK FROM P OF G", "P OF G")] {
        let m = analyzed_with(assign, "01 G.\n  05 P PIC X(9).", &format!("MOVE 'X' TO {item}. OPEN INPUT F."), Options::of(Dialect::MicroFocus));
        let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).filter(|t| t.contains("never used")).collect();
        assert_eq!(found, Vec::<&str>::new(), "{assign}");
    }
}

/// The uses of a statement which it does not name, in a program with a file of each kind; `~` for one which may keep the value.
fn implicit(procedure: &str) -> Vec<String> {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT SEQ ASSIGN TO 'SEQ' FILE STATUS IS FS.\nSELECT SRT ASSIGN TO 'SRT'.\n\
         DATA DIVISION.\nFILE SECTION.\nFD SEQ.\n01 S1 PIC X(9).\n01 S2 PIC X(9).\n01 PIC X(9).\nSD SRT.\n01 R1.\n   05 RK PIC X.\n\
         WORKING-STORAGE SECTION.\n01 FS PIC XX.\n01 A PIC X(9).\nPROCEDURE DIVISION.\n{procedure}\n"
    );
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let m = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
    let p = &m.programs[0];
    let text = |u: &Use| format!("{}{} {:?}", if u.may_keep { "~" } else { "" }, p.items[u.item].name.as_deref().unwrap_or("FILLER"), u.access);
    p.uses.iter().filter(|u| u.implicit).map(text).collect()
}

/// READ and RETURN put the record into all records of the file, which share their storage; after one which fails the record area
/// is undefined ([MF] HRLHLHPDFB02, HRLHLHPDFB04). OPEN, CLOSE and WRITE do not.
#[test]
fn records_of_read_hrlhlhpdfb02_and_return_hrlhlhpdfb04() {
    assert_eq!(implicit("READ SEQ."), ["~S1 Write", "~S2 Write", "~FILLER Write", "FS Write"]);
    assert_eq!(implicit("READ SEQ INTO A AT END CONTINUE."), ["~S1 Write", "~S2 Write", "~FILLER Write", "FS Write"]);
    assert_eq!(implicit("RETURN SRT AT END CONTINUE."), ["~R1 Write"]);
    assert_eq!(implicit("OPEN INPUT SEQ. WRITE S1. CLOSE SEQ."), ["FS Write", "FS Write", "FS Write"]);
}

/// USE is never executed ([MF] HRLHLHPDFC0C): it names the file, and the statements for the file set the FILE STATUS.
#[test]
fn use_sets_no_file_status_hrlhlhpdfc0c() {
    let procedure = "DECLARATIVES.\nD SECTION.\nUSE AFTER ERROR PROCEDURE ON SEQ.\nDP.\nDISPLAY FS.\nEND DECLARATIVES.\nM SECTION.\nM1.\nOPEN INPUT SEQ.";
    assert_eq!(implicit(procedure), ["FS Write"]);
}

/// What a PERFORM adds BY to its item after each round only makes the next value of it ([MF] HRLHLHPDFB01): to count is not to
/// use, and the value which the loop gives an item is what the BY and the condition WITH TEST AFTER see.
#[test]
fn items_of_perform_hrlhlhpdfb01() {
    check("PERFORM VARYING A FROM 1 BY 1 UNTIL V > 5 ADD 1 TO V END-PERFORM.", &[UNUSED]);
    check("PERFORM VARYING A FROM 1 BY 1 UNTIL A > 5 CONTINUE END-PERFORM.", &[]);
    check("PERFORM VARYING V FROM 1 BY A UNTIL V > 5 MOVE 2 TO A END-PERFORM.", &[]);
    check("PERFORM WITH TEST AFTER UNTIL A = 5 MOVE 5 TO A END-PERFORM.", &[]);
    check("PERFORM P WITH TEST AFTER UNTIL A = 5. STOP RUN. P. MOVE 5 TO A.", &[]);
}

/// The items which the clauses of a file name: what `check` says of them. The relative key which a READ takes (HRLHLHPDFB02) is
/// used, the one which READ NEXT gives has a value, and so has the length of a record (HRLHLHPDF40I).
#[test]
fn items_of_files_hrlhlhpdfb02_hrlhlhpdf40i() {
    let of = |clauses: &str, description: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'F' {clauses}.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F {description}.\n01 R PIC X(9).\nWORKING-STORAGE SECTION.\n01 K PIC 9.\nPROCEDURE DIVISION.\n{procedure}\n"
        );
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        let p = &m.programs[0];
        let uses: Vec<String> = p.uses.iter().filter(|u| u.implicit && p.items[u.item].name.as_deref() == Some("K")).map(|u| format!("{:?}", u.access)).collect();
        (uses.join(" "), p.issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>().join("; "))
    };
    let is = |uses: &str| (uses.to_string(), String::new());
    let relative = |mode: &str| format!("ORGANIZATION RELATIVE ACCESS {mode} RELATIVE KEY K");
    assert_eq!(of(&relative("RANDOM"), "", "OPEN I-O F. MOVE 1 TO K. READ F. REWRITE R. DELETE F. WRITE R. START F. CLOSE F."), is("Any Read Read Read Read Read Any"));
    assert_eq!(of(&relative("DYNAMIC"), "", "MOVE 1 TO K. READ F."), is("Read"));
    assert_eq!(of(&relative("DYNAMIC"), "", "READ F NEXT. DISPLAY K. STOP RUN."), is("Write"));
    assert_eq!(of(&relative("SEQUENTIAL"), "", "READ F. DISPLAY K. WRITE R. DELETE F."), is("Write Write Any"));
    let varying = "RECORD VARYING FROM 1 TO 9 DEPENDING ON K";
    assert_eq!(of("", varying, "MOVE 1 TO K. WRITE R."), is("Read"));
    assert_eq!(of("", varying, "READ F. DISPLAY K. STOP RUN."), is("Write"));
    // `check` says nothing of a key without a value, as no statement names it.
    assert_eq!(of(&relative("RANDOM"), "", "READ F. STOP RUN."), is("Read"));
}

/// READ KEY and START by the name of a split key read all its parts, also for the graph, and SIZE its item (HRLHLHPDF209, HRLHLHPDFB02, HRLHLHPDFC05);
/// DELETE FILE reads the item with the name of the file (HRLHLHPDF80C).
#[test]
fn parts_of_a_split_key_hrlhlhpdf209_hrlhlhpdfc05_and_delete_file_hrlhlhpdf80c() {
    let of = |statement: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO DYNAMIC W ORGANIZATION INDEXED \
             ACCESS DYNAMIC RECORD KEY SK = P2 P1 ALTERNATE RECORD KEY P3.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n05 P1 PIC X.\n05 P2 PIC X.\n05 P3 PIC X.\n\
             WORKING-STORAGE SECTION.\n01 N PIC 9.\n01 W PIC X(9).\nPROCEDURE DIVISION.\nMOVE 1 TO N. MOVE 'F' TO W.\n{statement}\n"
        );
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        let p = &m.programs[0];
        let mut read: Vec<&str> = p.uses.iter().filter(|u| u.access == Access::Read).filter_map(|u| p.items[u.item].name.as_deref()).collect();
        read.sort();
        read.join(" ")
    };
    assert_eq!(of("READ F KEY IS SK."), "P1 P2");
    assert_eq!(of("START F KEY = SK."), "P1 P2");
    assert_eq!(of("START F KEY = SK WITH SIZE N."), "N P1 P2");
    assert_eq!(of("DELETE FILE F."), "W");
}

#[test]
fn gnucobol_initializes() {
    let m = analyzed(ITEMS, "DISPLAY A.", Options { initialized: true, ..Default::default() });
    assert!(m.programs[0].issues.is_empty());
}

/// Functions of the user get their arguments by reference.
#[test]
fn functions() {
    let of = |repository: &str, text: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. {repository}.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n{ITEMS}\nPROCEDURE DIVISION.\n{text}\n"
        );
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::default());
        m.programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
    };
    assert!(of("FUNCTION F", "DISPLAY F(A). DISPLAY A.").is_empty());
    assert!(of("FUNCTION F", "DISPLAY FUNCTION F(A). DISPLAY A.").is_empty());
    assert_eq!(of("FUNCTION F", "DISPLAY F(A + 1)."), [NEVER]);
    assert_eq!(of("FUNCTION ALL INTRINSIC", "DISPLAY TRIM(A)."), [NEVER]);
    assert_eq!(of("FUNCTION TRIM INTRINSIC", "DISPLAY TRIM(A)."), [NEVER]);
    assert_eq!(of("FUNCTION F", "DISPLAY FUNCTION MAX(A, 1)."), [NEVER]);
}

#[test]
fn condition_of_filler() {
    let data = "01 G.\n  05 FILLER PIC 9.\n    88 C VALUE 1.";
    check_with(data, "SET C TO TRUE.", &["C is given a value, but it is never used"]);
}

#[test]
fn incomplete() {
    let m = analyzed(ITEMS, "COPY MISSING. DISPLAY A. MOVE 1 TO B.", Options::default());
    assert!(m.programs[0].issues.iter().all(|i| !i.certainty.is_remark()));
}

#[test]
fn what_a_loop_evaluates_later() {
    const B: &str = "B is used before it is given a value";
    // Never set is never set, even if the loop could do so in time.
    check("PERFORM VARYING V FROM 1 BY A UNTIL V = 5 CONTINUE END-PERFORM.", &[NEVER]);
    check("PERFORM VARYING V FROM 1 BY B UNTIL V = 5 MOVE 1 TO B END-PERFORM.", &[]);
    check("PERFORM VARYING V FROM B BY 1 UNTIL V = 5 MOVE 1 TO B END-PERFORM.", &[]);
    check("PERFORM VARYING V FROM 1 BY B UNTIL V = 5 CONTINUE END-PERFORM. MOVE 1 TO B. STOP RUN.", &[B]);
    check("PERFORM P VARYING V FROM 1 BY B UNTIL V = 5. STOP RUN.\nP. MOVE 1 TO B.", &[]);
    check("PERFORM P VARYING V FROM 1 BY B UNTIL V = 5. MOVE 1 TO B. STOP RUN.\nP. CONTINUE.", &[B]);
    check("PERFORM WITH TEST AFTER UNTIL B = 5 MOVE 5 TO B END-PERFORM.", &[]);
    check("PERFORM WITH TEST AFTER UNTIL B = 5 CONTINUE END-PERFORM. MOVE 5 TO B. STOP RUN.", &[B]);
    check("PERFORM P WITH TEST AFTER UNTIL B = 5. MOVE 5 TO B. STOP RUN.\nP. CONTINUE.", &[B]);
}

/// XML PARSE performs its procedure for each event, so what one event leaves is there for the next one (Enterprise COBOL 6.4
/// Language Reference SC27-8713-03, pp. 491, 493). A PERFORM does it once.
#[test]
fn a_value_left_for_the_next_event_of_xml_parse() {
    const P: &str = "STOP RUN.\nP. DISPLAY A. MOVE 1 TO A.\nQ. STOP RUN.";
    check(&format!("XML PARSE V PROCESSING PROCEDURE P. {P}"), &[]);
    check(&format!("PERFORM P. {P}"), &[EARLY]);
    // Nothing gives it a value.
    check("XML PARSE V PROCESSING PROCEDURE P. STOP RUN.\nP. DISPLAY A.", &[NEVER]);
    // A procedure which ends the run has no next event.
    check("XML PARSE V PROCESSING PROCEDURE P. STOP RUN.\nP. DISPLAY A. MOVE 1 TO A. STOP RUN.", &[EARLY]);
}

#[test]
fn corresponding_items() {
    const GROUPS: &str = "01 G.\n 02 A PIC 9.\n 02 B PIC 9.\n 02 N PIC X.\n01 H.\n 02 A PIC 9.\n 02 C PIC 9.\n 02 N PIC X.";
    let accesses = |procedure: &str| {
        let m = analyzed(GROUPS, procedure, Options::default());
        let p = &m.programs[0];
        let name = |u: &Use| format!("{} {:?}", p.qualified_name(u.item), u.access);
        p.uses.iter().filter(|u| !u.implicit && u.step.is_some()).map(name).collect::<Vec<_>>()
    };
    assert_eq!(
        accesses("MOVE CORRESPONDING G TO H."),
        ["A OF G Read", "N OF G Read", "A OF H Write", "N OF H Write"]
    );
    // Only numbers.
    assert_eq!(accesses("ADD CORR G TO H."), ["A OF G Read", "A OF H Update"]);
    assert_eq!(accesses("SUBTRACT CORR G FROM H."), ["A OF G Read", "A OF H Update"]);
    check_with(GROUPS, "MOVE SPACES TO G. MOVE CORR G TO H. DISPLAY C A OF H.", &["N is given a value, but it is never used", "C is used, but never given a value"]);
}

#[test]
fn how_statements_use_names() {
    const TABLE: &str = "01 TB.\n 02 E PIC 9 OCCURS 5 INDEXED BY I.\n01 A PIC 9.\n01 B PIC 9 VALUE 1.";
    check_with(TABLE, "SEARCH E VARYING A WHEN E(I) = 1 CONTINUE END-SEARCH.", &[
        "E is used, but never given a value",
        UNUSED,
    ]);
    check("XML GENERATE A FROM B COUNT IN V. DISPLAY A.", &["B is used, but never given a value", "V is given a value, but it is never used"]);
    check("JSON PARSE V INTO A NAME OF A IS 'a'.", &[UNUSED]);
    check("DISPLAY V AT A. CANCEL B.", &[NEVER, "B is used, but never given a value"]);
    // Its length is not its value.
    check("MOVE 1 TO A. MOVE LENGTH OF A TO V. DISPLAY V.", &[UNUSED]);
    check("MOVE LENGTH OF A TO V. DISPLAY V A.", &[NEVER]);
    // So with the function (HRLHLHPDF70O); what tells which part is taken is read.
    check("MOVE 1 TO A. MOVE FUNCTION LENGTH(A) TO V. DISPLAY V.", &[UNUSED]);
    check("MOVE FUNCTION LENGTH(A) TO V. DISPLAY V A.", &[NEVER]);
    check("MOVE FUNCTION LENGTH(V(1:A)) TO V. DISPLAY V.", &[NEVER]);
    check("EXEC CICS SEND TEXT FROM(V) LENGTH(LENGTH OF A) END-EXEC. DISPLAY A.", &[NEVER]);
    check("EXEC CICS READ FILE('X') INTO(WS-PATH) RIDFLD(V) RESP2(A) END-EXEC. DISPLAY WS-PATH.", &[UNUSED]);
    check("CALL 'X' USING BY CONTENT LENGTH OF A.", &[]);
    // A phrase after another one.
    check(
        "MOVE 1 TO A. INSPECT V REPLACING FIRST '1' BY B ALL A BY '2'. DISPLAY V.",
        &["B is used, but never given a value"],
    );
}

/// INDICATING and CONVERTING read their items in JSON GENERATE (c5hUvFM3~REdTprn24lLIg of Visual COBOL 11.0), and give them a
/// value in JSON PARSE, also an item outside the group; IGNORING is no use of its item (rO5PKRtYxXpyRfrc_2cbqw).
#[test]
fn items_of_json_null_c5huvfm3_redtprn24lllig_ro5pkrtyxxpyrfrc_2cbqw() {
    const GROUP: &str = "01 G.\n 02 A PIC X.\n 02 B PIC X.\n 02 N PIC X.\n  88 N-NULL VALUE 'Y' FALSE 'N'.\n01 M PIC X.\n  88 M-NULL VALUE 'Y' FALSE 'N'.\n01 D PIC X(9) VALUE SPACE.";
    let accesses = |statement: &str| {
        let m = analyzed(GROUP, statement, Options::of(Dialect::MicroFocus));
        let p = &m.programs[0];
        let name = |u: &Use| format!("{} {:?}", p.items[u.item].name.as_deref().unwrap_or("FILLER"), u.access);
        p.uses.iter().filter(|u| !u.implicit && u.step.is_some()).map(name).collect::<Vec<_>>()
    };
    assert_eq!(accesses("JSON GENERATE D FROM G INDICATING A IS JSON NULL USING 'Y' IN N."), ["D Write", "G Read", "A Read", "N Read"]);
    assert_eq!(accesses("JSON GENERATE D FROM G INDICATING A NULL N-NULL CONVERTING B NULL SPACE."), ["D Write", "G Read", "A Read", "N Read", "B Read"]);
    assert_eq!(accesses("JSON PARSE D INTO G INDICATING A NULL 'Y' AND 'N' IN M ALSO B NULL N-NULL."), ["D Read", "G Write", "A Write", "M Write", "B Write", "N Write"]);
    assert_eq!(accesses("JSON PARSE D INTO G IGNORING NULL FOR A CONVERTING B NULL SPACE."), ["D Read", "G Write", "B Write"]);
}

/// Pro*COBOL: the name of a descriptor without a colon is a host variable, and the SQL statement
/// reads and writes the items of its group (Pro*COBOL Programmer's Guide 10.2, 10-12 to 10-14;
/// Sample Program 12).
#[test]
fn descriptors_of_pro_cobol() {
    let data = "01 BNDDSC.\n  05 MAXLEN PIC 9.\n  05 FOUND PIC 9.";
    let procedure = "MOVE 5 TO MAXLEN. EXEC SQL DESCRIBE BIND VARIABLES FOR S INTO BNDDSC END-EXEC. DISPLAY FOUND. STOP RUN.";
    let m = analyzed(data, procedure, Options { pro_cobol: true, ..Options::default() });
    let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(found, &[] as &[&str]);
}

/// Pro*COBOL: `SET DESCRIPTOR ... REF INDICATOR = :I` puts the address of the host variable in the
/// descriptor, which FETCH then writes and other statements read (Pro*COBOL Programmer's Guide
/// 10.2, 10-7 and 10-14): the variable is neither unused nor never given a value.
#[test]
fn descriptor_ref_of_pro_cobol() {
    let data = "01 IND PIC 9.";
    let procedure = "EXEC SQL SET DESCRIPTOR 'out' VALUE 2 REF INDICATOR = :IND END-EXEC. STOP RUN.";
    let m = analyzed(data, procedure, Options { pro_cobol: true, ..Options::default() });
    let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(found, &[] as &[&str]);
}

/// The word REF counts only before the name of the item: `:REF1` without it is read, as the page says of SET DESCRIPTOR
/// (Pro*COBOL Programmer's Guide 10.2, 10-7 and 10-14).
#[test]
fn descriptor_item_of_a_host_variable_named_ref() {
    for (item, expected) in [("DATA = :REF1", &["REF1 is used, but never given a value"][..]), ("REF DATA = :REF1", &[])] {
        let m = analyzed("01 REF1 PIC 9.", &format!("EXEC SQL SET DESCRIPTOR 'out' VALUE 1 {item} END-EXEC. STOP RUN."), Options { pro_cobol: true, ..Options::default() });
        let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(found, expected, "{item}");
    }
}

/// SAME RECORD AREA makes the records of its files share their storage (HRLHLHPDF20A), and not a file whose name begins with RECORD. SAME
/// AREA does so with Micro Focus (HRLHLHPDF20A), not with GnuCOBOL, and with IBM not for sequential files (Enterprise COBOL 6.4 Language
/// Reference, PDF p. 184). SAME SORT AREA is about work files.
#[test]
fn same_area_of_a_file_named_record1_hrlhlhpdf20a() {
    use Dialect::{GnuCobol, Ibm, MicroFocus};
    let [plain, of_record, of_sort] = ["SAME AREA FOR RECORD1 F2", "SAME RECORD AREA FOR RECORD1 F2", "SAME SORT AREA FOR RECORD1 F2"];
    for (dialect, clause, is_shared) in [(MicroFocus, plain, true), (MicroFocus, of_record, true), (MicroFocus, of_sort, false), (GnuCobol, plain, false), (GnuCobol, of_record, true), (Ibm, plain, false), (Ibm, of_record, true)] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT RECORD1 ASSIGN TO 'A'.\nSELECT F2 ASSIGN TO 'B'.\nI-O-CONTROL.\n{clause}.\nDATA DIVISION.\nFILE SECTION.\n\
             FD RECORD1.\n01 R1 PIC X.\nFD F2.\n01 R2 PIC X.\nPROCEDURE DIVISION.\nSTOP RUN.\n"
        );
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(dialect));
        let p = &m.programs[0];
        let item = |name: &str| p.items.iter().position(|i| i.name.as_deref() == Some(name)).unwrap();
        assert_eq!(share_storage(p, item("R1"), item("R2")), is_shared, "{dialect:?}, {clause}");
    }
}

/// [MF] An argument in the parentheses after a method is that of the same INVOKE (HRLHLHCLANU045F009), and the invocation does
/// not say whether the method gives it a value (`invoke type MyUtils::CheckByReference(a)`, GUID-6B8BB4BF): so it is neither
/// unused nor never given one, unless it is BY VALUE, BY CONTENT or in an expression.
#[test]
fn arguments_in_parentheses_hrlhlhclanu045f009_guid_6b8bb4bf() {
    let of = |statement: &str| {
        let m = analyzed("01 O OBJECT REFERENCE.\n01 A PIC 9.", &format!("INVOKE O \"new\" RETURNING O. {statement} STOP RUN."), Options::of(Dialect::MicroFocus));
        m.programs[0].issues.iter().filter(|i| i.text.starts_with("A ")).map(|i| i.text.clone()).collect::<Vec<_>>()
    };
    for statement in ["INVOKE O::M(A).", "MOVE 1 TO A. INVOKE O::M(A).", "INVOKE O::M(A). DISPLAY A.", "DISPLAY O::M(A).", "INVOKE O::M(BY REFERENCE A)."] {
        assert_eq!(of(statement), Vec::<String>::new(), "{statement}");
    }
    for statement in ["INVOKE O::M(BY VALUE A).", "INVOKE O::M(BY CONTENT A).", "INVOKE O::M(A + 1).", "DISPLAY O::M(A * 2)."] {
        assert_eq!(of(statement), [NEVER], "{statement}");
    }
}

/// [IBM, MF] What a program gives away is known for both, as a parameter can then be that storage; only for Micro Focus it leads to words in
/// remarks and to edges of the graph (HRLHLHDPF60RU031; Enterprise COBOL 6.4 Language Reference, PDF p. 327).
#[test]
fn storage_given_away_hrlhlhdpf60ru031() {
    let of = |statement: &str, dialect: Dialect| {
        let m = analyzed("01 G.\n 05 A PIC 9.\n01 R REDEFINES G PIC X(4).\n01 B PIC 9.", &format!("{statement} STOP RUN."), Options::of(dialect));
        let p = &m.programs[0];
        let names = cobaltite_semantics::given::reachable(&m)[0].iter().map(|&i| p.items[i].name.clone().unwrap()).collect::<Vec<_>>();
        (names, p.gives_away.is_empty())
    };
    for statement in ["CALL 'X' USING A.", "CALL 'X' USING R.", "CALL 'X' USING BY CONTENT B BY REFERENCE A."] {
        assert_eq!(of(statement, Dialect::Ibm), (vec!["G".to_string()], true), "{statement}");
        assert_eq!(of(statement, Dialect::MicroFocus), (vec!["G".to_string()], false), "{statement}");
        assert_eq!(of(statement, Dialect::GnuCobol), (Vec::new(), true), "{statement}");
    }
    for statement in ["CALL 'X' USING BY CONTENT A.", "CALL 'X' USING BY VALUE A.", "CALL 'X'.", "MOVE 1 TO A."] {
        assert_eq!(of(statement, Dialect::Ibm).0, Vec::<String>::new(), "{statement}");
        assert_eq!(of(statement, Dialect::MicroFocus).0, Vec::<String>::new(), "{statement}");
    }
}

/// A program of Micro Focus which calls another one with an item R after RETURNING, and what is before it in the source, its
/// SPECIAL-NAMES, its header and its statements.
fn returning(before: &str, names: &str, header: &str, statements: &str, rules: Dialect) -> Model {
    let source = format!(
        "{before}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    {names}.\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC 9(5).\nPROCEDURE DIVISION{header}.\n{statements}\n    STOP RUN.\nEND PROGRAM T.\n"
    );
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    analyze(&results.tree.unwrap(), Options::of(rules))
}

/// The item after RETURNING of a CALL is passed to the called program, which can read it, so a value given to it before is not
/// surely unused: with every call convention "the storage for the returning item is allocated in the activating source unit"
/// (HRLHLHDPF602), and with 1024 "The first parameter is always the RETURNING item for the CALL" (HHMXCHMIXL19 of Visual
/// COBOL 11.0). The convention is that of the CALL (HRLHLHPDF804), of the prototype (HRLHLHDPF602) or of DEFAULTCALLS, without
/// a value that of the header (HRCDRHCDIR2M). In other dialects it is only given a value.
#[test]
fn item_after_returning_hrlhlhdpf602_hhmxchmixl19() {
    let names = "CALL-CONVENTION 0 IS STD CALL-CONVENTION 1024 IS RMC CALL-CONVENTION 2 IS OTHER-WAY";
    let call = |of: &str| format!("    MOVE 1 TO R.\n    CALL {of} 'SUB' RETURNING R.");
    let prototype = |set: &str| format!("{set}PROGRAM-ID. SUB IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC 9(5).\nPROCEDURE DIVISION RETURNING L.\nEND PROGRAM SUB.\n");
    let first = "$SET DEFAULTCALLS\"1024\"\n";
    let bare = "$SET DEFAULTCALLS\n";
    let used = |m: &Model| {
        let p = m.programs.last().unwrap();
        let of_call = p.uses.iter().find(|u| u.node.ancestor("callStatement").is_some()).unwrap();
        (of_call.access, of_call.argument, p.issues.iter().any(|i| i.text == "R is given a value, but it is never used"))
    };
    let passed = (Access::Any, Some((0, calls::RETURNED)), false);
    let cases = [
        ("", "", ""), ("", "", "RMC"), (first, "", ""), (first, "", "STD"), (bare, "", ""), (bare, " RMC", ""), (bare, " STD", ""), ("", " RMC", ""),
        (&prototype(first), "", ""), (&prototype(""), "", ""),
        // A convention which cannot be executed: what the program does with the item is not known either.
        ("", "", "OTHER-WAY"),
    ];
    for (before, header, of) in cases {
        assert_eq!(used(&returning(before, names, header, &call(of), Dialect::MicroFocus)), passed, "{before}{header} {of}");
    }
    assert_eq!(used(&returning("", names, "", &call("").replace("RETURNING", "GIVING"), Dialect::MicroFocus)), passed);
    let written = (Access::Write, None, true);
    assert_eq!(used(&returning("", names, "", &call("RMC"), Dialect::GnuCobol)), written);
    assert_eq!(used(&returning("", "DECIMAL-POINT IS COMMA", "", &call(""), Dialect::Ibm)), written);
    // The CALL can give it its first value.
    let m = returning("", names, "", "    CALL 'SUB' RETURNING R.\n    DISPLAY R.", Dialect::MicroFocus);
    let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).filter(|t| t.starts_with("R ")).collect();
    assert_eq!(found, &[] as &[&str]);
}

/// The item can be qualified, an element or a part (HRLHLHPDF804): it is passed, and the subscript only read. What ADDRESS OF
/// names is as before.
#[test]
fn names_after_returning_hrlhlhpdf804() {
    let data = "01 G. 05 R PIC 9(4). 05 I PIC 9 VALUE 1. 05 T PIC 9(4) OCCURS 3.\n01 S PIC X(4).\n01 LONG-ITEM PIC X(200).\n";
    for (name, expected) in [
        // Larger than the system area.
        ("LONG-ITEM", vec![("LONG-ITEM", Access::Any, true)]),
        ("R OF G", vec![("R", Access::Any, true)]),
        ("T(I)", vec![("T", Access::Any, true), ("I", Access::Read, false)]),
        ("S(1:2)", vec![("S", Access::Any, true)]),
        ("ADDRESS OF LK", vec![("LK", Access::Any, false)]),
    ] {
        let m = analyzed(data, &format!("CALL 'SUB' RETURNING {name}."), Options::of(Dialect::MicroFocus));
        let p = &m.programs[0];
        let mut found: Vec<(&str, Access, bool)> =
            p.uses.iter().filter(|u| u.step.is_some() && !u.implicit).map(|u| (p.items[u.item].name.as_deref().unwrap(), u.access, u.argument.is_some())).collect();
        found.sort_by_key(|f| f.1 == Access::Read);
        assert_eq!(found, expected, "{name}");
    }
}

/// The operands which INVOKE passes by reference, "both a sending and receiving operand" (HRLHLHPDF90D), and the item after
/// RETURNING, which has the storage of that of the method, as for a CALL (HRLHLHDPF602): a value before it can be used, one is
/// not needed. The address of an item is taken.
#[test]
fn operands_of_invoke_hrlhlhpdf90d_hrlhlhdpf602() {
    let data = "01 O OBJECT REFERENCE.\n01 R PIC 9(5).\n01 T.\n   05 E PIC 9 OCCURS 5.\n01 I PIC 9 VALUE 1.\nLINKAGE SECTION.\n01 LK PIC 9.\n";
    let of = |operands: &str, dialect: Dialect| {
        let m = analyzed(data, &format!("INVOKE O \"get\" {operands}."), Options::of(dialect));
        let p = &m.programs[0];
        let uses: Vec<String> = p
            .uses
            .iter()
            .filter(|u| u.node.ancestor("invokeStatement").is_some() && p.items[u.item].name.as_deref() != Some("O"))
            .map(|u| format!("{} {:?}{}", p.items[u.item].name.as_deref().unwrap(), u.access, if u.in_out { " in out" } else { "" }))
            .collect();
        let remarks: Vec<String> = p.issues.iter().map(|i| i.text.clone()).filter(|t| t.starts_with("R ")).collect();
        (uses, remarks)
    };
    let one = |text: &str| (vec![text.to_string()], Vec::<String>::new());
    let mf = Dialect::MicroFocus;
    assert_eq!(of("USING R", mf), one("R Any in out"));
    assert_eq!(of("USING BY REFERENCE R", mf), one("R Any in out"));
    assert_eq!(of("RETURNING R", mf), one("R Any in out"));
    assert_eq!(of("USING E(I)", mf).0, ["E Any in out", "I Read"]);
    assert_eq!(of("USING BY CONTENT R", mf).0, ["R Read"]);
    assert_eq!(of("USING BY VALUE R", mf).0, ["R Read"]);
    assert!(of("USING ADDRESS OF LK", mf).0.iter().all(|u| u == "LK Any"));
    let m = analyzed(data, "MOVE 1 TO R. INVOKE O \"get\" RETURNING R.", Options::of(mf));
    assert!(!m.programs[0].issues.iter().any(|i| i.text.starts_with("R ")), "{:?}", m.programs[0].issues);
    // Another dialect does not tell that the method gets it.
    assert_eq!(of("RETURNING R", Dialect::Ibm).0, ["R Write"]);
}

/// [RM] "The GIVING argument is functionally the same as any of the USING arguments" (RM/COBOL Language Reference 12, p. 283):
/// the program can read it, or leave it as it was.
#[test]
fn item_after_giving_of_call_rm() {
    let of = |dialect: Dialect| {
        let m = analyzed("01 R PIC 9(5).\n", "MOVE 1 TO R. CALL \"SUB\" GIVING R.", Options::of(dialect));
        let p = &m.programs[0];
        let u = p.uses.iter().find(|u| u.node.ancestor("callStatement").is_some()).unwrap();
        (u.access, u.in_out, p.issues.iter().filter(|i| i.text.starts_with("R ")).count())
    };
    assert_eq!(of(Dialect::Rm), (Access::Any, true, 0));
}

/// What a block of PL/SQL and a CALL do with their host variables: INTO, `:=` and a bind OUT give a value, an argument may be both,
/// so an earlier value is no condition for it, and what is only read needs one (Pro*COBOL Programmer's Guide 10.2, 6-3 to 6-9 and
/// 6-16; PL/SQL Language Reference 19, chapter 13, p. 78).
#[test]
fn host_variables_of_plsql_and_call() {
    let data = "01 A PIC S9(4) COMP.\n01 B PIC S9(4) COMP.";
    let remarks = |statement: &str| {
        let procedure = format!("EXEC SQL {statement} END-EXEC. STOP RUN.");
        let m = analyzed(data, &procedure, Options { pro_cobol: true, ..Options::default() });
        m.programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
    };
    let none: [&str; 0] = [];
    assert_eq!(remarks("EXECUTE BEGIN P1(:A); END;"), none);
    assert_eq!(remarks("CALL P1(:A)"), none);
    assert_eq!(remarks("CALL P1(:A + 1)"), ["A is used, but never given a value"]);
    assert_eq!(remarks("EXECUTE BEGIN P1(:A + 1); END;"), ["A is used, but never given a value"]);
    assert_eq!(remarks("EXECUTE BEGIN EXECUTE IMMEDIATE 'X' USING IN :A; END;"), ["A is used, but never given a value"]);
    assert_eq!(remarks("EXECUTE BEGIN EXECUTE IMMEDIATE 'X' USING IN OUT :A; END;"), none);
    assert_eq!(remarks("EXECUTE BEGIN :A := 1; END;"), ["A is given a value, but it is never used"]);
    assert_eq!(remarks("EXECUTE BEGIN SELECT X INTO :A FROM T; P1(:A); END;"), none);
}

/// EXECUTE ... USING of a prepared statement: a placeholder of a block of PL/SQL gets a value or gives one, and only its text
/// tells it (Pro*COBOL Programmer's Guide 10.2, 9-22).
#[test]
fn host_variables_of_a_prepared_statement() {
    let remarks = |text: &str, pro_cobol: bool| {
        let prepare = if text.is_empty() { String::new() } else { format!("EXEC SQL PREPARE S1 FROM {text} END-EXEC. ") };
        let procedure = format!("{prepare}EXEC SQL EXECUTE S1 USING :A END-EXEC. STOP RUN.");
        let m = analyzed("01 A PIC S9(4) COMP.\n01 B PIC X(80) VALUE \"X\".", &procedure, Options { pro_cobol, ..Options::default() });
        m.programs[0].issues.iter().map(|i| i.text.clone()).filter(|t| t.starts_with("A ")).collect::<Vec<_>>()
    };
    let none: [&str; 0] = [];
    let unset = ["A is used, but never given a value"];
    for text in [
        "'BEGIN :X := 5; END;'",
        "'declare N NUMBER; begin :X := 5; end;'",
        "'<<L>> BEGIN :X := 5; END;'",
        "'/* C */ BEGIN :X := 5; END;'",
        "'CALL P1(:X)'",
        "'DELETE FROM T RETURNING C INTO :X'",
        "'DELETE FROM T RETURN C INTO :X'",
        // The text is not known, or no PREPARE is in the file.
        ":B",
        "",
    ] {
        assert_eq!(remarks(text, true), none, "{text}");
    }
    assert_eq!(remarks("'DELETE FROM T WHERE C = :X'", true), unset);
    assert_eq!(remarks("'UPDATE T SET BEGIN_AT = :X'", true), unset);
    // Of Db2 and OpenESQL they are inputs.
    assert_eq!(remarks("'DELETE FROM T WHERE C = ?'", false), unset);
}

/// OPEN ... USING of a prepared CALL or block gives its host variables a value, as EXECUTE ... USING does: each is set or used
/// (Pro*COBOL Programmer's Guide 10.2, 9-22); OPEN of a prepared statement which is not a query executes it (11-25). A query reads its
/// place-holders only.
#[test]
fn host_variables_of_a_prepared_call_opened_by_open_using() {
    let of = |text: &str, pro_cobol: bool| {
        let prepare = if text.is_empty() { String::new() } else { format!("EXEC SQL PREPARE S1 FROM {text} END-EXEC. ") };
        let procedure = format!("{prepare}EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC. EXEC SQL OPEN C1 USING :A END-EXEC. STOP RUN.");
        let m = analyzed("01 A PIC S9(4) COMP.\n01 B PIC X(80) VALUE \"X\".", &procedure, Options { pro_cobol, ..Options::default() });
        let p = &m.programs[0];
        let uses: Vec<String> = p.uses.iter().filter(|u| u.step.is_some() && p.items[u.item].name.as_deref() == Some("A")).map(|u| format!("A {:?}{}", u.access, if u.in_out { " in_out" } else { "" })).collect();
        let issues: Vec<String> = p.issues.iter().map(|i| i.text.clone()).filter(|t| t.starts_with("A ")).collect();
        (uses, issues)
    };
    let any = (vec!["A Any in_out".to_string()], Vec::<String>::new());
    for text in ["'CALL P1(:X)'", "'BEGIN :X := 5; END;'"] {
        assert_eq!(of(text, true), any, "{text}");
    }
    // A query reads its place-holders only, and a CALL of another precompiler is an input.
    assert_eq!(of("'SELECT X FROM T WHERE Y = :X'", true), (vec!["A Read".to_string()], vec!["A is used, but never given a value".to_string()]));
    assert_eq!(of("'DELETE FROM T WHERE C = :X'", false), (vec!["A Read".to_string()], vec!["A is used, but never given a value".to_string()]));
}

/// [MF] `T(1)::E(2)` is `E(1 2)`, "DATA-NAME-1::DATA-NAME-2" of HRLHLHCLANU045F001: the same is said of both, whatever the
/// statement does, and nothing of the table T itself.
#[test]
fn names_after_a_group_hrlhlhclanu045f001() {
    let data = "01 G.\n 05 T OCCURS 3.\n  10 E PIC 9 OCCURS 2.\n  10 H PIC 9.\n01 I PIC 9 VALUE 1.";
    let issues = |procedure: &str| analyzed(data, procedure, Options::default()).programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>();
    let (unused, never) = ("E is given a value, but it is never used", "H is used, but never given a value");
    for (statement, expected) in [
        ("MOVE 3 TO #. DISPLAY H(1).", &[unused, never][..]),
        ("COMPUTE # = 1. DISPLAY H(1).", &[unused, never]),
        ("COMPUTE # = # + 1.", &[unused]),
        ("ADD 1 TO #.", &[unused]),
        ("MOVE 3 TO #. DISPLAY #.", &[]),
        ("DISPLAY #.", &["E is used, but never given a value"]),
        ("MULTIPLY 2 BY #.", &[unused]),
        ("DIVIDE 2 INTO #.", &[unused]),
        ("MULTIPLY I BY 2 GIVING #. DISPLAY H(1).", &[unused, never]),
        ("DIVIDE I BY 2 GIVING I REMAINDER #. DISPLAY H(1).", &[unused, never]),
        ("ACCEPT # FROM DAY-OF-WEEK. DISPLAY H(1).", &[unused, never]),
        ("INSPECT I TALLYING # FOR ALL '1'.", &[unused]),
    ] {
        assert_eq!(issues(&statement.replace('#', "T(I)::E(2)")), expected, "{statement}");
        assert_eq!(issues(&statement.replace('#', "E(I 2)")), expected, "{statement}");
    }
}

/// The uses of the items `names` of a program in free form, in the order of the program.
fn uses_of(source: &str, dialect: Option<&str>, options: Options, names: &[&str]) -> Vec<String> {
    let dialect = dialect.map(|d| cobaltite_parser::Dialect::from_name(d).unwrap());
    let config = ParserConfig { format: SourceFormat::FREE, dialect, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let m = analyze(&results.tree.unwrap(), options);
    let p = &m.programs[0];
    let name = |u: &Use| p.items[u.item].name.clone().unwrap_or_default();
    p.uses.iter().filter(|u| names.contains(&name(u).as_str())).map(|u| format!("{} {:?}", name(u), u.access)).collect()
}

/// START of a thread gives the handle and the return code, and reads what USING names (fku0q6E4gsbdnxs7LoAIHg, VC 11.0 en).
#[test]
fn start_of_a_thread_writes_its_status_and_handle_fku0q6e4gsbdnxs7loaihg() {
    for (phrases, expected) in [
        ("USING A RETURNING H STATUS S", ["A Read", "H Write", "S Write"]),
        ("USING A IDENTIFIED BY H STATUS IS S", ["A Read", "H Write", "S Write"]),
    ] {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n01 H USAGE POINTER.\n01 S PIC S9(9) COMP-5.\nPROCEDURE DIVISION.\n    START \"SUB\" {phrases}.\n    STOP RUN.\n");
        let mut uses = uses_of(&source, Some("MF"), Options::of(Dialect::MicroFocus), &["A", "H", "S"]);
        uses.sort();
        assert_eq!(uses, expected, "{phrases}");
    }
    // THR-007: WAIT reads the thread handle (HRLHLHPDFC0D).
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T USAGE THREAD-POINTER.\nPROCEDURE DIVISION.\n    WAIT T.\n    STOP RUN.\n";
    let uses = uses_of(source, Some("MF"), Options::of(Dialect::MicroFocus), &["T"]);
    assert_eq!(uses, ["T Read"]);
}

/// The run-time library of Pro*COBOL reads the flags of the ORACA at each SQL statement which runs, not at a declaration
/// (Programmer's Guide 10.2, 8-18, 8-19).
#[test]
fn sql_statements_read_the_flags_of_the_oraca_8_18_8_19() {
    let of = |sql: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 ORACA.\n   05 ORACCHF PIC S9(9) COMP.\n   05 ORASTXTF PIC S9(9) COMP.\nPROCEDURE DIVISION.\n    {sql}\n    STOP RUN.\n");
        let mut uses = uses_of(&source, None, Options::default(), &["ORACCHF", "ORASTXTF"]);
        uses.sort();
        uses
    };
    assert_eq!(of("EXEC SQL COMMIT END-EXEC. EXEC SQL DELETE FROM T END-EXEC."), ["ORACCHF Read", "ORACCHF Read", "ORASTXTF Read", "ORASTXTF Read"]);
    assert_eq!(of("EXEC SQL DECLARE C CURSOR FOR SELECT X FROM T END-EXEC."), [""; 0]);
}

/// Behind DYNAMIC in ASSIGN the name is that of an item in every dialect, which OPEN reads (HRLHLHPDF209, VC 11.0 ja); without
/// the word it is none for IBM.
#[test]
fn assign_to_dynamic_reads_the_item_hrlhlhpdf209() {
    let of = |to: &str, options: Options| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO {to}.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(9).\nWORKING-STORAGE SECTION.\n01 F-NAME PIC X(9).\nPROCEDURE DIVISION.\n    OPEN INPUT F.\n    STOP RUN.\n");
        uses_of(&source, None, options, &["F-NAME"])
    };
    for options in [Options::default(), Options::of(Dialect::MicroFocus), Options::of(Dialect::Ibm)] {
        assert_eq!(of("DYNAMIC F-NAME", options), ["F-NAME Read"]);
    }
    assert_eq!(of("F-NAME", Options::of(Dialect::Ibm)), [""; 0]);
}

/// Two operands which share storage by their descriptions: undefined for Micro Focus (HRLHLHDPF60RU031, HRLHLHPDFC0B, HRLHLHPDF90C)
/// and IBM (pp. 326 and 327 of the Language Reference of Enterprise COBOL 6.4). Nothing is told where only the run can know it.
#[test]
fn operands_which_share_storage_hrlhlhdpf60ru031() {
    let told = |dialect: Dialect, statement: &str| -> Vec<String> {
        let data = "01 X PIC X(8).\n01 XR REDEFINES X.\n 02 XA PIC X(2).\n 02 XB PIC X(6).\n01 XJ REDEFINES X PIC X(8) JUSTIFIED.\n01 Y PIC X(8).\n01 N PIC 9(4).\n01 NR REDEFINES N.\n 02 N1 PIC 99.\n 02 N2 PIC 99.\n01 N9 REDEFINES N PIC 9(4).\n01 NX REDEFINES N PIC X(4).\n01 M PIC 9.\n01 T.\n 02 TE PIC X OCCURS 8.\n01 I PIC 9.";
        analyzed(data, statement, Options::of(dialect)).programs[0]
            .issues
            .iter()
            .filter(|i| i.id == "check.storage.shared")
            .map(|i| {
                assert!(i.text.contains("URR061"), "{}", i.text);
                i.text.split(',').next().unwrap().to_string()
            })
            .collect()
    };
    let (mf, ibm) = (Dialect::MicroFocus, Dialect::Ibm);
    for (statement, in_mf, in_ibm) in [
        ("MOVE XB TO X.", "MOVE with XB and X", "MOVE with XB and X"),
        ("ADD N1 TO N.", "ADD with N1 and N", "ADD with N1 and N"),
        ("STRING XB DELIMITED BY SIZE INTO X.", "STRING with XB and X", "STRING with XB and X"),
        ("UNSTRING X DELIMITED BY 'c' INTO XB Y.", "UNSTRING with X and XB", "UNSTRING with X and XB"),
        ("INSPECT X REPLACING ALL 'a' BY XA.", "INSPECT with XA and X", "INSPECT with XA and X"),
        // INSPECT TALLYING: a pattern or a BEFORE/AFTER text of a phrase with a counter of another, and IBM's item with its text.
        ("INSPECT Y TALLYING M FOR ALL N9 N FOR ALL 'b'.", "INSPECT with N9 and N", "INSPECT with N9 and N"),
        ("INSPECT X TALLYING M FOR ALL 'a' N FOR CHARACTERS BEFORE XA.", "", "INSPECT with XA and X"),
        ("INSPECT X TALLYING M FOR ALL 'a' N FOR CHARACTERS BEFORE X.", "", "INSPECT with X and X"),
        // The same byte: another data description entry for Micro Focus, told by IBM.
        ("MOVE XA TO X.", "MOVE with XA and X", ""),
        ("MOVE XR TO XA.", "MOVE with XR and XA", ""),
        ("MOVE X TO XR.", "MOVE with X and XR", ""),
        // Depends on BYTE-MODE-MOVE; and on the characters.
        ("MOVE X TO XB.", "", ""),
        ("MOVE X TO X.", "", ""),
        ("ADD N TO N.", "", ""),
        ("MOVE XA TO XB.", "", ""),
        ("MOVE XB TO Y.", "", ""),
        // To the end of a justified item, and a number to characters: no such MOVE is told by IBM.
        ("MOVE XA TO XJ.", "MOVE with XA and XJ", "MOVE with XA and XJ"),
        ("MOVE N TO NX.", "MOVE with N and NX", "MOVE with N and NX"),
        // Each a statement of its own for Micro Focus (HRLHLHDPF60RU032); all operands for IBM (p. 326).
        ("ADD 1 TO N N9.", "", "ADD with N9 and N"),
        // What only gets something, and one counter twice.
        ("INSPECT Y TALLYING M FOR ALL 'a' M FOR ALL 'b'.", "", ""),
        ("UNSTRING Y DELIMITED BY 'c' INTO X COUNT IN M X COUNT IN M.", "", ""),
        ("MOVE XB(1:2) TO X.", "", ""),
        ("MOVE TE(I) TO TE(1).", "", ""),
    ] {
        for (dialect, expected) in [(mf, in_mf), (ibm, in_ibm)] {
            assert_eq!(told(dialect, statement).join("; "), expected, "{dialect:?} {statement}");
        }
        assert!(told(Dialect::GnuCobol, statement).is_empty(), "{statement}");
    }
    // SET (SHS-084, 085 and 212; HRLHLHPDFC03; Enterprise COBOL 6.4 Language Reference, PDF p. 468): the programs of design/probes. What is
    // between items by their descriptions is told, and nothing where the operands are one item, where two only get something (stz), or
    // which only the run knows: a subscript, a parameter, an address.
    let of_probe = |dialect: Dialect, name: &str| -> String {
        let source = std::fs::read_to_string(format!("{}/../../design/probes/shared-storage/{name}.cbl", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{name}: {:?}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(dialect));
        let shared: Vec<_> = m.programs.iter().flat_map(|p| &p.issues).filter(|i| i.id == "check.storage.shared").collect();
        assert!(shared.iter().all(|i| i.certainty == Certainty::Unsure), "{name}");
        shared.iter().map(|i| i.text.split(',').next().unwrap()).collect::<Vec<_>>().join("; ")
    };
    for (name, expected) in [
        ("set1", "SET with P1 and P2"),
        ("sei", "SET with I1 and I2"),
        ("seq", "SET with Q1 and Q2"),
        ("sem", "SET with Q1 and Q2"),
        ("stx", "SET with IA and IB"),
        ("ste", "SET with P1 and P2"),
        ("stn", "SET with NM and P1"),
        ("sto", "SET with O1 and O2"),
        ("stu", "SET with IA and IB"),
        // Told too where the record may have no address then (SHS-210).
        ("str", "SET with A and B"),
    ] {
        assert_eq!([mf, ibm].map(|d| of_probe(d, name)), [expected; 2], "{name}");
        assert_eq!(of_probe(Dialect::GnuCobol, name), "", "{name}");
    }
    for name in [
        "ses", "sea", "stv", "st2", "stl", "stm", "stp", "stj", "sty", "stw", "stc", "sta", "sod", "svn", "svo", "svk", "svq", "svr", "stt", "sqa", "sqb", "sdk", "soe",
    ] {
        assert_eq!([mf, ibm].map(|d| of_probe(d, name)), [""; 2], "{name}");
    }
    for name in ["sek", "stq", "sub", "stz"] {
        assert_eq!(of_probe(mf, name), "", "{name}");
    }
    assert_eq!(of_probe(mf, "seu"), "SET with QN and Q1");
}

/// Of the statements for files only the record with FROM or INTO is a pair (HRLHLHPDFB02, HRLHLHPDFB04, HRLHLHPDFC0E, HRLHLHPDFB03,
/// HRLHLHPDFB05): not FILE STATUS, the lines of ADVANCING, or the item with the length of the record.
#[test]
fn records_which_share_storage_hrlhlhpdfb02_hrlhlhpdfb04_hrlhlhpdfc0e_hrlhlhpdfb03_hrlhlhpdfb05() {
    let told = |dialect: Dialect, statement: &str| -> Vec<String> {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO 'F' FILE STATUS IS FS.\nSELECT S ASSIGN TO 'S'.\nSELECT O ASSIGN TO 'O' FILE STATUS IS R2.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 8 DEPENDING ON LEN.\n01 R.\n 02 RA PIC X(6).\n 02 RN PIC 99.\n01 R2 PIC XX.\n\
             SD S.\n01 SR.\n 02 SA PIC X(4).\n 02 SB PIC X(4).\nFD O.\n01 OREC PIC X(8).\n\
             WORKING-STORAGE SECTION.\n01 WS.\n 02 WA PIC X(4).\n 02 LEN PIC 99.\n 02 FS PIC XX.\n01 LINE-AREA.\n 02 LA PIC X(6).\n 02 SPACING-N PIC 99.\n\
             PROCEDURE DIVISION.\n{statement}\n"
        );
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(dialect));
        let shared = m.programs[0].issues.iter().filter(|i| i.id == "check.storage.shared");
        shared.map(|i| i.text.split(',').next().unwrap().to_string()).collect()
    };
    for (statement, expected) in [
        ("READ F INTO RA AT END CONTINUE.", "READ with R and RA"),
        ("READ F INTO R AT END CONTINUE.", "READ with R and R"),
        // FILE STATUS and the length are in WS; the FILE STATUS of O is in the record of F.
        ("READ F INTO WS AT END CONTINUE.", ""),
        ("READ O INTO R AT END CONTINUE.", ""),
        ("READ F AT END CONTINUE.", ""),
        ("RETURN S INTO SB AT END CONTINUE.", "RETURN with SR and SB"),
        ("RETURN S INTO WS AT END CONTINUE.", ""),
        ("WRITE R FROM RA.", "WRITE with RA and R"),
        ("WRITE R FROM R.", "WRITE with R and R"),
        ("WRITE R FROM R2 AFTER ADVANCING SPACING-N LINES.", "WRITE with R2 and R"),
        ("WRITE R FROM LINE-AREA AFTER ADVANCING SPACING-N LINES.", ""),
        ("WRITE R AFTER ADVANCING RN LINES.", ""),
        ("WRITE R FROM LINE-AREA AFTER ADVANCING RN LINES.", ""),
        ("REWRITE R FROM RA.", "REWRITE with RA and R"),
        ("REWRITE R FROM WS.", ""),
        ("REWRITE R.", ""),
        ("RELEASE SR FROM SB.", "RELEASE with SB and SR"),
        ("RELEASE SR FROM WS.", ""),
        ("RELEASE SR.", ""),
    ] {
        for dialect in [Dialect::MicroFocus, Dialect::Ibm] {
            assert_eq!(told(dialect, statement).join("; "), expected, "{dialect:?} {statement}");
        }
        assert!(told(Dialect::GnuCobol, statement).is_empty(), "{statement}");
    }
}

/// ACCEPT with TIME-OUT AFTER reads the item of the time and gives a value to that which is typed (HRLHLHPDF801 of
/// Enterprise Developer 2.1).
#[test]
fn time_out_of_accept_hrlhlhpdf801() {
    check("ACCEPT A AT 0101 WITH TIME-OUT AFTER B.", &[UNUSED, "B is used, but never given a value"]);
    check("MOVE 5 TO B. ACCEPT A AT 0101 WITH TIME-OUT AFTER B. DISPLAY A.", &[]);
}

/// The remarks for Micro Focus, with directives.
fn of_micro_focus(directives: &str, procedure: &str) -> Vec<String> {
    let source = format!("{directives}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{ITEMS}\nPROCEDURE DIVISION.\n{procedure}\n");
    let config = ParserConfig { format: SourceFormat::FREE, dialect: Some(cobaltite_parser::Dialect::from_name("MF").unwrap()), ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus)).programs[0].issues.iter().map(|i| i.text.clone()).collect()
}

/// DFL-921, 922. An ACCEPT from the screen shows the item first ("Predisplay of all fields before any data entry is allowed. This is the
/// default", uiadcf of Server Express 4.0 SP2; HRLHLHPDF801), so what was there is used. It needs no value there, but with UPDATE.
#[test]
fn old_contents_of_accept_hrlhlhpdf801_uiadcf() {
    let forms = ["ACCEPT A AT 0101.", "ACCEPT A AT LINE 1 COLUMN 1.", "ACCEPT A WITH HIGHLIGHT.", "ACCEPT A FROM CRT.", "ACCEPT A MODE IS BLOCK.", "ACCEPT A ON EXCEPTION CONTINUE END-ACCEPT."];
    for form in forms {
        assert_eq!(of_micro_focus("", &format!("MOVE 1 TO A. {form} STOP RUN.")), NOTHING, "{form}");
        // What is typed and not used is no remark either: the statement itself used the item.
        assert_eq!(of_micro_focus("", &format!("{form} STOP RUN.")), NOTHING, "{form}");
        assert_eq!(of_micro_focus("", &format!("{form} DISPLAY A. STOP RUN.")), NOTHING, "{form}");
    }
    assert_eq!(of_micro_focus("", "ACCEPT A AT 0101 WITH UPDATE. STOP RUN."), [NEVER]);
    // ADD uses A where nothing has given it a value.
    assert_eq!(of_micro_focus("", "ADD 1 TO A. ACCEPT A AT 0101. STOP RUN."), [EARLY]);
    // Another item stays without a use.
    assert_eq!(of_micro_focus("", "MOVE 1 TO A B. ACCEPT A AT 0101. STOP RUN."), ["B is given a value, but it is never used"]);
}

/// DFL-923. Not from the screen (HRLHLHPDF801), or with MS, whose field starts as spaces (HRLHLHDMSO01U909): the old contents are not used.
#[test]
fn old_contents_which_accept_does_not_show_hrlhlhpdf801_hrlhlhdmso01u909() {
    for form in ["ACCEPT A.", "ACCEPT A FROM CONSOLE.", "ACCEPT A FROM DATE.", "ACCEPT A FROM COMMAND-LINE."] {
        assert_eq!(of_micro_focus("", &format!("MOVE 1 TO A. {form} STOP RUN.")), [UNUSED], "{form}");
    }
    assert_eq!(of_micro_focus("$SET MS\n", "MOVE 1 TO A. ACCEPT A AT 0101. STOP RUN."), [UNUSED]);
    assert_eq!(of_micro_focus("$SET MS\n", "MOVE 1 TO A. ACCEPT A AT 0101 WITH UPDATE. STOP RUN."), NOTHING);
    assert_eq!(of_micro_focus("$SET MS\n$SET NOMS\n", "MOVE 1 TO A. ACCEPT A AT 0101. STOP RUN."), NOTHING);
}

/// The remarks of the first program about its items, without those of the test's own.
fn remarks_of(data: &str, procedure: &str, options: Options) -> Vec<String> {
    analyzed(data, procedure, options).programs[0].issues.iter().map(|i| i.text.clone()).collect()
}

const NOTHING: [&str; 0] = [];

/// DFL-948. The count of a table is an implicit read of what is behind it, where that moves (Enterprise COBOL 6.4 Language Reference
/// SC27-8713-03, p. 206; HRLHLHPDF40F for ODOSLIDE; after-variable-table of GC+IBM.toml, measured), so the remarks are as without it.
#[test]
fn counts_behind_a_table_and_of_all_p206_hrlhlhpdf40f() {
    let data = "01 N PIC 9.\n01 G.\n   05 E PIC 9 OCCURS 1 TO 5 DEPENDING ON N.\n   05 TAIL PIC X(3).\n";
    let moved = "MOVE 4 TO N. MOVE '>>>' TO TAIL. DISPLAY TAIL. STOP RUN.";
    let of = |name: &str, directives: &str, procedure: &str| {
        let source = format!("{directives}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}PROCEDURE DIVISION.\n{procedure}\n");
        let config = ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name(name.split('+').next().unwrap()), ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let rules = std::sync::Arc::new(Rules::load(&[name.to_string()], std::path::Path::new("")).unwrap());
        let m = analyze(&results.tree.unwrap(), Options { rules, ..Default::default() });
        let p = &m.programs[0];
        let counts = p.uses.iter().filter(|u| u.implicit && u.step.is_some() && p.items[u.item].name.as_deref() == Some("N")).count();
        (counts, p.issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>())
    };
    for (name, directives, counts) in [("IBM", "", 2), ("MF", "$SET ODOSLIDE\n", 2), ("GC+IBM", "", 2), ("MF", "", 0)] {
        assert_eq!(of(name, directives, moved), (counts, Vec::new()), "{name} {directives}");
    }
    let never = |item: &str| format!("{item} is used, but never given a value");
    assert_eq!(of("IBM", "", "DISPLAY TAIL. IF FUNCTION SUM(E(ALL)) > 1 CONTINUE END-IF. STOP RUN."), (2, vec![never("TAIL"), never("E")]));
}

/// DFL-866 to 871. The item of INVOKE ... AS is the instance data of the method, which can set it and read it ("setValue", clintr0k of
/// Server Express 4.0 SP2; 18.2.2 of opfwin, Server Express 2.0), also a group, an occurrence or a redefined item.
#[test]
fn data_of_invoke_as_clintr0k_opfwin_18_2_2() {
    let data = "01 A PIC X(4).\n01 R REDEFINES A PIC X(4).\n01 G.\n   05 G1 PIC X(4).\n01 T.\n   05 E PIC X(4) OCCURS 3.\n01 C OBJECT REFERENCE.\n01 Q PIC X(4) VALUE \"NEW\".\n01 L PIC S9(9) COMP-5.\n";
    let of = |procedure: &str| remarks_of(data, procedure, Options::of(Dialect::MicroFocus));
    let send = |item: &str| format!("INVOKE {item} AS C \"setValue\" USING Q.");
    // 866: without a value before; 867: the method is not looked up; 870: a value which only the method can read.
    assert_eq!(of(&format!("{} DISPLAY A.", send("A"))), NOTHING);
    assert_eq!(of("INVOKE A AS C \"size\" RETURNING L."), NOTHING);
    assert_eq!(of(&format!("MOVE \"x\" TO A. {} STOP RUN.", send("A"))), NOTHING);
    // 868: used before; without the STOP RUN a second call has the value of the first.
    assert_eq!(of(&format!("DISPLAY A. {} STOP RUN.", send("A"))), ["A is used before it is given a value"]);
    // 869: a group and an item in it, an occurrence, and what redefines it.
    for (item, shown) in [("G", "G1"), ("G1", "G"), ("E(2)", "E(1)"), ("E(1)", "T"), ("A", "R"), ("R", "A")] {
        assert_eq!(of(&format!("{} DISPLAY {shown}.", send(item))), NOTHING, "{item} {shown}");
    }
    // 871: without the INVOKE.
    assert_eq!(of("MOVE \"x\" TO A. DISPLAY L. STOP RUN."), ["A is given a value, but it is never used", "L is used, but never given a value"]);
}

/// What an INVOKE does with the names in it: `item access`, with `in out` where the method gets the storage.
fn uses_of_invoke(data: &str, invoke: &str, dialect: Dialect) -> Vec<String> {
    let m = analyzed(data, invoke, Options::of(dialect));
    let p = &m.programs[0];
    let of = |u: &&Use| u.node.ancestor("invokeStatement").is_some();
    p.uses.iter().filter(of).map(|u| format!("{} {:?}{}", p.items[u.item].name.as_deref().unwrap(), u.access, if u.in_out { " in out" } else { "" })).collect()
}

/// DFL-837, 838, 843, 844 and LKP-165. An object reference before AS is only read, with a subscript, a comment or a line between; the
/// address of an item is no data of the method (NetCOBOL Language Reference V12.2, 11.3.3.3; HRLHLHPDF90D).
#[test]
fn what_stands_before_as_of_invoke_hrlhlhpdf90d() {
    let data = "01 X PIC X(4).\n01 OB OBJECT REFERENCE.\n01 T.\n   05 OT OBJECT REFERENCE OCCURS 3.\n   05 E PIC X(4) OCCURS 3.\n01 I PIC 9 VALUE 1.\n01 C OBJECT REFERENCE.\n01 Q PIC X(4).\n";
    let of = |invoke: &str| uses_of_invoke(data, invoke, Dialect::MicroFocus);
    assert_eq!(of("INVOKE X AS C \"m\"."), ["X Any in out", "C Read"]);
    assert_eq!(of("INVOKE X *> text\n\n AS C \"m\"."), ["X Any in out", "C Read"]);
    assert_eq!(of("INVOKE E(I) AS C \"m\"."), ["E Any in out", "I Read", "C Read"]);
    assert_eq!(of("INVOKE OB AS C \"m\"."), ["OB Read", "C Read"]);
    assert_eq!(of("INVOKE OT(I) AS C \"m\"."), ["OT Read", "I Read", "C Read"]);
    assert_eq!(of("INVOKE OB AS OBJECT \"m\" USING Q."), ["OB Read", "Q Any in out"]);
    // The same item as an argument and by value.
    assert_eq!(of("INVOKE X AS C \"m\" USING X BY VALUE I RETURNING X."), ["X Any in out", "C Read", "X Any in out", "I Read", "X Any in out"]);
}

/// DFL-874 to 878. An SQLDA of Db2 or OpenESQL without a colon is the item which it is with one (SC27-8859-02, p. 1985; "the colon is
/// optional", ELF1742952514882, WYI1742952484157, XHP1742952515067 and XTH1742952515813 of Enterprise Developer 11.0); the name of a
/// descriptor of ANSI dynamic SQL is none.
#[test]
fn an_sqlda_without_a_colon_sc27_8859_p1985() {
    let data = "01 DA.\n   05 SQLDAID PIC X(8).\n   05 SQLDABC PIC S9(9) COMP.\n   05 SQLN PIC S9(4) COMP.\n   05 SQLD PIC S9(4) COMP.\n01 Q PIC X(9).\n";
    let texts = |options: &Options, procedure: &str| remarks_of(data, procedure, options.clone());
    let db2 = Options::default();
    let open_esql = Options { open_esql: true, ..Options::of(Dialect::MicroFocus) };
    for options in [&db2, &open_esql] {
        for name in ["DA", ":DA"] {
            let sql = |s: &str| format!("EXEC SQL {} END-EXEC.", s.replace('@', name));
            for fill in ["DESCRIBE S2 INTO @", "DESCRIBE SELECT LIST FOR S2 INTO @", "DESCRIBE BIND VARIABLES FOR S2 INTO @", "DESCRIBE CURSOR C4 INTO @", "PREPARE S2 INTO @ FROM 'SELECT 1 FROM T'"] {
                assert_eq!(texts(options, &format!("MOVE 3 TO SQLN. {} DISPLAY SQLD.", sql(fill))), NOTHING, "{fill} {name}");
                assert_eq!(texts(options, &format!("DISPLAY SQLD. {} STOP RUN.", sql(fill))), ["SQLD is used before it is given a value"], "{fill} {name}");
            }
            for used in ["OPEN C4 USING DESCRIPTOR @", "FETCH C4 USING DESCRIPTOR @", "FETCH C4 INTO DESCRIPTOR @", "EXECUTE S2 USING DESCRIPTOR @", "EXECUTE S2 INTO DESCRIPTOR @"] {
                let m = analyzed(data, &sql(used), options.clone());
                let p = &m.programs[0];
                let found: Vec<_> = p.uses.iter().filter(|u| p.items[u.item].name.as_deref() == Some("DA")).map(|u| (u.access, u.in_out)).collect();
                assert_eq!(found, [(Access::Any, false)], "{used} {name}");
            }
        }
        // 876: no statement of SQL names it.
        assert_eq!(texts(options, "MOVE 3 TO SQLN. DISPLAY SQLD."), ["SQLN is given a value, but it is never used", "SQLD is used, but never given a value"]);
        // 877 and 878: not described; and where the name is that of a descriptor.
        let undefined = |statement: &str| {
            let m = analyzed("01 N PIC S9(9) COMP.\n", &format!("EXEC SQL {statement} END-EXEC."), options.clone());
            m.programs[0].references.iter().filter(|r| r.outcome == Outcome::Undefined).map(|r| r.name.clone()).collect::<Vec<_>>()
        };
        for name in ["DA", ":DA"] {
            assert_eq!(undefined(&format!("DESCRIBE S2 INTO {name}")), ["DA"]);
        }
        for statement in ["GET DESCRIPTOR D1 :N = COUNT", "ALLOCATE DESCRIPTOR D1", "DEALLOCATE DESCRIPTOR D1", "FETCH C1 USING SQL DESCRIPTOR LOCAL D1", "OPEN C1 USING DESCRIPTOR GLOBAL D1", "DESCRIBE S2 USING DESCRIPTOR D1"] {
            assert_eq!(undefined(statement), NOTHING, "{statement}");
        }
    }
}

const LOCATORS: &str = "01 CL SQL-CLOB.\n01 RID SQL-ROWID.\n01 RC PIC X(18).\n01 IND PIC S9(4) COMP.\n01 I PIC S9(4) COMP.\n01 TT.\n   05 TC SQL-CLOB OCCURS 3.\n\
    01 GL.\n   05 GX PIC X(4).\n   05 GI.\n      10 GC SQL-CLOB.\n      10 GR SQL-ROWID.\n   05 GD REDEFINES GI.\n      10 GB SQL-BLOB.\n      10 FILLER PIC X(4).\n   05 GU SQL-CURSOR.\n01 CX PIC X(4).\n";

/// What an EXEC SQL of Pro*COBOL does with the items which it names, `i` before an implicit use.
fn uses_of_sql(statement: &str) -> Vec<String> {
    let m = analyzed(LOCATORS, &format!("EXEC SQL {statement} END-EXEC."), Options { pro_cobol: true, ..Options::of(Dialect::MicroFocus) });
    let p = &m.programs[0];
    let mut all: Vec<String> = p.uses.iter().filter(|u| u.step.is_some()).map(|u| format!("{}{} {:?}", if u.implicit { "i" } else { "" }, p.items[u.item].name.as_deref().unwrap_or("FILLER"), u.access)).collect();
    all.sort();
    all
}

/// DFL-853 to 857, 885 to 887. INTO of SELECT, FETCH and RETURNING reads the locator which ALLOCATE has put there (Pro*COBOL
/// Programmer's Guide 10.2, 4-26, 5-13, 13-5, 13-6, E-7): the target alone, and each locator in a group once.
#[test]
fn locators_which_into_fills_13_5() {
    assert_eq!(uses_of_sql("SELECT C INTO :CL FROM T"), ["CL Update"]);
    assert_eq!(uses_of_sql("SELECT C INTO CL FROM T"), ["CL Update"]);
    assert_eq!(uses_of_sql("SELECT C INTO :CL:IND FROM T"), ["CL Update", "IND Write"]);
    assert_eq!(uses_of_sql("SELECT ROWID INTO :RC FROM T"), ["RC Write"]);
    assert_eq!(uses_of_sql("SELECT C INTO :CL FROM T WHERE ROWID = :RID"), ["CL Update", "RID Read"]);
    assert_eq!(uses_of_sql("FETCH C1 INTO :TC, :CL"), ["CL Update", "TC Update"]);
    assert_eq!(uses_of_sql("UPDATE T SET A = 1 RETURNING C, ROWID INTO :CL, :RID"), ["CL Update", "RID Update"]);
    // The table and the group around the redefined items; no cursor variable, and nothing for an item which is no locator.
    assert_eq!(uses_of_sql("SELECT A, C, ROWID INTO :GL FROM T"), ["GL Write", "iGB Update", "iGC Update", "iGR Update"]);
    assert_eq!(uses_of_sql("SELECT C, D, E INTO :TT FROM T"), ["TT Write", "iTC Update"]);
    // Where no page tells of a read.
    for statement in ["EXECUTE S1 INTO :CL", "CALL F(1) INTO :CL", "GET DESCRIPTOR 'O' VALUE 1 :CL = DATA", "ALLOCATE :CL"] {
        assert_eq!(uses_of_sql(statement), ["CL Write"], "{statement}");
    }
    for block in ["SELECT C INTO :CL FROM T;", "FETCH C1 INTO :CL;", ":CL := EMPTY_CLOB();", "INSERT INTO T VALUES (1) RETURNING C INTO :CL;", "EXECUTE IMMEDIATE 'X' USING OUT :CL;"] {
        assert_eq!(uses_of_sql(&format!("EXECUTE BEGIN {block} END;")), ["CL Write"], "{block}");
    }
    assert_eq!(uses_of_sql("EXECUTE DECLARE N NUMBER; BEGIN SELECT C INTO :CL FROM T; END;"), ["CL Write"]);
}

/// DFL-879. No remark for a locator, with ALLOCATE and without; one on the group stays, and what shares the storage of an allocated one
/// has its value (Pro*COBOL Programmer's Guide 10.2, 13-5).
#[test]
fn remarks_beside_locators_13_5() {
    let data = "01 CL SQL-CLOB.\n01 CR REDEFINES CL PIC X(4).\n01 GL.\n   05 GC SQL-CLOB.\n   05 GR SQL-ROWID.\n01 CX PIC X(4).\n";
    let rules = |procedure: &str| {
        let mut options = Options { pro_cobol: true, ..Options::of(Dialect::MicroFocus) };
        // The length of a locator is known.
        let mut rules = (*options.rules).clone();
        rules.platform = Some(Platform::Windows);
        options.rules = rules.into();
        remarks_of(data, procedure, options)
    };
    let sql = |s: &str| format!("EXEC SQL {s} END-EXEC. ");
    let (allocate, select) = (sql("ALLOCATE :CL"), sql("SELECT C INTO :CL FROM T"));
    let group = sql("SELECT C, ROWID INTO :GL FROM T");
    assert_eq!(rules(&format!("{allocate}{select}")), NOTHING);
    assert_eq!(rules(&select), NOTHING);
    assert_eq!(rules(&format!("{allocate}{select}{}", sql("LOB CLOSE :CL"))), NOTHING);
    assert_eq!(rules(&format!("{allocate}{select}MOVE CR TO CX. DISPLAY CX.")), NOTHING);
    assert_eq!(rules(&group), ["GL is given a value, but it is never used"]);
    assert_eq!(rules(&format!("{group}DISPLAY GL.")), NOTHING);
}

/// DAT-972 (HRLHLHPDFA02 of Enterprise Developer 2.1): MOVE of an address uses its operands as the SET which does the same.
#[test]
fn uses_of_an_address_in_move_are_those_of_set_hrlhlhpdfa02() {
    let of = |statements: &str| {
        let data = "01 A PIC X(4).\n01 P POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).\n";
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}PROCEDURE DIVISION.\n{statements}\nGOBACK.\n");
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        let p = &m.programs[0];
        let mut found: Vec<(Option<String>, Access, Option<usize>)> = p.uses.iter().filter(|u| !u.implicit).map(|u| (p.items[u.item].name.clone(), u.access, u.step)).collect();
        found.sort_by_key(|(name, _, step)| (*step, name.clone()));
        found
    };
    let set = of("SET P TO ADDRESS OF A\nSET ADDRESS OF L TO P");
    let access = |name: &str| set.iter().filter(|(n, ..)| n.as_deref() == Some(name)).map(|(_, a, _)| *a).collect::<Vec<_>>();
    assert_eq!((access("A"), access("L"), access("P")), (vec![Access::Any], vec![Access::Any], vec![Access::Write, Access::Read]));
    assert_eq!(of("MOVE ADDRESS OF A TO P\nMOVE P TO ADDRESS OF L"), set);
}
