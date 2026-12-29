      * EXHIBIT (HRLHLHPDF906): one line in the order of the
      * statement, with NAMED the names with all their groups
      * (urd1742952287901); CHANGED shows what has changed since
      * the statement was executed last, also after a CALL again.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXHIBITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9 VALUE 1.
       01 X PIC X(4) VALUE "ab".
       01 C PIC S9(9) COMP VALUE 106.
       01 G.
          05 H.
             10 T PIC X(3) VALUE "uvw".
       PROCEDURE DIVISION.
           EXHIBIT NAMED A "and" X.
           EXHIBIT A X C.
           EXHIBIT NAMED T OF G.
           CALL "CHANGES" USING A X.
           MOVE 2 TO A.
           CALL "CHANGES" USING A X.
           CALL "CHANGES" USING A X.
           STOP RUN.
       END PROGRAM EXHIBITS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHANGES.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9.
       01 M PIC X(4).
       PROCEDURE DIVISION USING L M.
           EXHIBIT CHANGED NAMED L M.
           EXHIBIT CHANGED L M "z".
           GOBACK.
       END PROGRAM CHANGES.
