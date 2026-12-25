      $SET TRUNC
      * A size error without ON SIZE ERROR (yaGIFm~isanvDJYFRzN45g):
      * TRUNC cuts a COMP target to its picture (HRCDRHCDIR73,
      * e_tGrNvvqQi1SuyfwFUsHw), COMP-5 keeps what its bytes hold
      * (gor1gbCfj_mv7KpGDb7mTQ); a DISPLAY target without
      * HOSTARITHMETIC is undefined, and the program is refused there.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC 99 COMP VALUE 13.
       01 F PIC 99 COMP-5 VALUE 13.
       01 D PIC 99 VALUE 13.
       PROCEDURE DIVISION.
           ADD 150 TO B
           DISPLAY B
           ADD 150 TO F
           DISPLAY F
           ADD 150 TO D ON SIZE ERROR DISPLAY "SIZE ERROR" END-ADD
           DISPLAY D
           ADD 150 TO D
           DISPLAY "NOT REACHED"
           STOP RUN.
