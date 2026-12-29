      $SET DBCS"3"
      * PIC N: J and N count characters, of 2 bytes each
      * (HRLHLHCLANU045F005; HRLHLHDPF602; ANSI X3.23-1985, IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTNCH.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G VALUE ALL "-".
          05 T PIC N(6).
       01 J PIC 9 VALUE 3.
       01 N PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           CALL "GIVENCH" USING J N RETURNING T(J:N).
           DISPLAY G J N.
           CALL "GIVEHALF" USING J N GIVING T(J + 1:N).
           DISPLAY G J N.
           MOVE 5 TO J.
           MOVE 3 TO N.
           CALL "GIVENCH" USING J N RETURNING T(J:N).
           DISPLAY "BACK".
           STOP RUN.
       END PROGRAM PARTNCH.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVENCH.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(4) VALUE "abcd".
       LINKAGE SECTION.
       01 JX PIC 9.
       01 NX PIC 9.
       01 L PIC N(2).
       PROCEDURE DIVISION USING JX NX RETURNING L.
           DISPLAY "CALLED".
           MOVE W TO L.
           MOVE 1 TO JX.
           MOVE 2 TO NX.
           GOBACK.
       END PROGRAM GIVENCH.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVEHALF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC N(2).
       01 W PIC X(4) VALUE "efgh".
       LINKAGE SECTION.
       01 JX PIC 9.
       01 NX PIC 9.
       PROCEDURE DIVISION USING JX NX.
           MOVE W TO K.
           MOVE 6 TO JX.
           GOBACK GIVING K.
       END PROGRAM GIVEHALF.
