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

/// A program inside a recursive one would need a frame of its own as well.
#[test]
fn recursive_program_with_another_in_it() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. RECOUT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 N PIC 9 VALUE 2.\nPROCEDURE DIVISION.\nCALL 'RECIN' USING N\nSTOP RUN.\nEND PROGRAM RECOUT.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. RECIN.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 M PIC 9.\n\
         LINKAGE SECTION.\n01 K PIC 9.\nPROCEDURE DIVISION USING K.\nIF K > 0 COMPUTE M = K - 1 CALL 'RECIN' USING M END-IF\n\
         CALL 'INNER'\nGOBACK.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\nDISPLAY 'IN'\nGOBACK.\nEND PROGRAM INNER.\n\
         END PROGRAM RECIN.\n";
    let errors = translated_together(&[program.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("RECIN can be called again before it came back")), "{errors:?}");
}
