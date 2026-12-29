//! Pointers, ADDRESS OF and SET ADDRESS OF, which have to do the same in Java as in the
//! interpreter, with the same addresses.

mod common;

use common::{check_groups_by, java_failures, translated_together};
use cobaltite_semantics::Dialect;

fn program(name: &str, data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

const DATA: &str = "WORKING-STORAGE SECTION.
01 P USAGE POINTER.
01 Q USAGE POINTER VALUE NULL.
01 R. 05 A PIC X(3) VALUE 'ABC'. 05 B PIC X(3) VALUE 'DEF'.
01 N PIC 9(4).
LINKAGE SECTION.
01 L. 05 L1 PIC X(2). 05 L2 PIC X(4).
01 M PIC X(6).
77 O PIC X(100).";

fn groups(prefix: &str, data: &str, procedures: &[&str]) -> Vec<Vec<String>> {
    procedures.iter().enumerate().map(|(n, p)| vec![program(&format!("{prefix}{n}"), data, &format!("{p}\nSTOP RUN."))]).collect()
}

/// The records of the LINKAGE SECTION which are where a pointer says, by the rules of IBM and of
/// GnuCOBOL; also when they have no address, or are longer than the storage.
#[test]
fn address_of_linkage_items() {
    let procedures = [
        "SET ADDRESS OF L TO ADDRESS OF R DISPLAY L1 '-' L2
        MOVE 'XY' TO L1 DISPLAY R
        SET P TO ADDRESS OF L SET ADDRESS OF M TO P DISPLAY M
        SET Q TO ADDRESS OF R IF P = Q DISPLAY 'SAME' END-IF
        SET Q TO NULL IF Q = NULL AND P NOT = NULL DISPLAY 'NULL' END-IF
        IF ADDRESS OF L = ADDRESS OF R DISPLAY 'ALSO' END-IF
        SET P Q TO ADDRESS OF B IF P = Q AND P NOT = ADDRESS OF A DISPLAY 'B' END-IF
        SET ADDRESS OF L TO P DISPLAY L1
        PERFORM UNTIL Q = NULL SET Q TO NULL DISPLAY 'LOOP' END-PERFORM
        IF NOT P = NULL AND NOT P = Q DISPLAY 'NOT' END-IF",
        "IF ADDRESS OF L = NULL DISPLAY 'NO' END-IF DISPLAY L1",
        "SET ADDRESS OF L TO ADDRESS OF R SET ADDRESS OF L TO NULL MOVE 'A' TO L1",
        "SET ADDRESS OF O TO ADDRESS OF R DISPLAY O(1:6) DISPLAY O(2:6)",
    ];
    check_groups_by("ptr-ibm", &groups("PIBM", DATA, &procedures), &[], Dialect::Ibm);
    check_groups_by("ptr-gnu", &groups("PGNU", DATA, &procedures), &[], Dialect::GnuCobol);
}

/// Micro Focus: pointers go up and down within a record, and INITIALIZE makes them NULL.
#[test]
fn micro_focus() {
    let data = "WORKING-STORAGE SECTION.
01 R. 05 A PIC X(4) VALUE 'abcd'. 05 B PIC X(4) VALUE 'efgh'.
01 P USAGE POINTER.
01 Q USAGE POINTER.
01 G. 05 GP USAGE POINTER. 05 GX PIC XX.
LINKAGE SECTION.
01 L PIC X(4).";
    let procedures = [
        "SET P TO ADDRESS OF R SET P UP BY 4 SET ADDRESS OF L TO P DISPLAY L
        SET P DOWN BY 2 SET ADDRESS OF L TO P DISPLAY L
        SET Q TO P INITIALIZE P IF P = NULL DISPLAY 'NULL' END-IF SET P TO Q
        SET P UP BY 6 SET P DOWN BY 6 SET P UP BY 7",
        "SET P UP BY 1",
        "SET GP TO ADDRESS OF R INITIALIZE G REPLACING ALPHANUMERIC BY 'yy'
        IF GP = ADDRESS OF R DISPLAY GX END-IF INITIALIZE G REPLACING ALPHANUMERIC BY A
        IF GP = ADDRESS OF R DISPLAY GX END-IF INITIALIZE G IF GP = NULL DISPLAY '[' GX ']' END-IF",
        "SET GP TO NULL INITIALIZE G REPLACING DATA-POINTER BY ADDRESS OF B ALPHANUMERIC BY 'zz'
        IF GP = ADDRESS OF B DISPLAY 'B ' GX END-IF SET P TO ADDRESS OF R SET P UP BY 4 IF P = GP DISPLAY 'SAME' END-IF",
    ];
    check_groups_by("ptr-mf", &groups("PMF", data, &procedures), &[], Dialect::MicroFocus);
}

/// LANGLEVEL"14" of Micro Focus: INITIALIZE leaves pointers as they are, unless INITPTR is given (HRLHLHPDF90B, GUID-71314EC2);
/// ALPHABETIC takes lower-case letters at every level, as ANS85, the default, has it (HRCDRHCDIR18).
#[test]
fn initialize_and_alphabetic_by_the_level_hrlhlhpdf90b_guid_71314ec2() {
    let data = "WORKING-STORAGE SECTION.\n01 G. 05 GP USAGE POINTER. 05 GX PIC X.\n01 Q USAGE POINTER.\n01 R PIC XX VALUE 'ab'.";
    let procedures = ["SET GP Q TO ADDRESS OF R INITIALIZE G Q IF GP = NULL AND Q = NULL DISPLAY 'NULL' END-IF
        IF GP = ADDRESS OF R AND Q = GP DISPLAY 'KEPT' END-IF IF R ALPHABETIC DISPLAY 'LOWER' END-IF"];
    for (name, line, expected) in [("14", "LANGLEVEL\"14\"", "KEPT\nLOWER\n"), ("14i", "LANGLEVEL\"14\" INITPTR", "NULL\nLOWER\n"), ("15", "LANGLEVEL\"15\"", "NULL\nLOWER\n"), ("2", "LANGLEVEL\"2\"", "KEPT\nLOWER\n")] {
        let set: Vec<Vec<String>> = groups("PLEV", data, &procedures).iter().map(|g| g.iter().map(|s| format!("$SET {line}\n{s}")).collect()).collect();
        assert_eq!(common::interpreted_by(&set[0], Dialect::MicroFocus), expected, "{line}");
        check_groups_by(&format!("ptr-mf-level-{name}"), &set, &[], Dialect::MicroFocus);
    }
}

/// INITIALIZE of a pointer at level 14, whose books do not agree (lhpdf90b, HRLHLHPDF90B): UDI071 in Java as in the interpreter,
/// refused, or NULL if it is accepted.
#[test]
fn initialize_pointers_at_level_14_udi071_lhpdf90b() {
    let data = "WORKING-STORAGE SECTION.\n01 G. 05 GP USAGE POINTER. 05 GX PIC X.\n01 R PIC XX VALUE 'ab'.";
    let all = groups("PTR14", data, &["SET GP TO ADDRESS OF R INITIALIZE G IF GP = NULL DISPLAY 'NULL' END-IF"]);
    let by = |levels: &str| {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax("MF:LEVEL-14")).clone();
        rules.unspecified.take(levels).unwrap();
        rules
    };
    let errors = common::with_rules(by("refuse"), || translated_together(&all[0], Dialect::MicroFocus).map(|_| ())).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("(UDI071 ")), "{errors:?}");
    common::with_rules(by("UDI071=unguaranteed"), || {
        assert_eq!(common::interpreted_by(&all[0], Dialect::MicroFocus), "NULL\n");
        check_groups_by("ptr-mf-14", &all, &[], Dialect::MicroFocus);
    });
}

/// GIVING ADDRESS OF of GOBACK and EXIT PROGRAM for Micro Focus: the CALL gets the address
/// after GIVING (HRLHLHPDF804, HRLHLHPDF907, HRLHLHPDF908).
#[test]
fn giving_addresses() {
    let main = heading("T", "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).", "",
        "CALL 'S' GIVING P SET ADDRESS OF L TO P DISPLAY L MOVE 'ZZ' TO L CALL 'S' GIVING P SET ADDRESS OF L TO P DISPLAY L STOP RUN.\nEND PROGRAM T.");
    let sub = |statement: &str| heading("S", "WORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'WXYZ'.", "", &format!("{statement} GIVING ADDRESS OF W.\nEND PROGRAM S."));
    for statement in ["GOBACK", "EXIT PROGRAM"] {
        assert_eq!(common::interpreted_by(&[main.clone(), sub(statement)], Dialect::MicroFocus), "WXYZ\nZZ  \n", "{statement}");
    }
    check_calls("PGIV", Dialect::MicroFocus, &[(main.clone(), sub("GOBACK")), (main, sub("EXIT PROGRAM"))]);
}

/// Tables of pointers.
#[test]
fn tables_of_pointers() {
    let data = "WORKING-STORAGE SECTION.
01 G. 05 P USAGE POINTER OCCURS 3. 05 X PIC X.
01 I PIC 9 VALUE 2.
01 A PIC X(3) VALUE 'ABC'.
LINKAGE SECTION.
01 L PIC X(3).";
    let procedures = ["SET P(1) P(3) TO NULL SET P(I) TO ADDRESS OF A MOVE 'Z' TO X
        SET ADDRESS OF L TO P(2) DISPLAY L X IF P(3) = NULL AND P(1) NOT = P(2) DISPLAY 'OK' END-IF"];
    check_groups_by("ptr-tables", &groups("PTAB", data, &procedures), &[], Dialect::GnuCobol);
}

/// Micro Focus: INITIALIZE ... REPLACING DATA-POINTER BY and ALPHANUMERIC BY an item sets each occurrence of
/// the pointers and items in a table (HRLHLHPDF90B; T0152: Java once had no subscript there). With FASTINIT,
/// the default, the first element first gives its pointers to the others (HRLHLHPDF90B): Java has no group to
/// copy them in then, and refuses it; with NOFASTINIT it does as `cobaltite run`.
#[test]
fn initialize_tables_of_pointers() {
    let data = "WORKING-STORAGE SECTION.
01 G. 05 GE OCCURS 3. 10 GP USAGE POINTER. 10 GX PIC XX.
01 A PIC X(3) VALUE 'ABC'.
01 W PIC XX VALUE 'ww'.
LINKAGE SECTION.
01 L PIC X(3).";
    let procedures = ["INITIALIZE G REPLACING DATA-POINTER BY ADDRESS OF A ALPHANUMERIC BY W
        SET ADDRESS OF L TO GP(3) DISPLAY L GX(1) GX(3) IF GP(1) = GP(2) DISPLAY 'SAME' END-IF
        SET GP(2) TO NULL INITIALIZE GE(2) REPLACING DATA-POINTER BY ADDRESS OF A IF GP(2) = GP(1) DISPLAY 'AGAIN' END-IF"];
    let fast = groups("PMFT", data, &procedures);
    let errors = translated_together(&fast[0], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("whose first element FASTINIT copies to the others")), "{errors:?}");
    let plain: Vec<Vec<String>> = fast.iter().map(|g| g.iter().map(|s| format!("$SET NOFASTINIT\n{s}")).collect()).collect();
    check_groups_by("ptr-mf-tables", &plain, &[], Dialect::MicroFocus);
}

/// GnuCOBOL: MOVE of pointers, and SET UP BY and DOWN BY, which can go outside the record; only
/// using the address then fails.
#[test]
fn moves_and_arithmetic() {
    let procedures = [
        "SET P TO ADDRESS OF A MOVE P TO Q SET Q UP BY 3 MOVE 2 TO N SET Q UP BY N SET Q DOWN BY 2
        IF Q = ADDRESS OF B DISPLAY 'B' END-IF
        SET ADDRESS OF L TO Q DISPLAY L1 MOVE NULL TO P
        EVALUATE Q WHEN NULL DISPLAY 'NULL' WHEN ADDRESS OF B DISPLAY 'AT B' END-EVALUATE
        IF NULL = P DISPLAY 'YES' END-IF
        MOVE LOW-VALUES TO R SET Q DOWN BY 200 SET Q UP BY 200 SET ADDRESS OF M TO Q DISPLAY M(1:3)
        SET Q DOWN BY 200 SET ADDRESS OF M TO Q DISPLAY M",
    ];
    check_groups_by("ptr-moves", &groups("PMOVE", DATA, &procedures), &[], Dialect::GnuCobol);
}

/// Addresses are numbers, which are those of the interpreter: they are shown, compared, and put
/// into the bytes of a group.
#[test]
fn numbers_of_addresses() {
    let shown = "DISPLAY P SET P TO ADDRESS OF R DISPLAY P SET Q TO ADDRESS OF B DISPLAY Q
        IF P < Q DISPLAY 'LESS' END-IF IF Q > P DISPLAY 'GREATER' END-IF IF P >= Q DISPLAY 'NOT' END-IF
        SET P UP BY 3 IF P = Q DISPLAY 'SAME' END-IF SET P TO ADDRESS OF N DISPLAY P";
    // For GnuCOBOL an item in a record without an address has its offset as one.
    let offsets = "SET P TO ADDRESS OF A SET Q TO P SET Q UP BY 3 IF P < Q AND Q >= P DISPLAY 'LESS' END-IF
        MOVE NULL TO P DISPLAY P SET ADDRESS OF L TO NULL SET P TO ADDRESS OF L2 DISPLAY P";
    check_groups_by("ptr-numbers", &groups("PNUM", DATA, &[shown, offsets]), &[], Dialect::GnuCobol);
    // IBM has no order of addresses, and they do not go up or down.
    let ibm = "DISPLAY P SET P TO ADDRESS OF R DISPLAY P SET Q TO ADDRESS OF B DISPLAY Q
        IF P = Q DISPLAY 'SAME' END-IF SET P TO ADDRESS OF N DISPLAY P SET Q TO ADDRESS OF A DISPLAY Q";
    check_groups_by("ptr-numbers-ibm", &groups("PNUMI", DATA, &[ibm]), &[], Dialect::Ibm);
    let data = "WORKING-STORAGE SECTION.
01 G. 05 P USAGE POINTER OCCURS 3. 05 X PIC X VALUE 'X'.
01 H. 05 Q USAGE POINTER OCCURS 3. 05 Y PIC X.
01 C PIC X(25).";
    let procedures = [
        "SET P(1) TO ADDRESS OF G SET P(2) TO ADDRESS OF X MOVE G TO H DISPLAY Q(1) ' ' Q(2) ' ' Q(3) ' ' Y
        IF G = H DISPLAY 'SAME' END-IF SET Q(3) TO ADDRESS OF Y IF G = H DISPLAY 'STILL' END-IF",
        "SET P(2) TO ADDRESS OF H MOVE G TO C MOVE C TO H DISPLAY Q(2) IF Q(2) = ADDRESS OF H DISPLAY 'H' END-IF",
        "INITIALIZE G DISPLAY P(1) ' ' X SET P(3) TO ADDRESS OF C INITIALIZE H DISPLAY Q(3)",
    ];
    check_groups_by("ptr-bytes", &groups("PBYTES", data, &procedures), &[], Dialect::GnuCobol);
    check_groups_by("ptr-bytes-ibm", &groups("PBYTESI", data, &procedures), &[], Dialect::Ibm);
}

fn heading(name: &str, data: &str, header: &str, statements: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION{header}.\n{statements}\n")
}

/// Each a main program and the one which it calls, which have to have names of their own.
fn check_calls(what: &str, dialect: Dialect, pairs: &[(String, String)]) {
    let groups: Vec<Vec<String>> = pairs
        .iter()
        .enumerate()
        .map(|(n, (main, sub))| {
            let (t, s) = (format!("{what}T{n}"), format!("{what}S{n}"));
            let rename = |text: &str| text.replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. {t}.")).replace("END PROGRAM T.", &format!("END PROGRAM {t}."))
                .replace("PROGRAM-ID. S.", &format!("PROGRAM-ID. {s}.")).replace("END PROGRAM S.", &format!("END PROGRAM {s}.")).replace("'S'", &format!("'{s}'"));
            vec![rename(main), rename(sub)]
        })
        .collect();
    check_groups_by(&what.to_lowercase(), &groups, &[], dialect);
}

/// Pointers as parameters: BY REFERENCE the called program can set them, BY CONTENT and BY
/// VALUE it gets a copy.
#[test]
fn parameters() {
    let data = "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\n01 R PIC X(4) VALUE 'ABCD'.\nLINKAGE SECTION.\n01 L PIC X(4).";
    let sub = |header: &str, statements: &str| {
        heading("S", "WORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'WXYZ'.\nLINKAGE SECTION.\n01 Q USAGE POINTER.\n01 K PIC X(4).", header, &format!("{statements}\nGOBACK.\nEND PROGRAM S."))
    };
    let main = |statements: &str| heading("T", data, "", &format!("{statements}\nSTOP RUN.\nEND PROGRAM T."));
    let get = sub(" USING Q", "SET Q TO ADDRESS OF W");
    let show = sub(" USING BY VALUE Q", "SET ADDRESS OF K TO Q DISPLAY K SET Q TO NULL");
    let pairs = [
        (main("CALL 'S' USING P SET ADDRESS OF L TO P DISPLAY L MOVE 'ZZ' TO L CALL 'S' USING P DISPLAY L"), get.clone()),
        (main("SET P TO NULL CALL 'S' USING BY CONTENT P IF P = NULL DISPLAY 'NULL' END-IF"), get.clone()),
        (main("SET P TO ADDRESS OF R CALL 'S' USING BY VALUE P IF P = ADDRESS OF R DISPLAY 'KEPT' END-IF"), show.clone()),
    ];
    check_calls("PPAR", Dialect::GnuCobol, &pairs);
    check_calls("PPARI", Dialect::Ibm, &pairs);
}

/// A record of the LINKAGE SECTION which is no parameter keeps its address from one call to the
/// next. A parameter whose address the program uses is where the argument is, with its address,
/// also when the program sets it, and also when the program which calls only passes on its own
/// parameter. A copy BY CONTENT has storage of its own, until the call ends. Java has no CALL
/// with OMITTED yet.
#[test]
fn address_of_parameters() {
    let main = heading("T", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'ABCD'.", "", "CALL 'S' USING R CALL 'S' USING R DISPLAY R STOP RUN.\nEND PROGRAM T.");
    let sub = |more: &str| {
        heading("S", "WORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'WXYZ'.\nLINKAGE SECTION.\n01 K PIC X(4).\n01 O PIC X(4).", " USING K",
            &format!("DISPLAY K IF ADDRESS OF O = NULL SET ADDRESS OF O TO ADDRESS OF W END-IF MOVE 'N' TO O\n{more} DISPLAY O GOBACK.\nEND PROGRAM S."))
    };
    check_calls("PADR", Dialect::GnuCobol, &[(main.clone(), sub("MOVE 'ZZ' TO W")), (main.clone(), sub("SET ADDRESS OF K TO ADDRESS OF W MOVE 'KW' TO K"))]);
    // The address of a parameter is that of the argument, and what the program puts there the
    // caller has at once.
    let data = "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\n01 G. 05 A PIC X(4) VALUE 'AAAA'. 05 B PIC X(4) VALUE 'BBBB'.";
    let main = |statements: &str| heading("T", data, "", &format!("{statements} DISPLAY G STOP RUN.\nEND PROGRAM T."));
    let sub = |header: &str, statements: &str| {
        heading("S", "WORKING-STORAGE SECTION.\n01 Q USAGE POINTER.\nLINKAGE SECTION.\n01 X PIC X(4).\n01 Y PIC X(4).", header, &format!("{statements} GOBACK.\nEND PROGRAM S."))
    };
    let tells = sub(" USING X Y", "SET Q TO ADDRESS OF X DISPLAY Q SET Q TO ADDRESS OF Y DISPLAY Q MOVE 'XX' TO X MOVE 'YY' TO Y");
    let pairs = [
        (main("SET P TO ADDRESS OF B DISPLAY P CALL 'S' USING A B"), tells.clone()),
        (main("CALL 'S' USING B A SET P TO ADDRESS OF G DISPLAY P"), tells.clone()),
        (main("CALL 'S' USING A"), sub(" USING X Y", "SET Q TO ADDRESS OF Y DISPLAY Q SET ADDRESS OF Y TO ADDRESS OF X MOVE 'Z' TO Y")),
    ];
    check_calls("PADP", Dialect::GnuCobol, &pairs);
    check_calls("PADPI", Dialect::Ibm, &pairs[..2]);
    let copies = [(main("CALL 'S' USING BY CONTENT A B CALL 'S' USING BY CONTENT A 'QQQQ' SET P TO ADDRESS OF G DISPLAY P"), tells.clone())];
    check_calls("PADC", Dialect::GnuCobol, &copies);
    check_calls("PADCI", Dialect::Ibm, &copies);
    // What has no address is passed as nothing by GnuCOBOL, and cannot be passed for IBM.
    let main = heading("T", "LINKAGE SECTION.\n01 L PIC X(4).", "", "SET ADDRESS OF L TO NULL CALL 'S' USING L STOP RUN.\nEND PROGRAM T.");
    let sub = heading("S", "LINKAGE SECTION.\n01 K PIC X(4).", " USING K", "IF ADDRESS OF K = NULL DISPLAY 'NONE' END-IF GOBACK.\nEND PROGRAM S.");
    check_calls("PNONE", Dialect::GnuCobol, &[(main.clone(), sub.clone())]);
    check_calls("PNONEI", Dialect::Ibm, &[(main, sub)]);
    let main = |statements: &str| heading("T", data, "", &format!("{statements} DISPLAY G STOP RUN.\nEND PROGRAM T."));
    let passes = heading("R", "LINKAGE SECTION.\n01 Z PIC X(8).", " USING Z", "CALL 'S' USING Z Z GOBACK.\nEND PROGRAM R.");
    let group = |n: &str| {
        [main("CALL 'R' USING G"), passes.clone(), tells.clone()].map(|p| {
            p.replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. PAL{n}T.")).replace("END PROGRAM T.", &format!("END PROGRAM PAL{n}T."))
                .replace("PROGRAM-ID. R.", &format!("PROGRAM-ID. PAL{n}R.")).replace("END PROGRAM R.", &format!("END PROGRAM PAL{n}R.")).replace("'R'", &format!("'PAL{n}R'"))
                .replace("PROGRAM-ID. S.", &format!("PROGRAM-ID. PAL{n}S.")).replace("END PROGRAM S.", &format!("END PROGRAM PAL{n}S.")).replace("'S'", &format!("'PAL{n}S'"))
        }).to_vec()
    };
    check_groups_by("ptr-pass-along", &[group("G")], &[], Dialect::GnuCobol);
    check_groups_by("ptr-pass-along-ibm", &[group("I")], &[], Dialect::Ibm);
    let omitted = heading("T", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'ABCD'.", "", "CALL 'S' USING OMITTED CALL 'S' USING R STOP RUN.\nEND PROGRAM T.");
    let tells = heading("S", "LINKAGE SECTION.\n01 K PIC X(4).", " USING K", "IF ADDRESS OF K = NULL DISPLAY 'NONE' ELSE DISPLAY K END-IF GOBACK.\nEND PROGRAM S.");
    let errors = translated_together(&[omitted, tells.clone()], Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("CALL with OMITTED")), "{errors:?}");
    // NULL, which cobc passes as a null address as well (`null_as_an_argument_of_call` of the
    // interpreter), the same.
    let null = heading("T", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'ABCD'.", "", "CALL 'S' USING NULL STOP RUN.\nEND PROGRAM T.");
    let errors = translated_together(&[null, tells], Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("CALL with OMITTED or NULL, which pass a null address")), "{errors:?}");
}

/// A pointer to WORKING-STORAGE of another program, which CANCEL makes new, and to its
/// LOCAL-STORAGE, which is gone after the call.
#[test]
fn storage_which_is_gone() {
    let main = |statements: &str| heading("T", "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).", "", &format!("{statements} SET ADDRESS OF L TO P DISPLAY L STOP RUN.\nEND PROGRAM T."));
    let sub = |section: &str| heading("S", &format!("{section} SECTION.\n01 W PIC X(4) VALUE 'WXYZ'.\nLINKAGE SECTION.\n01 Q USAGE POINTER."), " USING Q", "SET Q TO ADDRESS OF W GOBACK.\nEND PROGRAM S.");
    check_calls("PGONE", Dialect::GnuCobol, &[
        (main("CALL 'S' USING P"), sub("WORKING-STORAGE")),
        (main("CALL 'S' USING P CANCEL 'S'"), sub("WORKING-STORAGE")),
        (main("CALL 'S' USING P"), sub("LOCAL-STORAGE")),
    ]);
    // For IBM with NODYNAM CANCEL does nothing to a program which a CALL with a literal made a
    // part of the one which calls it.
    check_calls("PGONEI", Dialect::Ibm, &[(main("CALL 'S' USING P CANCEL 'S'"), sub("WORKING-STORAGE"))]);
}

/// HRLHLHCLANU020: ADDRESS OF can be of an item of the FILE SECTION, at any level.
#[test]
fn pointers_into_records_of_files() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PFILE.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/pointers' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
         FD F.\n01 R.\n 05 R1 PIC XX.\n 05 R2 PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 P USAGE POINTER.\n\
         LINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION.\n\
         OPEN OUTPUT F MOVE 'abcdef' TO R WRITE R CLOSE F OPEN INPUT F READ F\n\
         SET P TO ADDRESS OF R2 SET ADDRESS OF L TO P DISPLAY L\n\
         SET P DOWN BY 2 SET ADDRESS OF L TO P DISPLAY L SET P UP BY 7 CLOSE F.\n";
    check_groups_by("ptr-files", &[vec![source.to_string()]], &[], Dialect::MicroFocus);
}

const BASED: &str = "WORKING-STORAGE SECTION.
01 P USAGE POINTER.
01 Q USAGE POINTER.
01 N PIC 9(9) VALUE 5.
01 D PIC 9V9 VALUE 4.5.
01 B BASED. 05 B1 PIC X(3) VALUE 'ABC'. 05 B2 PIC 9(3). 05 FILLER PIC X(2). 05 B3 PIC 9(4) COMP VALUE 7.
LINKAGE SECTION.
01 L PIC X(5).
01 K PIC X(20).";

const LINKED: &str = "WORKING-STORAGE SECTION.
01 P USAGE POINTER.
01 Q USAGE POINTER.
01 N PIC S9(9) VALUE 5.
01 D PIC 9V9 VALUE 4.5.
LINKAGE SECTION.
01 B. 05 B1 PIC X(3) VALUE 'ABC'. 05 B2 PIC 9(3). 05 FILLER PIC X(2). 05 B3 PIC 9(4) COMP VALUE 7.
01 L PIC X(5).
01 K PIC X(20).";

/// ALLOCATE and FREE, with the addresses of the interpreter: storage which was given back has
/// another address when it is used again.
#[test]
fn allocate_and_free() {
    let both = [
        "ALLOCATE B INITIALIZED RETURNING P DISPLAY B1 '/' B2 '/' B3 IF P = ADDRESS OF B DISPLAY 'P' END-IF
        MOVE 'XYZ' TO B1 ALLOCATE B INITIALIZED SET ADDRESS OF L TO P DISPLAY L(1:3) B1
        FREE P IF P = NULL AND ADDRESS OF L NOT = NULL DISPLAY 'FREE' END-IF DISPLAY L",
        "ALLOCATE N CHARACTERS INITIALIZED RETURNING P SET ADDRESS OF L TO P
        IF L = LOW-VALUES DISPLAY 'LOW' END-IF MOVE 'ABCDE' TO L SET Q TO P ALLOCATE 5 CHARACTERS RETURNING P DISPLAY L
        IF P NOT = Q DISPLAY 'OTHER' END-IF SET ADDRESS OF K TO Q DISPLAY K",
        "MOVE 0 TO N ALLOCATE N CHARACTERS RETURNING P IF P = NULL DISPLAY 'NULL' END-IF
        ALLOCATE 2 * 3 + 1 CHARACTERS RETURNING P IF P NOT = NULL DISPLAY 'SOME' END-IF",
        "PERFORM 3000 TIMES ALLOCATE 1000000 CHARACTERS RETURNING P IF P = NULL DISPLAY 'NONE' END-IF FREE P END-PERFORM DISPLAY 'DONE'",
        "ALLOCATE 1073741824 CHARACTERS RETURNING P ALLOCATE 1 CHARACTERS RETURNING Q IF Q = NULL DISPLAY 'FULL' END-IF",
    ];
    let gnucobol = [
        "ALLOCATE 5 CHARACTERS INITIALIZED TO 'AB' RETURNING P SET ADDRESS OF L TO P DISPLAY L '.'
        ALLOCATE 5 CHARACTERS INITIALIZED TO ALL 'XY' RETURNING P SET ADDRESS OF L TO P DISPLAY L '.' DISPLAY P",
        "FREE P SET P TO ADDRESS OF N SET Q TO P FREE P IF P = Q DISPLAY 'KEPT' END-IF
        ALLOCATE B FREE B IF ADDRESS OF B = NULL DISPLAY 'NULL' END-IF
        ALLOCATE B SET P TO ADDRESS OF B SET Q TO P FREE P FREE Q IF Q NOT = NULL DISPLAY 'TWICE' END-IF
        FREE ADDRESS OF B DISPLAY B1",
    ];
    let ibm = [
        "ALLOCATE D CHARACTERS INITIALIZED RETURNING P SET ADDRESS OF L TO P IF L = LOW-VALUES DISPLAY 'FIVE' END-IF",
        "ALLOCATE B LOC 24 RETURNING P IF P NOT = NULL DISPLAY 'YES' END-IF DISPLAY P",
        "FREE P",
        "ALLOCATE 9 CHARACTERS RETURNING P SET Q TO P FREE P FREE Q",
    ];
    let all = |more: &[&'static str]| both.iter().chain(more).copied().collect::<Vec<&str>>();
    check_groups_by("ptr-alloc", &groups("PALLOC", BASED, &all(&gnucobol)), &[], Dialect::GnuCobol);
    check_groups_by("ptr-alloc-ibm", &groups("PALLOCI", LINKED, &all(&ibm)), &[], Dialect::Ibm);
    // A program cannot go on with what another one has freed.
    let main = heading("T", "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).", "",
        "ALLOCATE 4 CHARACTERS RETURNING P SET ADDRESS OF L TO P CALL 'S' USING L P STOP RUN.\nEND PROGRAM T.");
    let sub = heading("S", "LINKAGE SECTION.\n01 K PIC X(4).\n01 Q USAGE POINTER.", " USING K Q", "MOVE 'A' TO K DISPLAY K FREE Q DISPLAY K GOBACK.\nEND PROGRAM S.");
    check_calls("PFREED", Dialect::GnuCobol, &[(main.clone(), sub.clone())]);
    check_calls("PFREEDI", Dialect::Ibm, &[(main, sub)]);
}

/// SET ... TO ENTRY and CALL through a pointer: a program keeps its address until CANCEL, but
/// for GnuCOBOL also after it.
#[test]
fn pointers_to_programs() {
    let data = |usage: &str| format!("WORKING-STORAGE SECTION.\n01 P USAGE {usage}.\n01 Q USAGE {usage}.\n01 X PIC X(8) VALUE 'S'.\n01 D USAGE POINTER.");
    let sub = heading("S", "WORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.", "", "ADD 1 TO N DISPLAY 'S' N GOBACK.\nEND PROGRAM S.");
    let main = |usage: &str, statements: &str| (heading("T", &data(usage), "", &format!("{statements} STOP RUN.\nEND PROGRAM T.")), sub.clone());
    for (d, usage) in [(Dialect::GnuCobol, "PROGRAM-POINTER"), (Dialect::GnuCobol, "PROCEDURE-POINTER"), (Dialect::Ibm, "PROCEDURE-POINTER"), (Dialect::Ibm, "FUNCTION-POINTER"), (Dialect::MicroFocus, "PROCEDURE-POINTER"), (Dialect::MicroFocus, "PROGRAM-POINTER")] {
        // For IBM with NODYNAM SET with a literal finds S in the same program object, and with
        // an item one which it loads: two copies, which the program must not mix.
        let first = match d {
            Dialect::Ibm => "SET P TO ENTRY X",
            Dialect::MicroFocus => "SET P TO ENTRY 'S'",
            _ => "SET P TO ENTRY 'S' SET D TO ADDRESS OF X DISPLAY P DISPLAY D",
        };
        let mut pairs = vec![
            main(usage, &format!("{first} CALL P SET Q TO ENTRY X CALL Q IF P = Q DISPLAY 'SAME' END-IF SET Q TO P CALL Q")),
            main(usage, "SET P TO NULL IF P = NULL DISPLAY 'NULL' END-IF CALL P"),
        ];
        if d == Dialect::Ibm {
            pairs.push(main(usage, "SET P TO ENTRY 'S' CALL P CANCEL 'S' CALL P"));
            pairs.push(main(usage, "SET P TO ENTRY X CALL P CANCEL 'S' CALL P"));
            pairs.push(main(usage, "SET P TO ENTRY 'S' CALL P SET Q TO ENTRY X"));
        } else if d == Dialect::MicroFocus {
            // CANCEL takes its address away.
            pairs.push(main(usage, "SET P TO ENTRY 'S' CALL P CANCEL 'S' CALL P"));
        } else {
            pairs.push(main(usage, "SET P TO ENTRY 'S' CALL P CANCEL 'S' CALL P"));
            pairs.push(main(usage, "SET P TO ENTRY 'NOPE' IF P = NULL DISPLAY 'NULL' END-IF MOVE 'NOPE' TO X SET Q TO ENTRY X IF Q = NULL DISPLAY 'NONE' END-IF"));
        }
        let what = format!("PP{}{}", match d { Dialect::Ibm => "I", Dialect::MicroFocus => "M", _ => "G" }, usage[..5].chars().last().unwrap_or('X'));
        check_calls(&what, d, &pairs);
    }
}

/// Items of a group whose names are those of what `Cobol.Area` has for addresses: the group is a
/// class which extends it, with methods by these names.
#[test]
fn items_named_as_methods_of_areas() {
    let data = "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\n01 G.\n 05 OFFSET PIC 9(4) VALUE 12.\n 05 ROOT-AREA PIC X(2) VALUE 'RA'.\n\
                05 PIECE-FIRST PIC 9 VALUE 1.\n 05 PIECE-SIZE PIC 9 VALUE 2.\n 05 SHARE-WITH PIC X VALUE 'S'.\nLINKAGE SECTION.\n01 L PIC X(9).";
    let procedure = "SET P TO ADDRESS OF G SET ADDRESS OF L TO P DISPLAY L DISPLAY OFFSET ROOT-AREA PIECE-FIRST PIECE-SIZE SHARE-WITH";
    check_groups_by("ptr-names", &groups("PNAMES", data, &[procedure]), &[], Dialect::GnuCobol);
}

/// A GLOBAL item of the LINKAGE SECTION in a program which is in that one (HRLHLHPDF40A): Java has its place, and refuses to
/// set its address from there.
#[test]
fn global_linkage_items_in_a_contained_program_hrlhlhpdf40a() {
    let nested = |name: &str, outer: &str, inner: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. {name}. DATA DIVISION. WORKING-STORAGE SECTION. 01 W PIC X(3). 01 R PIC X(4) VALUE 'ABCD'.
LINKAGE SECTION. 01 L GLOBAL. 05 L1 PIC X. 05 L2 PIC X OCCURS 3.
PROCEDURE DIVISION. {outer} STOP RUN.
IDENTIFICATION DIVISION. PROGRAM-ID. S. DATA DIVISION. WORKING-STORAGE SECTION. 01 A PIC X. 01 B PIC X. LINKAGE SECTION. 01 K PIC X(4).
PROCEDURE DIVISION USING K. {inner} GOBACK.
END PROGRAM S. END PROGRAM {name}.
"
        )
    };
    let used = nested("GLNK1", "SET ADDRESS OF L TO ADDRESS OF R CALL 'S' USING R DISPLAY L R", "DISPLAY L '-' L2(2) MOVE 'X' TO L1 MOVE 'Y' TO L2(3)");
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        check_groups_by("ptr-global", &[vec![used.clone()]], &[], dialect);
    }
    let set = nested("GLNK2", "CALL 'S' USING R DISPLAY L", "SET ADDRESS OF L TO ADDRESS OF K MOVE 'XY' TO L");
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        let errors = translated_together(&[set.clone()], dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("not supported in Java: SET of ADDRESS OF L")), "{errors:?}");
    }
}

/// ACCEPT ... FROM ENVIRONMENT into an item of level 01 or 77 which is in no other storage (HRLHLHPDF801).
#[test]
fn accept_from_environment_into_an_elementary_item_is_refused_hrlhlhpdf801() {
    let data = "WORKING-STORAGE SECTION.\n01 NM PIC X(8) VALUE 'NOTHERE'.\n01 X PIC X(8) VALUE 'old'.\n77 Y PIC X(4).\n01 G. 05 Z PIC X(4).";
    for item in ["X", "Y", "Z", "G"] {
        let source = program("ENVEL", data, &format!("ACCEPT {item} FROM ENVIRONMENT NM ON EXCEPTION DISPLAY 'NO' END-ACCEPT DISPLAY {item}. STOP RUN."));
        let errors = translated_together(&[source], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("the arguments, the command line and the values of environment variables")), "{item}: {errors:?}");
    }
}

/// The item of RETURNING of a program with parameters, both of level 01 without items in them (HRLHLHDPF602): of one which another
/// program calls, and of the first one, which Java refuses as the interpreter does, with parameters and without.
#[test]
fn elementary_item_of_returning_beside_parameters_hrlhlhdpf602() {
    let called = |name: &str| {
        let data = "LINKAGE SECTION.\n01 P PIC 9(4).\n01 Q PIC 9(4).";
        program(name, data, "DISPLAY Q. MOVE 2 TO P. GOBACK.").replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING Q RETURNING P.")
    };
    let main = program("RETEL", "WORKING-STORAGE SECTION.\n01 A PIC 9(4) VALUE 7.\n01 B PIC 9(4) VALUE 8.", "CALL 'RETELS' USING A RETURNING B DISPLAY A B STOP RUN.");
    check_groups_by("ptr-returning", &[vec![main, called("RETELS")]], &[], Dialect::MicroFocus);
    for first in [called("RETELF"), called("RETELF").replace("USING Q ", "").replace("DISPLAY Q. ", "")] {
        let errors = translated_together(&[first], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert_eq!(errors, ["RETELF gives back P with RETURNING, so it has to be called by another program"]);
    }
}

/// An OCCURS DEPENDING ON which names a group whose length depends on such a table is refused as in `run` (HRLHLHPDF40F).
#[test]
fn circular_tables_are_refused_hrlhlhpdf40f() {
    let source = program("CIRC", "WORKING-STORAGE SECTION.\n01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.", "STOP RUN.");
    for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol] {
        let errors = translated_together(&[source.clone()], dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("A is not an integer")), "{errors:?}");
    }
    // In the LINKAGE SECTION only the statement which uses it is refused.
    let linkage = "LINKAGE SECTION.\n01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.";
    for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol] {
        check_groups_by("ptr-circular", &[vec![program("CIRCL", linkage, "DISPLAY 'RUNS'. STOP RUN.")]], &[], dialect);
        // Only named after USING: its length is not needed.
        let caller = program("CIRCM", "WORKING-STORAGE SECTION.\n01 G PIC X(5) VALUE '33333'.", "CALL 'CIRCN' USING G. DISPLAY 'BACK' G. STOP RUN.");
        let named = program("CIRCN", linkage, "DISPLAY 'RUNS'. GOBACK.").replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING A.");
        check_groups_by("ptr-circular-named", &[vec![caller, named]], &[], dialect);
        let used = program("CIRCU", linkage, "DISPLAY A. STOP RUN.").replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING A.");
        let errors = translated_together(&[used], dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("A is not an integer")), "{errors:?}");
    }
}

/// CALL of a program which is not there, with ON EXCEPTION, in a program without another text (HRLHLHPDF804).
#[test]
fn missing_program_with_on_exception_hrlhlhpdf804() {
    let source = program("NOTHERE", "", "CALL 'NOTTHERE' ON EXCEPTION DISPLAY 'NONE' END-CALL. STOP RUN.");
    for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol] {
        check_groups_by("ptr-missing", &[vec![source.clone()]], &[], dialect);
    }
}

/// The arguments of a CALL are found before the program is entered, whether it uses them or not: a record without storage ends the
/// run at the CALL, as in the interpreter (`arguments_without_address` there), also where only a copy of it is passed.
#[test]
fn argument_without_storage_which_the_program_does_not_use() {
    let main = |statements: &str, using: &str| {
        let data = "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\n01 W PIC X(8) VALUE 'ABCDEFGH'.\nLINKAGE SECTION.\n01 L. 05 A PIC X(4). 05 B PIC X(4).";
        heading("T", data, "", &format!("SET ADDRESS OF L TO ADDRESS OF W CALL 'S' USING {using} DISPLAY 'BEFORE'\n{statements}\nCALL 'S' USING {using} DISPLAY 'AFTER' STOP RUN.\nEND PROGRAM T."))
    };
    let sub = |statements: &str| {
        heading("S", "LINKAGE SECTION.\n01 K PIC X(4).\n01 M PIC X(4).", " USING K M", &format!("DISPLAY 'CALLED' {statements} GOBACK.\nEND PROGRAM S."))
    };
    let none = "SET ADDRESS OF L TO NULL";
    let gone = "ALLOCATE 8 CHARACTERS RETURNING P SET ADDRESS OF L TO P FREE P";
    let cases = [
        (main(none, "L W"), sub(""), "L is used, but it has no address"),
        (main(none, "B W"), sub(""), "L is used, but it has no address"),
        (main(none, "BY CONTENT L W"), sub(""), "L is used, but it has no address"),
        (main(none, "W L"), sub("DISPLAY M"), "L is used, but it has no address"),
        (main(gone, "L W"), sub(""), "L is used, but its address is not that of any storage, or of storage which is gone"),
    ];
    for (what, dialect) in [("PSTOI", Dialect::Ibm), ("PSTOM", Dialect::MicroFocus)] {
        let pairs: Vec<(String, String)> = cases.iter().map(|(m, s, _)| (m.clone(), s.clone())).collect();
        check_calls(what, dialect, &pairs);
        for (n, (main, sub, message)) in cases.iter().enumerate() {
            let failures = java_failures(&format!("{}-{n}", what.to_lowercase()), &[vec![main.clone(), sub.clone()]], dialect);
            assert!(failures.contains(message), "{dialect:?} {n}: {failures}");
        }
    }
}

/// The address of a GLOBAL record of the LINKAGE SECTION is that in a pointer of its own program, which Java has no way to from a
/// contained one: refused where ADDRESS OF names it or a part of it (HRLHLHPDFC03), and where it is given to a parameter whose address
/// is used or set there, or in a program to which that one passes it on (HRLHLHPDF804). calls-484, calls-507.
#[test]
fn address_of_a_global_linkage_record_in_a_contained_program_hrlhlhpdfc03_hrlhlhpdf804() {
    let source = |inner: &str, called: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. GLADR. DATA DIVISION. WORKING-STORAGE SECTION. 01 R PIC X(4) VALUE 'ABCD'.
LINKAGE SECTION. 01 L GLOBAL. 05 L1 PIC X. 05 L2 PIC X(3).
PROCEDURE DIVISION. SET ADDRESS OF L TO ADDRESS OF R CALL 'S' DISPLAY R STOP RUN.
IDENTIFICATION DIVISION. PROGRAM-ID. S. DATA DIVISION. WORKING-STORAGE SECTION. 01 Z1 PIC X. 01 Z2 PIC X. 01 Z3 PIC X. 01 Z4 PIC X. 01 Q USAGE POINTER.
PROCEDURE DIVISION. {inner} GOBACK.
END PROGRAM S. END PROGRAM GLADR.
IDENTIFICATION DIVISION. PROGRAM-ID. T. DATA DIVISION. WORKING-STORAGE SECTION. 01 Q USAGE POINTER. LINKAGE SECTION. 01 A. 05 A1 PIC X(4).
PROCEDURE DIVISION USING A. {called} GOBACK.
END PROGRAM T.
IDENTIFICATION DIVISION. PROGRAM-ID. U. DATA DIVISION. WORKING-STORAGE SECTION. 01 Q USAGE POINTER. LINKAGE SECTION. 01 B PIC X(4).
PROCEDURE DIVISION USING B. SET Q TO ADDRESS OF B GOBACK.
END PROGRAM U.
"
        )
    };
    let passed = "passing L to a parameter whose address is used, as it is a record of the LINKAGE SECTION of a program around this one";
    let whole = "the address of L, a record of the LINKAGE SECTION of a program around this one";
    for (inner, called, words) in [
        ("SET Q TO ADDRESS OF L", "DISPLAY A", whole),
        ("SET Q TO ADDRESS OF L2", "DISPLAY A", "the address of L2, a record of the LINKAGE SECTION of a program around this one"),
        ("CALL 'T' USING L", "SET ADDRESS OF A TO NULL", passed),
        ("CALL 'T' USING L", "CALL 'U' USING A", passed),
    ] {
        let errors = translated_together(&[source(inner, called)], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&format!("not supported in Java: {words}"))), "{inner} {called}: {errors:?}");
    }
    check_groups_by("ptr-global-passed", &[vec![source("CALL 'T' USING L DISPLAY L2", "MOVE 'WXYZ' TO A")]], &[], Dialect::MicroFocus);
}

/// Addresses of 4 bytes which come to an end, with a small space in the place of 4 GiB, and a heap without room.
const ADDRESSES: &str = r#"
import java.math.BigDecimal;

public class AddressesProbe {
    static long allocate(long size) {
        return Cobol.Addresses.allocate(BigDecimal.valueOf(size));
    }

    static void is(long found, long expected, String what) {
        if (found != expected) {
            throw new AssertionError(what + ": " + found + ", not " + expected);
        }
    }

    public static void main(String[] args) {
        long first = 0x1_0000L;
        Cobol.Addresses.limit = first + 3 * 48;
        long[] given = {allocate(32), allocate(32), allocate(32)};
        for (int i = 0; i < 3; i++) {
            is(given[i], first + 48 * i, "a new one");
        }
        is(allocate(32), 0, "none is left");
        Cobol.Addresses.release(given[1]);
        Cobol.Addresses.release(given[0]);
        is(allocate(32), given[1], "the one gone longest ago");
        is(allocate(32), given[0], "the next");
        for (int i = 0; i < 5000; i++) {
            Cobol.Addresses.release(given[2]);
            is(allocate(32), given[2], "in a loop");
        }
        for (int i : new int[] {2, 0, 1}) {
            Cobol.Addresses.release(given[i]);
        }
        is(allocate(128), first, "joined");
        is(allocate(1), 0, "none is left again");
        // A class tells it when it is loaded, once; a new run keeps it.
        Cobol.Addresses.pointers(4);
        Cobol.Addresses.startAgain();
        is(Cobol.Addresses.limit, 1L << 32, "the limit");
        // The bytes which were asked for count (MLM-031).
        long size = args.length > 0 && args[0].equals("full") ? 1 << 29 : 0;
        if (size > 0) {
            // -Xmx64m: the heap has no room (MLM-102).
            is(allocate(size), 0, "no heap");
            is(CobolLibrary.allocate(size, 4, 0, 4, "P", "-a", "-b", "-c", "-d")[0], 157, "status");
        }
        if (args.length > 0 && args[0].equals("copy")) {
            // -Xmx512m: there is room for the characters, 2 bytes each, but not for a second copy of them (MLM-102).
            is(CobolLibrary.allocate(150L << 20, 4, 0, 4, "P", "-a", "-b", "-c", "-d")[0], 0, "no copy");
            Cobol.Addresses.startAgain();
        }
        is(allocate(16), first, "after it");
        System.out.println("done");
    }
}
"#;

/// MLM-034, MLM-095 and MLM-096 of design/cases/mf-library-memory.tsv, as `addresses_are_given_again` and `free_addresses_are_joined` of
/// cobaltite-runtime; MLM-102: status 157 "Unable to allocate memory" (prcblr of Server Express 2.0, HRCLRHCALL1B) where the heap
/// has no room, and 0 where it has room for the memory only once.
#[test]
fn addresses_and_the_heap_come_to_an_end_hrclrhcall1b() {
    let shown = common::probed("addresses", "AddressesProbe", ADDRESSES, &[], &[(&[], &[]), (&["-Xmx64m"], &["full"]), (&["-Xmx512m"], &["copy"])]);
    assert_eq!(shown, ["done\n"; 3]);
}

/// MLM-077 and MLM-078: a program which Java code runs without its `main` has the memory of CBL_ALLOC_MEM at the next run too, until
/// the storage of the run is new (HRCLRHCALL1B).
#[test]
fn memory_of_a_program_run_by_java_code_hrclrhcall1b() {
    let source = program("KEEPS", "WORKING-STORAGE SECTION.\n01 P POINTER.\n01 K PIC 9 VALUE 0.\n01 RC PIC X(4) COMP-5.\nLINKAGE SECTION.\n01 A PIC X(8).",
        "ADD 1 TO K\nIF K = 1 CALL 'CBL_ALLOC_MEM' USING P BY VALUE 8 0 RETURNING RC END-IF\nSET ADDRESS OF A TO P\nIF K = 1 MOVE 'abc' TO A END-IF\nDISPLAY K A(1:3)\nGOBACK.");
    let classes = translated_together(&[source], Dialect::MicroFocus).unwrap();
    let name = &classes[0].name;
    let driver = format!(
        "public class Driver {{ public static void main(String[] a) {{ {name} k = new {name}(); k.run(); k.run(); new {name}().run(); \
         long next = Cobol.Addresses.allocate(java.math.BigDecimal.ONE); Cobol.Addresses.startAgain(); \
         System.out.println(next > 0x10000L && Cobol.Addresses.allocate(java.math.BigDecimal.ONE) == 0x10000L); }} }}\n"
    );
    assert_eq!(common::probed("keeps", "Driver", &driver, &classes, &[(&[], &[])]), ["1abc\n2abc\n1abc\ntrue\n"]);
}

/// MLM-163: where the numbers BY VALUE of a routine can be in memory of CBL_ALLOC_MEM they are looked at before the CALL, so the variable of
/// the loop around it is a field; without such memory in the run it stays a variable of the loop (design/calls.md; HRCLRHCALL53, HRCLRHCALL1B).
/// In the first program, and in a second one which gets the numbers as its parameter.
#[test]
fn loop_around_a_routine_with_a_number_in_memory_hrclrhcall53_hrclrhcall1b() {
    let table = "01 LNS.\n03 LN PIC X(4) COMP-5 OCCURS 3.";
    let own = "01 P POINTER.\n01 I PIC 9(4) COMP-5.\n01 W PIC X(4) VALUE 'abcd'.";
    let around = "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2\nCALL 'CBL_TOUPPER' USING W BY VALUE LN(I)\nDISPLAY W\nEND-PERFORM.\nGOBACK.";
    let second = program("SECOND-ONE", &format!("WORKING-STORAGE SECTION.\n{own}\nLINKAGE SECTION.\n{table}"), around).replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING LNS.");
    assert!(second.contains("USING LNS."), "{second}");
    for (section, before, is_field) in [
        ("LINKAGE SECTION.\n", "CALL 'CBL_ALLOC_MEM' USING P BY VALUE 12 0\nSET ADDRESS OF LNS TO P\n", true),
        ("", "", false),
    ] {
        let data = format!("WORKING-STORAGE SECTION.\n{own}\n{section}{table}");
        let fill = format!("{before}MOVE 2 TO LN(1) MOVE 4 TO LN(2)\n");
        let alone = translated_together(&[program("LOOPS", &data, &format!("{fill}{around}"))], Dialect::MicroFocus).unwrap().remove(0).source;
        let calls = program("CALLS", &data, &format!("{fill}CALL 'SECOND-ONE' USING LNS.\nGOBACK."));
        let called = translated_together(&[calls, second.clone()], Dialect::MicroFocus).unwrap().remove(1).source;
        for source in [alone, called] {
            assert_eq!((source.contains("for (i = 1; "), source.contains("for (int i = 1; ")), (is_field, !is_field), "{source}");
        }
    }
}
