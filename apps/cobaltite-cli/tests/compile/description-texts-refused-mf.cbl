       IDENTIFICATION DIVISION.
       PROGRAM-ID. DESCR.
      * A value for ACCEPT with a character which Shift_JIS has two
      * codes for (X'81BE' and X'879B') is refused, naming it, before
      * the program gets anything of it (GUID-12D27CD2).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(6).
       PROCEDURE DIVISION.
           DISPLAY "STARTED"
           ACCEPT A
           DISPLAY "ACCEPTED"
           STOP RUN.
