      * A part of the item after GIVING of a program which is only
      * described: it starts where J named it before the CALL, though
      * the description sets J (HRLHLHCLANU045F005; ANSI X3.23-1985,
      * 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DPART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           CALL "OUTSIDE" USING J GIVING T(J:4).
           DISPLAY T " " J.
           STOP RUN.
