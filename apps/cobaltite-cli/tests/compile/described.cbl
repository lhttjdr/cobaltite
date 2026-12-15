       IDENTIFICATION DIVISION.
       PROGRAM-ID. DESCRIBED.
      * What a description of the input gives: the values for ACCEPT,
      * of which one is not used, the date and time, which go on by a
      * tick, a switch, USE FOR DEBUGGING, the arguments and the
      * environment, and STOP with a literal, which waits for nobody.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. X WITH DEBUGGING MODE.
       SPECIAL-NAMES.
           SWITCH-1 IS S1 ON STATUS IS S1-ON
           SWITCH-2 IS S2 ON STATUS IS S2-ON.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(10).
       01 C PIC 99.
       01 D PIC 9(8).
       01 T PIC 9(8).
       01 V PIC X(10).
       PROCEDURE DIVISION.
       DECLARATIVES.
       DP SECTION.
           USE FOR DEBUGGING ON M2.
       DP1.
           DISPLAY "DEBUGGING " DEBUG-NAME.
       END DECLARATIVES.
       MAIN SECTION.
       M1.
           ACCEPT A
           DISPLAY "ACCEPTED " A
           ACCEPT D FROM DATE YYYYMMDD
           ACCEPT T FROM TIME
           DISPLAY D " " T
           ACCEPT T FROM TIME
           DISPLAY T
           DISPLAY FUNCTION CURRENT-DATE
           IF S1-ON DISPLAY "S1 ON" ELSE DISPLAY "S1 OFF" END-IF
           IF S2-ON DISPLAY "S2 ON" ELSE DISPLAY "S2 OFF" END-IF.
       M2.
           ACCEPT C FROM ARGUMENT-NUMBER
           DISPLAY "COUNT " C
           ACCEPT A FROM ARGUMENT-VALUE
           DISPLAY "FIRST " A
           ACCEPT V FROM ENVIRONMENT "COBALTITE_X"
           DISPLAY "X [" V "]"
           ACCEPT V FROM ENVIRONMENT "COBALTITE_NONE"
               ON EXCEPTION DISPLAY "NONE"
           END-ACCEPT
           STOP "NOBODY WAITS"
           STOP RUN.
