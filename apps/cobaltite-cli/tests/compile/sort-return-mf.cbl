      * SORT-RETURN is S9(4) COMP (HRLHLHCLANU020), whatever size
      * RETURN-CODE has: with TRUNC it holds 4 digits, and RETURN-CODE
      * of RTNCODE-SIZE"4" holds 9. 16 in it ends the SORT after the
      * next RELEASE. Compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SORTRET.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT W ASSIGN TO "SORTWK".
       DATA DIVISION.
       FILE SECTION.
       SD W.
       01 RW PIC X.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 12345 TO SORT-RETURN RETURN-CODE.
           ADD 1 TO SORT-RETURN RETURN-CODE.
           DISPLAY SORT-RETURN.
           DISPLAY RETURN-CODE.
           MOVE 0 TO RETURN-CODE.
           SORT W ASCENDING RW
               INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP.
           DISPLAY SORT-RETURN.
           STOP RUN.
       INP SECTION.
           RELEASE RW FROM "b".
           MOVE 16 TO SORT-RETURN.
           RELEASE RW FROM "a".
       OUTP SECTION.
           RETURN W AT END DISPLAY "END".
       END PROGRAM SORTRET.
