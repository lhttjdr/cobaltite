//! Pointers, ADDRESS OF and SET ADDRESS OF, which have to do the same in Java as in the
//! interpreter, with the same addresses.

mod common;

use common::{check_groups_by, translated_together};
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
        SET ADDRESS OF L TO P DISPLAY L1",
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

/// GIVING ADDRESS OF of GOBACK for Micro Focus: the CALL gets the address
/// after GIVING (HRLHLHPDF804).
#[test]
fn giving_addresses() {
    let main = heading("T", "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).", "",
        "CALL 'S' GIVING P SET ADDRESS OF L TO P DISPLAY L MOVE 'ZZ' TO L CALL 'S' GIVING P SET ADDRESS OF L TO P DISPLAY L STOP RUN.\nEND PROGRAM T.");
    let sub = heading("S", "WORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'WXYZ'.", "", "GOBACK GIVING ADDRESS OF W.\nEND PROGRAM S.");
    check_calls("PGIV", Dialect::MicroFocus, &[(main, sub)]);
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
/// also when the program sets it. Java gives no address to a copy, or to a parameter which it
/// only passes on. It has no CALL with OMITTED yet.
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
    let errors = translated_together(&[main("CALL 'S' USING BY CONTENT A B"), tells.clone()], Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("as Java does not give addresses to copies")), "{errors:?}");
    // What has no address is passed as nothing by GnuCOBOL, and cannot be passed for IBM.
    let main = heading("T", "LINKAGE SECTION.\n01 L PIC X(4).", "", "SET ADDRESS OF L TO NULL CALL 'S' USING L STOP RUN.\nEND PROGRAM T.");
    let sub = heading("S", "LINKAGE SECTION.\n01 K PIC X(4).", " USING K", "IF ADDRESS OF K = NULL DISPLAY 'NONE' END-IF GOBACK.\nEND PROGRAM S.");
    check_calls("PNONE", Dialect::GnuCobol, &[(main.clone(), sub.clone())]);
    check_calls("PNONEI", Dialect::Ibm, &[(main, sub)]);
    let main = |statements: &str| heading("T", data, "", &format!("{statements} DISPLAY G STOP RUN.\nEND PROGRAM T."));
    let passes = heading("R", "LINKAGE SECTION.\n01 Z PIC X(8).", " USING Z", "CALL 'S' USING Z Z GOBACK.\nEND PROGRAM R.");
    let errors = translated_together(&[main("CALL 'R' USING G"), passes, tells], Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the address of Z, a parameter of the program")), "{errors:?}");
    let omitted = heading("T", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'ABCD'.", "", "CALL 'S' USING OMITTED CALL 'S' USING R STOP RUN.\nEND PROGRAM T.");
    let tells = heading("S", "LINKAGE SECTION.\n01 K PIC X(4).", " USING K", "IF ADDRESS OF K = NULL DISPLAY 'NONE' ELSE DISPLAY K END-IF GOBACK.\nEND PROGRAM S.");
    let errors = translated_together(&[omitted, tells], Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("CALL with OMITTED")), "{errors:?}");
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
