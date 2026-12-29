      * An EXTERNAL item which is passed: SPAR has it as its
      * parameter, SOWN by its own description.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC 9 EXTERNAL.
       PROCEDURE DIVISION.
           MOVE 1 TO X.
           CALL "SPAR" USING X.
           CALL "SOWN" USING X.
           DISPLAY X.
           STOP RUN.
       END PROGRAM OUTE.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPAR.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION USING L.
           ADD 1 TO L.
           GOBACK.
       END PROGRAM SPAR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SOWN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC 9 EXTERNAL.
       LINKAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION USING L.
           ADD 1 TO X.
           GOBACK.
       END PROGRAM SOWN.
