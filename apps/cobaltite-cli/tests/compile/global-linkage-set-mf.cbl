       IDENTIFICATION DIVISION.
       PROGRAM-ID. GLNK.
      * The contained program sets the address of the GLOBAL item
      * (HRLHLHPDF40A).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(4) VALUE 'ABCD'.
       LINKAGE SECTION.
       01 L GLOBAL.
          05 L1 PIC X.
          05 L2 PIC X OCCURS 3.
       PROCEDURE DIVISION.
           CALL 'S' USING R
           DISPLAY L
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(4).
       PROCEDURE DIVISION USING K.
           SET ADDRESS OF L TO ADDRESS OF K
           MOVE 'XY' TO L
           GOBACK.
       END PROGRAM S.
       END PROGRAM GLNK.
