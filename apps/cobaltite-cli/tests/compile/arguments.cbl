       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARGUMENTS.
      * The arguments and the environment, as ACCEPT, DISPLAY and SET
      * get at them, a file assigned by a variable which the program
      * has set, and USE FOR DEBUGGING with the switch off.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. X WITH DEBUGGING MODE.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "COBALTITE_TEST_FILE"
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       WORKING-STORAGE SECTION.
       01 A PIC X(10).
       01 C PIC 99.
       01 L PIC X(40).
       01 V PIC X(20).
       PROCEDURE DIVISION.
       DECLARATIVES.
       DP SECTION.
           USE FOR DEBUGGING ON ALL PROCEDURES.
       DP1.
           DISPLAY "NOT WITH THE SWITCH OFF".
       END DECLARATIVES.
       MAIN SECTION.
       M1.
           ACCEPT C FROM ARGUMENT-NUMBER
           DISPLAY "COUNT " C
           ACCEPT L FROM COMMAND-LINE
           DISPLAY "LINE " L
           PERFORM 4 TIMES
               MOVE ALL "-" TO A
               ACCEPT A FROM ARGUMENT-VALUE
                   ON EXCEPTION DISPLAY "NO MORE " A
                   NOT ON EXCEPTION DISPLAY "VALUE " A
               END-ACCEPT
           END-PERFORM
           DISPLAY 2 UPON ARGUMENT-NUMBER
           ACCEPT A FROM ARGUMENT-VALUE
           DISPLAY "SECOND " A
           DISPLAY 9 UPON ARGUMENT-NUMBER
           ACCEPT A FROM ARGUMENT-VALUE
               ON EXCEPTION DISPLAY "NONE AFTER 9"
           END-ACCEPT
           DISPLAY "NEW LINE" UPON COMMAND-LINE
           ACCEPT L FROM COMMAND-LINE
           DISPLAY "LINE " L
           ACCEPT V FROM ENVIRONMENT "COBALTITE_NOT_THERE"
               ON EXCEPTION DISPLAY "NOT THERE [" V "]"
           END-ACCEPT
           SET ENVIRONMENT "COBALTITE_TEST_FILE" TO "set.dat   "
           ACCEPT V FROM ENVIRONMENT "COBALTITE_TEST_FILE"
           DISPLAY "SET [" V "]"
           DISPLAY "COBALTITE_TEST_X" UPON ENVIRONMENT-NAME
           DISPLAY "X1" UPON ENVIRONMENT-VALUE
           ACCEPT V FROM ENVIRONMENT-VALUE
           DISPLAY "X [" V "]"
           OPEN OUTPUT F
           MOVE "DATA" TO R
           WRITE R
           CLOSE F
           STOP RUN.
