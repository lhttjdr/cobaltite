      * A part whose length an item tells, of a program which is only
      * described and sets both items: they count as before the CALL
      * (ANSI X3.23-1985, 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DPART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 2.
       01 N PIC 9 VALUE 4.
       PROCEDURE DIVISION.
           CALL "OUTSIDE" USING J N GIVING T(J:N).
           DISPLAY T " " J N.
           STOP RUN.
