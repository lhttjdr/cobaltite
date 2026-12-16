//! Recursive programs, which have to do the same in Java as in the interpreter: each call has its
//! own LOCAL-STORAGE and parameters, and WORKING-STORAGE is shared.

mod common;

use common::{check_groups_by, translated_together};
use cobaltite_semantics::Dialect;

/// RECURSIVE of IBM, with and without LOCAL-STORAGE; a parameter BY CONTENT, a number and a group
/// as parameters, and RETURN-CODE, which all calls share.
#[test]
fn recursive() {
    let program = |main: &str, sub: &str, local: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {main}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 N PIC 9(2) VALUE 5.\n01 R PIC 9(6).\n01 G. 05 GX PIC X(3) VALUE 'abc'.\nPROCEDURE DIVISION.\n\
             CALL '{sub}' USING N R G\nDISPLAY R ' ' G ' ' RETURN-CODE\nMOVE 0 TO RETURN-CODE\nSTOP RUN.\nEND PROGRAM {main}.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. {sub} RECURSIVE.\nDATA DIVISION.\n\
             WORKING-STORAGE SECTION.\n01 DEPTH PIC 9(2) VALUE 0.\n01 W PIC 9(2).\n{local}\
             LINKAGE SECTION.\n01 K PIC 9(2).\n01 V PIC 9(6).\n01 H. 05 HX PIC X(3).\n\
             PROCEDURE DIVISION USING K V H.\nADD 1 TO DEPTH\n\
             IF K = 0\n  MOVE 1 TO V\n  MOVE 'xyz' TO H\nELSE\n  \
             COMPUTE W = K - 1\n  CALL '{sub}' USING BY CONTENT W BY REFERENCE V H\n  \
             MULTIPLY K BY V\nEND-IF\nMOVE K TO RETURN-CODE\nDISPLAY K ' ' DEPTH ' ' V\nGOBACK.\nEND PROGRAM {sub}.\n"
        )
    };
    let local = "LOCAL-STORAGE SECTION.\n01 L PIC 9(2).\n";
    check_groups_by("rec-ibm", &[vec![program("RECI", "RECIS", "")], vec![program("RECIL", "RECILS", local)]], &[], Dialect::Ibm);
}

/// Two programs of Micro Focus which call each other, each with LOCAL-STORAGE; a loop which is
/// running in the outer call.
#[test]
fn programs_which_call_each_other() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MUTMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 N PIC 9(2) VALUE 6.\nPROCEDURE DIVISION.\nCALL 'MUTEVEN' USING N\nSTOP RUN.\nEND PROGRAM MUTMAIN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. MUTEVEN.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n\
         01 M PIC 9(2).\n01 I PIC 9.\nLINKAGE SECTION.\n01 K PIC 9(2).\nPROCEDURE DIVISION USING K.\n\
         PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2\n  IF K > 0 AND I = 1\n    COMPUTE M = K - 1\n    \
         CALL 'MUTODD' USING M\n  END-IF\n  DISPLAY 'EVEN ' K ' ' I\nEND-PERFORM\nGOBACK.\nEND PROGRAM MUTEVEN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. MUTODD.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n\
         01 M PIC 9(2).\nLINKAGE SECTION.\n01 K PIC 9(2).\nPROCEDURE DIVISION USING K.\n\
         IF K > 0\n  COMPUTE M = K - 1\n  CALL 'MUTEVEN' USING M\nEND-IF\nDISPLAY 'ODD ' K\nGOBACK.\nEND PROGRAM MUTODD.\n";
    check_groups_by("rec-mutual", &[vec![program.to_string()]], &[], Dialect::MicroFocus);
}

/// A recursive program with programs in it, which use its GLOBAL items: those of WORKING-STORAGE
/// are the same for all calls, and LINKAGE is that of the call which is running. A program in
/// it has its own storage, the same for all calls of the one around it, as in the interpreter.
#[test]
fn recursive_program_with_others_in_it() {
    let program = |main: &str, sub: &str, recursive: &str, local: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {main}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 N PIC 9 VALUE 3.\nPROCEDURE DIVISION.\nCALL '{sub}' USING N\nDISPLAY 'N ' N\nSTOP RUN.\nEND PROGRAM {main}.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. {sub}{recursive}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 C PIC 9(2) VALUE 0 GLOBAL.\n{local}LINKAGE SECTION.\n01 K PIC 9 GLOBAL.\nPROCEDURE DIVISION USING K.\n\
             IF K > 0 COMPUTE M = K - 1 CALL '{sub}' USING M END-IF\n\
             CALL 'INNER' CALL 'OTHER' USING M\nDISPLAY 'BACK ' K ' ' M ' ' C\nGOBACK.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC 9(2) VALUE 0.\n\
             PROCEDURE DIVISION.\nADD 1 TO C W\nDISPLAY 'INNER ' K ' ' C ' ' W\nCALL 'OTHER' USING K\nGOBACK.\nEND PROGRAM INNER.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. OTHER COMMON.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC 9(2) VALUE 10.\n\
             LINKAGE SECTION.\n01 P PIC 9.\nPROCEDURE DIVISION USING P.\nADD P TO W\nDISPLAY 'OTHER ' P ' ' K ' ' W\nGOBACK.\nEND PROGRAM OTHER.\n\
             END PROGRAM {sub}.\n"
        )
    };
    let local = "LOCAL-STORAGE SECTION.\n01 M PIC 9 VALUE 0.\n";
    check_groups_by("rec-nested-mf", &[vec![program("RECNM", "RECNMS", "", local)]], &[], Dialect::MicroFocus);
    check_groups_by("rec-nested-ibm", &[vec![program("RECNI", "RECNIS", " RECURSIVE", local)]], &[], Dialect::Ibm);
}

/// Parameterized sections and DECLARE of Micro Focus in a recursive program: what a call of the
/// program has in them is its own, as its LOCAL-STORAGE.
#[test]
fn recursive_program_with_parameterized_sections() {
    let program = |then: &str, more: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. RECSMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 N PIC 9 VALUE 3.\nPROCEDURE DIVISION.\nCALL 'RECSSUB' USING N\nSTOP RUN.\nEND PROGRAM RECSMAIN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. RECSSUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 TD TYPEDEF.\n 03 TA PIC 9.\n 03 TB PIC X(2).\n01 G TD.\nLOCAL-STORAGE SECTION.\n01 M PIC 9.\n\
             LINKAGE SECTION.\n01 K PIC 9.\nPROCEDURE DIVISION USING K.\n\
             declare t as binary-long = K * 2\n\
             display 'STEP ' step(K) ' ' t ' ' TA of G TB of G\n{then}goback.\n\
             step section (i as binary-long) returning r as binary-long.\n\
             declare d as binary-long = i * 10\n\
             if i > 0 compute M = i - 1 call 'RECSSUB' using M end-if\n\
             compute r = d + i\nmove i to TA of G move 'ab' to TB of G\ndisplay 'D ' d ' I ' i.\n\
             {more}END PROGRAM RECSSUB.\n"
        )
    };
    check_groups_by("rec-sections", &[vec![program("", "")]], &[], Dialect::MicroFocus);
    // The interpreter does not give addresses to the storage of such a call, and a parameter
    // BY REFERENCE has one.
    let by_reference = program("perform show(content G)\n", "show section (reference h as TD).\ndisplay TA of h.\n");
    let errors = translated_together(&[by_reference], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("a CALL of RECSSUB, which can be running and uses pointers")), "{errors:?}");
}
