//! COMP and COMP-6 of RM/COBOL 12 in Java: they do the same as with the interpreter. Java has
//! only the signs in a digit of SIGN"ASCII", and the manuals of RM/COBOL leave rules for
//! executing programs unknown which every program needs (see rules/RM-run.toml), so these
//! programs have the storage of RM/COBOL with those signs, and the rules of GnuCOBOL for the
//! rest. Neither COMP nor COMP-6 has such a sign.

mod common;

use cobaltite_semantics::{Dialect, EmbeddedSign, Options};
use common::{check_groups_by, source, with_files, with_rules};

fn rules() -> cobaltite_semantics::Rules {
    let mut rules = (*Options::of(Dialect::Rm).rules).clone();
    rules.run = rules.run.or(&Options::of(Dialect::GnuCobol).rules.run);
    rules.storage.embedded_sign = Some(EmbeddedSign::Ascii);
    rules
}

/// COMP is a digit in each byte, with a byte for the sign after them, 0Dh for negative numbers and
/// 0Ch for others (UG pp. 461-462). COMP-6 has two digits in each byte and no sign, and with an
/// odd number of them a half byte at the left which holds none (LRM p. 144; UG p. 472); it is
/// NUMERIC if each half byte is a digit (LRM p. 219).
#[test]
fn comp_and_comp_6() {
    let data = "01 G.\n 05 A PIC 9(3) COMP-6 VALUE 123.\n 05 B PIC S9(3)V9 COMP VALUE -12.5.\n 05 C PIC 9(5) COMP-6.\n\
                05 D PIC 9(2) COMP VALUE 7.\n01 H REDEFINES G PIC X(12).";
    let procedure = "
        DISPLAY A ' ' B ' ' D. DISPLAY G.
        MOVE 1234 TO A. ADD 1 TO B. COMPUTE C = A * 10 + 7. MOVE 345 TO D.
        DISPLAY A ' ' B ' ' C ' ' D. DISPLAY G.
        ADD 999 TO A ON SIZE ERROR DISPLAY 'SIZE' END-ADD. DISPLAY A.
        MOVE -3 TO A. SUBTRACT 20 FROM B. DISPLAY A ' ' B. DISPLAY G.
        IF A NUMERIC AND B NUMERIC AND C NUMERIC AND D NUMERIC DISPLAY 'NUMERIC' END-IF.
        MOVE ALL 'A' TO H.
        IF A NUMERIC DISPLAY 'A' ELSE DISPLAY 'NOT A' END-IF.
        IF B NUMERIC DISPLAY 'B' ELSE DISPLAY 'NOT B' END-IF.
        STOP RUN.";
    with_rules(rules(), || check_groups_by("rm-comp", &[vec![source("COMPS", data, procedure)]], &[], Dialect::GnuCobol));
}

/// STOP RUN with an integer sets RETURN-CODE before it ends (HRLHLHDRMF01U922; LRM p. 424), and ASSIGN TO PRINTER
/// without a name assigns the file to its SELECT name (LRM p. 79).
#[test]
fn stop_run_integer_and_printer_device_hrlhlhdrmf01u922_lrm_p79() {
    let program = with_files(
        "RMSTOP",
        "    SELECT P ASSIGN TO PRINTER.",
        "FD P.\n01 RP PIC X.",
        "01 N PIC 9(3) VALUE 5.",
        "        DISPLAY \"A\"\n        STOP RUN N\n        DISPLAY \"B\"\n        STOP RUN.",
    );
    with_rules(rules(), || check_groups_by("rm-stop-run-printer", &[vec![program]], &[], Dialect::GnuCobol));
}

/// GIVING of CALL and of the header is one more argument BY REFERENCE (LRM pp. 189-191, 283),
/// which Java does not have: such programs are refused, others not.
#[test]
fn giving_is_refused() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G PIC 9(3).\n\
                PROCEDURE DIVISION.\nCALL \"SUB\" GIVING G.\nSTOP RUN.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Y PIC 9(3).\n\
               PROCEDURE DIVISION GIVING Y.\nMOVE 7 TO Y.\nEXIT PROGRAM.\n";
    let errors = with_rules(rules(), || common::translated_together(&[main.to_string(), sub.to_string()], Dialect::GnuCobol)).unwrap_err();
    let refused = errors.iter().filter(|e| e.contains("GIVING as one more argument BY REFERENCE")).count();
    assert_eq!(refused, 2, "{errors:?}");
}
