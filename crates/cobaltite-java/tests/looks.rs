//! The looks at places in Java: whether the bytes of a place are known and defined, and whether the place is there (design/calls.md,
//! "How Java looks at places"; CALLS-1200 to 1249 and 1360 to 1370 of design/cases/calls.tsv). A lambda looks at a place which need not be found, and Java
//! lets it read only variables which are never set again: each program here is compiled by `javac`. The programs run with a description
//! of the input which gives some bytes of a parameter; a use of others ends the run (docs/using/input/README.md).

mod common;

use cobaltite_semantics::Dialect;
use common::*;

const DATA: &str = "01 I PIC 9 VALUE 0.
01 J PIC 9 VALUE 0.
01 K PIC 9 VALUE 0.
01 C PIC 9(3) VALUE 0.
01 A PIC X(3) VALUE '---'.
01 B PIC X(3) VALUE 'a,b'.
01 XT PIC X VALUE 'z'.
01 X REDEFINES XT PIC 9.
01 ET VALUE '123'.
 02 E PIC 9 OCCURS 3.
01 EXT VALUE 'pqr'.
 02 EX PIC X OCCURS 3.";
const LINKAGE: &str = "01 T.
 02 TN PIC 9 OCCURS 3 INDEXED BY IX.
01 M.
 02 MR OCCURS 2.
  03 MC PIC 9 OCCURS 2.
01 V.
 02 VN PIC 9.
 02 VE PIC X OCCURS 1 TO 3 DEPENDING ON VN.
01 U PIC 9.";

const EACH: [Dialect; 3] = [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol];
/// Those which end the run at an item without a valid number.
const CHECKED: [Dialect; 2] = [Dialect::MicroFocus, Dialect::Ibm];

/// All of T is known.
const FULL: &str = "format = 1\n[[parameters]]\nname = 'T'\n[parameters.values]\n'TN(1)' = 1\n'TN(2)' = 2\n'TN(3)' = 3\n";
/// Only the first byte of T is.
const FIRST: &str = "format = 1\n[[parameters]]\nname = 'T'\nrest = 'unknown'\n[parameters.values]\n'TN(1)' = 1\n";
/// The same, and there is no program NOSUCH: with a description, a CALL of a program which is not in the run has to be told so.
const NO_NOSUCH: &str = "format = 1\n[[parameters]]\nname = 'T'\nrest = 'unknown'\n[parameters.values]\n'TN(1)' = 1\n[[calls]]\nprogram = 'NOSUCH'\nmissing = true\n";
/// Only the first byte of M is. Those before it have to be there too.
const CORNER: &str = "format = 1\n[[parameters]]\nname = 'T'\nrest = 'spaces'\n[[parameters]]\nname = 'M'\nrest = 'unknown'\n[parameters.values]\n'MC(1 1)' = 1\n";
/// The number of occurrences in V is one which there cannot be.
const NINE: &str = "format = 1\n[[parameters]]\nname = 'T'\nrest = 'spaces'\n[[parameters]]\nname = 'M'\nrest = 'spaces'\n[[parameters]]\nname = 'V'\nrest = 'spaces'\n[parameters.values]\nVN = 9\n";

const NOT_KNOWN: Ends = With("TN is used, but what is in it is not known");

/// How a program ends.
#[derive(Clone, Copy)]
enum Ends {
    /// With `after`.
    Well,
    /// With this text.
    With(&'static str),
    /// As X, whose character `z` is no number: Java does not name the item.
    NoNumber,
}
use Ends::{NoNumber, Well, With};

/// The description of the input, a statement, what it shows, and how the run ends. A paragraph is after `||`.
type Row = (&'static str, &'static str, &'static str, Ends);

fn program(name: &str, statement: &str) -> String {
    let (statement, paragraph) = statement.split_once(" || ").unwrap_or((statement, ""));
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{DATA}\nLINKAGE SECTION.\n{LINKAGE}\n\
         PROCEDURE DIVISION USING T M V U.\nMAIN-P.\n{statement}\nDISPLAY 'after' GOBACK.\n{paragraph}\n"
    )
}

/// What the interpreter displays with this description, and with what it ends if it fails.
fn interpreted_with(source: &str, toml: &str, dialect: Dialect) -> (String, Option<String>) {
    use cobaltite_interp::{description::Description, run_in, Described, Failure, World};
    let models = models_together(&[source.to_string()], dialect).unwrap();
    let programs = cobaltite_ir::join(models.iter().map(|m| cobaltite_ir::lower(m, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap()).collect());
    let mut described = Described::new(Description::parse(toml, "in.toml", std::path::Path::new("")).unwrap());
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut described), terminal: None };
    let failure = match run_in(&programs, world) {
        Ok(_) => None,
        Err(Failure::Program { text, .. }) => Some(text),
        Err(e) => panic!("{e}"),
    };
    (out.into_iter().map(char::from).collect(), failure)
}

/// What these programs show in Java with this description.
fn shown_with(what: &str, toml: &str, sources: &[String], dialect: Dialect) -> Vec<String> {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-input-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("in.toml");
    std::fs::write(&path, toml).unwrap();
    let groups: Vec<Vec<String>> = sources.iter().map(|s| vec![s.clone()]).collect();
    let shown = with_env("COBALTITE_INPUT", path.into_os_string(), || java_shown(what, &groups, dialect));
    let _ = std::fs::remove_dir_all(&folder);
    shown
}

/// Java shows this and ends so.
#[track_caller]
fn java_ends(theirs: &str, expected: &str, ends: Ends, source: &str) {
    match ends {
        Well => assert_eq!(theirs, expected, "{source}"),
        With(text) => assert!(theirs.starts_with(&format!("{expected}FAILED")) && theirs.contains(text), "Java shows {theirs}, not {expected} and {text}: {source}"),
        NoNumber => java_ends(theirs, expected, With("'z' is not a number"), source),
    }
}

/// Java and the interpreter do what each row says.
#[track_caller]
fn rows(what: &str, dialects: &[Dialect], rows: &[Row]) {
    rows_of(what, dialects, program, rows);
}

/// The same for programs which `program` makes of a name and a statement.
#[track_caller]
fn rows_of(what: &str, dialects: &[Dialect], program: impl Fn(&str, &str) -> String, rows: &[Row]) {
    let mut descriptions: Vec<&str> = rows.iter().map(|r| r.0).collect();
    descriptions.sort_unstable();
    descriptions.dedup();
    for &dialect in dialects {
        for (n, toml) in descriptions.iter().enumerate() {
            let these: Vec<(String, &Row)> = rows.iter().enumerate().filter(|(_, r)| r.0 == *toml).map(|(i, r)| (program(&format!("LOOK{i}"), r.1), r)).collect();
            let sources: Vec<String> = these.iter().map(|(s, _)| s.clone()).collect();
            let shown = shown_with(&format!("{what}-{dialect:?}-{n}"), toml, &sources, dialect);
            for ((source, (_, _, expected, ends)), theirs) in these.iter().zip(&shown) {
                let expected = format!("{expected}{}", if matches!(ends, Well) { "after\n" } else { "" });
                let (ours, why) = interpreted_with(source, toml, dialect);
                assert_eq!(ours, expected, "{dialect:?}: the interpreter ends with {why:?}: {source}");
                match ends {
                    Well => assert_eq!(why, None, "{dialect:?}: {source}"),
                    With(_) | NoNumber => {
                        let text = if let With(text) = ends { text } else { "X does not have a valid number in it" };
                        assert!(why.as_ref().is_some_and(|w| w.contains(text)), "{dialect:?}: the interpreter tells {why:?}: {source}");
                    }
                }
                java_ends(theirs, &expected, *ends, &format!("{dialect:?}: {source}"));
            }
        }
    }
}

fn java_of(source: String, dialect: Dialect) -> String {
    translated_together(&[source], dialect).unwrap().remove(0).source
}

/// The loop of CALLS-1200.
const LOOP: &str = "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 ADD E(I) TO C DISPLAY E(I) IF E(I) = 2 DISPLAY 'two' END-IF END-PERFORM DISPLAY C";

/// CALLS-1200 to 1212 and 1219: the variable of a loop tells where a place is that is looked at.
#[test]
fn looks_in_loops() {
    let all: Vec<Row> = vec![
        // CALLS-1200
        (FIRST, LOOP, "1\n2\ntwo\n3\n006\n", Well),
        // CALLS-1201, 1202 and 1203
        (FULL, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 ADD TN(I) TO C DISPLAY C IF TN(I) = 2 DISPLAY 'two' END-IF END-PERFORM", "001\n003\ntwo\n006\n", Well),
        (FIRST, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 ADD TN(I) TO C DISPLAY C END-PERFORM", "001\n", NOT_KNOWN),
        (FIRST, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 DISPLAY 'r' IF TN(I) = 2 DISPLAY 'two' END-IF END-PERFORM", "r\nr\n", NOT_KNOWN),
        // CALLS-1204, 1205, 1206 and 1207
        (FULL, "PERFORM VARYING I FROM 1 BY 1 UNTIL TN(I) = 3 DISPLAY 'r' END-PERFORM", "r\nr\n", Well),
        (FIRST, "PERFORM VARYING I FROM 1 BY 1 UNTIL TN(I) = 3 DISPLAY 'r' END-PERFORM", "r\n", NOT_KNOWN),
        (FULL, "PERFORM VARYING I FROM 1 BY 1 UNTIL TN(I) = 9 DISPLAY 'r' END-PERFORM", "r\nr\nr\n", With("a subscript of TN is 4")),
        (FULL, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 OR TN(I) = 9 DISPLAY 'r' END-PERFORM", "r\nr\nr\n", Well),
        (FIRST, "PERFORM VARYING I FROM 1 BY 1 UNTIL TN(I) = 1 OR I > 2 DISPLAY 'r' END-PERFORM", "", Well),
        // The value in the head of a loop is looked at too.
        (FIRST, "PERFORM VARYING I FROM TN(2) BY 1 UNTIL I > 0 DISPLAY 'r' END-PERFORM", "", NOT_KNOWN),
        (FIRST, "PERFORM VARYING I FROM 1 BY TN(2) UNTIL I > 3 DISPLAY 'r' END-PERFORM", "r\n", NOT_KNOWN),
        // CALLS-1208
        (CORNER, "PERFORM P VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM 1 BY 1 UNTIL J > 2 || P. DISPLAY MC(I J).", "1\n", With("MC is used, but what is in it is not known")),
        (CORNER, "PERFORM P VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM 1 BY 1 UNTIL J > 2 || P. DISPLAY I J E(J).", "111\n122\n211\n222\n", Well),
        // CALLS-1209 and 1210
        (FIRST, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 EVALUATE TN(I) WHEN 1 DISPLAY 'one' WHEN 2 DISPLAY 'two' END-EVALUATE END-PERFORM", "one\n", NOT_KNOWN),
        (FIRST, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 IF T(I:1) = '1' DISPLAY 'one' END-IF MOVE T(I:1) TO A DISPLAY A '|' END-PERFORM", "one\n1  |\n", With("T is used, but what is in it is not known")),
        // CALLS-1211
        (FULL, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 ADD TN(I + 1) TO C DISPLAY C END-PERFORM", "002\n005\n", Well),
        (FULL, "PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 3 ADD TN(IX) TO C DISPLAY C END-PERFORM", "001\n003\n006\n", Well),
        (FULL, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 ADD TN(FUNCTION MOD(I 3) + 1) TO C DISPLAY C END-PERFORM", "002\n005\n006\n", Well),
        // CALLS-1212
        (FULL, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 STRING 'abcdef' TN(I) DELIMITED BY SIZE INTO A END-STRING COMPUTE C = 1 / K + TN(I) ON SIZE ERROR DISPLAY 'se' END-COMPUTE END-PERFORM DISPLAY A", "se\nse\nse\nabc\n", Well),
        // CALLS-1219
        (FULL, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 UNSTRING B DELIMITED BY ',' INTO A EX(I) END-UNSTRING END-PERFORM DISPLAY EXT", "bbb\n", Well),
        (FIRST, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 MOVE E(I) TO TN(I) END-PERFORM DISPLAY T", "123\n", Well),
    ];
    rows("looks-loops", &EACH, &all);
    for dialect in EACH {
        // The lambda reads a field, which the head of the loop sets.
        let java = java_of(program("LOOPS", LOOP), dialect);
        assert!(java.contains("for (i = 1;"), "{dialect:?}: {java}");
        // CALLS-1208: both variables of a loop with AFTER, also where only one of them is a subscript.
        for shown in ["MC(I J)", "I J E(J)"] {
            let java = java_of(program("LOOPSJ", &format!("PERFORM P VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM 1 BY 1 UNTIL J > 2 || P. DISPLAY {shown}.")), dialect);
            assert!(java.contains("for (i = 1, j = 1;"), "{dialect:?}: {java}");
        }
    }
}

/// CALLS-1213, 1214, 1220, 1223, 1224 and 1233: a place which cannot be found says nothing where control does not come to it, and what is in
/// the operands is asked first.
#[test]
fn places_which_are_not_come_to() {
    rows(
        "looks-not-come-to",
        &EACH,
        &[
            // CALLS-1213
            (FIRST, "DISPLAY E(TN(2))", "", NOT_KNOWN),
            (FIRST, "IF K = 1 AND E(TN(2)) = 1 DISPLAY 'yes' END-IF", "", Well),
            // CALLS-1214
            (NINE, "IF K = 1 AND V = 'x' DISPLAY 'yes' END-IF", "", Well),
            (NINE, "IF K = 0 AND V = 'x' DISPLAY 'yes' END-IF", "", With("the number of occurrences in V is 9")),
            // CALLS-1220
            (FIRST, "COMPUTE C = 1 / K + E(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", Well),
            // CALLS-1224
            (FIRST, "COMPUTE C = 1 / K + TN(2) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "", NOT_KNOWN),
            // CALLS-1233
            (FIRST, "MOVE 2 TO I IF K = 1 AND TN(I) = 1 DISPLAY 'yes' END-IF", "", Well),
            (FIRST, "MOVE 2 TO I IF I = 2 AND TN(I) = 1 DISPLAY 'yes' END-IF", "", NOT_KNOWN),
            // CALLS-1223
            (FIRST, "COMPUTE C = 1 / K + TN(X) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", Well),
        ],
    );
}

/// CALLS-1225 to 1228: what is in the operands is asked first, then whether each place is there, in the order in which control comes to them.
#[test]
fn the_order_of_the_looks() {
    // CALLS-1225, and CALLS-1228
    rows("looks-order-gc", &[Dialect::GnuCobol], &[(FIRST, "ADD TN(2) TO U", "", NOT_KNOWN)]);
    rows("looks-order", &CHECKED, &[(FIRST, "ADD TN(2) TO U", "", NOT_KNOWN)]);
    rows("looks-order-if", &EACH, &[(FIRST, "IF X = TN(2) AND U = 1 DISPLAY 'yes' END-IF", "", NOT_KNOWN)]);
    // CALLS-1226 and 1227
    rows(
        "looks-order-number",
        &CHECKED,
        &[
            (FIRST, "COMPUTE C = X + TN(2)", "", NOT_KNOWN),
            (FIRST, "COMPUTE C = X + TN(K)", "", NoNumber),
        ],
    );
}

/// CALLS-1230, 1231, 1234, 1364 and 1365: a receiver whose place the statement changes is looked at when its turn comes.
#[test]
fn looks_at_a_turn() {
    rows(
        "looks-turn",
        &EACH,
        &[
            (FIRST, "ADD 1 TO K TN(K) DISPLAY K TN(1)", "12\n", Well),
            (FIRST, "MOVE 1 TO K ADD 1 TO K TN(K)", "", NOT_KNOWN),
            // CALLS-1364 and 1365
            (FIRST, "MOVE 1 TO K COMPUTE K E(TN(K)) = 2", "", NOT_KNOWN),
            (FIRST, "MOVE 1 TO K DIVIDE 5 BY 2 GIVING K REMAINDER E(TN(K))", "", NOT_KNOWN),
            (FIRST, "MOVE 2 TO K SUBTRACT 1 FROM K TN(K) DISPLAY K TN(1)", "10\n", Well),
            // A missing parameter behind a receiver whose subscript the statement sets: that has the new value by then
            // (docs/using/calls.md, "Translated programs which stop where run stops").
            (FIRST, "MOVE 1 TO I E(I) U", "", With("U is used, but the program was called without it")),
        ],
    );
    let turn = |statement: &str| format!("MOVE 4 TO I {statement} DISPLAY TN(5) DISPLAY TN(4)");
    for (i, statement) in ["MOVE 5 TO I TN(I)", "COMPUTE I TN(I) = 5"].iter().enumerate() {
        short_record(&format!("LOOKTURN{i}"), &turn(statement), "5\n", With("TN is used, but READ left it undefined"));
    }
}

/// CALLS-1730: STRING of GnuCOBOL does not come to E(J), as 0 is no subscript of it, behind an overflow. The interpreter looks at each operand
/// before the statement while some bytes are not known, and stops, not yet; Java goes on, as both do without such bytes (CALLS-1221).
#[test]
fn string_does_not_come_to_a_subscript_while_bytes_are_not_known() {
    let source = program("LOOKTURN", "STRING 'abcdef' E(J) DELIMITED BY SIZE INTO A DISPLAY A");
    let (shown, why) = interpreted_with(&source, FIRST, Dialect::GnuCobol);
    let is_known = why.as_ref().is_some_and(|w| w.contains("a subscript of E is 0")) && shown.is_empty();
    assert!(is_known, "the interpreter shows {shown:?} and ends with {why:?}: if it goes on, CALLS-1730 is right for it, and a row of `rows` says so");
    assert_eq!(shown_with("looks-turn", FIRST, &[source], Dialect::GnuCobol), ["abc\nafter\n"]);
}

/// What STRING has to wait for: an item which need not be there, and each function but those which take any characters, of items which are
/// there (CALLS-1720, 1722, 1731, 1732). What cannot
/// end the run is put together in one text. For GnuCOBOL behind an overflow, for Micro Focus and IBM with a POINTER, as they evaluate functions
/// once at the beginning (HRLHLHPDFC07; Enterprise COBOL 6.4 Language Reference, p. 459).
#[test]
fn string_waits_for_what_can_end_the_run_hrlhlhpdfc07() {
    let never = [
        "FUNCTION TRIM (B)", "FUNCTION TRIM (B LEADING)", "FUNCTION TRIM (B TRAILING)", "FUNCTION UPPER-CASE (B)", "FUNCTION LOWER-CASE (B)", "FUNCTION REVERSE (B)",
        "FUNCTION UPPER-CASE (FUNCTION TRIM (B))", "FUNCTION TRIM (E (1))", "E (1)", "B (2:1)",
    ];
    let can = [
        "FUNCTION CHAR (K)", "FUNCTION TRIM (E (K))", "FUNCTION UPPER-CASE (E (K))", "FUNCTION LOWER-CASE (E (K))", "FUNCTION REVERSE (E (K))",
        "FUNCTION TRIM (FUNCTION CHAR (K))", "FUNCTION TRIM (B (K:1))", "FUNCTION UPPER-CASE (B) (K:1)", "E (K)", "B (K:1)",
    ];
    let data = "01 W PIC X(6) VALUE 'abcdef'.\n01 A PIC X(3) VALUE '---'.\n01 B PIC X(4) VALUE ' Zz '.\n01 K PIC 9 VALUE 0.\n01 P PIC 9 VALUE 0.\n01 ET VALUE 'pqpqpq'.\n 02 E PIC X(2) OCCURS 3.";
    for (dialect, start, end, shown) in [
        (Dialect::GnuCobol, "STRING W", "INTO A", "abc\n"),
        (Dialect::MicroFocus, "STRING", "INTO A WITH POINTER P", "---\n"),
        (Dialect::Ibm, "STRING", "INTO A WITH POINTER P", "---\n"),
    ] {
        let mut groups = Vec::new();
        for (waits, operands) in [(false, &never), (true, &can)] {
            for o in operands {
                let source = source(&format!("T{}", groups.len()), data, &format!("{start} {o} DELIMITED BY SIZE {end} DISPLAY A."));
                let java = java_of(source.clone(), dialect);
                assert_eq!(java.contains("new Cobol.Stringing("), waits, "{dialect:?}, {o}:\n{java}");
                groups.push(vec![source]);
            }
        }
        for (theirs, group) in java_shown(&format!("looks-waits-{dialect:?}"), &groups, dialect).iter().zip(&groups) {
            assert_eq!(theirs, shown, "{dialect:?}: {}", group[0]);
            assert_eq!(interpreted_by(group, dialect), shown, "{dialect:?}: {}", group[0]);
        }
    }
}

/// Only TN(2) = 1 of T is known.
const SECOND: &str = "format = 1\n[[parameters]]\nname = 'T'\nrest = 'unknown'\n[parameters.values]\n'TN(2)' = 1\n";
/// Nothing of T is.
const NOTHING: &str = "format = 1\n[[parameters]]\nname = 'T'\nrest = 'unknown'\n";

/// CHK-057, 094, 128, 129 and 130: what a statement does while some bytes of a parameter are not known is what it does without them, and a
/// receiver is looked at where an earlier one has put it (HRLHLHPDFA02; Language Reference of Enterprise COBOL 6.4, pp. 298 and 401).
#[test]
fn unknown_bytes_change_nothing_else_hrlhlhdpf60ru032_hrlhlhpdfa02() {
    rows(
        "looks-nothing-else",
        &EACH,
        &[
            // CHK-094
            (FIRST, "ADD 1 TO K E(K) DISPLAY K ET", "1223\n", Well),
            // CHK-129
            (FIRST, "MOVE 2 TO K EXT(TN(K):1)", "", NOT_KNOWN),
            (FIRST, "MOVE 1 TO K MOVE 2 TO K EXT(TN(K):1)", "", NOT_KNOWN),
            (SECOND, "MOVE 1 TO K MOVE 2 TO K EXT(TN(K):1) DISPLAY K EXT", "22qr\n", Well),
        ],
    );
    // CHK-057. Java ends with the division by zero of the subscript, under ON SIZE ERROR too: not yet.
    for dialect in [Dialect::MicroFocus, Dialect::GnuCobol] {
        let source = program("LOOK0", "ADD 1 TO K E(5 / J) ON SIZE ERROR DISPLAY 'se' END-ADD DISPLAY K ET");
        assert_eq!(interpreted_with(&source, FIRST, dialect), ("se\n1123\nafter\n".to_string(), None), "{dialect:?}");
        let shown = shown_with("looks-division-in-subscript", FIRST, std::slice::from_ref(&source), dialect).concat();
        java_ends(&shown, "", With("division by zero"), &source);
    }
    // CHK-128
    rows("looks-found-is-asked", &[Dialect::MicroFocus], &[(FIRST, "STRING '12345' TN(3) DELIMITED BY SIZE INTO A", "", NOT_KNOWN)]);
    // CHK-130
    let counted = |name: &str, statement: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 V.\n 02 VE PIC X OCCURS 1 TO 3 DEPENDING ON NU.\nLINKAGE SECTION.\n01 T.\n 02 NU PIC 9.\n\
             PROCEDURE DIVISION USING T.\n{statement}\nDISPLAY 'after' GOBACK.\n"
        )
    };
    rows_of("looks-count", &[Dialect::MicroFocus, Dialect::GnuCobol], counted, &[(NOTHING, "MOVE 2 TO NU V DISPLAY NU V '.'", "22 .\n", Well), (NOTHING, "DISPLAY V", "", With("NU is used, but what is in it is not known"))]);
}

/// CHK-131: INSPECT, UNSTRING and STRING of Micro Focus and IBM find all operands before they change one (HRLHLHPDF90C, HRLHLHPDFC0B,
/// HRLHLHPDFC07; Language Reference of Enterprise COBOL 6.4, pp. 360, 459 and 471), so a look before the statement is right for each.
#[test]
fn operands_which_are_found_once_have_no_turn_hrlhlhpdf90c_hrlhlhpdfc0b_hrlhlhpdfc07() {
    let mut all: Vec<Row> = Vec::new();
    for (statement, shown) in [
        ("MOVE 1 TO K INSPECT B TALLYING K FOR ALL 'b' TN(K) FOR ALL 'a' DISPLAY K TN(1)", "22\n"),
        ("MOVE 1 TO K MOVE '2,x' TO B UNSTRING B DELIMITED BY ',' INTO K EX(TN(K)) DISPLAY K EXT", "2xqr\n"),
        ("MOVE 1 TO K MOVE '2,x' TO B UNSTRING B DELIMITED BY ',' INTO K TALLYING IN TN(K) DISPLAY K TN(1)", "22\n"),
        ("MOVE 1 TO K MOVE '2,x' TO B UNSTRING B DELIMITED BY ',' INTO K DELIMITER IN EX(TN(K)) DISPLAY K EXT", "2,qr\n"),
        ("MOVE 1 TO X STRING '2' EX(TN(X)) DELIMITED BY SIZE INTO XT DISPLAY XT", "2\n"),
    ] {
        all.extend([(FIRST, statement, shown, Well), (SECOND, statement, "", NOT_KNOWN)]);
    }
    // COUNT IN only gets a value, so its own bytes are not asked for: TN(1) goes on though nothing told it.
    let counted = "MOVE 1 TO K MOVE '2,x' TO B UNSTRING B DELIMITED BY ',' INTO K COUNT IN TN(K) DISPLAY K TN(1)";
    all.extend([(FIRST, counted, "21\n", Well), (SECOND, counted, "21\n", Well)]);
    rows("looks-found-once", &CHECKED, &all);
    // TN(4) is behind the 3 bytes which were read.
    short_record("LOOKONCE0", "MOVE 4 TO I. STRING '2' XW(TN(I)) DELIMITED BY SIZE INTO GI. DISPLAY I", "", With("TN is used, but READ left it undefined"));
}

/// A program whose parameter has the characters which `parm` gives: four groups HE of X and Y, nine digits SN, or nine characters CX.
fn with_parm(name: &str, statement: &str) -> String {
    let (set, name) = name.split_once('|').unwrap_or(("", name));
    format!(
        "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 I PIC 9 VALUE 0.\n01 K PIC 9 VALUE 0.\n01 Q PIC 9 VALUE 0.\n\
         01 AA.\n 02 X PIC 9 VALUE 1.\n 02 Y PIC 9 VALUE 1.\n01 AM.\n 02 X PIC S9 VALUE -1.\n 02 Y PIC S9 VALUE 1.\n01 GA.\n 02 X PIC 9 VALUE 1.\n 02 Y PIC 9 VALUE 0.\n\
         01 TI.\n 02 TE PIC X OCCURS 9 INDEXED BY IX.\nLINKAGE SECTION.\n01 P.\n 02 L PIC S9(4) COMP.\n 02 PS.\n  03 SN PIC 9 OCCURS 9.\n 02 PC REDEFINES PS.\n  03 CX PIC X OCCURS 9.\n\
         02 PT REDEFINES PS.\n  03 HE OCCURS 4.\n   04 X PIC 9.\n   04 Y PIC 9.\nPROCEDURE DIVISION USING P.\n{statement}\nDISPLAY 'after' GOBACK.\n"
    )
}

const TWO: &str = "format = 1\nparm = '12'\n";
const TWENTY_TWO: &str = "format = 1\nparm = '22'\n";
const FOUR: &str = "format = 1\nparm = '1234'\n";
const FOUR_OF_TWO: &str = "format = 1\nparm = '2234'\n";
const Y_BEYOND: Ends = With("Y goes up to byte 6, but the program was called with something of 4 bytes");
const DIGITS: &str = "SN(1) SN(2) SN(3) SN(4)";

/// CALLS-1243, 1244, 1247 and 1248: a receiver of a later operation of the statement.
#[test]
fn looks_at_a_turn_of_several_operations() {
    let shows = |statement: &str| format!("{statement} DISPLAY K {DIGITS}").leak() as &'static str;
    rows_of(
        "looks-several-gc",
        &[Dialect::GnuCobol],
        with_parm,
        &[
            // CALLS-1243
            (TWO, "ADD CORRESPONDING AA TO HE(X OF HE(1))", "", Y_BEYOND),
            (TWO, "ADD CORRESPONDING AA TO HE(X OF HE(1)) ON SIZE ERROR DISPLAY 'se' END-ADD", "", Y_BEYOND),
            // CALLS-1244
            (FOUR, shows("ADD CORRESPONDING AA TO HE(X OF HE(1))"), "02235\n", Well),
            (FOUR, shows("SUBTRACT CORRESPONDING AM FROM HE(X OF HE(1))"), "02233\n", Well),
        ],
    );
    // CALLS-1247
    rows_of(
        "looks-several-set",
        &EACH,
        with_parm,
        &[
            (FOUR, shows("SET IX TO 1 SET K SN(K) TO IX"), "11234\n", Well),
            (FOUR, "MOVE 1 TO K SET IX TO 5 SET K SN(K) TO IX", "", With("SN goes up to byte 7, but the program was called with something of 6 bytes")),
        ],
    );
    rows("looks-several-known", &EACH, &[(FIRST, "SET IX TO 1 SET K TN(K) TO IX DISPLAY K TN(1)", "11\n", Well)]);
    // CALLS-1248
    let acos = |name: &str, statement: &str| with_parm(&format!("$SET CHECKDIV\"ACOS\"\n|{name}"), statement);
    rows_of(
        "looks-several-acos",
        &[Dialect::MicroFocus],
        acos,
        &[
            (FOUR, "MOVE 2 TO K DIVIDE 7 BY K GIVING Q REMAINDER SN(Q) DISPLAY Q SN(1) SN(2) SN(3) SN(4)", "31214\n", Well),
            (FOUR, "DIVIDE 7 BY K GIVING Q REMAINDER SN(Q)", "", With("SN goes up to byte 9, but the program was called with something of 6 bytes")),
            (FOUR, "DIVIDE K INTO 3 GIVING Q SN(Q) DISPLAY Q SN(1) SN(2) SN(3) SN(4)", "31234\n", Well),
        ],
    );
}

/// CALLS-1245, 1360 to 1363 and 1366: each operation of a statement is looked at with what the earlier ones have changed.
#[test]
fn looks_at_each_operation() {
    rows(
        "looks-each",
        &EACH,
        &[
            // CALLS-1360
            (FIRST, "MOVE 2 TO K SET K TN(K) DOWN BY 1 DISPLAY K TN(1)", "10\n", Well),
            (FIRST, "MOVE 2 TO K SET IX TO 1 SET K E(TN(K)) TO IX DISPLAY K ET", "1123\n", Well),
            (FIRST, "MOVE 1 TO K SET K TN(K) UP BY 1", "", NOT_KNOWN),
            // CALLS-1361
            (FIRST, "SET IX TO 1 SET U E(TN(2)) TO IX", "", With("U is used, but the program was called without it")),
        ],
    );
    // CALLS-1245, 1363 and 1366
    let one = "INITIALIZE I X OF HE(I) REPLACING NUMERIC DATA BY 1 DISPLAY I SN(1) SN(2) SN(3) SN(4)";
    let four = "MOVE 1 TO I INITIALIZE I X OF HE(I) REPLACING NUMERIC DATA BY 4 DISPLAY I SN(1) SN(2)";
    let q = "INITIALIZE I CX(I) REPLACING NUMERIC DATA BY 1 ALPHANUMERIC DATA BY 'q' DISPLAY I CX(1) CX(2) CX(3) CX(4)";
    let six = "MOVE 1 TO I INITIALIZE I CX(I) REPLACING NUMERIC DATA BY 6 ALPHANUMERIC DATA BY 'q' DISPLAY I CX(1) CX(2)";
    rows_of(
        "looks-each-gc",
        &[Dialect::GnuCobol],
        with_parm,
        &[
            (FOUR, one, "11234\n", Well),
            (TWO, four, "", With("X goes up to byte 9, but the program was called with something of 4 bytes")),
            (FOUR, q, "1q234\n", Well),
            (FOUR, six, "", With("CX goes up to byte 8, but the program was called with something of 6 bytes")),
            // CALLS-1362
            (TWO, "ADD CORRESPONDING HE(X OF GA) TO GA DISPLAY GA", "", Y_BEYOND),
            (TWENTY_TWO, "MOVE CORRESPONDING HE(X OF GA) TO GA DISPLAY GA", "", Y_BEYOND),
            (FOUR, "ADD CORRESPONDING HE(X OF GA) TO GA DISPLAY GA", "24\n", Well),
            (FOUR_OF_TWO, "MOVE CORRESPONDING HE(X OF GA) TO GA DISPLAY GA", "24\n", Well),
        ],
    );
    let others = [Dialect::MicroFocus, Dialect::Ibm, Dialect::Iso1985];
    // INITIALIZE finds its subscripts before it sets the first item (ANSI X3.23-1985, IV-18; HRLHLHPDF90B).
    rows_of(
        "looks-each-others",
        &others,
        with_parm,
        &[
            (FOUR, one, "", With("a subscript of X is 0, and has to be from 1 to 4")),
            (TWO, four, "442\n", Well),
            (FOUR, q, "", With("a subscript of CX is 0, and has to be from 1 to 9")),
            (FOUR, six, "6q2\n", Well),
        ],
    );
}

/// CALLS-1246: a status whose number is not told is known not to be 0 (UCA053, HRCLRHCALL7J), also at a place which need not be found.
#[test]
fn a_status_which_is_compared_with_zero() {
    let program = |name: &str, statement: &str| {
        source(
            name,
            "01 H PIC X(4) COMP-X VALUE 77.\n01 STS.\n 02 ST PIC X(2) COMP-5 OCCURS 3.\n01 I PIC 9 VALUE 0.\n01 K PIC 9 VALUE 0.",
            &format!("MOVE 0 TO ST(1) ST(2) ST(3)\nCALL 'CBL_CLOSE_FILE' USING H RETURNING ST(2)\n{statement}\nDISPLAY 'after' GOBACK."),
        )
    };
    let all = [
        ("PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 IF ST(I) = 0 DISPLAY 'zero' ELSE DISPLAY 'failed' END-IF END-PERFORM", "zero\nfailed\nzero\n", Well),
        ("IF ST(K) = 0 DISPLAY 'zero' END-IF", "", With("a subscript of ST is 0")),
        ("IF K = 1 AND ST(K) = 0 DISPLAY 'zero' END-IF", "", Well),
    ];
    for (i, (statement, shown, ends)) in all.into_iter().enumerate() {
        let group = [vec![program(&format!("STATUS{i}"), statement)]];
        let expected = format!("{shown}{}", if matches!(ends, Well) { "after\n" } else { "" });
        java_ends(&java_shown(&format!("looks-status-{i}"), &group, Dialect::MicroFocus).concat(), &expected, ends, &group[0][0]);
        let failed = if matches!(ends, Well) { "" } else { "FAILED" };
        assert_eq!(interpreted_by(&group[0], Dialect::MicroFocus), format!("{expected}{failed}"), "{}", group[0][0]);
        if i == 0 {
            let java = java_of(group[0][0].clone(), Dialect::MicroFocus);
            assert!(java.contains("definedWithZeroIfFound"), "{java}");
        }
    }
}

/// CALLS-1249: the examples and the table of docs/using/other-results.md, "Receivers and subscripts while bytes are not known", in three languages.
#[test]
fn the_guide() {
    // The rows of the table: how the page writes each, the description, the statement and what it does. The bold one whose bytes are used
    // later is in CHK-142 to 145 of design/cases/checks-of-operations.tsv.
    let nosuch = ("`CALL \"NOSUCH\" USING E(K) ON EXCEPTION ...`", "CALL \"NOSUCH\" USING E(K) ON EXCEPTION DISPLAY 'exc' END-CALL");
    const ROWS: [(&str, &str, &str, &str, Ends); 6] = [
        ("`ADD 1 TO K E(K)`", FIRST, "ADD 1 TO K E(K) DISPLAY K ET", "1223\n", Well),
        ("`COMPUTE C = 1 / K + E(K) ON SIZE ERROR ...`", FIRST, "COMPUTE C = 1 / K + E(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE", "se\n", Well),
        ("`division by zero`", FIRST, "COMPUTE C = 1 / K + E(K)", "", With("division by zero")),
        ("`SUBTRACT 1 FROM K TN(K)`", FIRST, "MOVE 2 TO K SUBTRACT 1 FROM K TN(K) DISPLAY K TN(1)", "10\n", Well),
        // Nothing of TN is known before.
        ("`MOVE 2 TO TN(1) E(TN(1))`", NOTHING, "MOVE '111' TO ET MOVE 2 TO TN(1) E(TN(1)) DISPLAY ET", "121\n", Well),
        ("`ADD 1 TO K TN(K)`", FIRST, "MOVE 1 TO K ADD 1 TO K TN(K)", "", NOT_KNOWN),
    ];
    // Java goes on there too, as run does.
    let string = ("`STRING \"abcdef\" E(K) DELIMITED BY SIZE INTO A`", "STRING \"abcdef\" E(K) DELIMITED BY SIZE INTO A DISPLAY A");
    let mut pages = Vec::new();
    for folder in ["docs", "docs/zh", "docs/ja"] {
        let path = format!("{}/../../{folder}/using/other-results.md", env!("CARGO_MANIFEST_DIR"));
        let page = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let title = "## Receivers and subscripts while bytes are not known\n";
        let (_, part) = page.split_once("<a id=\"receivers-and-subscripts-while-bytes-are-not-known\"></a>").or_else(|| page.split_once(title)).unwrap_or_else(|| panic!("{path}: no such part"));
        let blocks: Vec<String> = part.split("```").skip(1).step_by(2).take(7).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        for written in ROWS.iter().map(|r| r.0).chain([string.0, nosuch.0]) {
            assert!(part.contains(written), "{path}: no {written}");
        }
        for text in ["a subscript of E is 0, and has to be from 1 to 3", "TN is used, but what is in it is not known", "TN is used, but READ left it undefined", "move 0 to tn(2)", "--unspecified UCA072=unguaranteed", "G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined", "move spaces to g", "H is used, but READ left it undefined", "move ur(1:ul) to h"] {
            assert!(part.contains(text), "{path}: no {text}");
        }
        pages.push(blocks);
    }
    assert!(pages[0] == pages[1] && pages[0] == pages[2], "the programs of the three languages differ");
    let [turn, moved, steps, looks, toml, kept, carried] = &pages[0][..] else { panic!("{:?}", pages[0]) };
    // TURN stops at the ADD, and goes on with a value for TN(2) or with the level.
    let group = [vec![turn.clone()]];
    assert_eq!(interpreted_by(&group[0], Dialect::MicroFocus), "FAILED");
    assert!(interpreted_failure(&group[0], Dialect::MicroFocus).contains("TN is used, but what is in it is not known"));
    java_ends(&java_shown("looks-guide-turn", &group, Dialect::MicroFocus).concat(), "", NOT_KNOWN, turn);
    let valued = [vec![turn.replace("add 1 to k", "move 0 to tn(2)\nadd 1 to k")]];
    assert_eq!(interpreted_by(&valued[0], Dialect::MicroFocus), "2 00001\n");
    java_ends(&java_shown("looks-guide-turn-valued", &valued, Dialect::MicroFocus).concat(), "2 00001\n", Well, &valued[0][0]);
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UCA072=unguaranteed").unwrap();
    with_rules(rules, || {
        assert_eq!(interpreted_by(&group[0], Dialect::MicroFocus), "2 00001\n");
        check_groups_by("looks-guide-turn-accepted", &group, &[], Dialect::MicroFocus);
    });
    // MOVED stops at its last SET, also with a value in the storage where NM was, and goes on in three steps.
    let in_steps = moved.replace("set address of nm e(tn(1) + 1) to pt\n", steps);
    assert_ne!(in_steps, *moved);
    for (what, source, expected, ends) in [("moved", moved, "", NOT_KNOWN), ("steps", &in_steps, "after\n", Well)] {
        let group = [vec![source.clone()]];
        assert_eq!(interpreted_by(&group[0], Dialect::MicroFocus), if matches!(ends, Well) { expected } else { "FAILED" }, "{source}");
        java_ends(&java_shown(&format!("looks-guide-{what}"), &group, Dialect::MicroFocus).concat(), expected, ends, source);
    }
    assert!(interpreted_failure(&[moved.clone()], Dialect::MicroFocus).contains("TN is used, but what is in it is not known"));
    // KEPT stops behind the SET, and goes on with a value first. Java refuses ACCEPT ... FROM ENVIRONMENT.
    let group = [vec![kept.clone()]];
    assert_eq!(interpreted_by(&group[0], Dialect::MicroFocus), "FAILED");
    assert!(interpreted_failure(&group[0], Dialect::MicroFocus).contains("G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined"));
    let valued = [kept.replace("display g\n", "move spaces to g\ndisplay g\n")];
    assert_eq!(interpreted_by(&valued, Dialect::MicroFocus), "    \n");
    // CARRIED takes the marks along with the MOVE, and goes on with only what was read.
    let file = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("looks-guide-kept-{}.dat", std::process::id()));
    let carried = carried.replace("kept.dat", &file.display().to_string().replace('\\', "/"));
    let only_read = carried.replace("move ur to h\n", "move ur(1:ul) to h\n");
    assert_ne!(only_read, carried);
    for (what, source, expected, ends) in [("carried", &carried, "AB\n", With("H is used, but READ left it undefined")), ("only-read", &only_read, "AB\n  \n", Well)] {
        let group = [vec![source.clone()]];
        match ends {
            With(text) => {
                assert_eq!(interpreted_by(&group[0], Dialect::MicroFocus), format!("{expected}FAILED"), "{source}");
                assert!(interpreted_failure(&group[0], Dialect::MicroFocus).contains(text), "{source}");
            }
            _ => assert_eq!(interpreted_by(&group[0], Dialect::MicroFocus), expected, "{source}"),
        }
        java_ends(&java_shown(&format!("looks-guide-{what}"), &group, Dialect::MicroFocus).concat(), expected, ends, source);
    }
    // LOOKS goes on, with bytes which are not known and without.
    let spaces = toml.replace("rest = \"unknown\"", "rest = \"spaces\"");
    assert_ne!(spaces, *toml);
    for (what, toml) in [("looks-guide", toml), ("looks-guide-spaces", &spaces)] {
        assert_eq!(interpreted_with(looks, toml, Dialect::MicroFocus), ("size error\nafter\n".to_string(), None));
        assert_eq!(shown_with(what, toml, &[looks.clone()], Dialect::MicroFocus), ["size error\nafter\n"]);
    }
    // With a description of the input, a program which is not in the run has to be told as missing, which a translated program does not
    // take; CHK-070 of design/cases/checks-of-operations.tsv has the statement in all three ways, with new memory.
    assert_eq!(interpreted_with(&program("GUIDEN", nosuch.1), NO_NOSUCH, Dialect::MicroFocus), ("exc\nafter\n".to_string(), None));
    let all: Vec<Row> = ROWS.iter().map(|(_, toml, statement, shown, ends)| (*toml, *statement, *shown, *ends)).collect();
    rows("looks-guide-rows", &[Dialect::MicroFocus, Dialect::Ibm], &all);
    let source = program("GUIDES", string.1);
    for dialect in [Dialect::MicroFocus, Dialect::Ibm] {
        assert_eq!(interpreted_with(&source, FIRST, dialect), ("abc\nafter\n".to_string(), None), "{dialect:?}");
        let shown = shown_with("looks-guide-string", FIRST, std::slice::from_ref(&source), dialect).concat();
        java_ends(&shown, "abc\nafter\n", Well, &source);
    }
}

/// IBM: these statements after a READ of a record of 3 bytes, `ABC` or what is before `|`, into an area of 6. What is behind them is undefined.
#[track_caller]
fn short_record(name: &str, statements: &str, expected: &str, ends: Ends) {
    let (record, statements) = statements.split_once("| ").filter(|(r, _)| r.len() == 3).unwrap_or(("ABC", statements));
    let source = with_files(
        name,
        &format!("SELECT F ASSIGN TO '@/{name}.dat' FILE STATUS S."),
        "FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\n01 G.\n 05 T PIC X OCCURS 6.\n01 H.\n 05 TN PIC 9 OCCURS 6.",
        "01 S PIC XX.\n01 L PIC 9.\n01 GI.\n 02 I PIC 9 VALUE 0.\n01 W PIC X(6).\n01 XWS VALUE ALL '-'.\n 02 XW PIC X(6) OCCURS 2.\n01 XWN REDEFINES XWS.\n 02 XI PIC 9.",
        &format!("OPEN OUTPUT F. MOVE '{record}' TO R. MOVE 3 TO L. WRITE R. CLOSE F. OPEN INPUT F. READ F.\n{statements}.\nDISPLAY 'after'. GOBACK."),
    );
    let group = [vec![source.clone()]];
    check_groups_by(&format!("looks-{name}"), &group, &[], Dialect::Ibm);
    let shown = java_shown(&format!("looks-{name}-shown"), &group, Dialect::Ibm).concat();
    let expected = format!("{expected}{}", if matches!(ends, Well) { "after\n" } else { "" });
    java_ends(&shown, &expected, ends, &source);
    if let With(text) = ends {
        let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("looks-{name}-ours-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let ours = interpreted_failure(&[source.replace('@', &folder.display().to_string().replace('\\', "/"))], Dialect::Ibm);
        assert!(ours.contains(text), "the interpreter tells {ours}: {source}");
        let _ = std::fs::remove_dir_all(&folder);
    }
}

/// CALLS-1367: SET of several pointers is one operation, whose first receiver changes the subscript of the second one.
#[test]
fn looks_at_a_turn_of_several_pointers() {
    let pointers = |name: &str, statement: &str| {
        let (set, name) = name.split_once('|').unwrap_or(("", name));
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 QS.\n 02 Q1 POINTER.\n01 NS REDEFINES QS.\n 02 N PIC S9(9) COMP-5.\n\
             LINKAGE SECTION.\n01 P.\n 02 L PIC S9(4) COMP.\n 02 TP POINTER OCCURS 4.\nPROCEDURE DIVISION USING P.\n{statement}\nDISPLAY 'after' GOBACK.\n"
        )
    };
    let toml = "format = 1\nparm = '12345678901234'\n";
    let all = [(toml, "MOVE 3 TO N SET Q1 TP(N + 1) TO NULL IF TP(1) = NULL DISPLAY 'null' ELSE DISPLAY 'set' END-IF", "null\n", Well)];
    rows_of("looks-pointers-gc", &[Dialect::GnuCobol], pointers, &all);
    rows_of("looks-pointers-mf", &[Dialect::MicroFocus], |name, statement| pointers(&format!("$SET NOP64\n|{name}"), statement), &all);
}

/// CALLS-1368: INITIALIZE forgets and gives marks at each of its operations, before a later one changes the subscript.
#[test]
fn marks_of_initialize_at_its_operation() {
    short_record("LOOKFILL", "MOVE 2 TO I INITIALIZE T(I) I DISPLAY T(2) '|' DISPLAY T(4)", " |\n", With("T is used, but READ left it undefined"));
    let by_item = "MOVE R TO W MOVE 1 TO I INITIALIZE XW(I) I REPLACING ALPHANUMERIC DATA BY W NUMERIC DATA BY 2 DISPLAY XW(2) DISPLAY XW(1)";
    short_record("LOOKCARR", by_item, "------\n", With("XW is used, but READ left it undefined"));
}

/// The SQLCA of a statement whose answer does not tell the rows, moved to `@TO`.
const SQL_MOVED: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. @NAME.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
    01 SQLCA. 05 SQLCODE PIC S9(9) COMP-5. 05 SQLERRM. 49 SQLERRML PIC S9(4) COMP-5. 49 SQLERRMC PIC X(70).\n\
    05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5. 05 SQLWARN. 10 SQLWARN0 PIC X. 05 SQLEXT. 10 SQLSTATE PIC X(5).\n\
    01 SVS.\n 02 SV OCCURS 2.\n  03 FILLER PIC X(76).\n  03 E PIC S9(9) COMP-5 OCCURS 6.\n  03 FILLER PIC X(6).\n@INDEX\n\
    PROCEDURE DIVISION.\nMOVE LOW-VALUES TO SVS\n@SET\nEXEC SQL DELETE FROM T1 END-EXEC\nMOVE SQLCA TO @TO\n\
    IF I = 0 DISPLAY 'none' END-IF\nIF E(2 3) = 0 DISPLAY 'zero' END-IF\nIF E(1 3) = 0 DISPLAY 'zero' END-IF\nDISPLAY 'after' GOBACK.\n";

/// CALLS-1370: each receiver of a MOVE gets the marks of what is sent right after its own store, before a later one changes its subscript.
#[test]
fn marks_of_a_move_at_each_receiver() {
    let undefined = With("XW is used, but READ left it undefined");
    short_record("LOOKFIRST", "2BC| MOVE 1 TO I MOVE R TO XW(I) GI DISPLAY I DISPLAY XW(2) DISPLAY XW(1)", "2\n------\n", undefined);
    short_record("LOOKLAST", "2BC| MOVE 1 TO I MOVE R TO GI XW(I) DISPLAY I DISPLAY XW(1) DISPLAY XW(2)", "2\n------\n", undefined);
    // The receiver has its own subscript in it: the marks go to the element which was stored.
    short_record("LOOKOWN", "2BC| MOVE 1 TO XI MOVE R TO XW(XI) DISPLAY XI DISPLAY XW(2) DISPLAY XW(1)", "2\n------\n", undefined);
    // The same for what EXEC SQL left not known: I is 0 after it.
    let toml = "format = 1\nother-sql = { sqlcode = 0 }\n";
    let program = |name: &str, index: &str, set: &str, to: &str| {
        SQL_MOVED.replacen("@NAME", name, 1).replacen("@INDEX", index, 1).replacen("@SET", set, 1).replacen("@TO", to, 1)
    };
    let own = "01 SVN REDEFINES SVS.\n 02 I PIC 99 COMP-5.";
    let sources = [
        program("LOOKSQLM", "01 GI.\n 02 I PIC 99 COMP-5 VALUE 1.\n01 GX REDEFINES GI PIC X.", "", "SV(I) GI"),
        program("LOOKSQLO", own, "MOVE 1 TO I", "SV(I)"),
    ];
    let not_known = "is used, but what is in it is not known, as it comes from the description of the input, which has no `row-count`";
    let shown = shown_with("looks-sql-move", toml, &sources, Dialect::MicroFocus);
    for (source, theirs) in sources.iter().zip(&shown) {
        let (ours, why) = interpreted_with(source, toml, Dialect::MicroFocus);
        assert!(ours == "none\nzero\n" && why.as_ref().is_some_and(|w| w.contains(not_known)), "the interpreter shows {ours} and tells {why:?}: {source}");
        java_ends(theirs, "none\nzero\n", With(not_known), source);
    }
}

/// CALLS-1217 and 1218: what a READ of a shorter record left undefined, by the variable of a loop.
#[test]
fn undefined_bytes_in_loops() {
    let undefined = With("T is used, but READ left it undefined");
    short_record("LOOKIF", "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 6 IF T(I) = 'A' DISPLAY 'first' END-IF DISPLAY T(I) END-PERFORM", "first\nA\nB\nC\n", undefined);
    short_record("LOOKSHOW", "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 6 DISPLAY T(I) END-PERFORM", "A\nB\nC\n", undefined);
    short_record("LOOKAND", "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 6 IF I < 4 AND T(I) = 'Z' DISPLAY 'yes' END-IF END-PERFORM", "", Well);
}

/// CALLS-1216: bytes which EXEC SQL left not known, in an argument which the variable of a loop finds, of a CALL of a program which is not
/// there and of an INVOKE.
#[test]
fn looks_in_loops_with_exec_sql() {
    // The answer does not tell how many rows there were: E(3), which is SQLERRD(3) in the copy.
    let toml = "format = 1\nother-sql = { sqlcode = 0 }\n";
    let program = |name: &str, classes: &str, used: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\n{classes}DATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 SQLCA. 05 SQLCODE PIC S9(9) COMP-5. 05 SQLERRM. 49 SQLERRML PIC S9(4) COMP-5. 49 SQLERRMC PIC X(70).\n\
             05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5. 05 SQLWARN. 10 SQLWARN0 PIC X. 05 SQLEXT. 10 SQLSTATE PIC X(5).\n\
             01 SAVED.\n 02 FILLER PIC X(76).\n 02 E PIC S9(9) COMP-5 OCCURS 6.\n 02 FILLER PIC X(6).\n01 Y PIC X VALUE 'y'.\n01 I PIC 9 VALUE 0.\n01 O OBJECT REFERENCE.\n\
             PROCEDURE DIVISION.\nEXEC SQL DELETE FROM T1 END-EXEC\nMOVE SQLCA TO SAVED MOVE 1 TO E(1) E(2)\n\
             PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3\n{used}\nDISPLAY 'r'\nEND-PERFORM\nDISPLAY 'after' GOBACK.\n"
        )
    };
    let sources = [
        // A description which does not tell of NOPE ends the run at a CALL whose arguments are known.
        program("SQLCALL", "", "IF I = 3 CALL 'NOPE' USING E(I) END-IF"),
        program(
            "SQLINVOK",
            "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    CharacterArray IS CLASS \"chararry\".\n",
            "INVOKE CharacterArray \"withLengthValue\" USING E(I) Y RETURNING O",
        ),
    ];
    let shown = shown_with("looks-sql", toml, &sources, Dialect::MicroFocus);
    // Java names the item which was marked, SQLERRD, and the interpreter the one which is used.
    let not_known = "is used, but what is in it is not known, as it comes from the description of the input, which has no `row-count`";
    for (source, theirs) in sources.iter().zip(&shown) {
        let (ours, why) = interpreted_with(source, toml, Dialect::MicroFocus);
        assert!(ours == "r\nr\n" && why.as_ref().is_some_and(|w| w.contains(not_known)), "the interpreter shows {ours} and tells {why:?}: {source}");
        java_ends(theirs, "r\nr\n", With(not_known), source);
        let java = java_of(source.clone(), Dialect::MicroFocus);
        assert!(java.contains("checkUnknownIfFound(() ->") && java.contains("for (i = 1;"), "{java}");
    }
}

/// A program of Micro Focus which gets 3 bytes by CBL_ALLOC_MEM and fills two of them.
fn on_new_memory(name: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P POINTER.\n01 RC PIC X(4) COMP-5.\n01 I PIC 9 VALUE 0.\n01 K PIC 9 VALUE 0.\n\
         01 C PIC 9(3) VALUE 0.\nLINKAGE SECTION.\n01 T.\n 02 E PIC X OCCURS 3.\n01 S REDEFINES T.\n 02 SN PIC 9 OCCURS 3.\nPROCEDURE DIVISION.\n\
         CALL 'CBL_ALLOC_MEM' USING P BY VALUE 3 0 RETURNING RC\nSET ADDRESS OF T TO P\n{statements}\nDISPLAY 'after' GOBACK.\n"
    )
}

/// CALLS-1235 and 1236: bytes of new memory which nothing was put into (UCA072, HRCLRHCALL1B), by the variable of a loop, and at a place
/// which control does not come to.
#[test]
fn looks_at_new_memory() {
    let source = on_new_memory("NEWMEM", "MOVE 'a' TO E(1) MOVE 'b' TO E(2)\nPERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 IF E(I) = 'b' DISPLAY 'hit' END-IF DISPLAY E(I) END-PERFORM");
    let group = vec![source.clone()];
    java_ends(&java_shown("looks-new", &[group.clone()], Dialect::MicroFocus).concat(), "a\nhit\nb\n", With("UCA072"), &source);
    assert_eq!(interpreted_by(&group, Dialect::MicroFocus), "a\nhit\nb\nFAILED");
    let ours = interpreted_failure(&group, Dialect::MicroFocus);
    assert!(ours.contains("UCA072"), "{ours}");
    let java = java_of(source, Dialect::MicroFocus);
    assert!(java.contains("for (i = 1;"), "{java}");
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UCA072=unguaranteed").unwrap();
    with_rules(rules, || {
        assert_eq!(interpreted_by(&group, Dialect::MicroFocus), "a\nhit\nb\n\0\nafter\n");
        check_groups_by("looks-new-accepted", &[group.clone()], &[], Dialect::MicroFocus);
    });
    // CALLS-1236
    let source = on_new_memory("NEWNONE", "MOVE 1 TO SN(1)\nCOMPUTE C = 1 / K + SN(K) ON SIZE ERROR DISPLAY 'se' END-COMPUTE");
    java_ends(&java_shown("looks-new-none", &[vec![source.clone()]], Dialect::MicroFocus).concat(), "se\nafter\n", Well, &source);
    assert_eq!(interpreted_by(&[source], Dialect::MicroFocus), "se\nafter\n");
}

/// CALLS-1240 and 1241: a variable of a loop which no look reads stays one of the method.
#[test]
fn loops_which_stay_as_they_are() {
    for dialect in EACH {
        let shown = "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 DISPLAY I END-PERFORM";
        rows("looks-stay", &[dialect], &[(FIRST, shown, "1\n2\n3\n", Well)]);
        let java = java_of(program("STAYS", shown), dialect);
        assert!(java.contains("for (int i = 1;"), "{dialect:?}: {java}");
        // Without USING no bytes can be unknown.
        let source = source("PLAIN", DATA, &format!("{LOOP} GOBACK."));
        check_groups_by(&format!("looks-plain-{dialect:?}"), &[vec![source.clone()]], &[], dialect);
        assert_eq!(interpreted_by(&[source.clone()], dialect), "1\n2\ntwo\n3\n006\n");
        let java = java_of(source, dialect);
        assert!(java.contains("for (int i = 1;") && !java.contains("knownIfFound"), "{dialect:?}: {java}");
    }
}
