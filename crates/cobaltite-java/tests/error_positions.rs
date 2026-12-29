//! The place which a run-time error has in Java is the one which the interpreter tells: also where that is a part of a statement, or
//! a statement of another program. No manual tells it, as it is how `cobaltite run` words its messages.

mod common;

use cobaltite_semantics::Dialect;
use common::*;

/// Where `~` is in the sources, as `<file>:<line>:<column>`, and the sources without it.
fn marked(sources: &[&str]) -> (String, Vec<String>) {
    let at = sources.iter().enumerate().find_map(|(i, s)| {
        let before = &s[..s.find('~')?];
        Some(format!("{}:{}:{}: ", source_name(i), before.matches('\n').count() + 1, before.rsplit('\n').next().unwrap().chars().count() + 1))
    });
    (at.expect("one place is marked"), sources.iter().map(|s| s.replacen('~', "", 1)).collect())
}

/// Both end at the marked place, the interpreter with `text`, and Java with `in_java` if that is not empty.
fn fails_at(what: &str, sources: &[&str], dialect: Dialect, text: &str, in_java: &str) {
    let (at, sources) = marked(sources);
    let ours = interpreted_failure(&sources, dialect);
    assert!(ours.contains(&format!("{at}{text}")), "{what}: {at}{text}, but the interpreter tells {ours}");
    let theirs = java_failures(what, &[sources], dialect);
    let expected = format!("{at}{}", if in_java.is_empty() { text } else { in_java });
    assert!(theirs.contains(&expected), "{what}: {expected}, but Java tells {theirs}");
}

/// The file G is in the folder `place`.
fn sorting(place: &str, name: &str, status: &str, declaratives: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '{}/sorted-{name}'.\nSELECT G ASSIGN TO '{place}/{name}'{status}.\nSELECT W ASSIGN TO 'W'.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR PIC X.\nFD G.\n01 GR PIC X.\nSD W.\n01 WR PIC X.\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{declaratives}M SECTION.\nM1.\n\
         OPEN OUTPUT F. MOVE 'B' TO FR. WRITE FR. MOVE 'A' TO FR. WRITE FR. CLOSE F.\n{statements}\nSTOP RUN.\n",
        folder()
    )
}

/// Where the files of the programs are.
fn folder() -> &'static str {
    env!("CARGO_TARGET_TMPDIR")
}

/// SORT and MERGE (HRLHLHPDFC04): the file which fails, not the statement; the text is that of SORT where the program has a
/// FILE STATUS, or for IBM a declarative for the file, which SORT does not perform. For Micro Focus a missing folder gives 9/009 where
/// OPEN makes the file (HRERRHRERR0B), and no page tells the status where it does not (UFI055): there 35 is for a file which is not there
/// (HRLHLPDF613U907).
#[test]
fn file_of_sort_and_merge_hrlhlhpdfc04() {
    let using = "SORT W ON ASCENDING KEY WR USING F\n  ~G GIVING F.";
    let giving = "SORT W ON ASCENDING KEY WR USING F\n  GIVING ~G.";
    let use_on = |what: &str| format!("DECLARATIVES.\nON-ERROR SECTION. USE AFTER STANDARD ERROR PROCEDURE ON {what}.\nON-ERROR-1. DISPLAY 'DECLARED'.\nEND DECLARATIVES.\n");
    for (n, dialect) in [Dialect::MicroFocus, Dialect::Ibm].into_iter().enumerate() {
        let nowhere = format!("{}/nowhere", folder());
        let is_mf = dialect == Dialect::MicroFocus;
        let in_place = |place: &str, k: usize, status: &str, declaratives: &str, statement: &str, text: &str| {
            let name = format!("POS{n}{k}");
            fails_at(&format!("positions-sort-{n}-{k}"), &[&sorting(place, &name, status, declaratives, statement)], dialect, &text.replace('@', &format!("{place}/{name}")), "");
        };
        // A file which is not there: for Micro Focus in a folder which is.
        let one = |k: usize, status: &str, declaratives: &str, statement: &str, text: &str| in_place(if is_mf { folder() } else { &nowhere }, k, status, declaratives, statement, text);
        one(0, "", "", using, "opening G (@) failed with the status 35");
        one(1, " FILE STATUS S", "", using, "opening G for SORT failed with the status 35");
        // The declarative is performed, and no page tells how the statement goes on after that, for Micro Focus only a MERGE
        // (UFI043): it ends the run.
        let after_use = "not supported: SORT and MERGE after the USE procedure for G came to its end";
        if is_mf {
            let untold = "not supported: going on with SORT or MERGE after the USE procedure, as opening G failed with the status 35 (UFI043 ";
            one(2, "", &use_on("G"), "MERGE W ON ASCENDING KEY WR USING ~G F\n  OUTPUT PROCEDURE P1.\nSTOP RUN.\nP1.\nRETURN W AT END CONTINUE.", untold);
        } else {
            one(2, "", &use_on("G"), "~SORT W ON ASCENDING KEY WR USING F\n  G GIVING F.", after_use);
        }
        in_place(&nowhere, 5, " FILE STATUS S", "", giving, if is_mf { "opening G for SORT failed with the status 9/009" } else { "opening G for SORT failed with the status 3" });
        one(7, "", "", "MERGE W ON ASCENDING KEY WR USING ~F G\n  OUTPUT PROCEDURE P1.\nSTOP RUN.\nP1.\nRETURN W AT END CONTINUE.", "the records of F are not in the order of the keys of MERGE");
        if is_mf {
            let untold = "not supported: OPEN INPUT of the file G, whose folder is not there (UFI055 ";
            for (k, status, declaratives) in [(8, "", String::new()), (9, " FILE STATUS S", String::new()), (10, "", use_on("G"))] {
                in_place(&nowhere, k, status, &declaratives, using, untold);
            }
        }
        // Micro Focus does not tell for which files a declarative for a mode is (URR014).
        if dialect == Dialect::Ibm {
            one(3, "", &use_on("INPUT"), "~SORT W ON ASCENDING KEY WR USING F\n  G GIVING F.", after_use);
            one(4, "", &use_on("OUTPUT"), using, "opening G (@) failed with the status 35");
            one(6, "", &use_on("OUTPUT"), "~SORT W ON ASCENDING KEY WR USING F\n  GIVING G.", after_use);
        }
    }
}

/// The WHEN of SEARCH, SEARCH ALL and EVALUATE whose condition fails (HRLHLHPDFC01, HRLHLHPDF903), not the statement.
#[test]
fn condition_of_a_when_hrlhlhpdfc01_hrlhlhpdf903() {
    let source = |name: &str, statement: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T.\n 02 E PIC 9 OCCURS 5 ASCENDING KEY E INDEXED BY I VALUE 1.\n\
                 01 K PIC 9 VALUE 3.\n01 J PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nSET I TO 1.\n{statement}\nSTOP RUN.\n")
    };
    let statements = [
        "SEARCH E\n  WHEN E(I) = 7 DISPLAY 'A'\n  ~WHEN E(J) = 1 DISPLAY 'B'\nEND-SEARCH.",
        "SEARCH ALL E\n  ~WHEN E(I) = E(J) DISPLAY 'A'\nEND-SEARCH.",
        "EVALUATE TRUE\n  WHEN K = 7 DISPLAY 'A'\n  ~WHEN E(J) = 1 DISPLAY 'B'\nEND-EVALUATE.",
        "EVALUATE E(J)\n  ~WHEN 1 DISPLAY 'A'\n  WHEN 2 DISPLAY 'B'\nEND-EVALUATE.",
    ];
    for (n, statement) in statements.into_iter().enumerate() {
        let source = source(&format!("POSW{n}"), statement);
        fails_at(&format!("positions-when-{n}"), &[&source], Dialect::MicroFocus, "a subscript of E is 0, and has to be from 1 to 5", "");
    }
}

/// What a program gives back without the type and usage of the item after RETURNING, or without a number for RETURN-CODE
/// (HRLHLHPDF804): the GOBACK which was reached, in the source of its program, not the CALL. The items of the program can have the names of what Java keeps for it.
#[test]
fn goback_of_what_does_not_fit_hrlhlhpdf804() {
    let main = |call: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. POSM.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4).\n01 P USAGE POINTER.\n01 X USAGE BINARY PIC S9(9).\n01 NAM PIC X(8) VALUE 'POSS'.\nPROCEDURE DIVISION.\n{call}\nDISPLAY 'NOT HERE'\nSTOP RUN.\nEND PROGRAM POSM.\n");
    let sub = |statements: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. POSS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 AREA-NAME PIC X(4) VALUE 'WXYZ'.\n01 LEFT-AT PIC X(4) VALUE '0012'.\n01 GIVEN-AREA PIC 9 VALUE 2.\nPROCEDURE DIVISION.\n{statements}\nEND PROGRAM POSS.\n");
    let two = "IF GIVEN-AREA = 1\n  GOBACK GIVING LEFT-AT\nEND-IF\n~GOBACK GIVING AREA-NAME.";
    let no_type = |given: &str, item: &str| format!("POSS gives back {given}, but {item} after RETURNING does not have its type and usage");
    let no_number = "AREA-NAME does not have a valid number in it, but X\"5758595A\"";
    let cases = [
        ("CALL 'POSS' RETURNING P", two, no_type("AREA-NAME", "P")),
        ("CALL NAM GIVING X", two, no_type("AREA-NAME", "X")),
        ("CALL 'POSS' GIVING R", "DISPLAY LEFT-AT\n  ~GOBACK.", no_type("RETURN-CODE", "R")),
        ("CALL 'POSS' GIVING R", "DISPLAY LEFT-AT\n  ~EXIT PROGRAM.", no_type("RETURN-CODE", "R")),
        ("CALL 'POSS'", two, no_number.to_string()),
        ("CALL NAM", two, no_number.to_string()),
    ];
    for (n, (call, statements, text)) in cases.iter().enumerate() {
        fails_at(&format!("positions-goback-{n}"), &[&main(call), &sub(statements)], Dialect::MicroFocus, text, "");
        // Both in one source.
        fails_at(&format!("positions-goback-one-{n}"), &[&format!("{}{}", main(call), sub(statements))], Dialect::MicroFocus, text, "");
    }
}

/// A program which comes to the end of its statements goes back there, as by an implicit EXIT PROGRAM (HRLHLHCPRO01U958): what it gives back and does
/// not fit has the place of the last character of its statements. Also where a CALL of the same program left it by GOBACK before that.
#[test]
fn end_of_the_statements_of_what_does_not_fit_hrlhlhpdf804() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. POSM.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(4).\nPROCEDURE DIVISION.\nCALL 'POSS' GIVING R\nDISPLAY 'NOT HERE'\nSTOP RUN.\nEND PROGRAM POSM.\n";
    let sub = |data: &str, statements: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. POSS.\n{data}{statements}\nEND PROGRAM POSS.\n");
    let counted = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 M PIC 9 VALUE 0.\n";
    let cases = [
        sub("", "PROCEDURE DIVISION.\nDISPLAY 'IN S'~."),
        sub("", "PROCEDURE DIVISION.\nP1.\n  DISPLAY 'IN S'.\nP2.\n  CONTINUE~."),
        sub(counted, "PROCEDURE DIVISION.\nADD 1 TO N\nIF N = 2\n  GOBACK\nEND-IF\nCALL 'POSS'\nDISPLAY 'BACK'~."),
    ];
    let text = "POSS gives back RETURN-CODE, but R after RETURNING does not have its type and usage";
    for (n, sub) in cases.iter().enumerate() {
        fails_at(&format!("positions-end-{n}"), &[main, sub], Dialect::MicroFocus, text, "");
        fails_at(&format!("positions-end-one-{n}"), &[&format!("{main}{sub}")], Dialect::MicroFocus, text, "");
    }
}

/// For IBM a numeric-edited item after RETURNING gets the number which the characters show (Enterprise COBOL 6.5 Language Reference,
/// p. 332): where they show none the run ends at the GOBACK.
#[test]
fn goback_of_a_numeric_edited_item_which_shows_no_number() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. POSE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n   02 T PIC ZZ9 OCCURS 2.\n01 I PIC 9 VALUE 2.\nPROCEDURE DIVISION.\nCALL 'POSES' RETURNING T(I)\nDISPLAY 'NOT HERE'\nSTOP RUN.\nEND PROGRAM POSE.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. POSES.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC ZZ9.\n01 LX REDEFINES L PIC XXX.\nPROCEDURE DIVISION RETURNING L.\nMOVE 'abc' TO LX\n~GOBACK.\nEND PROGRAM POSES.\n";
    fails_at("positions-numeric-edited", &[main, sub], Dialect::Ibm, "L does not have a valid number in it, but X\"616263\"", "");
}
