       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST081.
      * PST081: two cursors for the same statement name. Expected:
      * synonyms: OPEN of the first processes the text prepared last (G
      * 10.2, 9-15).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       01 N PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT 1 FROM DUAL' END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT 2 FROM DUAL' END-EXEC.
           EXEC SQL DECLARE C2 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "fetch" E1.
           MOVE N TO E1.
           DISPLAY "n" E1.
           EXEC SQL CLOSE C1 END-EXEC.
           GO TO FINISH.
       FINISH.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
