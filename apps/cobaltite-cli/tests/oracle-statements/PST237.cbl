       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST237.
      * PST237: a place-holder three times in a dynamic block, another
      * between them. Expected: each appearance has the value of its own
      * host variable, in the order of USING (Programmer's Guide 10.2,
      * 9-22).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 A PIC S9(4) COMP VALUE 5.
       01 B PIC S9(4) COMP VALUE 6.
       01 C PIC S9(4) COMP VALUE 7.
       01 D PIC S9(4) COMP VALUE 8.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS237'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS237 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           MOVE SPACES TO TXT.
           STRING "BEGIN INSERT INTO CBL_PS237 VALUES (:P, TO_C"
             "HAR(:P)); INSERT INTO CBL_PS237 VALUES (:Q, "
             "TO_CHAR(:P)); END;"
             DELIMITED BY SIZE INTO TXT.
           EXEC SQL PREPARE S1 FROM :TXT END-EXEC.
           EXEC SQL EXECUTE S1 USING :A, :B, :C, :D END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS237 WHERE K
             = 5 AND V = '6' OR K = 7 AND V = '8' END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS237 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
