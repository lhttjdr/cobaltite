      * Files whose name starts a process on UNIX, by dd_ and by a
      * literal: > (BKFHFHNAMES013), < (BKFHFHNAMES014) and |
      * (BKFHFHNAMES015), and PRINTER-1, the file LPT2 (15.2.3 of
      * prdevc), which dd_LPT2 maps, and SORT with pipes.
      * The end of a command which has
      * the standard output is shown where CLOSE is. A write to one
      * which has ended has the status 9/042 (HRERRHRERR18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "OUT" LINE SEQUENTIAL FILE STATUS S.
           SELECT G ASSIGN TO "<printf 'one\ntwo\n'"
               LINE SEQUENTIAL FILE STATUS S.
           SELECT H ASSIGN TO "| cat" LINE SEQUENTIAL FILE STATUS S.
           SELECT K ASSIGN TO ">exit 5" LINE SEQUENTIAL
               FILE STATUS S.
           SELECT P ASSIGN TO PRINTER-1 FILE STATUS S.
           SELECT A ASSIGN TO "<printf 'b\na\n'" LINE SEQUENTIAL.
           SELECT B ASSIGN TO ">cat" LINE SEQUENTIAL.
           SELECT W ASSIGN TO "w".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 RF PIC X(9).
       FD G.
       01 RG PIC X(9).
       FD H.
       01 RH PIC X(9).
       FD K.
       01 RK PIC X(9).
       FD P.
       01 RP PIC X(9).
       FD A.
       01 RA PIC X(9).
       FD B.
       01 RB PIC X(9).
       SD W.
       01 RW PIC X(9).
       WORKING-STORAGE SECTION.
       01 S.
          02 S1 PIC X.
          02 S2 PIC X.
       01 N PIC 9(6) VALUE 0.
       PROCEDURE DIVISION.
           DISPLAY "FIRST"
           OPEN OUTPUT F
           WRITE RF FROM "SECOND"
           CLOSE F
           DISPLAY "THIRD " S
           OPEN INPUT G
           PERFORM UNTIL S1 = "1"
               READ G NOT AT END DISPLAY "READ " RG S END-READ
           END-PERFORM
           CLOSE G
           OPEN I-O H
           WRITE RH FROM "TO CAT"
           MOVE SPACES TO RH
           READ H
           DISPLAY "BACK " RH S
           CLOSE H
      *    More than the pipes hold before the first READ.
           OPEN I-O H
           PERFORM 50000 TIMES
               WRITE RH FROM "ALL OF IT"
           END-PERFORM
           PERFORM 50000 TIMES
               MOVE SPACES TO RH
               READ H
               IF RH = "ALL OF IT" ADD 1 TO N END-IF
           END-PERFORM
           CLOSE H
           DISPLAY "HELD " N
           MOVE 0 TO N
           SORT W ASCENDING KEY RW USING A GIVING B
           DISPLAY "SORTED"
           OPEN OUTPUT K
           PERFORM UNTIL S1 = "9" OR N > 100000
               ADD 1 TO N
               WRITE RK FROM "LOST"
           END-PERFORM
           IF S1 = "9" AND S2 = X"2A" DISPLAY "BROKEN" END-IF
           CLOSE K
           DISPLAY "CLOSED " S
           OPEN OUTPUT P
           WRITE RP FROM "PRINTED"
           CLOSE P
           DISPLAY "LAST " S
           STOP RUN.
