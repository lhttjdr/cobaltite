       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(3) VALUE 33.
       01 B PIC S9(3) VALUE -12.
       01 E PIC ZZ9.
       01 X PIC X(5) VALUE "abc".
       01 G. 02 GN PIC 9(3) VALUE 7. 02 GX PIC X VALUE "z".
       PROCEDURE DIVISION.
       M.
           DISPLAY "T" X.
           MOVE A TO E. DISPLAY E.
           DISPLAY G.
           DISPLAY 5.
           DISPLAY -5.
           DISPLAY LENGTH OF X.
           STOP RUN.
