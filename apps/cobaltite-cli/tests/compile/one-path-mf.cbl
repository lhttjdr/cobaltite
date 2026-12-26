      * Two files of a run unit open on one path (HRLHLHCPRO01U019,
      * HRLHLHPDFA07): only two for INPUT; any other OPEN has the
      * status 9/065 (BKFHFHSHAFS012) and changes nothing, also of a
      * file of another program, which CANCEL closes.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.txt" FILE STATUS S.
           SELECT G ASSIGN TO "path.txt" FILE STATUS S.
           SELECT H ASSIGN TO "sorted.txt" FILE STATUS S.
           SELECT W ASSIGN TO "work".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 RF PIC X(3).
       FD G.
       01 RG PIC X(3).
       FD H.
       01 RH PIC X(3).
       SD W.
       01 RW PIC X(3).
       WORKING-STORAGE SECTION.
       01 S.
          02 S1 PIC X.
          02 S2 PIC X.
       01 WHAT PIC X(7).
       PROCEDURE DIVISION.
       MAIN-PART.
           OPEN OUTPUT F
           WRITE RF FROM "ONE"
           WRITE RF FROM "TWO"
           CLOSE F
           MOVE "INPUT" TO WHAT
           OPEN INPUT F
           PERFORM TELL
           OPEN INPUT G
           PERFORM TELL
           CLOSE G
           MOVE "I-O" TO WHAT
           OPEN I-O G
           PERFORM TELL
           MOVE "OUTPUT" TO WHAT
           OPEN OUTPUT G
           PERFORM TELL
           READ F
           DISPLAY RF
           READ F
           DISPLAY RF
           CLOSE F
           MOVE "CLOSED" TO WHAT
           OPEN EXTEND G
           PERFORM TELL
           CLOSE G
           OPEN INPUT F
           SORT W ON ASCENDING KEY RW USING G GIVING H
           DISPLAY "SORTED"
           CLOSE F
           CALL "U"
           MOVE "OTHER" TO WHAT
           OPEN OUTPUT F
           PERFORM TELL
           CANCEL "U"
           MOVE "AFTER" TO WHAT
           OPEN OUTPUT F
           PERFORM TELL
           CLOSE F
           STOP RUN.
       TELL.
           IF S1 = "9" AND S2 = X"41"
               DISPLAY WHAT "9/065"
           ELSE
               DISPLAY WHAT S
           END-IF.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. U.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT K ASSIGN TO "path.txt".
       DATA DIVISION.
       FILE SECTION.
       FD K.
       01 RK PIC X(3).
       PROCEDURE DIVISION.
           OPEN INPUT K
           GOBACK.
       END PROGRAM U.
