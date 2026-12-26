      * UFI025: whether another file can have one which is open
      * EXTEND with SHARING WITH ALL OTHER; HRLHLHPDFA07 tells both.
      * unguaranteed gives 9/065.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCK MODE IS AUTOMATIC FILE STATUS S.
           SELECT G ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCK MODE IS AUTOMATIC FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 RF PIC X(3).
       FD G.
       01 RG PIC X(3).
       WORKING-STORAGE SECTION.
       01 S.
          02 S1 PIC X.
          02 S2 PIC X.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           WRITE RF FROM "ONE"
           CLOSE F
           OPEN I-O F
           DISPLAY "FIRST " S
           OPEN EXTEND SHARING WITH ALL OTHER G
           IF S1 = "9" AND S2 = X"41" DISPLAY "LOCKED" END-IF
           CLOSE F
           STOP RUN.
