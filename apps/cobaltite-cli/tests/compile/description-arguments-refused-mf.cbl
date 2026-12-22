       IDENTIFICATION DIVISION.
       PROGRAM-ID. DESCA.
      * An argument with a character which Shift_JIS has two codes
      * for (X'81BE' and X'879B') is refused, naming it, before the
      * program starts (HRLHLHPDF801, GUID-12D27CD2).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(6).
       PROCEDURE DIVISION.
           DISPLAY "STARTED"
           ACCEPT A FROM ARGUMENT-VALUE
           STOP RUN.
