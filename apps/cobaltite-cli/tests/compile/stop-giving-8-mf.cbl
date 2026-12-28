      $SET P64
      * The system area has 8 bytes with P64 (HRLHLHPDF804), and so has
      * the item of STOP RUN GIVING (HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOPWIDE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 F PIC S9(18) COMP-5 VALUE 9.
       PROCEDURE DIVISION.
           DISPLAY "A".
           STOP RUN GIVING F.
       END PROGRAM STOPWIDE.
