       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST066.
      * PST066: PREFETCH=100 and 250 rows. Expected: every row once, in
      * order, and the end after the last (G 10.2, 5-13, 14-26).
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
       01 I PIC S9(4) COMP VALUE 0.
       01 WRONG PIC S9(4) COMP VALUE 0.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT LEVEL FROM DUAL CONNECT
             BY LEVEL <= 250 ORDER BY 1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           PERFORM UNTIL SQLCODE NOT = 0
             ADD 1 TO I
             IF N NOT = I ADD 1 TO WRONG END-IF
             EXEC SQL FETCH C1 INTO :N END-EXEC
           END-PERFORM.
           MOVE SQLCODE TO E1.
           MOVE SQLERRD(3) TO E2.
           DISPLAY "end" E1 E2.
           MOVE I TO E1.
           DISPLAY "rows" E1.
           MOVE WRONG TO E1.
           DISPLAY "wrong" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
