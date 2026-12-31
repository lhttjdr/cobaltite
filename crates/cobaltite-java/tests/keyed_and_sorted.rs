//! Indexed and relative files, SORT and MERGE: they have to display and write
//! the same in Java as with the interpreter.

mod common;

use cobaltite_semantics::Dialect;
use common::{check_groups_by, translated, with_files};

/// `#` stands for the number of the program, so that each has its own files.
fn check(what: &str, select: &str, files: &str, data: &str, programs: &[&str], files_there: &[(&str, &[u8])]) {
    let one = |(i, p): (usize, &&str)| {
        vec![with_files(&format!("{}{i}", what.to_uppercase()), select, files, data, p).replace('#', &i.to_string())]
    };
    let groups = programs.iter().enumerate().map(one).collect::<Vec<_>>();
    for (dialect, by) in [(Dialect::Ibm, "ibm"), (Dialect::GnuCobol, "gc")] {
        check_groups_by(&format!("{what}-{by}"), &groups, files_there, dialect);
    }
}


const CUSTOMERS: &str = "SELECT C ASSIGN TO '@/c#' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY C-ID ALTERNATE RECORD KEY C-CITY WITH DUPLICATES.";
const CUSTOMER: &str = "FD C.\n01 CUSTOMER.\n 05 C-ID.\n  10 C-AREA PIC X.\n  10 C-NO PIC 9(2).\n 05 C-CITY PIC X(4).\n 05 C-PAY PIC S9(3)V99 COMP-3.";
const DATA: &str = "01 FS PIC XX VALUE SPACES.\n01 EOF PIC X VALUE 'N'.\n01 N PIC 99 VALUE 0.\n01 PARTS.\n 05 P1 PIC X(3).\n 05 P2 PIC X(8).";
const FILL: &str = "OPEN OUTPUT C. MOVE 'B' TO C-AREA MOVE 1 TO C-NO MOVE 'ROME' TO C-CITY MOVE 1.5 TO C-PAY WRITE CUSTOMER.
    MOVE 'A' TO C-AREA MOVE 7 TO C-NO MOVE 'OSLO' TO C-CITY MOVE -2 TO C-PAY WRITE CUSTOMER. MOVE 3 TO C-NO MOVE 'ROME' TO C-CITY WRITE CUSTOMER. CLOSE C.";
const SHOW: &str = "SHOW SECTION. S1. MOVE 'N' TO EOF. PERFORM 9 TIMES READ C NEXT AT END MOVE 'Y' TO EOF NOT AT END DISPLAY C-ID C-CITY C-PAY END-READ END-PERFORM.";

#[test]
fn indexed() {
    let with_fill = |p: &str| format!("MAIN SECTION. M1. {} {p} STOP RUN. {SHOW}", FILL);
    let programs = [
        // In the order of each key.
        "OPEN INPUT C. PERFORM SHOW. MOVE LOW-VALUES TO C-CITY. START C KEY NOT < C-CITY. PERFORM SHOW. CLOSE C.",
        // By a key.
        "OPEN I-O C. MOVE 'A07' TO C-ID. READ C INVALID KEY DISPLAY 'NO' NOT INVALID KEY DISPLAY C-CITY END-READ. MOVE 9 TO C-NO. READ C INVALID KEY DISPLAY 'NONE ' C-NO C-CITY.
         MOVE 'ROME' TO C-CITY. READ C INTO PARTS KEY C-CITY INVALID KEY DISPLAY 'NO' END-READ. DISPLAY P1 C-ID. READ C NEXT. DISPLAY C-ID.
         MOVE 'PARI' TO C-CITY. READ C KEY IS C-CITY INVALID KEY DISPLAY 'NO PARIS'. MOVE 'B01' TO C-ID. READ C. DISPLAY C-PAY. CLOSE C.",
        // Changes.
        "OPEN I-O C. MOVE 'B01' TO C-ID. READ C. ADD 1 TO C-PAY. MOVE 'OSLO' TO C-CITY. REWRITE CUSTOMER INVALID KEY DISPLAY 'NO' END-REWRITE. MOVE 'A03' TO C-ID. DELETE C INVALID KEY DISPLAY 'NO' NOT INVALID KEY DISPLAY 'GONE' END-DELETE.
         DELETE C INVALID KEY DISPLAY 'NOT THERE'. REWRITE CUSTOMER INVALID KEY DISPLAY 'NOT THERE'. MOVE 'B01' TO C-ID. WRITE CUSTOMER INVALID KEY DISPLAY 'TWICE' NOT INVALID KEY DISPLAY 'NO'.
         MOVE 'C01' TO C-ID. WRITE CUSTOMER NOT INVALID KEY DISPLAY 'NEW'. MOVE LOW-VALUES TO C-ID. START C KEY > C-ID. PERFORM SHOW. CLOSE C.",
        // By the first part of a key.
        "OPEN INPUT C. MOVE 'A' TO C-AREA. START C KEY > C-AREA INVALID KEY DISPLAY 'NO' END-START. PERFORM SHOW. MOVE 'Z' TO C-AREA. START C KEY = C-AREA INVALID KEY DISPLAY 'NO Z' NOT INVALID KEY DISPLAY 'Z'.
         START C KEY <= C-AREA. PERFORM SHOW. START C KEY < C-AREA. READ C NEXT RECORD AT END DISPLAY 'END' END-READ. DISPLAY C-ID. CLOSE C.",
        // What ends the program.
        "OPEN I-O C. MOVE 'X01' TO C-ID. DISPLAY 'BEFORE'. READ C. DISPLAY 'NO'.",
        "OPEN I-O C. MOVE 'A07' TO C-ID. WRITE CUSTOMER. DISPLAY 'NO'.",
        "OPEN INPUT C. DELETE C INVALID KEY DISPLAY 'NO'. DISPLAY 'NO'.",
        "OPEN I-O C. MOVE 'X01' TO C-ID. START C. DISPLAY 'NO'.",
        "OPEN INPUT C. MOVE 'B01' TO C-ID. READ C. READ C NEXT. DISPLAY 'NO'.",
        "OPEN I-O C. MOVE 'X01' TO C-ID. READ C INVALID KEY GO TO M2. DISPLAY 'NO'. M2. DISPLAY 'JUMPED'.",
    ];
    let programs: Vec<String> = programs.iter().map(|p| with_fill(p)).collect();
    let all: Vec<&str> = programs.iter().map(String::as_str).collect();
    check("idx", CUSTOMERS, CUSTOMER, DATA, &all, &[]);
    // With a FILE STATUS nothing ends it.
    let programs: Vec<String> = programs.iter().map(|p| p.replace("END-REWRITE.", "END-REWRITE DISPLAY FS.").replace("DISPLAY 'N", "DISPLAY FS 'N")).collect();
    let all: Vec<&str> = programs.iter().map(String::as_str).collect();
    check("idxs", &CUSTOMERS.replace("DUPLICATES.", "DUPLICATES FILE STATUS FS."), CUSTOMER, DATA, &all, &[]);
    // Other files with the records in any order, and what is no such file.
    let read = format!("OPEN INPUT C. DISPLAY FS. IF FS = '00' PERFORM SHOW END-IF. STOP RUN. {SHOW}");
    let file: &[u8] = b"Z01ROME\0\x15\x0CA01OSLO\x00\x25\x0D";
    check("idxf", &CUSTOMERS.replace("DUPLICATES.", "DUPLICATES STATUS FS."), CUSTOMER, DATA, &[&read, &read], &[("c0", file), ("c1", b"Z01")]);
}

/// READ PREVIOUS and UNLOCK, which IBM does not have.
#[test]
fn previous_and_unlock() {
    let gnucobol = |what: &str, select: &str, files: &str, programs: &[String]| {
        let one = |(i, p): (usize, &String)| vec![with_files(&format!("{}{i}", what.to_uppercase()), select, files, DATA, p).replace('#', &i.to_string())];
        check_groups_by(what, &programs.iter().enumerate().map(one).collect::<Vec<_>>(), &[], Dialect::GnuCobol);
    };
    let back = "BACK SECTION. B1. PERFORM 5 TIMES READ C PREVIOUS AT END DISPLAY 'END ' FS NOT AT END DISPLAY C-ID C-CITY ' ' FS END-READ END-PERFORM.";
    let with_fill = |p: &str| format!("MAIN SECTION. M1. {FILL} {p} STOP RUN. {SHOW} {back}");
    let programs = [
        // From the start, and after the end.
        "OPEN INPUT C. READ C PREVIOUS. DISPLAY FS. READ C PREVIOUS. DISPLAY FS. READ C NEXT. DISPLAY C-ID FS. READ C PREVIOUS. DISPLAY FS. READ C NEXT. DISPLAY C-ID FS.
         PERFORM SHOW. READ C PREVIOUS. DISPLAY C-ID FS. PERFORM BACK. CLOSE C.",
        // After START, by each key.
        "OPEN INPUT C. MOVE HIGH-VALUES TO C-ID. START C KEY <= C-ID. PERFORM BACK. MOVE 'B01' TO C-ID. START C KEY >= C-ID. PERFORM BACK.
         MOVE HIGH-VALUES TO C-CITY. START C KEY <= C-CITY. PERFORM BACK. MOVE 'OSLO' TO C-CITY. START C KEY > C-CITY. PERFORM BACK. CLOSE C.",
        // Where nothing was found.
        "OPEN INPUT C. MOVE 'A05' TO C-ID. READ C INVALID KEY DISPLAY 'NONE ' FS END-READ. PERFORM BACK. MOVE 'Z99' TO C-ID. START C KEY > C-ID INVALID KEY DISPLAY 'NO ' FS END-START.
         READ C NEXT. DISPLAY FS. PERFORM BACK. MOVE 'ZZZZ' TO C-CITY. START C KEY = C-CITY. READ C PREVIOUS. DISPLAY C-ID FS. CLOSE C.",
        // Changes in between, and UNLOCK.
        "OPEN I-O C. MOVE HIGH-VALUES TO C-ID. START C KEY < C-ID. READ C PREVIOUS. DISPLAY C-ID FS. DELETE C. DISPLAY FS. PERFORM BACK. UNLOCK C. DISPLAY 'UNLOCK ' FS.
         UNLOCK C RECORDS. DISPLAY FS. CLOSE C. UNLOCK C. DISPLAY FS.",
    ];
    let programs: Vec<String> = programs.iter().map(|p| with_fill(p)).collect();
    gnucobol("prev", &CUSTOMERS.replace("DUPLICATES.", "DUPLICATES FILE STATUS FS."), CUSTOMER, &programs);
    // Without a FILE STATUS the end is still no error.
    let plain = [with_fill("OPEN INPUT C. READ C PREVIOUS AT END DISPLAY 'NOTHING'. PERFORM SHOW. PERFORM BACK. CLOSE C.").replace(" FS", "")];
    gnucobol("prevp", CUSTOMERS, CUSTOMER, &plain);
    // The interpreter refuses READ PREVIOUS for relative files of GnuCOBOL.
}

/// A directory opened for input. GnuCOBOL opens it, but cannot read from it.
#[test]
fn directories() {
    let relative = "SELECT C ASSIGN TO \x27@\x27 ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N FILE STATUS FS.";
    let read = "OPEN INPUT C. DISPLAY FS. READ C NEXT. DISPLAY FS. READ C NEXT. DISPLAY FS. MOVE 1 TO N. READ C. DISPLAY FS.
        START C KEY >= N. DISPLAY FS. READ C NEXT. DISPLAY FS. WRITE R FROM \x27xx1\x27. DISPLAY FS. CLOSE C. DISPLAY FS. OPEN I-O C. DISPLAY FS.";
    check("reld", relative, "FD C.\n01 R PIC X(3).", DATA, &[read], &[]);
    let lines = "OPEN INPUT C. DISPLAY FS. READ C. DISPLAY FS. READ C. DISPLAY FS. CLOSE C. DISPLAY FS. OPEN OUTPUT C. DISPLAY FS.";
    for (what, organization) in [("seqd", "SEQUENTIAL"), ("lind", "LINE SEQUENTIAL")] {
        let select = format!("SELECT C ASSIGN TO \x27@\x27 ORGANIZATION {organization} FILE STATUS FS.");
        check(what, &select, "FD C.\n01 R PIC X(3).", DATA, &[lines], &[]);
    }
}

/// Lines opened I-O, as GnuCOBOL does it: REWRITE replaces them where they are.
#[test]
fn rewritten_lines() {
    let select = "SELECT C ASSIGN TO \x27@/l\x27 ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.";
    let program = "OPEN I-O C. DISPLAY FS. MOVE \x27A\x27 TO R. REWRITE R. DISPLAY FS.
        READ C. DISPLAY FS R. REWRITE R FROM \x27XY\x27. DISPLAY FS. REWRITE R FROM \x27A\x27. DISPLAY FS.
        READ C. DISPLAY FS R. REWRITE R FROM \x27LONG\x27. DISPLAY FS. REWRITE R FROM \x27A\x27. DISPLAY FS.
        READ C. DISPLAY FS R. REWRITE R FROM \x27Z\x27. DISPLAY FS.
        READ C. DISPLAY FS R. REWRITE R FROM X\x275101\x27. DISPLAY FS. READ C. DISPLAY FS R. REWRITE R FROM \x27Q\x27. DISPLAY FS.
        READ C. DISPLAY FS R. REWRITE R FROM \x27NO\x27. DISPLAY FS. READ C. DISPLAY FS R. REWRITE R FROM \x27NO\x27. DISPLAY FS.
        READ C. DISPLAY FS. REWRITE R. DISPLAY FS. WRITE R. DISPLAY FS. CLOSE C. DISPLAY FS.
        OPEN INPUT C. PERFORM 7 TIMES READ C DISPLAY FS R END-PERFORM. CLOSE C.";
    let groups = [vec![with_files("LINIO", select, "FD C.\n01 R PIC X(4).", DATA, program)]];
    check_groups_by("linio-gc", &groups, &[("l", b"abcd\nef\r\nghijklm\nst\nno")], Dialect::GnuCobol);
}

#[test]
fn relative() {
    let select = |access: &str, status: &str| format!("SELECT C ASSIGN TO '@/r#' ORGANIZATION RELATIVE ACCESS {access} RELATIVE KEY N{status}.");
    let files = "FD C.\n01 R.\n 05 R1 PIC X(2).\n 05 R2 PIC 9.";
    let direct = [
        "OPEN OUTPUT C. MOVE 3 TO N MOVE 'cc' TO R1 MOVE 1 TO R2 WRITE R. MOVE 1 TO N WRITE R FROM 'aa2'. WRITE R INVALID KEY DISPLAY 'TWICE'. MOVE 0 TO N. WRITE R INVALID KEY DISPLAY 'ZERO' NOT INVALID KEY DISPLAY 'NO'. CLOSE C.
         OPEN I-O C. READ C NEXT. DISPLAY R N. READ C NEXT. DISPLAY R N. READ C NEXT AT END DISPLAY 'END ' N END-READ. MOVE 2 TO N. READ C INVALID KEY DISPLAY 'NONE' END-READ.
         START C KEY > N. READ C NEXT AT END DISPLAY 'NO' NOT AT END DISPLAY R N END-READ. MOVE 1 TO N. ADD 5 TO R2. REWRITE R. READ C. DISPLAY R. DELETE C. DELETE C INVALID KEY DISPLAY 'GONE'. CLOSE C.",
        "OPEN OUTPUT C. PERFORM VARYING N FROM 1 BY 2 UNTIL N > 9 MOVE N TO R1 MOVE 7 TO R2 WRITE R END-PERFORM. CLOSE C. OPEN INPUT C. PERFORM VARYING N FROM 1 BY 1 UNTIL N > 9 READ C NOT INVALID KEY DISPLAY R END-READ END-PERFORM.",
    ];
    check("rel", &select("DYNAMIC", ""), files, DATA, &direct, &[]);
    check("rels", &select("DYNAMIC", " STATUS FS"), files, DATA, &direct, &[]);
    // GnuCOBOL has room for the second and fourth one, so that it finds nothing wrong there.
    let missing = ["OPEN OUTPUT C. MOVE 1 TO N WRITE R FROM 'aa1'. MOVE 4 TO N WRITE R FROM 'dd4'. CLOSE C. OPEN I-O C. DELETE C. DISPLAY FS. DELETE C. DISPLAY FS.
        MOVE 2 TO N. DELETE C INVALID KEY DISPLAY 'INV' NOT INVALID KEY DISPLAY 'OK' END-DELETE. REWRITE R. DISPLAY FS. READ C. DISPLAY FS.
        MOVE 5 TO N. DELETE C. DISPLAY FS. REWRITE R. DISPLAY FS. MOVE 0 TO N. DELETE C. DISPLAY FS. REWRITE R. DISPLAY FS. CLOSE C."];
    check("relm", &select("DYNAMIC", " STATUS FS"), files, DATA, &missing, &[]);
    let in_order = [
        "OPEN OUTPUT C. MOVE 50 TO N. WRITE R FROM 'aa1'. DISPLAY N. WRITE R FROM 'bb2'. DISPLAY N. WRITE R FROM 'cc3' NOT INVALID KEY DISPLAY 'OK' N. CLOSE C. OPEN I-O C. READ C. READ C. DISPLAY N. DELETE C. READ C. ADD 1 TO R2. REWRITE R. CLOSE C.
         OPEN EXTEND C. WRITE R FROM 'dd4'. DISPLAY N. CLOSE C. OPEN INPUT C. READ C. DISPLAY R N. READ C. DISPLAY R N. MOVE 4 TO N. START C KEY = N INVALID KEY DISPLAY 'NO' END-START. READ C AT END DISPLAY 'NO' NOT AT END DISPLAY R END-READ. READ C AT END DISPLAY N.",
        // The last one is deleted before others are added.
        "OPEN OUTPUT C. WRITE R FROM 'aa1'. WRITE R FROM 'bb2'. CLOSE C. OPEN I-O C. READ C. READ C. DELETE C. CLOSE C. OPEN EXTEND C. WRITE R FROM 'cc3'. DISPLAY N. CLOSE C.",
        "OPEN OUTPUT C. PERFORM 101 TIMES WRITE R FROM 'xx0' INVALID KEY DISPLAY 'FULL ' N END-WRITE END-PERFORM. CLOSE C.",
    ];
    check("relo", &select("SEQUENTIAL", ""), files, DATA, &in_order, &[]);
    // Two descriptions of the same file see what the other changes.
    let two = "SELECT C ASSIGN TO \x27@/r#\x27 ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N.\nSELECT D ASSIGN TO \x27@/r#\x27 ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N.";
    let both = "FD C.\n01 R.\n 05 R1 PIC X(2).\n 05 R2 PIC 9.\nFD D.\n01 Q PIC X(3).";
    let shared = ["OPEN OUTPUT C. MOVE 1 TO N WRITE R FROM \x27aa1\x27. CLOSE C. OPEN I-O C. OPEN I-O D. MOVE 2 TO N. WRITE R FROM \x27bb2\x27. READ D. DISPLAY Q.
        MOVE 1 TO N. READ D. REWRITE Q FROM \x27cc3\x27. READ C. DISPLAY R. MOVE 2 TO N. DELETE D. READ C INVALID KEY DISPLAY \x27GONE\x27 END-READ.
        MOVE 3 TO N. WRITE Q FROM \x27dd4\x27. CLOSE D. CLOSE C. OPEN INPUT C. PERFORM 3 TIMES READ C NEXT AT END DISPLAY \x27END\x27 NOT AT END DISPLAY R N END-READ END-PERFORM. CLOSE C."];
    check("relt", two, both, DATA, &shared, &[]);
    check("relos", &select("SEQUENTIAL", " STATUS FS"), files, DATA, &in_order, &[]);
}

#[test]
fn sorted() {
    // H is the file of G under another name, as MERGE cannot name one twice.
    let select = "SELECT F ASSIGN TO '@/in'.\nSELECT G ASSIGN TO '@/out#' STATUS FS.\nSELECT H ASSIGN TO '@/out#'.\nSELECT L ASSIGN TO '@/lines#' ORGANIZATION LINE SEQUENTIAL.\nSELECT K ASSIGN TO '@/keys#' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N.\nSELECT W ASSIGN TO 'w'.\nSELECT V ASSIGN TO 'v'.";
    let files = "FD F.\n01 F-REC PIC X(6).\nFD G.\n01 G-REC PIC X(6).\nFD H.\n01 H-REC PIC X(6).\nFD L.\n01 L-REC PIC X(8).\nFD K.\n01 K-REC PIC X(7).\n\
                 SD W.\n01 W-REC.\n 05 W-NAME PIC X(3).\n 05 W-NO PIC S9(2).\n 05 W-KIND PIC X.\n\
                 SD V.\n01 V-REC.\n 05 V-NAME PIC X(3).\n 05 V-REST PIC X(3).";
    let procedures = "STOP RUN. GIVE SECTION. G1. MOVE 'ANN' TO W-NAME MOVE 5 TO W-NO MOVE 'A' TO W-KIND. RELEASE W-REC. MOVE -7 TO W-NO. RELEASE W-REC. RELEASE W-REC FROM 'ABE05B'. MOVE 'ANN' TO W-NAME MOVE 5 TO W-NO MOVE 'C' TO W-KIND. RELEASE W-REC.
        TAKE SECTION. T1. MOVE 'N' TO EOF. PERFORM T2 UNTIL EOF = 'Y'. GO TO T3. T2. RETURN W AT END MOVE 'Y' TO EOF NOT AT END DISPLAY W-NAME W-NO W-KIND. T3. EXIT.
        TAKE-ALL SECTION. A1. RETURN V INTO PARTS AT END GO TO A2. DISPLAY V-NAME '|' V-REST '|' P1. GO TO A1. A2. DISPLAY 'ALL'.";
    let programs = [
        "SORT W ASCENDING KEY W-NAME USING F GIVING G. DISPLAY FS. SORT W DESCENDING KEY W-NO ASCENDING W-NAME USING F G GIVING L.",
        "SORT W ON ASCENDING KEY W-NAME W-NO INPUT PROCEDURE GIVE OUTPUT PROCEDURE IS TAKE. SORT W DESCENDING W-KIND INPUT PROCEDURE GIVE GIVING G L K.",
        "SORT V ASCENDING V-REST USING F OUTPUT PROCEDURE TAKE-ALL. SORT V DESCENDING V-NAME USING F GIVING G. MERGE V DESCENDING V-NAME USING G H OUTPUT PROCEDURE TAKE-ALL.",
        "MERGE V ASCENDING V-NAME USING F G GIVING L. DISPLAY 'NO'.",
        "SORT V ASCENDING V-NAME USING F GIVING G. MERGE V DESCENDING V-NAME USING G H GIVING L. DISPLAY 'NO'.",
        "RETURN W AT END DISPLAY 'NO'. DISPLAY 'NO'.",
        "RELEASE W-REC FROM 'x'. DISPLAY 'NO'.",
        "SORT W ASCENDING W-NAME INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE. RETURN W AT END DISPLAY 'NO'.",
        "SORT V ASCENDING V-NAME USING G GIVING L. DISPLAY FS.",
    ];
    let programs: Vec<String> = programs.iter().map(|p| format!("MAIN SECTION. M1. {p} {procedures}")).collect();
    let all: Vec<&str> = programs.iter().map(String::as_str).collect();
    check("sort", select, files, DATA, &all, &[("in", b"CAT05xBOB1rxANN05yCAT00aBOB99b")]);
}

/// By the order of PROGRAM COLLATING SEQUENCE, or of the COLLATING SEQUENCE of the statement.
#[test]
fn sorted_by_an_alphabet() {
    let select = "SELECT F ASSIGN TO '@/in'.\nSELECT V ASSIGN TO 'v'.";
    let files = "FD F.\n01 F-REC PIC X(6).\nSD V.\n01 V-REC.\n 05 V-NAME PIC X(3).\n 05 V-REST PIC X(3).";
    let take = "TAKE SECTION. A1. RETURN V AT END GO TO A2. DISPLAY V-NAME '|' V-REST. GO TO A1. A2. DISPLAY 'ALL'.";
    let names = "SPECIAL-NAMES. ALPHABET S IS 'C' 'B' ALSO 'A'. ALPHABET R IS 'A' THRU 'Z'.";
    let configured = |name: &str, computer: &str, procedure: &str| {
        let configuration = format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n{computer}{names}\n");
        let procedure = format!("MAIN SECTION. M1. {procedure} STOP RUN. {take}");
        with_files(name, select, files, DATA, &procedure).replacen("ENVIRONMENT DIVISION.\n", &configuration, 1)
    };
    let groups = [
        vec![configured("PROGRAM1", "OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE S.\n", "SORT V ASCENDING V-NAME USING F OUTPUT PROCEDURE TAKE.")],
        vec![configured("STATEMENT2", "", "SORT V DESCENDING V-NAME V-REST COLLATING SEQUENCE S USING F OUTPUT PROCEDURE TAKE.")],
        vec![configured(
            "BOTH3",
            "OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE S.\n",
            "SORT V ASCENDING V-NAME COLLATING SEQUENCE R USING F OUTPUT PROCEDURE TAKE.",
        )],
    ];
    for (dialect, by) in [(Dialect::Ibm, "ibm"), (Dialect::GnuCobol, "gc")] {
        check_groups_by(&format!("alphabet-sort-{by}"), &groups, &[("in", b"ABC05xBAB1rxCAT05yAAA00aBOB99b")], dialect);
    }
}

#[test]
fn what_it_looks_like() {
    let has = |procedure: &str, expected: &[&str]| {
        let select = CUSTOMERS.to_string() + "\nSELECT S ASSIGN TO 'STOCK' ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY N.\nSELECT W ASSIGN TO 'W'.";
        let files = format!("{CUSTOMER}\nFD S.\n01 STOCK PIC X(8).\nSD W.\n01 W-REC.\n 05 W-KEY PIC 9(3).\n 05 W-NAME PIC X(5).");
        let java = translated(&with_files("T", &select, &files, DATA, procedure)).unwrap().source;
        for e in expected {
            assert!(java.contains(e), "{e}\n\n{java}");
        }
    };
    has("MOVE 'A01' TO C-ID. READ C INVALID KEY DISPLAY 'NONE' NOT INVALID KEY DISPLAY C-CITY.", &[
        "KeyedFile.indexed(\"C\", \"@/c#\", 10)",
        ".key(\"C-ID\", 1, 3)",
        ".keyWithDuplicates(\"C-CITY\", 4, 4)",
        "String text = c.at(customer.id.text()).find();\n        if (text != null) {\n            customerArea.set(text);",
    ]);
    has("DELETE C INVALID KEY DISPLAY 'NONE'.", &["if (!c.at(customer.id.text()).tryDelete()) {"]);
    has("WRITE STOCK FROM 'X'.", &["s.at(n).write(\"X\");", "KeyedFile.relative(\"S\", \"STOCK\", 8).direct().numbersUpTo(99).fits(8, 8)\n            .allocatedAs(CobolFile.Allocated.VSAM)", ".forOneWriter(\"93\", true);"]);
    has("SORT W DESCENDING W-KEY ASCENDING W-NAME USING S GIVING C.", &[
        "w.begin(CobolSort.number(1, 3, x -> Cobol.fromZoned(x, \"999\")).reversed(), CobolSort.text(4, 5));",
        "w.addAll(s);\n        w.sort();\n        w.writeTo(c);\n        w.end();",
    ]);
}

/// OPTIONAL files which are not there, also in a directory which is missing: the statuses are
/// those which were measured with cobc for GnuCOBOL.
#[test]
fn optional_files() {
    let select = "SELECT OPTIONAL C ASSIGN TO '@/s#' FILE STATUS FS.\nSELECT OPTIONAL D ASSIGN TO '@/none/s#' FILE STATUS FS.\n\
                  SELECT OPTIONAL L ASSIGN TO '@/l#' LINE SEQUENTIAL FILE STATUS FS.\nSELECT OPTIONAL E ASSIGN TO '@/none/l#' LINE SEQUENTIAL FILE STATUS FS.\n\
                  SELECT OPTIONAL K ASSIGN TO '@/k#' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N FILE STATUS FS.\n\
                  SELECT OPTIONAL J ASSIGN TO '@/none/k#' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N FILE STATUS FS.\n\
                  SELECT OPTIONAL X ASSIGN TO '@/x#' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY XK FILE STATUS FS.\n\
                  SELECT OPTIONAL Y ASSIGN TO '@/none/x#' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY YK FILE STATUS FS.";
    let files = "FD C.\n01 CR PIC X(3).\nFD D.\n01 DR PIC X(3).\nFD L.\n01 LR PIC X(3).\nFD E.\n01 ER PIC X(3).\nFD K.\n01 KR PIC X(3).\nFD J.\n01 JR PIC X(3).\n\
                 FD X.\n01 XR.\n 05 XK PIC XX.\n 05 XV PIC X.\nFD Y.\n01 YR.\n 05 YK PIC XX.\n 05 YV PIC X.";
    let sequential = "OPEN INPUT C. DISPLAY FS. READ C. DISPLAY FS. READ C. DISPLAY FS. CLOSE C. DISPLAY FS. OPEN INPUT C. DISPLAY FS. CLOSE C.
        OPEN I-O C. DISPLAY FS. READ C. DISPLAY FS. REWRITE CR. DISPLAY FS. CLOSE C. DISPLAY FS. OPEN INPUT C. DISPLAY FS. CLOSE C. DISPLAY FS.
        OPEN INPUT D. DISPLAY FS. READ D. DISPLAY FS. CLOSE D. DISPLAY FS. OPEN I-O D. DISPLAY FS.
        OPEN EXTEND D. DISPLAY FS. OPEN OUTPUT D. DISPLAY FS. STOP RUN.";
    let uncreated = "OPEN I-O D. DISPLAY FS. READ D. DISPLAY FS. READ D. DISPLAY FS. REWRITE DR. DISPLAY FS. WRITE DR. DISPLAY FS. CLOSE D. DISPLAY FS.
        STOP RUN.";
    let extended = "OPEN EXTEND C. DISPLAY FS. WRITE CR FROM 'abc'. DISPLAY FS. CLOSE C. OPEN INPUT C. DISPLAY FS. READ C. DISPLAY FS CR. CLOSE C.
        OPEN OUTPUT L. DISPLAY FS. WRITE LR FROM 'xy'. CLOSE L. OPEN EXTEND E. DISPLAY FS. OPEN OUTPUT E. DISPLAY FS. STOP RUN.";
    let relative = "OPEN INPUT K. DISPLAY FS. MOVE 1 TO N. READ K. DISPLAY FS. READ K. DISPLAY FS. READ K NEXT. DISPLAY FS. CLOSE K. DISPLAY FS.
        OPEN INPUT K. DISPLAY FS. READ K NEXT. DISPLAY FS. READ K. DISPLAY FS. CLOSE K.
        OPEN I-O J. DISPLAY FS. MOVE 1 TO N. WRITE JR FROM 'ab1'. DISPLAY FS. READ J. DISPLAY FS. CLOSE J. DISPLAY FS.
        OPEN I-O K. DISPLAY FS. MOVE 2 TO N. WRITE KR FROM 'xy2'. DISPLAY FS. CLOSE K. DISPLAY FS. OPEN INPUT K. DISPLAY FS. READ K NEXT. DISPLAY FS KR. CLOSE K.
        OPEN INPUT J. DISPLAY FS. START J KEY >= N. DISPLAY FS. READ J NEXT. DISPLAY FS. CLOSE J. STOP RUN.";
    let indexed = "OPEN INPUT X. DISPLAY FS. MOVE 'ab' TO XK. READ X. DISPLAY FS. READ X. DISPLAY FS. READ X NEXT. DISPLAY FS. CLOSE X. DISPLAY FS.
        OPEN I-O X. DISPLAY FS. MOVE 'ab' TO XK MOVE 'v' TO XV. WRITE XR. DISPLAY FS. CLOSE X. DISPLAY FS.
        OPEN INPUT X. DISPLAY FS. READ X NEXT. DISPLAY FS XR. CLOSE X. OPEN I-O Y. DISPLAY FS. OPEN INPUT Y. DISPLAY FS. READ Y NEXT. DISPLAY FS.
        CLOSE Y. DISPLAY FS. STOP RUN.";
    check("optional", select, files, DATA, &[sequential, uncreated, extended, relative, indexed], &[]);
    // Only GnuCOBOL has lines opened I-O. It does not make them.
    let lines = "OPEN I-O L. DISPLAY FS. READ L. DISPLAY FS. READ L. DISPLAY FS. REWRITE LR. DISPLAY FS. CLOSE L. DISPLAY FS.
        OPEN INPUT L. DISPLAY FS. CLOSE L. OPEN I-O E. DISPLAY FS. READ E. DISPLAY FS. REWRITE ER. DISPLAY FS. CLOSE E. DISPLAY FS.
        OPEN I-O C. DISPLAY FS. CLOSE C. STOP RUN.";
    let groups = [vec![with_files("OPTLINES", &select.replace('#', "9"), files, DATA, lines)]];
    check_groups_by("optional-lines-gc", &groups, &[], Dialect::GnuCobol);
}

/// OPEN of a file whose name is only spaces: cobc 3.2 gives 31, whatever the file. Only for
/// GnuCOBOL, as for IBM `ASSIGN TO NC` names the file NC, not a data item.
#[test]
fn files_without_names() {
    let select = "SELECT OPTIONAL C ASSIGN TO NC FILE STATUS FS.\nSELECT L ASSIGN TO NC LINE SEQUENTIAL FILE STATUS FS.\n\
                  SELECT OPTIONAL K ASSIGN TO NC ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N FILE STATUS FS.\n\
                  SELECT X ASSIGN TO NC ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY XK FILE STATUS FS.";
    let files = "FD C.\n01 CR PIC X(3).\nFD L.\n01 LR PIC X(3).\nFD K.\n01 KR PIC X(3).\nFD X.\n01 XR.\n 05 XK PIC XX.\n 05 XV PIC X.";
    let data = format!("{DATA}\n01 NC PIC X(200) VALUE SPACES.");
    let program = "OPEN INPUT C. DISPLAY FS. READ C. DISPLAY FS. CLOSE C. DISPLAY FS. OPEN OUTPUT C. DISPLAY FS.
        OPEN EXTEND L. DISPLAY FS. OPEN I-O K. DISPLAY FS. OPEN INPUT X. DISPLAY FS. OPEN OUTPUT X. DISPLAY FS.
        MOVE '@/named' TO NC. OPEN OUTPUT C. DISPLAY FS. CLOSE C. DISPLAY FS.";
    let groups = [vec![with_files("NAMELESS", select, files, &data, program)]];
    check_groups_by("nameless-gc", &groups, &[], Dialect::GnuCobol);
}

/// A relative file which the run has open by a description with records of 8 characters is not opened by one with 4 (Enterprise COBOL 6.5 Programming Guide, p. 207;
/// X3.23-1985, VIII-4, IX-5, XVII-75): 39, and READ 47, in IBM and ISO 1985; GnuCOBOL ends the run. Java does as Rust.
#[test]
fn records_longer_than_the_area() {
    let select = "SELECT C ASSIGN TO '@/two' ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY N FILE STATUS FS.\n\
                  SELECT D ASSIGN TO '@/two' ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY N FILE STATUS FS.";
    let files = "FD C.\n01 CR PIC X(8).\nFD D.\n01 DR PIC X(4).";
    let program = "OPEN OUTPUT C. MOVE 1 TO N. WRITE CR FROM 'ABCDEFGH'. DISPLAY FS. CLOSE C. OPEN I-O C. OPEN INPUT D. DISPLAY FS.
        MOVE 'WXYZ' TO DR. READ D. DISPLAY FS ' ' DR. CLOSE D C.";
    for (dialect, by) in [(Dialect::GnuCobol, "gc"), (Dialect::Ibm, "ibm"), (Dialect::Iso1985, "iso")] {
        let groups = [vec![with_files("LONGREC", select, files, DATA, program)]];
        check_groups_by(&format!("longer-{by}"), &groups, &[], dialect);
    }
}

/// The standard has the statuses of IBM, lengths before records which count only the record,
/// and the rest of the area kept after a shorter record, as GnuCOBOL has them.
#[test]
fn rules_of_the_standard() {
    let select = "SELECT K ASSIGN TO '@/k' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N FILE STATUS FS.\n\
                  SELECT X ASSIGN TO '@/x' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY XK FILE STATUS FS.\n\
                  SELECT S ASSIGN TO '@/s' FILE STATUS FS.\n\
                  SELECT B ASSIGN TO '@/bad' FILE STATUS FS.";
    let files = "FD K RECORD VARYING FROM 2 TO 8 DEPENDING ON L.\n01 KR PIC X(8).\n\
                 FD X RECORD VARYING FROM 2 TO 8 DEPENDING ON L.\n01 XR.\n 05 XK PIC X(2).\n 05 XT PIC X(6).\n\
                 FD S RECORD VARYING FROM 2 TO 8 DEPENDING ON L.\n01 SR PIC X(8).\n\
                 FD B RECORD VARYING FROM 2 TO 8 DEPENDING ON L.\n01 BR PIC X(8).";
    let data = "01 FS PIC XX.\n01 N PIC 99.\n01 L PIC 99.";
    let program = "OPEN OUTPUT K. MOVE 1 TO N MOVE 8 TO L WRITE KR FROM 'ABCDEFGH'. MOVE 2 TO N MOVE 3 TO L WRITE KR FROM 'XYZ'.
        DISPLAY FS. CLOSE K. OPEN I-O K. MOVE ALL '*' TO KR. MOVE 2 TO N. READ K. DISPLAY FS ' ' L ' ' KR.
        MOVE 1 TO N. READ K. DISPLAY FS ' ' L ' ' KR. MOVE 5 TO L. REWRITE KR. DELETE K. DISPLAY FS. MOVE 3 TO N. DELETE K.
        DISPLAY FS. MOVE 2 TO N. READ K. DISPLAY FS ' ' KR. CLOSE K.
        OPEN OUTPUT X. MOVE 8 TO L. WRITE XR FROM 'B1LONGER'. MOVE 2 TO L. WRITE XR FROM 'A1'. DISPLAY FS. CLOSE X.
        OPEN INPUT X. MOVE ALL '-' TO XR. MOVE 'A1' TO XK. READ X. DISPLAY FS ' ' L ' ' XR. READ X NEXT. DISPLAY FS ' ' L ' ' XR.
        CLOSE X.
        OPEN OUTPUT S. MOVE 8 TO L. WRITE SR FROM 'SEQUENCE'. MOVE 2 TO L. WRITE SR FROM 'AB'. CLOSE S.
        OPEN INPUT S. READ S. DISPLAY FS ' ' L ' ' SR. READ S. DISPLAY FS ' ' L ' ' SR. READ S. DISPLAY FS. CLOSE S.
        OPEN INPUT B. READ B. DISPLAY FS. CLOSE B. STOP RUN.";
    let groups = [vec![with_files("STANDARD", select, files, data, program)]];
    // A length before a record which cannot be one.
    check_groups_by("standard", &groups, &[("bad", b"\x00\x03\x01\x00ABC")], Dialect::Iso1985);
}

/// CLOSE WITH LOCK, WITH NO REWIND, REEL and UNIT, and OPEN WITH NO REWIND, by the rules of each.
#[test]
fn closing_as_tapes() {
    let select = "SELECT S ASSIGN TO '@/s' FILE STATUS FS.\n\
                  SELECT K ASSIGN TO '@/k' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N FILE STATUS FS.";
    let files = "FD S.\n01 SR PIC X(4).\nFD K.\n01 KR PIC X(4).";
    let data = "01 FS PIC XX.\n01 N PIC 99 VALUE 1.";
    let program = "OPEN OUTPUT S WITH NO REWIND. DISPLAY FS. WRITE SR FROM 'ONE'. WRITE SR FROM 'TWO'. CLOSE S WITH NO REWIND. DISPLAY FS.
        OPEN INPUT S. READ S. DISPLAY FS ' ' SR. CLOSE S REEL. DISPLAY FS. READ S. DISPLAY FS ' ' SR. CLOSE S UNIT FOR REMOVAL.
        DISPLAY FS. CLOSE S WITH LOCK. DISPLAY FS. OPEN INPUT S. DISPLAY FS. CLOSE S. DISPLAY FS. OPEN INPUT S. DISPLAY FS.
        CLOSE S WITH LOCK. DISPLAY FS.
        OPEN OUTPUT K. WRITE KR FROM 'REL'. CLOSE K WITH LOCK. DISPLAY FS. OPEN I-O K. DISPLAY FS. CLOSE K. DISPLAY FS. STOP RUN.";
    let groups = [vec![with_files("TAPES", select, files, data, program)]];
    for (dialect, by) in [(Dialect::Ibm, "ibm"), (Dialect::GnuCobol, "gc"), (Dialect::Iso1985, "iso")] {
        check_groups_by(&format!("tapes-{by}"), &groups, &[], dialect);
    }
}

/// SAME RECORD AREA: the records of the files are at the same place, also if they are not
/// as long.
#[test]
fn same_record_area() {
    let select = "SELECT A ASSIGN TO '@/a' FILE STATUS FS.\n\
                  SELECT B ASSIGN TO '@/b' FILE STATUS FS.\n\
                  SELECT K ASSIGN TO '@/k' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY KK FILE STATUS FS.\n\
                  I-O-CONTROL.\n SAME RECORD AREA FOR A B K.";
    let files = "FD A.\n01 AR PIC X(4).\nFD B.\n01 BR.\n 05 B1 PIC X(2).\n 05 B2 PIC 9(4).\nFD K.\n01 KR.\n 05 KK PIC X(3).\n 05 KT PIC X(5).";
    let data = "01 FS PIC XX.";
    let program = "MOVE 'ABCDEFGH' TO KR. DISPLAY AR '|' BR. OPEN OUTPUT A B K. MOVE 'WXYZ' TO AR. WRITE AR. WRITE BR. DISPLAY KR.
        MOVE '0012' TO B2. WRITE BR. WRITE KR. CLOSE A B K. OPEN INPUT A B K. MOVE ALL '-' TO KR. READ B. DISPLAY KR '|' B2.
        READ A. DISPLAY KR '|' BR. MOVE 'WXY' TO KK. READ K. DISPLAY FS ' ' AR '|' KR. CLOSE A B K. STOP RUN.";
    let groups = [vec![with_files("SAMEAREA", select, files, data, program)]];
    for (dialect, by) in [(Dialect::Ibm, "ibm"), (Dialect::GnuCobol, "gc"), (Dialect::Iso1985, "iso")] {
        check_groups_by(&format!("same-{by}"), &groups, &[], dialect);
    }
}

/// SAME RECORD AREA of a SORT file and another file, whose SELECT comes after that of the SORT
/// file and whose record is described before: what RELEASE and RETURN have is in the record of
/// the other file too.
#[test]
fn same_record_area_of_a_sort_file() {
    let select = "SELECT S ASSIGN TO '@/s'.\nSELECT F ASSIGN TO '@/f' FILE STATUS FS.\n\
                  I-O-CONTROL.\n SAME RECORD AREA FOR S F.";
    let files = "FD F.\n01 FR.\n 05 F1 PIC X(2).\n 05 F2 PIC 9(3).\nSD S.\n01 SR.\n 05 SK PIC 9(3).\n 05 ST PIC X(2).";
    let data = "01 FS PIC XX.\n01 EOF PIC X VALUE 'N'.";
    let program = "SORT S DESCENDING KEY SK INPUT PROCEDURE IS P1 OUTPUT PROCEDURE IS P2. STOP RUN.
        P1 SECTION. P11. MOVE '98712' TO FR. DISPLAY SK '|' ST. RELEASE SR. MOVE 7 TO SK MOVE 'CD' TO ST RELEASE SR.
        DISPLAY FR. RELEASE SR FROM '005EF'.
        P2 SECTION. P21. OPEN OUTPUT F. PERFORM UNTIL EOF = 'Y' RETURN S AT END MOVE 'Y' TO EOF
        NOT AT END DISPLAY SR '|' F1 '|' F2 WRITE FR END-RETURN END-PERFORM. CLOSE F. DISPLAY FS.";
    let groups = [vec![with_files("SAMESORT", select, files, data, program)]];
    for (dialect, by) in [(Dialect::Ibm, "ibm"), (Dialect::GnuCobol, "gc"), (Dialect::Iso1985, "iso")] {
        check_groups_by(&format!("same-sort-{by}"), &groups, &[], dialect);
    }
}

/// A numeric key with characters which are not digits is read as the interpreter reads it: of
/// each character only its last four bits count. One whose last four bits are more than 9 ends
/// the program.
#[test]
fn sort_keys_which_are_not_numbers() {
    let select = "SELECT S ASSIGN TO '@/s'.";
    let files = "SD S.\n01 SR.\n 05 SK PIC 9(3).\n 05 SS PIC S9(2).\n 05 ST PIC X(2).";
    let data = "01 EOF PIC X VALUE 'N'.";
    let program = |records: &str| {
        format!("SORT S ASCENDING KEY SK DESCENDING KEY SS INPUT PROCEDURE IS P1 OUTPUT PROCEDURE IS P2. STOP RUN.
        P1 SECTION. P11. {records}
        P2 SECTION. P21. PERFORM UNTIL EOF = 'Y' RETURN S AT END MOVE 'Y' TO EOF NOT AT END DISPLAY SR END-RETURN END-PERFORM.")
    };
    let read = program("RELEASE SR FROM 'AB101a1'. RELEASE SR FROM '12002b2'. RELEASE SR FROM 'A0003c3'. RELEASE SR FROM 'AB1A2d4'. RELEASE SR FROM ' 2 0 e5'.");
    let fails = program("RELEASE SR FROM '00101a1'. RELEASE SR FROM '0?102b2'.");
    let groups = [vec![with_files("SORTANY", select, files, data, &read)], vec![with_files("SORTBAD", select, files, data, &fails)]];
    for (dialect, by) in [(Dialect::Ibm, "ibm"), (Dialect::GnuCobol, "gc"), (Dialect::Iso1985, "iso")] {
        check_groups_by(&format!("sort-any-{by}"), &groups, &[], dialect);
    }
}
