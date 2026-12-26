       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISVARSHORT.
      * A block of PL/SQL gives a VARCHAR three characters of two bytes
      * at a database in JA16SJIS. "For output variables, set the length
      * field to the maximum length allowed by the string field"
      * (Pro*COBOL Programmer's Guide 19c, 6.1.2, GUID-9F511045; 10.2,
      * 6-1): with 10 there the value comes whole, its length in bytes;
      * with 5, less than the value has, no page tells what the program
      * gets: the point USQ096, refused (T0634).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN.
             10 SQLWARN0 PIC X.
             10 SQLWARN1 PIC X.
             10 SQLWARN2 PIC X.
             10 SQLWARN3 PIC X.
             10 SQLWARN4 PIC X.
             10 SQLWARN5 PIC X.
             10 SQLWARN6 PIC X.
             10 SQLWARN7 PIC X.
          05 SQLEXT PIC X(8).
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 TXT PIC X(10) VARYING.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 10 TO TXT-LEN.
           PERFORM GIVE.
           MOVE 5 TO TXT-LEN.
           PERFORM GIVE.
           DISPLAY "NOT REACHED".
           STOP RUN.
       GIVE.
           MOVE SPACES TO TXT-ARR.
           EXEC SQL EXECUTE
             BEGIN
               :TXT := UNISTR('\3042\3044\3046');
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE TXT-LEN TO SHOWN-N.
           IF TXT-ARR(1:6) = X"82A082A282A4"
             DISPLAY "THREE CHARACTERS" SHOWN-N
           END-IF.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
