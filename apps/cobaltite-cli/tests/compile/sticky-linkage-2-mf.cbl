      $SET STICKY-LINKAGE"2"
      * STICKY-LINKAGE"2" (HRCDRHCDIR6S): the example of the page, which
      * "runs to its end": all records of the LINKAGE SECTION keep their
      * links when SUB is called again, by ENT without parameters and by
      * SUB without one, compiled as with run (T0216).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PARAM PIC X VALUE "a".
       PROCEDURE DIVISION.
           CALL "SUB" USING PARAM
           CALL "ENT"
           CALL "SUB"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LINK-1 PIC X.
       01 LINK-2 PIC X.
       PROCEDURE DIVISION USING LINK-1.
           SET ADDRESS OF LINK-2 TO ADDRESS OF LINK-1
           DISPLAY LINK-1 LINK-2
           EXIT PROGRAM.
           ENTRY "ENT"
           DISPLAY LINK-1 LINK-2
           EXIT PROGRAM.
       END PROGRAM SUB.
