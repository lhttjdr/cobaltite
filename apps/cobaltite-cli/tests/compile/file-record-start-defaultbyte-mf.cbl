      $SET DEFAULTBYTE"0"
      * The record area of a file starts with the byte of DEFAULTBYTE
      * (HRLHLHCPRO01U052), and has it again after CANCEL.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RECSTART.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "none.dat".
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD CONTAINS 6 TO 8 CHARACTERS.
       01 R1.
          05 A PIC X(4).
          05 N PIC 9(4) COMP-5.
       01 R2 PIC X(8).
       PROCEDURE DIVISION.
           IF R2 = LOW-VALUES DISPLAY "FIRST" END-IF.
           DISPLAY N.
           CALL "SETREC".
           CALL "SETREC".
           CANCEL "SETREC".
           CALL "SETREC".
           STOP RUN.
       END PROGRAM RECSTART.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETREC.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT G ASSIGN TO "none.dat".
       DATA DIVISION.
       FILE SECTION.
       FD G.
       01 S PIC X(4).
       PROCEDURE DIVISION.
           IF S = LOW-VALUES DISPLAY "NEW" ELSE DISPLAY S END-IF.
           MOVE "BUSY" TO S.
           GOBACK.
       END PROGRAM SETREC.
