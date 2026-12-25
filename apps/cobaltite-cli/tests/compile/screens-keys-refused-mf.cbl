       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEYSR.
      * A key with a character which Shift_JIS has two codes for
      * (X'81BE' and X'879B') is refused, naming it (GUID-12D27CD2).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(4).
       PROCEDURE DIVISION.
           ACCEPT A AT 0101.
           DISPLAY "ACCEPTED" AT 0201.
           STOP RUN.
