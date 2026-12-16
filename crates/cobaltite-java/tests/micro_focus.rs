//! Programs by the rules of Micro Focus, which have to do the same in Java as in the
//! interpreter.

mod common;

use common::{check_groups_by, source};
use cobaltite_semantics::Dialect;

fn check(what: &str, data: &str, procedure: &str) {
    check_groups_by(what, &[vec![source("MFPROG", data, procedure)]], &[], Dialect::MicroFocus);
}

/// Data without a VALUE is spaces, also in numbers (run.data-without-value = "spaces").
#[test]
fn data_without_value() {
    let data = "01 G.\n   05 T PIC X(3).\n   05 N PIC 9(3).\n01 H PIC X(4).\n01 K PIC 9(2) COMP-3.";
    check("mf-spaces", data, "DISPLAY '[' G ']' '[' H ']'. MOVE 12 TO N. DISPLAY '[' G ']'. MOVE 5 TO K. DISPLAY K. STOP RUN.");
}

/// ARITHMETIC"MF": exact sums and products, with at most 40 digits from the first one which
/// is not zero, also in quotients (run.arithmetic = "40-digits").
#[test]
fn forty_digits() {
    let data = "01 A PIC S9(18) VALUE 123456789012345678.\n01 B PIC S9(18) VALUE -987654321098765432.\n\
                01 C PIC S9(3)V9(4) VALUE 7.25.\n01 Q PIC S9(5)V9(8).\n01 R PIC S9(18).\n01 X PIC S9(30)V9(8).\n\
                01 S PIC S9(4).\n01 M PIC S9(4).\n01 E PIC -9(18).9(8).";
    let procedure = "COMPUTE Q = 1 / 3. DISPLAY Q. COMPUTE Q ROUNDED = 2 / 3. DISPLAY Q. \
                     COMPUTE Q = C / 7 * 3. DISPLAY Q. COMPUTE X = A * B / 1000000000000. MOVE X TO E. DISPLAY E. \
                     COMPUTE R = A * B / A. DISPLAY R. COMPUTE X = (A * B * C) / (B * 3). MOVE X TO E. DISPLAY E. \
                     COMPUTE R = A * B ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY R END-COMPUTE. \
                     COMPUTE R = A + B - C * 4. DISPLAY R. \
                     DIVIDE 100 BY 7 GIVING S REMAINDER M. DISPLAY S ' ' M. \
                     DIVIDE C BY 3 GIVING S ROUNDED REMAINDER M. DISPLAY S ' ' M. \
                     COMPUTE Q = FUNCTION MOD(-11, 4) + FUNCTION REM(-11, 4). DISPLAY Q. \
                     COMPUTE X = FUNCTION SUM(A B C) / 9. MOVE X TO E. DISPLAY E. \
                     IF A * B / 7 > B THEN DISPLAY 'GREATER' ELSE DISPLAY 'NOT' END-IF. \
                     COMPUTE X = A * A / 7. MOVE X TO E. DISPLAY E. \
                     COMPUTE X = A * B * A / B / A. MOVE X TO E. DISPLAY E. \
                     COMPUTE X ROUNDED = A * B * A * B / (A * B * A). MOVE X TO E. DISPLAY E. \
                     IF A * A / 7 = 2177330088534894690990322417094.40 THEN DISPLAY 'CUT' ELSE DISPLAY 'ALL' END-IF. \
                     STOP RUN.";
    check("mf-forty", data, procedure);
}

/// DISPLAY of numbers by the rules of Micro Focus (run.display-numbers = "micro-focus"): the
/// digits, with a sign after them, or before them if it is leading.
#[test]
fn display_of_numbers() {
    let data = "01 Z1 PIC S9(3) VALUE -12.\n01 Z2 PIC 9(3)V99 VALUE 4.5.\n01 Z3 PIC S9(3) SIGN LEADING SEPARATE VALUE -7.\n\
                01 Z4 PIC S9(3) SIGN TRAILING SEPARATE VALUE 8.\n\
                01 B1 PIC S9(4) COMP VALUE -1234.\n01 B2 PIC 9(3) COMP-5 VALUE 999.\n01 B3 PIC S9(9) COMP-5 VALUE -5.\n\
                01 B4 PIC 9(2) COMP-X VALUE 77.\n01 P1 PIC 9(5)V99 COMP-3 VALUE 123.45.\n01 P2 PIC 9(4) COMP-3 VALUE 12.";
    check("mf-display", data, "DISPLAY Z1 ' ' Z2 ' ' Z3 ' ' Z4. DISPLAY B1 ' ' B2 ' ' B3. DISPLAY P1 ' ' P2. \
                                ADD 1 TO B2. DISPLAY B2. STOP RUN.");
}

#[test]
fn comp_5_keeps_its_bytes() {
    // MF COMP-5 keeps the last bytes, also of a number with more digits than
    // its PICTURE; only ON SIZE ERROR goes by the PICTURE.
    let data = "01 U1 PIC 9(3) COMP-5 VALUE 999.\n01 U2 PIC 9(4) COMP-5 VALUE 3.\n01 S1 PIC S9(4) COMP-5 VALUE 9999.\n\
                01 S2 PIC S9(9) COMP-5 VALUE 999999999.\n01 D1 PIC S9(3)V9 COMP-5 VALUE 12.5.\n01 N PIC S9(9) VALUE -2.";
    check("mf-comp-5", data, "ADD 70000 TO U1. DISPLAY U1. SUBTRACT 5 FROM U2. DISPLAY U2. \
                              MOVE N TO U2. DISPLAY U2. ADD 30000 TO S1. DISPLAY S1. ADD 2000000000 TO S2. DISPLAY S2. \
                              COMPUTE D1 = D1 * 1000. DISPLAY D1. \
                              ADD 1 TO U1 ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY U1 END-ADD. \
                              MOVE 999 TO U1. ADD 1 TO U1 ON SIZE ERROR DISPLAY 'SIZE ' U1 END-ADD. \
                              COMPUTE U2 = N * 3 ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY U2 END-COMPUTE. \
                              STOP RUN.");
}
