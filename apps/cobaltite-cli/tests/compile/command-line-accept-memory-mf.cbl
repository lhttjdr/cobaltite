       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMMAND-LINE-ACCEPT-MEMORY-MF.
      * command_line_accept TRUE in the run-time configuration file
      * (HRRTRHRTCF0R): what the first ACCEPT puts into memory of
      * CBL_ALLOC_MEM (HRCLRHCALL1B) is known, as what the second one
      * puts there from the input.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P POINTER.
       LINKAGE SECTION.
       01 G.
          05 A PIC X(9).
          05 B PIC X(9).
       PROCEDURE DIVISION.
           CALL "CBL_ALLOC_MEM" USING P BY VALUE 18 0
           SET ADDRESS OF G TO P
           ACCEPT A
           ACCEPT B
           DISPLAY '[' A '][' B ']'
           STOP RUN.
