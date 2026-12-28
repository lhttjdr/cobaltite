       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST161.
      * PST161: a cursor in a called program: OPEN in the first call, a
      * FETCH in each, its host variable a parameter. Expected: open
      * between the calls, the next row each time, at the end 1403 (G
      * 10.2, 2-19, 5-10; Enterprise COBOL 6.4 Language Reference, p.
      * 320 (BY REFERENCE)).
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
       01 WHAT PIC X(5).
       01 A PIC S9(4) COMP VALUE 1.
       01 N PIC S9(4) COMP.
       01 RC PIC S9(9) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS161'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS161 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS161 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS161 VALUES (2, 'b') END-EXEC.
           MOVE "OPEN" TO WHAT.
           CALL "PS161B" USING WHAT A N RC.
           MOVE "FETCH" TO WHAT.
           MOVE 9 TO A.
           PERFORM 3 TIMES
             CALL "PS161B" USING WHAT A N RC
             MOVE N TO E1
             MOVE RC TO E2
             DISPLAY "row" E1 E2
           END-PERFORM.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS161 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       END PROGRAM PST161.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PS161B.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       LINKAGE SECTION.
       01 WHAT PIC X(5).
       01 A PIC S9(4) COMP.
       01 N PIC S9(4) COMP.
       01 RC PIC S9(9) COMP.
       PROCEDURE DIVISION USING WHAT A N RC.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT K FROM CBL_PS161 WHERE
             K >= :A ORDER BY K END-EXEC.
           IF WHAT = "OPEN"
             EXEC SQL OPEN C1 END-EXEC
           ELSE
             EXEC SQL FETCH C1 INTO :N END-EXEC
           END-IF.
           MOVE SQLCODE TO RC.
           EXIT PROGRAM.
       END PROGRAM PS161B.
