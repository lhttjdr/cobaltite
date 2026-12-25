       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUNS.
      * A point which no manual settles (UCI003, UTF-16 data of an
      * odd number of bytes, dfhp3_dcprep): refused by run and by the
      * compiled program alike, with the code of the point.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC PIC X(5).
       PROCEDURE DIVISION.
           DISPLAY "STARTED"
           EXEC CICS PUT CONTAINER('C') CHANNEL('X') FROM('abc')
               FROMCCSID(1200) END-EXEC
           EXEC CICS GET CONTAINER('C') CHANNEL('X') INTO(REC)
               INTOCCSID(1202) END-EXEC
           DISPLAY "NOT REACHED"
           EXEC CICS RETURN END-EXEC.
