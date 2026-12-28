       IDENTIFICATION DIVISION.
       PROGRAM-ID. LINKCIRC.
      * No statement uses the tables, whose groups have no storage here:
      * a statement which does is refused (HRLHLHPDF40F).
       DATA DIVISION.
       LINKAGE SECTION.
       01 A.
          02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.
       01 C.
          02 D PIC 9 OCCURS 1 TO 5 DEPENDING ON E.
       01 E.
          02 F PIC 9 OCCURS 1 TO 5 DEPENDING ON C.
       PROCEDURE DIVISION.
           DISPLAY "RUNS".
           STOP RUN.
