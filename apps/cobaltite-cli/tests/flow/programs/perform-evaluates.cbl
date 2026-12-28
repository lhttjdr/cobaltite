      * What PERFORM evaluates after its first test.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EVALUATED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9.
       01 J PIC 9 VALUE 0.
       01 B PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           PERFORM VARYING I FROM 1 BY B UNTIL I > 2
               CONTINUE
           END-PERFORM.
           PERFORM WITH TEST AFTER UNTIL J > 1
               ADD 1 TO J
           END-PERFORM.
           PERFORM WITH TEST AFTER VARYING I FROM 1 BY 1 UNTIL I = 2
               CONTINUE
           END-PERFORM.
           STOP RUN.
