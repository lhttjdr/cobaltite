       IDENTIFICATION DIVISION.
       PROGRAM-ID. SEGMENTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TIMES PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       FIXED-ONE SECTION.
       START-HERE.
           PERFORM SEG-A.
           PERFORM SEG-A.
           PERFORM SEG-B.
           GO TO SEG-A-GO.
       HELPER.
           DISPLAY "HELPER " TIMES.
       SEG-A SECTION 60.
       SEG-A-GO.
           GO TO SEG-A-FIRST.
       SEG-A-FIRST.
           DISPLAY "FIRST " TIMES.
           ALTER SEG-A-GO TO PROCEED TO SEG-A-SECOND.
           ADD 1 TO TIMES.
           PERFORM HELPER.
           IF TIMES = 1 OR 3
               GO TO SEG-A-GO.
           GO TO SEG-A-OUT.
       SEG-A-SECOND.
           DISPLAY "SECOND " TIMES.
       SEG-A-OUT.
           IF TIMES > 4
               STOP RUN.
       SEG-B SECTION 61.
       SEG-B-1.
           DISPLAY "IN B " TIMES.
           ADD 1 TO TIMES.
