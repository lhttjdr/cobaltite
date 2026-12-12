//! Executes small programs. What they display is what they also do when
//! compiled by GnuCOBOL 3.2, unless it says otherwise.

use koopa_interp::{run, Failure};
use koopa_parser::{CobolParser, ParserConfig, SourceFormat};

fn lowered(data: &str, procedure: &str) -> Result<koopa_ir::Program, Vec<String>> {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    );
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(&source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = koopa_semantics::analyze(&results.tree.unwrap(), Default::default());
    let options = koopa_ir::Options { dialect: Default::default(), utf8: true };
    koopa_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

#[track_caller]
fn check(data: &str, procedure: &str, expected: &str) {
    let mut out = Vec::new();
    run(&lowered(data, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), expected, "{procedure}");
}

#[track_caller]
fn fails(data: &str, procedure: &str, expected: &str) {
    match run(&lowered(data, procedure).unwrap(), &mut Vec::new(), &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => assert_eq!(text, expected),
        other => panic!("{other:?}"),
    }
}

#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    let errors = lowered(data, procedure).map(|p| p.to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

const N: &str = "01 N PIC 9(3).\n01 M PIC S9(3)V99.\n01 I PIC 99.\n01 J PIC 99.";

#[test]
fn arithmetic() {
    check(N, "COMPUTE N = 1500 ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY N.", "SE\n\0\0\0\n");
    check(N, "COMPUTE N = 1500 DISPLAY N.", "500\n");
    check(N, "COMPUTE M ROUNDED = 2 / 3 DISPLAY M.", "+000.67\n");
    check(N, "COMPUTE M = - (2 + 1) * 2 ** 3 DISPLAY M.", "-024.00\n");
    check(N, "DIVIDE -7 BY 2 GIVING M REMAINDER N DISPLAY M ' ' N.", "-003.50 000\n");
    check(N, "DIVIDE 7 BY 2 GIVING N ROUNDED REMAINDER M DISPLAY N M.", "004+001.00\n");
    // The addends are added up once.
    check(N, "MOVE 5 TO N MOVE 1 TO M ADD 1 N TO N M DISPLAY N M.", "011+007.00\n");
    check(N, "DIVIDE 1 BY 0 GIVING N ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-DIVIDE.", "SE\n");
}

/// IBM cuts quotients off after as many decimals as the statement needs;
/// GnuCOBOL gives 10.
#[test]
fn precision_of_quotients() {
    check(N, "COMPUTE N = 10 / 4 * 4 DISPLAY N.", "008\n");
    check(N, "COMPUTE N = 10 * 4 / 4 DISPLAY N.", "010\n");
}

#[test]
fn abbreviated_conditions() {
    let test = |condition: &str, n: u32, expected: bool| {
        let text = format!("MOVE {n} TO N MOVE 9 TO I IF {condition} DISPLAY 'Y' ELSE DISPLAY 'N' END-IF.");
        check(N, &text, if expected { "Y\n" } else { "N\n" });
    };
    test("N = 1 OR 2", 2, true);
    test("N NOT = 1 AND 2", 2, false);
    test("N NOT = 1 OR 2", 2, true);
    // NOT is for the first one only, and AND goes before OR.
    test("NOT N = 1 OR 2", 1, false);
    test("NOT N = 2 OR 2", 2, true);
    test("I = 8 AND N = 1 OR 2", 2, true);
    test("N > 1 AND < 5", 3, true);
    test("N = (4 OR 5)", 5, true);
    test("N IS POSITIVE AND NOT I IS ZERO", 5, true);
}

#[test]
fn condition_names() {
    let data = "01 T.\n 05 E PIC 9 OCCURS 3.\n  88 OK VALUE 1 THRU 3 7.\n01 X PIC X(3).\n 88 NONE VALUE SPACES.";
    check(
        data,
        "SET OK(2) TO TRUE SET NONE TO TRUE MOVE 4 TO E(1) MOVE 7 TO E(3)
         IF OK(2) AND OK(3) AND NOT OK(1) AND NONE DISPLAY T '|' X '|' END-IF.",
        "417|   |\n",
    );
}

#[test]
fn evaluate() {
    let text = "PERFORM VARYING N FROM 0 BY 1 UNTIL N > 7
        EVALUATE N ALSO TRUE
          WHEN ZERO ALSO ANY DISPLAY 'ZERO'
          WHEN 1 ALSO N > 5 DISPLAY 'NEVER'
          WHEN 2 ALSO TRUE
          WHEN 3 THRU 4 ALSO N < 4 DISPLAY '2-3'
          WHEN NOT 5 ALSO NOT N = 6 DISPLAY 'NOT 5'
          WHEN OTHER DISPLAY 'OTHER'
        END-EVALUATE END-PERFORM.";
    check(N, text, "ZERO\nNOT 5\n2-3\n2-3\nNOT 5\nOTHER\nOTHER\nNOT 5\n");
}

#[test]
fn performing() {
    let text = "PERFORM B VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM I BY 1 UNTIL J > 3.
        DISPLAY '|' I J. PERFORM C THRU D 2 TIMES. DISPLAY '.'. STOP RUN.
        B. DISPLAY I J ' ' WITH NO ADVANCING.
        C. DISPLAY 'C' NO ADVANCING.
        D. DISPLAY 'D' NO ADVANCING.";
    check(N, text, "0101 0102 0103 0202 0203 |0303\nCDCD.\n");
    let text = "MOVE 1 TO I PERFORM WITH TEST AFTER UNTIL I > 1 DISPLAY I ADD 5 TO I END-PERFORM
        PERFORM UNTIL EXIT ADD 1 TO I IF I = 8 EXIT PERFORM CYCLE END-IF DISPLAY I IF I > 8 EXIT PERFORM END-IF END-PERFORM.";
    check(N, text, "01\n07\n09\n");
    check(
        N,
        "PERFORM WITH TEST AFTER VARYING I FROM 1 BY 1 UNTIL I = 2 AFTER J FROM 1 BY 1 UNTIL J = 2 DISPLAY I J END-PERFORM
         DISPLAY I J.",
        "0101\n0102\n0201\n0202\n0202\n",
    );
}

#[test]
fn jumps() {
    let text = "A. MOVE 2 TO I. GO TO B C D DEPENDING ON I.
        B. DISPLAY 'B'.
        C. DISPLAY 'C'. IF I = 2 NEXT SENTENCE ELSE DISPLAY 'NO'. DISPLAY 'D' WITH NO ADVANCING. EXIT PARAGRAPH. DISPLAY 'NO'.
        D. DISPLAY 'D'.";
    check(N, text, "C\nDD\n");
    // Out of a performed paragraph, again and again. What GnuCOBOL makes of
    // this displays nothing.
    let text = "MOVE 0 TO N. A. ADD 1 TO N PERFORM B. DISPLAY 'NO'.
        B. IF N < 900 GO TO A. DISPLAY N. STOP RUN.";
    check(N, text, "900\n");
}

#[test]
fn tables_and_parts() {
    let data = "01 T VALUE 'ABCDEF'.\n 05 R OCCURS 2 INDEXED BY X.\n  10 C PIC X OCCURS 3.\n01 I PIC 9 VALUE 2.";
    check(data, "SET X TO 1 SET X UP BY 1 DISPLAY C(X, I) C(X - 1 I + 1) R(1) T(I:2) T(5:).", "ECABCBCEF\n");
    // The source is taken once, and the second target after the first is set.
    check(data, "MOVE 3 TO I C(1 I) DISPLAY I T.", "3AB3DEF\n");
    fails(data, "MOVE 4 TO I DISPLAY C(1 I).", "a subscript of C is 4, and has to be from 1 to 3");
    fails(data, "DISPLAY T(I:6).", "T(2:6) is not within its 6 characters");
}

#[test]
fn what_is_wrong_is_not_hidden() {
    fails("01 N PIC 9(3) COMP-3.", "ADD 1 TO N.", "N does not have a valid number in it, but X\"0000\"");
    fails(N, "MOVE 0 TO N DIVIDE 1 BY N GIVING M.", "division by zero");
    refused(N, "DISPLAY 'A' CALL 'X' DISPLAY Q.", "not supported: CALL 'X'");
    refused(N, "DISPLAY 'A' CALL 'X' DISPLAY Q.", "Q is not defined");
    refused("01 N PIC 9 VALUE 12.", "DISPLAY N.", "the VALUE does not fit the PICTURE");
    refused(N, "MOVE M TO N MOVE SPACES TO N.", "N is a number");
    refused("01 X PIC X(5).\n01 M PIC 9V9.", "MOVE M TO X.", "X cannot receive a number with decimals");
    refused(N, "COMPUTE N = 2 ** N.", "an exponent");
}

#[test]
fn return_code() {
    let p = lowered(N, "MOVE 12 TO RETURN-CODE STOP RUN.").unwrap();
    assert_eq!(run(&p, &mut Vec::new(), &mut Vec::new()).unwrap(), 12);
}
