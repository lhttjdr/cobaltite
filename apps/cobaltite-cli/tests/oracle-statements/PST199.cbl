       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST199.
      * PST199: OPEN of a cursor of a prepared block with a host
      * variable of USING. Expected: the block is executed, and the host
      * variable has what it gives, as with EXECUTE (Programmer's Guide
      * 10.2, 11-22, 9-21).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 N PIC S9(4) COMP.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL PREPARE S1 FROM 'BEGIN :A := :A + 1; END;' END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           MOVE 5 TO N.
           EXEC SQL OPEN C1 USING :N, :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           MOVE N TO E1.
           DISPLAY "n" E1.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "close" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
