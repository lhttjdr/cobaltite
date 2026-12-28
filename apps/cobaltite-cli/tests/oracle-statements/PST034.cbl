       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST034.
      * PST034: global host variables in a contained program, one hidden
      * by its own. Expected: :REC1 and :REC1.VAR1 are those of the
      * outer program, :VAR1 its own (G 10.2, 2-17).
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
       01 REC1 GLOBAL.
             05 VAR1 PIC X(5).
             05 VAR2 PIC X(5).
       01 VAR1 PIC X(5) GLOBAL VALUE "keep".
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE SPACES TO REC1.
           CALL "INNER".
           DISPLAY VAR1 OF REC1 "," VAR2 OF REC1.
           GO TO FINISH.
       FINISH.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 VAR1 PIC S9(4).
       01 SHOWN PIC -(4)9.
       PROCEDURE DIVISION.
           EXEC SQL SELECT 'aa', 'bb' INTO :REC1 FROM DUAL END-EXEC.
           DISPLAY VAR1 OF REC1 "," VAR2 OF REC1.
           EXEC SQL SELECT 42 INTO :VAR1 FROM DUAL END-EXEC.
           MOVE VAR1 TO SHOWN.
           DISPLAY SHOWN.
           EXEC SQL SELECT 'cc' INTO :REC1.VAR1 FROM DUAL END-EXEC.
           EXIT PROGRAM.
       END PROGRAM INNER.
       END PROGRAM PST034.
