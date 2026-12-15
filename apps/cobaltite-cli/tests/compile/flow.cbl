       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLOW.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 0.
       01 J PIC 9 VALUE 0.
       01 K PIC 99 VALUE 0.
       PROCEDURE DIVISION.
       MAIN SECTION.
       M1.
           PERFORM A1 THRU A2.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                   AFTER J FROM 1 BY 1 UNTIL J > 2
               ADD 1 TO K
           END-PERFORM.
           DISPLAY "K=" K.
           PERFORM WITH TEST AFTER UNTIL K > 10
               ADD 3 TO K
           END-PERFORM.
           DISPLAY "K=" K.
           ALTER SW TO PROCEED TO B2.
           PERFORM SW-P.
           GO TO C1 C2 C3 DEPENDING ON I.
           DISPLAY "FELL " I.
           MOVE 2 TO I.
           GO TO C1 C2 C3 DEPENDING ON I.
       C1.
           DISPLAY "C1".
       C2.
           DISPLAY "C2".
           STOP RUN.
       C3.
           DISPLAY "C3".
       A1.
           DISPLAY "A1".
       A2.
           DISPLAY "A2".
       SW-P.
       SW.
           GO TO B1.
       B1.
           DISPLAY "B1".
       B2.
           DISPLAY "B2".
