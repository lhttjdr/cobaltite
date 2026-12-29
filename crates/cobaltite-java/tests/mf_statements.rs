//! Statements which programs in the manuals of Micro Focus use, in Java as in the interpreter: EXHIBIT (HRLHLHPDF906), ASSIGN TO DISK
//! FROM (HRLHLHPDF209), a currency string of a character which is not in ASCII (HRLHLHPDF205), and EXIT PROGRAM and GOBACK RETURNING of a short
//! alphanumeric item (HRLHLHPDF907). The cases are those of design/cases/mf-statements.tsv.

mod common;

use common::{check_groups_by, source, translated_together, with_files};
use cobaltite_semantics::Dialect;

const MF: Dialect = Dialect::MicroFocus;

/// The rules of Micro Focus with a level of the policy.
fn with_levels<T>(levels: &str, f: impl FnOnce() -> T) -> T {
    let mut rules = (*cobaltite_semantics::Rules::of(MF)).clone();
    rules.unspecified.take(levels).unwrap();
    common::with_rules(rules, f)
}

/// Checks one program in Java against the interpreter, and that against what it has to show.
#[track_caller]
fn check(what: &str, source: String, expected: &str) {
    assert_eq!(common::interpreted_by(std::slice::from_ref(&source), MF), expected, "{what}");
    check_groups_by(what, &[vec![source]], &[], MF);
}

/// EXHIBIT and EXHIBIT NAMED show the line which the interpreter shows; CHANGED is refused before there is a class (HRLHLHPDF906).
#[test]
fn exhibit_hrlhlhpdf906_urd1742952287901() {
    let data = "01 A PIC 9 VALUE 1.\n01 X PIC X(4) VALUE 'ab'.\n01 C PIC S9(9) COMP VALUE 106.\n01 COBOL-STRUCTURE.\n   05 postaladdress.\n      10 Town PIC X(5) VALUE 'Paris'.\n   05 T PIC 9 OCCURS 3 VALUE 4.\n01 I PIC 9 VALUE 2.";
    let shows = "EXHIBIT NAMED A 'x' X\nEXHIBIT A X C\nEXHIBIT NAMED Town OF COBOL-STRUCTURE C\nEXHIBIT T(I) SPACE ZERO\nSTOP RUN.";
    check("mf-exhibit", source("MFEXHIBIT", data, shows), "A = 1 x X = ab  \n1 ab   +000000106\nTOWN OF POSTALADDRESS OF COBOL-STRUCTURE = Paris C = +000000106\n4   0\n");
    let named = source("MFEXHIBITU", data, "EXHIBIT NAMED Town\nSTOP RUN.");
    with_levels("URR065=unguaranteed", || check("mf-exhibit-urr065", named.clone(), "TOWN OF POSTALADDRESS OF COBOL-STRUCTURE = Paris\n"));
    let refused = |statement: &str, expected: &str| {
        let errors = translated_together(&[source("MFEXHIBITR", data, &format!("DISPLAY 'runs'\n{statement}\nSTOP RUN."))], MF).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{statement}: {errors:?}");
    };
    refused("EXHIBIT NAMED Town", "(URR065 ");
    refused("EXHIBIT NAMED T(I)", "(URR066 ");
    refused("EXHIBIT CHANGED A", "not supported in Java: EXHIBIT CHANGED, not yet");
    refused("EXHIBIT CHANGED NAMED A", "not supported in Java: EXHIBIT CHANGED, not yet");
}

/// ASSIGN TO DISK FROM: the name which is in the item at the OPEN (HRLHLHPDF209).
#[test]
fn disk_from_hrlhlhpdf209() {
    let of = |id: &str, select: &str| {
        with_files(id, &format!("SELECT F ASSIGN TO DISK FROM {select}."), "FD F.\n01 R PIC X(4).", "01 G.\n   05 W PIC X(200) VALUE '@/one.dat'.\n01 H.\n   05 W PIC X(200) VALUE '@/two.dat'.",
            "OPEN OUTPUT F MOVE 'AB' TO R WRITE R CLOSE F\nMOVE '@/three.dat' TO W OF G\nOPEN OUTPUT F MOVE 'CD' TO R WRITE R CLOSE F\nMOVE '@/one.dat' TO W OF G\nOPEN INPUT F READ F DISPLAY R CLOSE F STOP RUN.")
    };
    let groups = [vec![of("MFDISKA", "W OF G")], vec![of("MFDISKB", "W OF H")]];
    check_groups_by("mf-disk-from", &groups, &[], MF);
}

/// A program with these SPECIAL-NAMES.
fn with_names(id: &str, names: &str, data: &str, procedure: &str) -> String {
    source(id, data, procedure).replacen("DATA DIVISION.", &format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{names}.\nDATA DIVISION."), 1)
}

/// The edited forms of a currency string, and its number: fixed, floating, with asterisks, CR and BLANK WHEN ZERO (HRLHLHPDF205, HRLHLHPDF40G).
const EDITED: &str = "MOVE 1234.5 TO E1 E2 E3 E4 E5 DISPLAY '[' E1 '][' E2 '][' E3 '][' E4 '][' E5 ']'\n\
                      MOVE -5 TO E1 E2 E3 E4 E5 DISPLAY '[' E1 '][' E2 '][' E3 '][' E4 '][' E5 ']'\n\
                      MOVE 0 TO E1 E2 E3 E4 E5 DISPLAY '[' E1 '][' E2 '][' E3 '][' E4 '][' E5 ']'\n\
                      MOVE 1234.5 TO E1 E2 MOVE E1 TO N DISPLAY N MOVE E2 TO N DISPLAY N\n\
                      COMPUTE N = FUNCTION NUMVAL-C(E1) DISPLAY N\nIF E1 = E2 DISPLAY 'SAME' ELSE DISPLAY 'OTHER' END-IF STOP RUN.";
const ITEMS: &str = "01 E1 PIC Q9999.99.\n01 E2 PIC QQQQ,QQ9.99.\n01 E3 PIC Q***,***.**.\n01 E4 PIC QQQ,QQ9.99CR.\n01 E5 PIC QZ(5) BLANK WHEN ZERO.\n01 N PIC 9(5)V99.";

/// A currency string of the characters of ASCII, and a symbol in lower case, which is its own string.
#[test]
fn currency_strings_hrlhlhpdf205_hrlhlhpdf40g() {
    let eur = with_names("MFEUR", "CURRENCY SIGN IS 'EUR' WITH PICTURE SYMBOL 'Q'", ITEMS, EDITED);
    let shown = common::interpreted_by(std::slice::from_ref(&eur), MF);
    assert!(shown.starts_with("[EUR1234.50][  EUR1,234.50]"), "{shown}");
    let small = with_names("MFSMALL", "CURRENCY SIGN IS 'q'", ITEMS, EDITED);
    assert!(common::interpreted_by(std::slice::from_ref(&small), MF).starts_with("[q1234.50]"));
    let json = with_names("MFEURJ", "CURRENCY SIGN IS 'EUR' WITH PICTURE SYMBOL 'Q'", "01 G.\n   05 K PIC 9 VALUE 1.\n   05 S PIC Q99,999.\n01 R PIC X(80).",
        "MOVE 40000 TO S MOVE SPACES TO R JSON GENERATE R FROM G DISPLAY R MOVE SPACES TO R XML GENERATE R FROM G DISPLAY R STOP RUN.");
    check_groups_by("mf-currency-strings", &[vec![eur], vec![small], vec![json]], &[], MF);
}

/// The euro of one byte (windows-1252), a sign of two bytes of Shift_JIS and the euro of three of UTF-8: Java shows the bytes which the
/// interpreter shows (abk1742952287635), and ends as it does at JSON GENERATE and XML GENERATE (UXJ025).
#[test]
fn currency_strings_beyond_ascii_hrlhlhpdf205_abk1742952287635() {
    let json = "01 G.\n   05 K PIC 9 VALUE 1.\n   05 S PIC Q99,999.\n01 R PIC X(80).\n01 N PIC 9(5).";
    let generated = |verb: &str| format!("MOVE 40000 TO S DISPLAY S COMPUTE N = FUNCTION NUMVAL-C(S) DISPLAY N {verb} GENERATE R FROM G DISPLAY R STOP RUN.");
    for (n, (encoding, sign, bytes)) in [("UTF-8", "\u{20AC}", &b"\xE2\x82\xAC"[..]), ("Shift_JIS", "\u{3012}", b"\x81\xA7"), ("windows-1252", "\u{20AC}", b"\x80")].into_iter().enumerate() {
        common::with_encoding(encoding, || {
            let names = format!("CURRENCY SIGN IS '{sign}' WITH PICTURE SYMBOL 'Q'");
            for (k, text) in [with_names(&format!("MFEURO{n}A"), &names, ITEMS, EDITED), with_names(&format!("MFEURO{n}B"), &names, json, &generated("JSON")), with_names(&format!("MFEURO{n}C"), &names, json, &generated("XML"))].into_iter().enumerate() {
                let model = common::model_with(&text, cobaltite_semantics::Options { encoding: Some(encoding.to_string()), ..cobaltite_semantics::Options::of(MF) });
                let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: encoding == "UTF-8", coverage: false }).unwrap_or_else(|e| panic!("{encoding}: {:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
                let ours = common::interpreted_lowered(&programs);
                // The bytes of the sign, each as a character.
                let sign: String = bytes.iter().map(|b| char::from(*b)).collect();
                assert!(ours.contains(&if k == 0 { format!("[{sign}1234.50]") } else { format!("{sign}40,000\n") }), "{encoding}: {ours}");
                // The failure has its message from UXJ025 (crates/cobaltite-interp/tests/currency_signs.rs).
                assert_eq!(ours.ends_with("FAILED"), k > 0, "{encoding}: {ours}");
                let classes = cobaltite_java::translate(&[&model], common::options()).unwrap_or_else(|e| panic!("{encoding}: {:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
                assert_eq!(common::java_displayed(&format!("mf-euro-{n}{k}"), &classes), ours, "{encoding}");
            }
        });
    }
}

/// EXIT PROGRAM and GOBACK RETURNING of an alphanumeric item with fewer bytes than the system area, and an integer for one
/// (HRLHLHPDF907, HRLHLHEXAM03); the CALL without RETURNING is the point UCA050.
#[test]
fn returning_short_items_uca050_hrlhlhpdf907_hrlhlhexam03() {
    let sub = |id: &str, data: &str, statement: &str| format!("{}\nEND PROGRAM {id}.", source(id, data, &format!("DISPLAY 'SUB'\n{statement}.")));
    let main = |id: &str, data: &str, procedure: &str| format!("{}\nEND PROGRAM {id}.", source(id, data, &format!("{procedure} STOP RUN.")));
    let two = "01 S PIC X(2) VALUE 'ab'.\n01 C5 PIC S9(9) COMP-5 VALUE 3.";
    let right = vec![
        main("MFSHORTM", "01 A PIC X(2).\n01 B PIC X.", "CALL 'MFSHORTA' RETURNING A DISPLAY A CALL 'MFSHORTB' GIVING A DISPLAY A\nCALL 'MFSHORTC' RETURNING B IF B = X'01' DISPLAY 'ONE' END-IF MOVE 0 TO RETURN-CODE"),
        sub("MFSHORTA", two, "EXIT PROGRAM RETURNING S"),
        sub("MFSHORTB", two, "GOBACK GIVING S"),
        sub("MFSHORTC", two, "GOBACK RETURNING 1"),
    ];
    assert_eq!(common::interpreted_by(&right, MF), "SUB\nab\nSUB\nab\nSUB\nONE\n");
    let one = |id: &str, call: &str, statement: &str| vec![main(&format!("{id}M"), "01 A PIC X(3).\n01 B PIC X(2).", &format!("CALL '{id}' {call} DISPLAY 'NO'")), sub(id, two, statement)];
    let wrong = [
        (one("MFSHORTD", "", "GOBACK RETURNING S"), "(UCA050 "),
        (one("MFSHORTE", "RETURNING B", "IF S = 'ab' GOBACK RETURNING C5 END-IF GOBACK RETURNING S"), "gives back C5, but B after RETURNING does not have its type and usage"),
        (one("MFSHORTF", "RETURNING A", "IF S = 'ab' GOBACK RETURNING S END-IF GOBACK RETURNING 1"), "gives back S with 2 bytes, but A after RETURNING has 3"),
    ];
    for (group, expected) in &wrong {
        let ours = common::interpreted_failure(group, MF);
        assert!(ours.contains(expected), "{expected}: {ours}");
    }
    let mut groups = vec![right];
    groups.extend(wrong.map(|(group, _)| group));
    check_groups_by("mf-returning-short", &groups, &[], MF);
}

/// A program of the tests of `cobaltite compile`, in free format, without its comments.
fn fixture(name: &str) -> String {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/{name}.cbl", env!("CARGO_MANIFEST_DIR"));
    let fixed = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    fixed.lines().filter(|l| l.get(6..7) != Some("*")).map(|l| format!("{}\n", l.get(7..).unwrap_or_default())).collect()
}

/// SET ... TO ENTRY of an entry point of an ENTRY statement (HRLHLHPDFC03): the example HRLHLHEXAM03 as it is, and the pointers of
/// `entry-pointers-late-mf`, of which the last one has the address of the error procedure (HRPGRHPROG03).
#[test]
fn procedure_pointers_to_entry_points_hrlhlhpdfc03_hrlhlhexam03_hrpgrhprog03() {
    let (example, late) = (fixture("entry-pointers-mf"), fixture("entry-pointers-late-mf"));
    assert_eq!(common::interpreted_by(std::slice::from_ref(&example), MF), "In menu\nIn sub1\nEnd of run\n");
    check_groups_by("mf-entry-pointers", &[vec![example], vec![late.clone()]], &[], MF);
    // Nothing calls the program with the entry point, so its class has no object to ask.
    let main = |k: usize, statements: &str| {
        let data = "01 P PROCEDURE-POINTER.\n01 X PIC X(8) VALUE 'E1'.";
        let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. EPNEVER.\nPROCEDURE DIVISION.\n    DISPLAY 'S'\n    GOBACK.\nENTRY 'E1'.\n    DISPLAY 'E1'\n    GOBACK.\nEND PROGRAM EPNEVER.\n";
        format!("{}\nEND PROGRAM EPSET{k}.\n{sub}", source(&format!("EPSET{k}"), data, statements).trim_end())
    };
    for (k, to) in ["'E1'", "X"].into_iter().enumerate() {
        check(&format!("mf-entry-never-{k}"), main(k, &format!("SET P TO ENTRY {to}\nIF P NOT = NULL DISPLAY 'set' END-IF\nSTOP RUN.")), "set\n");
    }
    let failures = common::java_failures("mf-entry-pointers-text", &[vec![late]], MF);
    let not = "EARLY is called, but it does not have the address of the entry point EPONE, which was not available at SET ... TO ENTRY (HRLHLHPDFC03): EPSUB itself has to be called before (HRPGRHPROG03)";
    assert!(failures.contains(not), "{failures}");
}

/// A MOVE from or to a group has the bytes of RETURN-CODE as they are, 4 or 8 of them (HRCDRHCDIR5S): the highest first, as COMP has them, spaces
/// behind a shorter group, and only the first ones of a longer one.
#[test]
fn return_code_from_and_to_a_group_hrcdrhcdir5s() {
    let data = |size: usize| format!("01 G.\n   05 N PIC S9({}) COMP.\n01 SHORT.\n   05 SX PIC X(2) VALUE 'ab'.\n01 LONG.\n   05 LX PIC X({size}) VALUE ALL 'c'.\n   05 LY PIC X(3) VALUE 'xyz'.\n01 A.\n   05 AX PIC X({size}).", if size == 8 { 18 } else { 9 });
    let statements = "MOVE 7 TO RETURN-CODE\nMOVE RETURN-CODE TO G\nDISPLAY N\nMOVE -5 TO N\nMOVE G TO RETURN-CODE\nIF RETURN-CODE = -5 DISPLAY 'minus' END-IF\n\
                      MOVE SHORT TO RETURN-CODE\nMOVE RETURN-CODE TO A\nDISPLAY AX '.'\nMOVE LONG TO RETURN-CODE\nMOVE RETURN-CODE TO A\nDISPLAY AX '.'\n\
                      MOVE RETURN-CODE TO SHORT\nMOVE RETURN-CODE TO LONG\nDISPLAY SHORT LONG '.'\nMOVE 0 TO RETURN-CODE\nSTOP RUN.";
    for (set, size) in [("P64", 8), ("NOP64", 4)] {
        let pad = |s: &str, n: usize| format!("{s:n$}");
        let digits = if size == 8 { "+000000000000000007" } else { "+000000007" };
        let c = "c".repeat(size);
        let expected = format!("{digits}\nminus\n{}.\n{c}.\ncc{}.\n", pad("ab", size), pad(&c, size + 3));
        let mut rules = (*cobaltite_semantics::Rules::of(MF)).clone();
        rules.platform = Some(cobaltite_rules::Platform::Unix);
        let program = format!("$SET {set}\n{}", source(&format!("RCGROUP{size}"), &data(size), statements));
        common::with_rules(rules, || check(&format!("mf-return-code-group-{size}"), program, &expected));
    }
}
