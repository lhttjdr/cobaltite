       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSR.
      * A text of the description which Shift_JIS, the encoding of
      * the source, has no code for is refused, by run and by the
      * compiled program alike, before the task starts (dfhp4_receive).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(10).
       PROCEDURE DIVISION.
           DISPLAY "STARTED"
           EXEC CICS RECEIVE INTO(R) END-EXEC
           EXEC CICS RETURN END-EXEC.
