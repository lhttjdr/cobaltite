       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLOCK.
      * ACCEPT of the date and the time, and a CLASS of the program.
      * Only what the run and the compiled program agree on is shown.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CLASS HEX IS "0" THRU "9" "A" THRU "F".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D6   PIC 9(6).
       01 D8   PIC 9(8).
       01 Y5   PIC 9(5).
       01 Y7   PIC 9(7).
       01 W    PIC 9.
       01 T    PIC 9(8).
       01 TX   PIC X(8).
       01 SHORT PIC 9(4).
       01 LOW6 PIC 9(6).
       01 LOW5 PIC 9(5).
       01 LOW4 PIC 9(4).
       01 H    PIC X(6) VALUE "09AF3C".
       01 NOT-H PIC X(6) VALUE "09AG3C".
       PROCEDURE DIVISION.
           ACCEPT D6 FROM DATE
           ACCEPT D8 FROM DATE YYYYMMDD
           ACCEPT Y5 FROM DAY
           ACCEPT Y7 FROM DAY YYYYDDD
           ACCEPT W FROM DAY-OF-WEEK
           ACCEPT T FROM TIME
           ACCEPT TX FROM TIME
           ACCEPT SHORT FROM DATE
           MOVE D8 TO LOW6
           MOVE Y7 TO LOW5
           MOVE D6 TO LOW4
           IF D6 = LOW6 DISPLAY "DATE" END-IF
           IF Y5 = LOW5 DISPLAY "DAY" END-IF
           IF W >= 1 AND W <= 7 DISPLAY "DAY-OF-WEEK" END-IF
           IF T < 24000000 AND TX IS NUMERIC DISPLAY "TIME" END-IF
           IF SHORT = LOW4 DISPLAY "SHORT" END-IF
           IF H IS HEX DISPLAY "HEX" END-IF
           IF NOT-H IS NOT HEX DISPLAY "NOT HEX" END-IF
           IF H(3:2) IS HEX DISPLAY "PART HEX" END-IF
           STOP RUN.
