      $SET DEFAULTCALLS"1024"
      * With the call convention 1024 the item after RETURNING is the
      * first argument (HHMXCHMIXL19), so a part of it is passed as one
      * after USING is (HRLHLHCLANU045F005).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART1024.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 2.
       01 L PIC 9 VALUE 4.
       PROCEDURE DIVISION.
           CALL "SUBPART" USING J RETURNING T(2:4).
           DISPLAY T " " J.
           MOVE ALL "-" TO T MOVE 3 TO J.
           CALL "SUBPART" USING J RETURNING T(J:L).
           DISPLAY T " " J.
           STOP RUN.
       END PROGRAM PART1024.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBPART.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9.
       01 LV PIC 9(4).
       PROCEDURE DIVISION USING N RETURNING LV.
           MOVE 5 TO N.
           MOVE 6789 TO LV.
           GOBACK.
       END PROGRAM SUBPART.
