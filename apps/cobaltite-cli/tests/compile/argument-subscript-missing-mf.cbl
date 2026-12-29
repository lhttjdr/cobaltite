      * What BY CONTENT copies, though the program is not there:
      * the run ends at the CALL (ANSI X3.23-1985 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARGMIS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X(4) OCCURS 3 VALUE "abcd".
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           CALL "NOTHERE" USING BY CONTENT E(I)
               ON EXCEPTION DISPLAY "CALLED"
           END-CALL.
           MOVE 4 TO I.
           DISPLAY "BEFORE".
           CALL "NOTHERE" USING BY CONTENT E(I)
               ON EXCEPTION DISPLAY "CALLED"
           END-CALL.
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM ARGMIS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNUSED.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(4).
       PROCEDURE DIVISION USING K.
           DISPLAY "CALLED".
           GOBACK.
       END PROGRAM UNUSED.
