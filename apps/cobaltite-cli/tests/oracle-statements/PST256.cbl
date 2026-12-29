       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST256.
      * PST256: GET DESCRIPTOR after a DESCRIBE OUTPUT which ended with
      * SQL-02149. Expected: refused where it runs: no page says what
      * the descriptor has then (Database Error Messages 19, 154-7;
      * docs/evidence/README.md, "Pro\*COBOL: descriptors after an
      * error").
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 CNT PIC S9(9) COMP VALUE 1.
       01 VAL PIC S9(9) COMP VALUE 1.
       01 NUL PIC S9(9) COMP VALUE 0.
       01 NEG PIC S9(9) COMP VALUE -1.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'd' WITH MAX 1 END-EXEC.
           EXEC SQL PREPARE S FROM 'SELECT 1, 2 FROM DUAL' END-EXEC.
           EXEC SQL DESCRIBE OUTPUT S USING DESCRIPTOR 'd' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "describe" E1.
           EXEC SQL GET DESCRIPTOR 'd' :VAL = COUNT END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "get" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
