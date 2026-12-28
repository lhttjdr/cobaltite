       IDENTIFICATION DIVISION.
       PROGRAM-ID. GLNK.
      * The contained program uses the GLOBAL item at the address which
      * this one has set (HRLHLHPDF40A).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(4) VALUE 'ABCD'.
       LINKAGE SECTION.
       01 L GLOBAL.
          05 L1 PIC X.
          05 L2 PIC X OCCURS 3.
       PROCEDURE DIVISION.
           SET ADDRESS OF L TO ADDRESS OF R
           CALL 'S' USING R
           DISPLAY L '|' R
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(4).
       PROCEDURE DIVISION USING K.
           DISPLAY L '-' L2(2)
           MOVE 'X' TO L1
           MOVE 'Y' TO L2(3)
           GOBACK.
       END PROGRAM S.
       END PROGRAM GLNK.
